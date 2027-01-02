//! The run pipeline (REQ-5 fetch discipline, REQ-7 resumable state,
//! REQ-8 cap and dry-run, REQ-9 idempotent ids).
//!
//! Per run: load config + state → for each source (sorted by id,
//! deterministic): policy check (deny, robots), rate-limit spacing,
//! fetch, parse, rubric quote-or-reject, content-hash change
//! detection → findings into the index → corroborate → select the
//! top-N (`--cap`, default 40) un-digested findings by (evidence desc,
//! fetched-date desc) → write digests atomically into `intel/` → save
//! state. A run that finds nothing is a no-op success, not an error.

use crate::compliance::{host_of, Decision, Policy, RateLimiter, SystemClock};
use crate::config::{Config, Source, SourceClass, SourceKind};
use crate::digest::{self, DigestInput};
use crate::error::Result;
use crate::grade::{self, GradeRow};
use crate::ids;
use crate::rubric;
use crate::scrape::{self, Candidate, Fetcher};
use crate::state::{self, CrawlState, Cursor, Finding, FindingStatus, FindingsIndex, SkipRecord};
use std::path::{Path, PathBuf};

/// Run options.
#[derive(Debug, Clone)]
pub struct RunOpts {
    /// Top-N un-digested findings to digest this run (REQ-8; default 40).
    pub cap: usize,
    /// Print the planned top-N from the index without fetching or
    /// writing (REQ-8 oracle).
    pub dry_run: bool,
    /// Config directory (`config/`).
    pub config_dir: PathBuf,
    /// State directory (`state/`).
    pub state_dir: PathBuf,
    /// Digest output directory (`intel/`).
    pub intel_dir: PathBuf,
    /// Max pages fetched per source per run (bounds runtime).
    pub page_budget: u32,
    /// Run every source regardless of cadence (--all).
    pub all_sources: bool,
}

impl Default for RunOpts {
    fn default() -> Self {
        Self {
            cap: 40,
            dry_run: false,
            config_dir: PathBuf::from("config"),
            state_dir: PathBuf::from("state"),
            intel_dir: PathBuf::from("intel"),
            page_budget: 2,
            all_sources: false,
        }
    }
}

/// What one run did (one status line per source, need-radar intel.rs style).
#[derive(Debug, Default)]
pub struct RunReport {
    /// `source: status` lines in deterministic order.
    pub lines: Vec<String>,
    /// Findings added this run.
    pub findings_new: usize,
    /// Policy skips recorded this run.
    pub skips: usize,
    /// Digests written this run (filenames).
    pub digests: Vec<String>,
    /// True when `--dry-run`.
    pub dry_run: bool,
    /// Per-source aperture: scanned (candidates examined) vs matched
    /// (rubric-admitted). The gauge that separates "the market published
    /// nothing" from "our rubric missed it" (2026-12-27 lesson: a stable
    /// digest count was ambiguous evidence for a week).
    pub flow: Vec<SourceFlow>,
}

/// One source's aperture for a run.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SourceFlow {
    /// Stable source id.
    pub source: String,
    /// Signal class.
    pub class: String,
    /// Candidates examined this run (the aperture).
    pub scanned: usize,
    /// Candidates the rubric admitted.
    pub matched: usize,
    /// Findings added this run.
    pub new_findings: usize,
}

/// Per-run aperture counters, persisted as
/// `problemminer.scan-counters.v1` for history (the gauge that makes the
/// aperture visible: scanned vs matched per source, per run).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ScanCounters {
    /// RFC3339 run timestamp.
    pub generated_at: String,
    /// Per-source aperture for the run.
    pub sources: Vec<SourceFlow>,
}

/// Counters to persist after a run: a run that fetched nothing (every
/// source skipped as not-due) keeps the previous gauge instead of erasing
/// the day's aperture (2027-01-02: a second same-day run overwrote the
/// counters with an empty source list).
pub fn counters_to_persist(
    previous: Option<ScanCounters>,
    generated_at: String,
    flow: Vec<SourceFlow>,
) -> Option<ScanCounters> {
    if flow.is_empty() {
        previous
    } else {
        Some(ScanCounters {
            generated_at,
            sources: flow,
        })
    }
}

/// Load-or-default state files (REQ-7: loud starts).
fn load_state(state_dir: &Path) -> Result<(CrawlState, FindingsIndex)> {
    let crawl =
        state::load_crawl(&state_dir.join("problemminer.crawl-state.v1.json"))?.unwrap_or_default();
    let index = state::load_index(&state_dir.join("problemminer.findings-index.v1.json"))?
        .unwrap_or_default();
    Ok((crawl, index))
}

/// Run the pipeline.
///
/// # Errors
///
/// Config failures, wrong-kind state files, and I/O failures abort the
/// run; per-source fetch failures are recorded skips, never aborts.
pub async fn run(opts: &RunOpts) -> Result<RunReport> {
    let cfg = Config::load(&opts.config_dir)?;
    let (mut crawl, mut index) = load_state(&opts.state_dir)?;

    let limiter = RateLimiter::new();
    let clock = SystemClock;
    let policy = Policy {
        deny_hosts: &cfg.deny.deny_hosts,
        limits: &cfg.ratelimits,
        clock: &clock,
    };

    let mut report = RunReport {
        flow: Vec::new(),
        dry_run: opts.dry_run,
        ..RunReport::default()
    };

    if opts.dry_run {
        // Planned top-N from the index; no fetch, no write (REQ-8).
        let today = ids::today();
        let picks = select_top_n(&index, opts.cap, &today);
        report.lines.push(format!(
            "dry-run: {} un-digested candidates, top-{} planned:",
            picks.len(),
            opts.cap.min(picks.len())
        ));
        for (finding, _row, evidence) in &picks {
            report.lines.push(format!(
                "  {evidence:.2} {} {} {}",
                finding.fetched_on,
                finding.id,
                finding.company_slug.clone() + "/" + &finding.problem_slug
            ));
        }
        return Ok(report);
    }

    let fetcher = scrape::FetchKitFetcher::new();
    let today = ids::today();

    for source in sorted_sources(&cfg) {
        let cadence = source.cadence.as_str();
        let last = crawl.last_fetch.get(&source.id).map(|s| s.as_str());
        if !opts.all_sources && !cadence_due(cadence, last, &today) {
            let line = format!("{cadence}: {cadence} cadence, last fetch {last:?} - skipped (not due; --all to force)");
            report.lines.push(line);
            continue;
        }
        let (line, flow) = run_source(
            source,
            &cfg,
            &policy,
            &limiter,
            &fetcher,
            &mut crawl,
            &mut index,
            &mut report,
            opts,
            &today,
        )
        .await?;
        if let Some(flow) = flow {
            report.flow.push(flow);
        }
        report.lines.push(line);
    }

    // Digest selection + emission (REQ-8 cap).
    let picks = select_top_n(&index, opts.cap, &today);
    emit_digests(opts, &cfg, &mut index, picks, &mut report)?;

    let counters_path = opts.state_dir.join("problemminer.scan-counters.v1.json");
    let previous = crate::state::load_counters(&counters_path)?;
    if let Some(counters) = counters_to_persist(previous, ids::now_rfc3339(), report.flow.clone()) {
        crate::state::save_counters(&counters_path, &counters)?;
    }
    state::save_crawl(
        &opts.state_dir.join("problemminer.crawl-state.v1.json"),
        &crawl,
    )?;
    state::save_index(
        &opts.state_dir.join("problemminer.findings-index.v1.json"),
        &index,
    )?;
    Ok(report)
}

/// Write the selected digests into `intel/` (REQ-4, REQ-8) and mark
/// the findings digested in the index.
///
/// # Errors
///
/// Template lint failures and I/O errors abort (the run's fetch phase
/// has already succeeded; state is saved by the caller only on total
/// success).
fn emit_digests(
    opts: &RunOpts,
    cfg: &Config,
    index: &mut FindingsIndex,
    picks: Vec<(Finding, GradeRow, f64)>,
    report: &mut RunReport,
) -> Result<()> {
    // Digest filenames are the ingest identity (REQ-4: the stem is
    // need-radar's signal title), so two findings of the same
    // authority × problem on the same day must never share a file —
    // the second write would silently destroy the first signal
    // (observed live 2026-12-26: two UNITE building-maintenance
    // tenders, different notice URLs and deadlines, same stem).
    // Disambiguate deterministically: first pick keeps the plain
    // grammar stem, a collidee gets its finding-id prefix inserted
    // into the problem slug (stable across re-runs — the id is a
    // content hash of class+url+slug). Existing digests from earlier
    // runs are also reserved so a new finding can't overwrite one.
    let mut used_names: std::collections::BTreeSet<String> = std::fs::read_dir(&opts.intel_dir)
        .map(|rd| {
            rd.filter_map(std::result::Result::ok)
                .filter(|e| e.path().extension().is_some_and(|x| x == "md"))
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    for (finding, row, evidence_final) in picks {
        let matched = rubric::Matched {
            pattern_id: finding.pattern_id.clone(),
            label: finding.problem_label.clone(),
            tier: finding.tier,
            quote: finding.quote.clone(),
        };
        let rub = cfg.rubric(finding.class);
        let fit = cfg.fit_for(&finding.pattern_id);
        let input = DigestInput {
            finding: &finding,
            matched: &matched,
            row,
            estate_fit: fit,
            risk_value: grade::risk(rub),
            risk_note: rub.risk_note.clone(),
            evidence_final,
            buyer_note: grade::buyer_label(grade::buyer_scope(finding.class)).to_string(),
        };
        let mut rendered = digest::render(&input);
        if !used_names.insert(rendered.filename.clone()) {
            // Stem collision (same day + authority + problem slug):
            // insert the finding-id prefix after the problem slug —
            // deterministic, id-stable, still <company>-<problem…> per
            // the REQ-4 grammar (the id rides in the problem slug).
            let id8 = finding.id.get(3..11).unwrap_or(&finding.id).to_string();
            rendered.filename = format!(
                "{}-{}-{}-{}.md",
                finding.fetched_on, finding.company_slug, finding.problem_slug, id8
            );
            let _ = used_names.insert(rendered.filename.clone());
        }
        digest::lint(&rendered.content)?;
        let path = opts.intel_dir.join(&rendered.filename);
        write_atomic(&path, &rendered.content)?;
        if let Some(stored) = index.findings.get_mut(&finding.id) {
            stored.status = FindingStatus::Digested;
            stored.digest_file = Some(rendered.filename.clone());
        }
        report.digests.push(rendered.filename.clone());
        report.lines.push(format!("digest: {}", rendered.filename));
    }
    Ok(())
}

/// Sources sorted by id — deterministic run order.
fn sorted_sources(cfg: &Config) -> Vec<&Source> {
    let mut sources: Vec<&Source> = cfg.sources.iter().collect();
    sources.sort_by(|a, b| a.id.cmp(&b.id));
    sources
}

#[allow(clippy::too_many_arguments)]
/// Cadence gate: is `source` due for a fetch today? Pure function of the
/// cadence tier, the last successful fetch date, and today's date.
/// Unknown cadence values are rejected at config load, so this match is
/// total in practice; `last_fetch` absent means never fetched (due).
#[must_use]
pub fn cadence_due(cadence: &str, last_fetch: Option<&str>, today: &str) -> bool {
    let Some(last) = last_fetch else {
        return true;
    };
    let days = match crate::grade::civil_days(last, today) {
        Some(d) => d,
        None => return true,
    };
    match cadence {
        "daily" => days >= 1,
        "weekly" => days >= 7,
        "monthly" => days >= 28,
        _ => true,
    }
}

async fn run_source(
    source: &Source,
    cfg: &Config,
    policy: &Policy<'_>,
    limiter: &RateLimiter,
    fetcher: &dyn Fetcher,
    crawl: &mut CrawlState,
    index: &mut FindingsIndex,
    report: &mut RunReport,

    opts: &RunOpts,
    today: &str,
) -> Result<(String, Option<SourceFlow>)> {
    // Deny-by-default policy gate (checked before any fetch, robots
    // included).
    match policy.check(&source.url)? {
        Decision::Allow => {}
        Decision::Deny(reason) => {
            record_skip(index, report, &source.id, &source.url, &reason);
            return Ok((format!("{}: DENIED ({reason})", source.id), None));
        }
    }

    // Pagination cursor: resume where the last run stopped (REQ-7).
    // Rolling-window sources (`fresh = true`) always start at page 1:
    // the window slid since yesterday, so an old cursor points into a
    // different result set.
    let mut page = if source.fresh {
        1
    } else {
        crawl.cursors.get(&source.id).map(|c| c.page).unwrap_or(1)
    };
    let mut candidates: Vec<Candidate> = Vec::new();
    let mut pages_done = 0;
    while pages_done < opts.page_budget.max(1) && pages_done < source.max_pages.max(1) {
        let paged_url = paginated(&source.url, page);
        if let Decision::Deny(reason) = policy.check(&paged_url)? {
            record_skip(index, report, &source.id, &paged_url, &reason);
            return Ok((format!("{}: DENIED ({reason})", source.id), None));
        }

        // robots.txt gate (TTL-cached per host). API-class sources
        // skip it: robots.txt governs crawlers, not clients of a
        // documented public read API (2026-12-24 resolution; see
        // config::SourceKind). Every other REQ-5 gate above and below
        // this block still runs.
        if source.kind == SourceKind::Scrape {
            if let Decision::Deny(reason) = policy.robots_check(&paged_url, crawl, fetcher).await? {
                record_skip(index, report, &source.id, &paged_url, &reason);
                return Ok((format!("{}: SKIP ({reason})", source.id), None));
            }
        }

        // Per-domain rate limit (REQ-5): hard floor 2s, config may raise.
        if let Some(host) = host_of(&paged_url) {
            policy.respect_rate_limit(&host, limiter).await?;
        }

        let body = match fetcher.fetch_text(&paged_url, &[]).await {
            Ok(b) => b,
            Err(crate::scrape::ScrapeError::HttpStatus(status @ (401 | 403))) => {
                // Public-data-only: a 401/403 is "skip and record",
                // never "retry harder" (REQ-5).
                let reason = format!("http {status} — public-data-only: skip and record");
                record_skip(index, report, &source.id, &paged_url, &reason);
                return Ok((format!("{}: SKIP ({reason})", source.id), None));
            }
            Err(crate::scrape::ScrapeError::HttpStatus(status)) => {
                record_skip(
                    index,
                    report,
                    &source.id,
                    &paged_url,
                    &format!("http {status}"),
                );
                return Ok((format!("{}: SKIP (http {status})", source.id), None));
            }
            Err(e) => {
                record_skip(
                    index,
                    report,
                    &source.id,
                    &paged_url,
                    &format!("fetch failed: {e}"),
                );
                return Ok((format!("{}: SKIP ({e})", source.id), None));
            }
        };

        let parsed = scrape::parse_body(source.format, &body, &source.company, today)
            .map_err(|e| crate::error::Error::Parse(source.id.clone(), e.to_string()))?;
        let before = candidates.len();
        candidates.extend(parsed);
        let on_page = candidates.len() - before;

        // Exhausted this source's pagination → clear the cursor so the
        // next run starts fresh; otherwise persist it for resume.
        // Fresh (rolling-window) sources never persist a cursor.
        if source.fresh {
            if on_page == 0 {
                break;
            }
            page += 1;
            pages_done += 1;
        } else if on_page == 0 || page >= 20 {
            crawl.cursors.remove(&source.id);
            break;
        } else {
            page += 1;
            pages_done += 1;
            crawl.cursors.insert(
                source.id.clone(),
                Cursor {
                    page,
                    updated_at: ids::now_rfc3339(),
                },
            );
        }
    }

    // Rubric quote-or-reject + change detection → findings.
    let rub = cfg.rubric(source.class);
    let total = candidates.len();
    let mut new = 0usize;
    let mut scanned = 0usize;
    let mut matched_n = 0usize;
    for candidate in candidates {
        scanned += 1;
        let hash = ids::content_hash(candidate.body.as_bytes());
        if crawl.seen.get(&candidate.url).is_some_and(|h| *h == hash) {
            continue; // unchanged content never re-digests (REQ-7)
        }
        let Some(matched) = rubric::evaluate(&candidate.body, rub) else {
            crawl.seen.insert(candidate.url, hash); // seen, no signal
            continue;
        };
        matched_n += 1;
        let id = ids::short_id(&[
            source.class.as_str(),
            &candidate.url,
            &format!(
                "{}-{}",
                ids::slug(&candidate.company),
                ids::slug(&matched.pattern_id)
            ),
        ]);
        if index.findings.contains_key(&id) {
            continue; // idempotent re-runs (REQ-9)
        }
        let company_slug = ids::slug(&candidate.company);
        index.findings.insert(
            id.clone(),
            Finding {
                id,
                class: source.class,
                source_id: source.id.clone(),
                company: candidate.company,
                company_slug,
                problem_slug: ids::slug(&matched.pattern_id),
                problem_label: matched.label,
                url: candidate.url.clone(),
                anchor: candidate.anchor,
                quote: matched.quote,
                pattern_id: matched.pattern_id,
                tier: matched.tier,
                fetched_on: candidate.fetched_on,
                source_date: candidate.source_date,
                deadline: candidate.deadline,
                status: FindingStatus::Candidate,
                digest_file: None,
                corroborated: false,
                first_seen: ids::now_rfc3339(),
                contacts: crate::handoff::extract_contacts(&candidate.body),
            },
        );
        new += 1;
        crawl.seen.insert(candidate.url, hash);
    }
    report.findings_new += new;
    crawl
        .last_fetch
        .insert(source.id.clone(), today.to_string());

    let flow = SourceFlow {
        source: source.id.clone(),
        class: source.class.as_str().to_string(),
        scanned,
        matched: matched_n,
        new_findings: new,
    };
    Ok((
        format!(
            "{}: {total} candidates ({scanned} scanned, {matched_n} matched), {new} new findings (class {})",
            source.id,
            source.class.as_str()
        ),
        Some(flow),
    ))
}

/// Append `page` to a URL that supports it (HN Algolia and GitHub both
/// take `&page=N`; sources use fixed per_page in their config URLs).
#[must_use]
fn paginated(url: &str, page: u64) -> String {
    if page <= 1 {
        return url.to_string();
    }
    if url.contains('?') {
        format!("{url}&page={page}")
    } else {
        format!("{url}?page={page}")
    }
}

fn record_skip(
    index: &mut FindingsIndex,
    report: &mut RunReport,
    source_id: &str,
    target: &str,
    reason: &str,
) {
    index
        .skips
        .entry(source_id.to_string())
        .or_default()
        .push(SkipRecord {
            source_id: source_id.to_string(),
            target: target.to_string(),
            reason: reason.to_string(),
            at: ids::now_rfc3339(),
        });
    report.skips += 1;
}

/// Select the top-N un-digested findings by (evidence desc,
/// fetched-date desc), with corroboration applied (REQ-3/REQ-8).
/// Returns (finding, graded row) pairs in selection order.
#[must_use]
pub fn select_top_n(
    index: &FindingsIndex,
    cap: usize,
    today: &str,
) -> Vec<(Finding, GradeRow, f64)> {
    // Corroboration: group by (company_slug, problem_slug); ≥2 distinct
    // classes → step the best base row up one row, capped at 0.9
    // (REQ-3); guesses never step (they are never in the index).
    let mut groups: std::collections::BTreeMap<(String, String), Vec<(String, SourceClass)>> =
        std::collections::BTreeMap::new();
    for f in index.findings.values() {
        groups
            .entry((f.company_slug.clone(), f.problem_slug.clone()))
            .or_default()
            .push((f.id.clone(), f.class));
    }
    let corroborated: std::collections::BTreeMap<String, bool> = groups
        .into_values()
        .flat_map(|members| {
            let mut classes: Vec<SourceClass> = members.iter().map(|(_, c)| *c).collect();
            classes.sort();
            classes.dedup();
            let yes = classes.len() >= 2;
            members.into_iter().map(move |(id, _)| (id, yes))
        })
        .collect();

    let mut rows: Vec<(Finding, GradeRow, f64)> = index
        .findings
        .values()
        .filter(|f| f.status == FindingStatus::Candidate)
        .map(|f| {
            let row = if f.class == crate::config::SourceClass::JobPosting {
                grade::posting_row(grade::classify_posting(&f.quote))
            } else {
                grade::base_row(f.class, f.tier)
            };
            let cor = corroborated.get(&f.id).copied().unwrap_or(false);
            let graded = grade::corroborate(&[row], usize::from(cor) + 1);
            // Final evidence = ladder row × age decay × buyer scope
            // (REQ-3 calibration, 2026-12-24): a stale tracker issue
            // read by downstream users must not outrank fresh
            // first-party pain.
            let age = grade::age_factor(f.source_date.as_deref(), today);
            let buyer = grade::buyer_factor(grade::buyer_scope(f.class));
            let evidence_final = (graded.value() * age * buyer).min(0.9);
            let mut f2 = f.clone();
            f2.corroborated = cor;
            (f2, graded, evidence_final)
        })
        .collect();
    // (final-evidence desc, fetched-date desc, id asc) — total order,
    // deterministic.
    rows.sort_by(|a, b| {
        b.2.partial_cmp(&a.2)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.0.fetched_on.cmp(&a.0.fetched_on))
            .then_with(|| a.0.id.cmp(&b.0.id))
    });
    rows.truncate(cap);
    rows
}

/// tmp + rename write (digests are artifacts, not state — no envelope,
/// mirroring need-radar's intel.rs write_digest).
fn write_atomic(path: &Path, content: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| crate::error::Error::Io(format!("{}: {e}", parent.display())))?;
    }
    let tmp = path.with_extension("md.tmp");
    std::fs::write(&tmp, content)
        .map_err(|e| crate::error::Error::Io(format!("{}: {e}", tmp.display())))?;
    std::fs::rename(&tmp, path)
        .map_err(|e| crate::error::Error::Io(format!("{}: {e}", path.display())))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    // Tests may use unwrap/expect: descriptive failures, no production path.
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use crate::compliance::Clock;
    use crate::config::Tier;
    use std::collections::BTreeMap;

    #[test]
    fn cadence_due_gates_by_tier() {
        // never fetched: always due
        assert!(cadence_due("daily", None, "2026-12-31"));
        assert!(cadence_due("monthly", None, "2026-12-31"));
        // daily: due on any new day
        assert!(cadence_due("daily", Some("2026-12-30"), "2026-12-31"));
        assert!(!cadence_due("daily", Some("2026-12-31"), "2026-12-31"));
        // weekly: due at 7+, not at 6
        assert!(cadence_due("weekly", Some("2026-12-24"), "2026-12-31"));
        assert!(!cadence_due("weekly", Some("2026-12-30"), "2026-12-31"));
        // monthly: due at 28+
        assert!(cadence_due("monthly", Some("2026-12-01"), "2026-12-31"));
        assert!(!cadence_due("monthly", Some("2026-12-10"), "2026-12-31"));
    }

    #[test]
    fn empty_flow_keeps_previous_counters() {
        let prev = ScanCounters {
            generated_at: "2027-01-02T07:00:00Z".into(),
            sources: vec![SourceFlow {
                source: "cfs-tender-rolling-7-0".into(),
                class: "tender".into(),
                scanned: 9,
                matched: 0,
                new_findings: 0,
            }],
        };
        // all-sources-skipped run: previous gauge preserved
        let kept = counters_to_persist(Some(prev.clone()), "2027-01-02T08:10:00Z".into(), vec![]);
        assert_eq!(kept, Some(prev.clone()));
        // nothing to preserve: no file written
        assert_eq!(
            counters_to_persist(None, "2027-01-02T08:10:00Z".into(), vec![]),
            None
        );
        // a run that fetched something replaces the gauge
        let flow = vec![SourceFlow {
            source: "hn-grafana-pain".into(),
            class: "manual-workaround".into(),
            scanned: 40,
            matched: 6,
            new_findings: 2,
        }];
        let next = counters_to_persist(Some(prev), "2027-01-02T08:10:00Z".into(), flow.clone());
        assert_eq!(next.unwrap().sources, flow);
    }

    fn finding(
        id: &str,
        class: SourceClass,
        company: &str,
        problem: &str,
        fetched: &str,
    ) -> Finding {
        Finding {
            id: id.into(),
            class,
            source_id: "s".into(),
            company: company.into(),
            company_slug: ids::slug(company),
            problem_slug: ids::slug(problem),
            problem_label: problem.into(),
            url: format!("https://example.com/{id}"),
            anchor: "a".into(),
            quote: "we maintain our in-house stack painfully".into(),
            pattern_id: ids::slug(problem),
            tier: Tier::Strong,
            fetched_on: fetched.into(),
            source_date: None,
            deadline: None,
            status: FindingStatus::Candidate,
            digest_file: None,
            corroborated: false,
            first_seen: "2026-12-24T00:00:00Z".into(),
            contacts: vec![],
        }
    }

    #[test]
    fn cap_enforced_with_deterministic_order() {
        // REQ-8 oracle: top-N selection by (evidence desc, fetched desc).
        let mut index = FindingsIndex::default();
        // complaint strong = 0.6; tracker strong = 0.6; job = 0.7.
        index.findings.insert(
            "a".into(),
            finding(
                "a",
                SourceClass::ComplaintThread,
                "Acme",
                "gap",
                "2026-12-24",
            ),
        );
        index.findings.insert(
            "b".into(),
            finding("b", SourceClass::JobPosting, "Bolt", "gap", "2026-12-23"),
        );
        index.findings.insert(
            "c".into(),
            finding("c", SourceClass::PublicTracker, "Acme", "gap", "2026-12-24"),
        );
        // digested finding is never selected
        let mut d = finding("d", SourceClass::JobPosting, "Dyne", "gap", "2026-12-25");
        d.status = FindingStatus::Digested;
        index.findings.insert("d".into(), d);

        let picks = select_top_n(&index, 2, "2026-12-24");
        assert_eq!(picks.len(), 2, "cap enforced");
        // a and c corroborate (acme/gap from 2 classes) → 0.6 → 0.7.
        // Order: evidence desc ties at 0.7 (a, c corroborated; b alone
        // 0.7); fetched desc puts the 12-24 pair first; a vs c tie
        // breaks by id asc.
        assert_eq!(picks[0].0.id, "a");
        assert!(picks[0].0.corroborated);
        assert_eq!(picks[0].1, GradeRow::JobPosting);
        // Final evidence: a is ComplaintThread — corroborated to
        // JobPosting 0.7, but age unknown (0.75) × buyer 1.0 → 0.525;
        // b (job-posting "we built it in-house") is HiringToBuild 0.3
        // under the hiring-vs-buying prior. a sorts first on the tie by
        // fetched-date (12-24 > 12-23).
        assert!((picks[0].2 - 0.525).abs() < 1e-9, "a = {}", picks[0].2);
        assert_eq!(picks[1].0.id, "c");
        assert!(picks[1].0.corroborated);
        // b (12-23) and d (digested) stay out of the cap-2 window.
        assert!(picks.iter().all(|(f, _, _)| f.id != "b" && f.id != "d"));
    }

    #[test]
    fn corroboration_steps_one_row_up_in_selection() {
        let mut index = FindingsIndex::default();
        let mut j = finding("j", SourceClass::JobPosting, "Acme", "gap", "2026-12-24");
        // Buying language: keeps the JobPosting base row (0.7) under the
        // hiring-vs-buying classification (2026-12-24).
        j.quote = "we are evaluating vendors for the stack".into();
        index.findings.insert("j".into(), j);
        index.findings.insert(
            "k".into(),
            finding(
                "k",
                SourceClass::ComplaintThread,
                "Acme",
                "gap",
                "2026-12-24",
            ),
        );
        index.findings.insert(
            "t".into(),
            finding("t", SourceClass::PublicTracker, "Acme", "gap", "2026-12-24"),
        );
        let picks = select_top_n(&index, 10, "2026-12-24");
        for (f, row, _) in picks {
            assert!(f.corroborated);
            // Every base row steps up exactly once (job 0.7 → 0.8,
            // complaint/tracker 0.6 → 0.7; the 0.9 cap binds only from
            // an 0.8 base, covered in grade:: tests).
            let expected = grade::base_row(f.class, f.tier).stepped_up();
            assert_eq!(row, expected, "{} base → stepped", f.id);
        }
    }

    #[test]
    fn empty_run_is_a_no_op_success() {
        // REQ-8: a run that finds nothing is a no-op exit 0.
        let index = FindingsIndex::default();
        let picks = select_top_n(&index, 40, "2026-12-24");
        assert!(picks.is_empty());
    }

    #[test]
    fn pagination_appends_page_param() {
        assert_eq!(paginated("https://x/api?a=1", 1), "https://x/api?a=1");
        assert_eq!(
            paginated("https://x/api?a=1", 2),
            "https://x/api?a=1&page=2"
        );
        assert_eq!(paginated("https://x/api", 3), "https://x/api?page=3");
    }

    #[test]
    fn offline_pipeline_over_mock_fetcher_writes_and_resumes() {
        // Full pipeline on fixtures, zero live HTTP: run twice — the
        // second run must not produce duplicate digests (REQ-7/REQ-9).
        let dir = std::env::temp_dir().join(format!("pm-run-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("config/rubric")).unwrap();
        let sources = r#"
[[sources]]
id = "hn-pain"
class = "complaint-thread"
company = "Acme"
url = "https://hn.algolia.com/api/v1/search_by_date?query=acme&hitsPerPage=10"
format = "hn_search"

[ratelimits]
default = 2.0

[ratelimits.hosts]
"hn.algolia.com" = 2.0
"#;
        std::fs::write(dir.join("config/sources.toml"), sources).unwrap();
        std::fs::write(dir.join("config/deny.toml"), "deny_hosts = []").unwrap();
        std::fs::write(dir.join("config/estate-fit.toml"), "").unwrap();
        let rub = r#"
risk_value = 0.2
risk_note = "public ToS-compliant source"

[[patterns]]
id = "in-house"
label = "in-house tooling gap"
tier = "strong"
regex = "we (built|maintain) (it|our) in.house"
"#;
        for c in [
            "complaint-thread",
            "job-posting",
            "public-tracker",
            "tender",
            "registry-delta",
        ] {
            std::fs::write(dir.join(format!("config/rubric/{c}.toml")), rub).unwrap();
        }
        let hn = r#"{"hits": [
          {"objectID": "77", "story_title": "Acme thread", "comment_text": "We built our in-house billing stack and it eats a week per month."}
        ]}"#;
        let robots = "# fake\nUser-agent: *\nAllow: /\n";
        let mut pages: BTreeMap<String, String> = BTreeMap::new();
        pages.insert(
            "https://hn.algolia.com/api/v1/search_by_date?query=acme&hitsPerPage=10".into(),
            hn.into(),
        );
        pages.insert("https://hn.algolia.com/robots.txt".into(), robots.into());
        let fetcher = scrape::MockFetcher::new(pages);

        let opts = RunOpts {
            cap: 40,
            dry_run: false,
            all_sources: true,
            config_dir: dir.join("config"),
            state_dir: dir.join("state"),
            intel_dir: dir.join("intel"),
            page_budget: 1,
        };

        // Drive the pipeline manually with the MockFetcher (run() wires
        // the real fetcher; the orchestration under test is identical).
        let cfg = Config::load(&opts.config_dir).unwrap();
        let (mut crawl, mut index) = load_state(&opts.state_dir).unwrap();
        let limiter = RateLimiter::new();
        let clock = SystemClock;
        let policy = Policy {
            deny_hosts: &cfg.deny.deny_hosts,
            limits: &cfg.ratelimits,
            clock: &clock,
        };
        let mut report = RunReport::default();
        let today = ids::today();
        tokio::runtime::Runtime::new().unwrap().block_on(async {
            for source in sorted_sources(&cfg) {
                let _ = run_source(
                    source,
                    &cfg,
                    &policy,
                    &limiter,
                    &fetcher,
                    &mut crawl,
                    &mut index,
                    &mut report,
                    &opts,
                    &today,
                )
                .await;
            }
        });
        assert_eq!(report.findings_new, 1, "one quote-or-reject hit");
        let picks = select_top_n(&index, opts.cap, "2026-12-24");
        assert_eq!(picks.len(), 1);
        std::fs::create_dir_all(&opts.intel_dir).unwrap();
        let matched = rubric::Matched {
            pattern_id: picks[0].0.pattern_id.clone(),
            label: picks[0].0.problem_label.clone(),
            tier: picks[0].0.tier,
            quote: picks[0].0.quote.clone(),
        };
        let rub_cfg = cfg.rubric(picks[0].0.class);
        let input = DigestInput {
            finding: &picks[0].0,
            matched: &matched,
            row: picks[0].1,
            estate_fit: None,
            risk_value: grade::risk(rub_cfg),
            risk_note: rub_cfg.risk_note.clone(),
            evidence_final: picks[0].2,
            buyer_note: grade::buyer_label(grade::buyer_scope(picks[0].0.class)).to_string(),
        };
        let rendered = digest::render(&input);
        digest::lint(&rendered.content).unwrap();
        write_atomic(&opts.intel_dir.join(&rendered.filename), &rendered.content).unwrap();
        assert!(opts.intel_dir.join(&rendered.filename).exists());

        // Resume: persist state as the first run would, reload it, and
        // re-run over the same fixture — no new findings, no dupes
        // (REQ-7 crash-resume + REQ-9 idempotent ids).
        state::save_crawl(
            &opts.state_dir.join("problemminer.crawl-state.v1.json"),
            &crawl,
        )
        .unwrap();
        state::save_index(
            &opts.state_dir.join("problemminer.findings-index.v1.json"),
            &index,
        )
        .unwrap();
        let (mut crawl2, mut index2) = load_state(&opts.state_dir).unwrap();
        assert_eq!(index2.findings.len(), 1);
        let mut report2 = RunReport::default();
        tokio::runtime::Runtime::new().unwrap().block_on(async {
            for source in sorted_sources(&cfg) {
                let _ = run_source(
                    source,
                    &cfg,
                    &policy,
                    &limiter,
                    &fetcher,
                    &mut crawl2,
                    &mut index2,
                    &mut report2,
                    &opts,
                    &today,
                )
                .await;
            }
        });
        assert_eq!(
            report2.findings_new, 0,
            "unchanged content never re-digests"
        );
        assert_eq!(index2.findings.len(), 1, "no duplicate digests");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ── API-kind sources (REQ-5 tuning, 2026-12-24): robots.txt governs
    //    crawlers, not documented public read APIs. The robots gate is
    //    bypassed ONLY; deny-list, public-data-only, and rate limits
    //    stay enforced. ──

    /// Config dir with one `kind = "api"` source plus rubric files;
    /// returns the dir (caller removes it).
    fn api_config_dir(deny_hosts: &str) -> std::path::PathBuf {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "pm-api-{}-{}",
            std::process::id(),
            N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("config/rubric")).unwrap();
        let sources = r#"
[[sources]]
id = "api-acme"
class = "complaint-thread"
company = "Acme"
url = "https://hn.algolia.com/api/v1/search_by_date?query=acme&hitsPerPage=10"
format = "hn_search"
kind = "api"

[ratelimits]
default = 2.0

[ratelimits.hosts]
"hn.algolia.com" = 2.0

[[disabled]]
id = "reddit-old"
reason = "403 unauthenticated; no v1 format"
"#
        .to_string();
        std::fs::write(dir.join("config/sources.toml"), sources).unwrap();
        std::fs::write(dir.join("config/deny.toml"), deny_hosts).unwrap();
        std::fs::write(dir.join("config/estate-fit.toml"), "").unwrap();
        let rub = r#"
risk_value = 0.2
risk_note = "public ToS-compliant source"

[[patterns]]
id = "in-house"
label = "in-house tooling gap"
tier = "strong"
regex = "we (built|maintain) (it|our) in.house"
"#;
        for c in [
            "complaint-thread",
            "job-posting",
            "public-tracker",
            "tender",
            "registry-delta",
        ] {
            std::fs::write(dir.join(format!("config/rubric/{c}.toml")), rub).unwrap();
        }
        dir
    }

    #[test]
    fn colliding_stems_get_id_suffixed_distinct_files() {
        // Observed live 2026-12-26: two UNITE building-maintenance
        // tenders (different notice URLs, different deadlines) share
        // authority × problem × day — the second write used to
        // silently destroy the first. Emission must disambiguate
        // deterministically and keep both digests.
        let dir = std::env::temp_dir().join(format!("pm-collide-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("config/rubric")).unwrap();
        std::fs::write(
            dir.join("config/sources.toml"),
            "[[sources]]\nid=\"s\"\nclass=\"tender\"\ncompany=\"Contracts Finder\"\nurl=\"https://x\"\nformat=\"cfs_ocds_search\"\n",
        )
        .unwrap();
        std::fs::write(dir.join("config/deny.toml"), "deny_hosts = []").unwrap();
        std::fs::write(dir.join("config/estate-fit.toml"), "").unwrap();
        for c in [
            "complaint-thread",
            "job-posting",
            "public-tracker",
            "tender",
            "registry-delta",
        ] {
            std::fs::write(
                dir.join(format!("config/rubric/{c}.toml")),
                "risk_value = 0.2\n\n[[patterns]]\nid = \"p\"\nlabel = \"tender: x\"\ntier = \"base\"\nregex = \"x\"\n",
            )
            .unwrap();
        }
        let cfg = Config::load(&dir.join("config")).unwrap();
        let mk = |url: &str, deadline: &str| {
            let id = ids::short_id(&["tender", url, "acme-p"]);
            Finding {
                id,
                class: SourceClass::Tender,
                source_id: "s".into(),
                company: "Acme".into(),
                company_slug: "acme".into(),
                problem_slug: "p".into(),
                problem_label: "tender: x".into(),
                url: url.into(),
                anchor: "a".into(),
                quote: "we maintain our in-house stack painfully".into(),
                pattern_id: "p".into(),
                tier: Tier::Base,
                fetched_on: "2026-12-26".into(),
                source_date: Some("2026-12-20".into()),
                deadline: Some(deadline.into()),
                status: FindingStatus::Candidate,
                digest_file: None,
                corroborated: false,
                first_seen: "2026-12-26T00:00:00Z".into(),
                contacts: vec![],
            }
        };
        let f1 = mk("https://notice/1", "2027-01-04");
        let f2 = mk("https://notice/2", "2027-01-11");
        assert_ne!(f1.id, f2.id, "distinct urls → distinct ids");
        let mut index = FindingsIndex::default();
        index.findings.insert(f1.id.clone(), f1);
        index.findings.insert(f2.id.clone(), f2);
        let picks = select_top_n(&index, 40, "2026-12-26");
        assert_eq!(picks.len(), 2);
        let opts = RunOpts {
            intel_dir: dir.join("intel"),
            ..RunOpts::default()
        };
        let mut report = RunReport::default();
        emit_digests(&opts, &cfg, &mut index, picks, &mut report).unwrap();
        assert_eq!(report.digests.len(), 2, "both digests written");
        assert_ne!(report.digests[0], report.digests[1], "distinct filenames");
        for name in &report.digests {
            assert!(
                dir.join("intel").join(name).exists(),
                "{name} exists on disk"
            );
            // Both remain valid, lintable digests with their own deadline.
            let text = std::fs::read_to_string(dir.join("intel").join(name)).unwrap();
            digest::lint(&text).unwrap();
        }
        // Index marks both digested with their own file.
        for f in index.findings.values() {
            assert_eq!(f.status, FindingStatus::Digested);
            assert!(f.digest_file.is_some());
        }
        assert_eq!(
            index
                .findings
                .values()
                .filter(|f| f.class == SourceClass::Tender)
                .count(),
            2
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn api_kind_fetches_without_robots_txt_and_still_finds() {
        // The v1 failure mode, offline: no robots.txt exists for the
        // API host (MockFetcher 404s it), yet an api-kind source must
        // fetch, parse, and find — robots never consulted, not even
        // attempted (2026-12-24 resolution).
        let dir = api_config_dir("deny_hosts = []");
        let hn = r#"{"hits": [
          {"objectID": "77", "story_title": "Acme thread", "comment_text": "We built our in-house billing stack and it eats a week per month."}
        ]}"#;
        let body_url = "https://hn.algolia.com/api/v1/search_by_date?query=acme&hitsPerPage=10";
        let robots_url = "https://hn.algolia.com/robots.txt";
        let fetcher = scrape::MockFetcher::new(BTreeMap::from([(body_url.into(), hn.into())]));

        let opts = RunOpts {
            cap: 40,
            dry_run: false,
            all_sources: true,
            config_dir: dir.join("config"),
            state_dir: dir.join("state"),
            intel_dir: dir.join("intel"),
            page_budget: 1,
        };
        let cfg = Config::load(&opts.config_dir).unwrap();
        assert_eq!(cfg.sources[0].kind, crate::config::SourceKind::Api);
        assert_eq!(cfg.disabled.len(), 1, "disabled list rides along");
        let (mut crawl, mut index) = load_state(&opts.state_dir).unwrap();
        let limiter = RateLimiter::new();
        let clock = SystemClock;
        let policy = Policy {
            deny_hosts: &cfg.deny.deny_hosts,
            limits: &cfg.ratelimits,
            clock: &clock,
        };
        let mut report = RunReport::default();
        let (outcome, _) = run_source(
            &cfg.sources[0],
            &cfg,
            &policy,
            &limiter,
            &fetcher,
            &mut crawl,
            &mut index,
            &mut report,
            &opts,
            &ids::today(),
        )
        .await
        .unwrap();
        assert_eq!(report.findings_new, 1, "api-kind mines: {outcome}");
        assert!(
            fetcher.last_headers(robots_url).is_none(),
            "robots.txt must not even be fetched for api-kind"
        );
        assert!(crawl.robots.is_empty(), "no robots state cached");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn api_kind_still_enforces_deny_list() {
        // REQ-5 oracle: the api-kind robots bypass does NOT bypass the
        // hard deny-list — a denied host is never fetched.
        let dir = api_config_dir("deny_hosts = [\"hn.algolia.com\"]");
        let body_url = "https://hn.algolia.com/api/v1/search_by_date?query=acme&hitsPerPage=10";
        let fetcher = scrape::MockFetcher::new(BTreeMap::from([(
            body_url.into(),
            r#"{"hits": []}"#.into(),
        )]));
        let opts = RunOpts {
            cap: 40,
            dry_run: false,
            all_sources: true,
            config_dir: dir.join("config"),
            state_dir: dir.join("state"),
            intel_dir: dir.join("intel"),
            page_budget: 1,
        };
        let cfg = Config::load(&opts.config_dir).unwrap();
        let (mut crawl, mut index) = load_state(&opts.state_dir).unwrap();
        let limiter = RateLimiter::new();
        let clock = SystemClock;
        let policy = Policy {
            deny_hosts: &cfg.deny.deny_hosts,
            limits: &cfg.ratelimits,
            clock: &clock,
        };
        let mut report = RunReport::default();
        let (outcome, _) = run_source(
            &cfg.sources[0],
            &cfg,
            &policy,
            &limiter,
            &fetcher,
            &mut crawl,
            &mut index,
            &mut report,
            &opts,
            &ids::today(),
        )
        .await
        .unwrap();
        assert!(
            outcome.contains("DENIED") && outcome.contains("hard deny-list"),
            "{outcome}"
        );
        assert_eq!(report.findings_new, 0);
        assert!(
            fetcher.last_headers(body_url).is_none(),
            "denied host is never fetched, api-kind or not"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn api_kind_still_passes_through_rate_limit_gate() {
        // REQ-5 oracle: api-kind goes through the same ≥2s spacing
        // gate — the limiter records the host during the run.
        let dir = api_config_dir("deny_hosts = []");
        let body_url = "https://hn.algolia.com/api/v1/search_by_date?query=acme&hitsPerPage=10";
        let fetcher = scrape::MockFetcher::new(BTreeMap::from([(
            body_url.into(),
            r#"{"hits": []}"#.into(),
        )]));
        let opts = RunOpts {
            cap: 40,
            dry_run: false,
            all_sources: true,
            config_dir: dir.join("config"),
            state_dir: dir.join("state"),
            intel_dir: dir.join("intel"),
            page_budget: 1,
        };
        let cfg = Config::load(&opts.config_dir).unwrap();
        let (mut crawl, mut index) = load_state(&opts.state_dir).unwrap();
        let limiter = RateLimiter::new();
        let clock = SystemClock;
        let policy = Policy {
            deny_hosts: &cfg.deny.deny_hosts,
            limits: &cfg.ratelimits,
            clock: &clock,
        };
        let mut report = RunReport::default();
        let _ = run_source(
            &cfg.sources[0],
            &cfg,
            &policy,
            &limiter,
            &fetcher,
            &mut crawl,
            &mut index,
            &mut report,
            &opts,
            &ids::today(),
        )
        .await;
        assert!(
            limiter
                .secs_since_last("hn.algolia.com", clock.now())
                .is_some(),
            "api-kind fetch still went through the rate-limit gate"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
