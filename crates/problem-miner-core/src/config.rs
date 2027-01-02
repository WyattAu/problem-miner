//! Config load (REQ-1, REQ-5): `config/sources.toml`, `config/deny.toml`,
//! `config/rubric/<class>.toml`, `config/estate-fit.toml`.
//!
//! Deny-by-default: only entries in `sources.toml` are reachable; the
//! hard deny list (`deny.toml`) overrides any entry (checked in
//! [`crate::compliance`]). v1.1 knows exactly five source classes (the
//! fourth, `tender`, resolved 2026-12-26 — UK public procurement; the
//! fifth, `registry-delta`, resolved 2027-01-02 — Companies House new
//! incorporations); an unknown class fails the load with a named reason.

use crate::error::{Error, Result};
use serde::Deserialize;
use std::collections::BTreeMap;

/// The two-second hard floor between requests to the same host (REQ-5;
/// config may raise it, never lower it).
pub const RATE_FLOOR_SECS: f64 = 2.0;

/// v1.1 source classes (REQ-1: v1 shipped exactly three; the fourth,
/// `tender`, was resolved 2026-12-26 — UK public procurement, need-radar
/// spec §6 note 5. Unknown classes still rejected at config load with a
/// named reason).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SourceClass {
    /// A posting whose substance is building/maintaining internal
    /// tooling ("build internal tools", "replace spreadsheets/manual
    /// process", "scalable ETL/pipeline").
    JobPosting,
    /// HN/Reddit/forum threads where a *company person* describes pain:
    /// "we built this in-house", "is there a tool that", workaround
    /// narratives, switching costs.
    ComplaintThread,
    /// Public GitHub/GitLab issue trackers of target companies:
    /// recurring support/FAQ clusters, `feature-request` labels, "how
    /// do I" issues with no answer.
    PublicTracker,
    /// UK public-procurement tender notices (Contracts Finder OCDS
    /// search, 2026-12-26): a published tender is money already
    /// allocated by a procuring authority — the strongest demand row
    /// the ladder carries ([`crate::grade::GradeRow::Tender`] 0.8 was
    /// in the ladder from day one). The buyer is the authority itself.
    Tender,
    /// Newly incorporated companies in a target SIC code from the public
    /// Companies House register (advanced search HTML, 2027-01-02): a
    /// registry event at the exact moment a business is being set up —
    /// the formalisation/VAT/billing decision window. Not a stated
    /// problem: graded below stated pain ([`crate::grade::GradeRow::RegistryDelta`]).
    RegistryDelta,
}

impl SourceClass {
    /// Kebab-case name used in config, filenames, and state.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            SourceClass::JobPosting => "job-posting",
            SourceClass::ComplaintThread => "complaint-thread",
            SourceClass::PublicTracker => "public-tracker",
            SourceClass::Tender => "tender",
            SourceClass::RegistryDelta => "registry-delta",
        }
    }

    /// All classes in stable order.
    pub const ALL: [SourceClass; 5] = [
        SourceClass::ComplaintThread,
        SourceClass::JobPosting,
        SourceClass::PublicTracker,
        SourceClass::Tender,
        SourceClass::RegistryDelta,
    ];
}

/// How a fetched body is parsed into candidates. Each format is a thin
/// parser over the same [`crate::scrape::Fetcher`] seam (REQ-6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceFormat {
    /// HN Algolia search endpoint (`search_by_date`): story and comment hits.
    HnSearch,
    /// HN Algolia items endpoint (`items/<id>`): a thread and its comments.
    HnItem,
    /// GitHub issues list JSON (`/repos/<org>/<repo>/issues`).
    GhIssues,
    /// Lever public postings JSON (`api.lever.co/v0/postings/<co>?mode=json`).
    LeverJobs,
    /// Contracts Finder published-notices OCDS search
    /// (`/Published/Notices/OCDS/Search`): an OCDS 1.1 release package
    /// per fetch; each release is one tender notice (verified live
    /// 2026-12-26). The endpoint filters server-side by date window +
    /// stage only; CPV/text selection happens in the tender rubric.
    CfsOcdsSearch,
    /// Companies House advanced-search HTML results
    /// (`/advanced-search/get-results`): one table row per company;
    /// server-rendered, public, no auth (verified live 2027-01-02).
    /// Date window + SIC code filter server-side; the registry rubric
    /// selects the target SIC.
    CompaniesHouseHtml,
}

/// Fetch-surface class of a source: which REQ-5 gates apply.
///
/// Resolution of the 2026-12-24 v1 tuning (all 17 seeded sources
/// skipped): robots.txt governs crawlers over HTML paths, not clients
/// of a documented public read API. Both seeded API hosts
/// (`api.github.com`, `hn.algolia.com`) return 404 for /robots.txt,
/// and the fail-closed posture was treating that as an unknown crawl
/// posture — skipping API endpoints robots.txt was never meant to
/// govern.
///
/// - `scrape` (default): full crawler posture — robots.txt fetched,
///   cached, enforced fail-closed.
/// - `api`: documented public read API — the robots gate is bypassed
///   for these sources ONLY. Every other REQ-5 gate still applies:
///   hard deny-list override, https-only, no credentials,
///   public-data-only (a 401/403 is skip+record), ≥2s per-host
///   spacing, named UA.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    /// HTML/page scraping: robots.txt gate enforced (default).
    #[default]
    Scrape,
    /// Documented public read API: robots gate bypassed, everything
    /// else enforced.
    Api,
}

/// One explicitly disabled fetch target from `sources.toml`. Unreachable
/// by construction (deny-by-default: only `[[sources]]` entries are
/// fetched); listed so a disablement is a recorded decision with its
/// reason, never a silent omission. Load-time validation forbids an id
/// being both enabled and disabled.
#[derive(Debug, Clone, Deserialize)]
pub struct DisabledSource {
    /// The id the entry would carry if enabled.
    pub id: String,
    /// Why it is disabled (fetchability, ToS, format gap, …).
    pub reason: String,
}

/// One fetch target from `sources.toml`. Anything not listed here is
/// unreachable (deny-by-default, REQ-5).
#[derive(Debug, Clone, Deserialize)]
pub struct Source {
    /// Stable id used in state, logs, and the run report.
    pub id: String,
    /// Which signal class this source belongs to (REQ-1).
    pub class: SourceClass,
    /// Company the finding is attributed to. For `job-posting`
    /// `HnItem` sources parsed per-posting, this is the fallback when
    /// the posting carries no company line.
    pub company: String,
    /// Endpoint URL (public JSON; no auth, REQ-5).
    pub url: String,
    /// Scan cadence: "daily" (default), "weekly", or "monthly". A source
    /// is fetched when due: daily sources every run; weekly sources when
    /// the last fetch was in a previous ISO week; monthly when in a
    /// previous calendar month. Overdue sources always run (--all too).
    #[serde(default = "default_cadence")]
    pub cadence: String,
    /// Body parser to apply.
    pub format: SourceFormat,
    /// Fetch-surface class (REQ-5): `scrape` (default) enforces the
    /// robots.txt gate; `api` bypasses the robots gate only — deny
    /// list, public-data-only, rate limits, and UA all still apply.
    #[serde(default)]
    pub kind: SourceKind,
    /// Pages to walk per run (pagination cursor, REQ-7). Default 1.
    #[serde(default = "default_max_pages")]
    pub max_pages: u32,
    /// Rolling-window sources start from page 1 on every run and do not
    /// persist a pagination cursor: the window slides, so a cursor from
    /// yesterday points into a different result set. Default false
    /// (deep-crawl sources resume where the last run stopped).
    #[serde(default)]
    pub fresh: bool,
}

fn default_max_pages() -> u32 {
    1
}

/// Hard deny-list (`config/deny.toml`): overrides any sources.toml
/// entry; ToS-forbidden domains land here (REQ-5).
#[derive(Debug, Clone, Deserialize)]
pub struct DenyConfig {
    /// Hosts (or parent domains) never fetched, whatever sources.toml says.
    #[serde(default)]
    pub deny_hosts: Vec<String>,
}

/// Per-domain rate limits (REQ-5): the default is the 2s hard floor;
/// host entries may raise it, never lower it (validated at load).
#[derive(Debug, Clone, Deserialize)]
pub struct RateLimits {
    /// Seconds between requests to any host not named in `hosts`.
    #[serde(default = "default_rate")]
    pub default: f64,
    /// Per-host seconds; every value must be >= 2.0.
    #[serde(default)]
    pub hosts: BTreeMap<String, f64>,
}

fn default_rate() -> f64 {
    RATE_FLOOR_SECS
}

/// One rubric pattern from `config/rubric/<class>.toml` (REQ-2:
/// deterministic keyword/pattern matching, quote-or-reject).
#[derive(Debug, Clone, Deserialize)]
pub struct Pattern {
    /// Stable pattern id — becomes the problem slug and the digest id
    /// component (REQ-9).
    pub id: String,
    /// Human label used in the digest heading and prose.
    pub label: String,
    /// `base` = class's base row; `strong` = complaint names a concrete
    /// replacement gap (the 0.6 row for complaint/tracker classes).
    pub tier: Tier,
    /// Regex applied case-insensitively to the candidate body.
    pub regex: String,
}

/// Evidence tier a matched pattern contributes (REQ-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    /// Pain stated without a named replacement (base row).
    Base,
    /// A concrete replacement gap: tool/workflow tried, what failed.
    Strong,
}

/// Compiled rubric for one source class.
#[derive(Debug, Clone)]
pub struct Rubric {
    /// Per-class risk value (REQ-3's `risk` field; all v1 classes are
    /// public ToS-compliant sources → 0.2 by config).
    pub risk_value: f64,
    /// Risk note recorded in the digest table (REQ-3: the
    /// ToS/regulatory note per source class).
    pub risk_note: String,
    /// Patterns in config order — first match on a candidate wins
    /// (deterministic).
    pub patterns: Vec<CompiledPattern>,
}

/// A pattern with its regex compiled.
#[derive(Debug, Clone)]
pub struct CompiledPattern {
    /// The parsed pattern.
    pub pattern: Pattern,
    /// Case-insensitive compiled regex.
    pub regex: regex::Regex,
}

/// Estate-fit mapping from `config/estate-fit.toml` (REQ-3:
/// time_to_money 1.0 when the fix maps onto an existing estate
/// capability sellable as an S1 artifact).
#[derive(Debug, Clone, Deserialize)]
pub struct EstateFit {
    /// Rubric pattern id this fit answers.
    pub pattern_id: String,
    /// Capability sentence for the digest's Estate fit section.
    pub capability: String,
    /// `repo/path` pointer per DESIGN.md §1.
    pub pointer: String,
}

/// Fully loaded config.
#[derive(Debug, Clone)]
pub struct Config {
    /// Fetch targets (deny-by-default).
    pub sources: Vec<Source>,
    /// Explicitly disabled targets with reasons (never fetched; an id
    /// must not appear on both sides — validated at load).
    pub disabled: Vec<DisabledSource>,
    /// Hard deny list.
    pub deny: DenyConfig,
    /// Rate limits (floors validated).
    pub ratelimits: RateLimits,
    /// Compiled rubric per class (all three files required).
    pub rubrics: BTreeMap<SourceClass, Rubric>,
    /// Estate-fit mappings (pattern id → capability).
    pub fits: Vec<EstateFit>,
}

impl Config {
    /// Load every config file from `dir` (`config/`).
    ///
    /// # Errors
    ///
    /// Named reasons for: unreadable file, unknown source class,
    /// rate limit below the 2s hard floor, missing rubric file for a
    /// known class, duplicate pattern ids, or an uncompilable regex.
    pub fn load(dir: &std::path::Path) -> Result<Self> {
        let raw = read_toml::<SourcesToml>(&dir.join("sources.toml"))?;
        if raw.sources.is_empty() {
            return Err(Error::Config(format!(
                "{}: no sources configured — deny-by-default means an empty list mines nothing",
                dir.join("sources.toml").display()
            )));
        }
        let deny = read_toml::<DenyConfig>(&dir.join("deny.toml"))?;
        let limits_raw = read_toml::<RateLimitsToml>(&dir.join("sources.toml"))?;
        let ratelimits = limits_raw.ratelimits.unwrap_or_default();
        validate_limits(&ratelimits)?;

        // An id may not be both enabled and disabled: the disabled list
        // documents unreachable targets, it must never shadow a live
        // one (fail loudly — that would be a config contradiction).
        let enabled: std::collections::BTreeSet<_> =
            raw.sources.iter().map(|s| s.id.as_str()).collect();
        for d in &raw.disabled {
            if enabled.contains(d.id.as_str()) {
                return Err(Error::Config(format!(
                    "{}: source id '{}' is both enabled and disabled — pick one side",
                    dir.join("sources.toml").display(),
                    d.id
                )));
            }
        }

        let mut rubrics = BTreeMap::new();
        for class in SourceClass::ALL {
            let file = dir.join("rubric").join(format!("{}.toml", class.as_str()));
            let raw = read_toml::<RubricToml>(&file)?;
            let mut patterns = Vec::new();
            let mut seen = std::collections::BTreeSet::new();
            for p in raw.patterns {
                if !seen.insert(p.id.clone()) {
                    return Err(Error::Config(format!(
                        "{}: duplicate pattern id '{}'",
                        file.display(),
                        p.id
                    )));
                }
                let regex = regex::RegexBuilder::new(&p.regex)
                    .case_insensitive(true)
                    .build()
                    .map_err(|e| Error::Regex(p.regex.clone(), e))?;
                patterns.push(CompiledPattern { pattern: p, regex });
            }
            if patterns.is_empty() {
                return Err(Error::Config(format!(
                    "{}: no rubric patterns — class can never match",
                    file.display()
                )));
            }
            rubrics.insert(
                class,
                Rubric {
                    risk_value: raw.risk_value.unwrap_or(0.2),
                    risk_note: raw
                        .risk_note
                        .unwrap_or_else(|| "public ToS-compliant source".into()),
                    patterns,
                },
            );
        }

        let fits = read_toml::<FitsToml>(&dir.join("estate-fit.toml"))?.fits;

        // Rolling date windows: `{{today}}` / `{{today-Nd}}` tokens in
        // source URLs substitute against the current UTC date so tender
        // windows slide with the clock (a hardcoded window goes stale and
        // silently mines nothing new). Unknown tokens fail closed.
        let today = crate::ids::today();
        let mut sources = Vec::with_capacity(raw.sources.len());
        for s in raw.sources {
            sources.push(Source {
                url: substitute_today(&s.url, &today)?,
                ..s
            });
        }

        Ok(Config {
            sources,
            disabled: raw.disabled,
            deny,
            ratelimits,
            rubrics,
            fits,
        })
    }

    /// Estate fit for a pattern id, if mapped.
    #[must_use]
    pub fn fit_for(&self, pattern_id: &str) -> Option<&EstateFit> {
        self.fits.iter().find(|f| f.pattern_id == pattern_id)
    }

    /// Rubric for a class (always present after a successful load).
    #[must_use]
    pub fn rubric(&self, class: SourceClass) -> &Rubric {
        &self.rubrics[&class]
    }
}

fn validate_limits(limits: &RateLimits) -> Result<()> {
    if limits.default < RATE_FLOOR_SECS {
        return Err(Error::Config(format!(
            "default rate limit {}s is below the {}s hard floor (REQ-5: config may raise, never lower)",
            limits.default, RATE_FLOOR_SECS
        )));
    }
    for (host, secs) in &limits.hosts {
        if *secs < RATE_FLOOR_SECS {
            return Err(Error::Config(format!(
                "rate limit for host '{host}' is {secs}s, below the {RATE_FLOOR_SECS}s hard floor"
            )));
        }
    }
    Ok(())
}

fn read_toml<T: for<'de> Deserialize<'de>>(path: &std::path::Path) -> Result<T> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| Error::Config(format!("{}: {e}", path.display())))?;
    toml::from_str(&text).map_err(|e| Error::Config(format!("{}: {e}", path.display())))
}

#[derive(Deserialize)]
struct SourcesToml {
    #[serde(default)]
    sources: Vec<Source>,
    /// Explicitly disabled targets with their reason (documentation +
    /// collision guard; never fetched).
    #[serde(default)]
    disabled: Vec<DisabledSource>,
}

#[derive(Deserialize)]
struct RateLimitsToml {
    ratelimits: Option<RateLimits>,
}

#[derive(Deserialize)]
struct RubricToml {
    risk_value: Option<f64>,
    risk_note: Option<String>,
    #[serde(default)]
    patterns: Vec<Pattern>,
}

#[derive(Deserialize)]
struct FitsToml {
    #[serde(default)]
    fits: Vec<EstateFit>,
}

impl Default for RateLimits {
    fn default() -> Self {
        Self {
            default: RATE_FLOOR_SECS,
            hosts: BTreeMap::new(),
        }
    }
}

/// Days since the civil epoch (Hinnant) for a `YYYY-MM-DD` date.
fn days_from_ymd(date: &str) -> Result<i64> {
    fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
        let y = if m <= 2 { y - 1 } else { y };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let mp = (m + 9).rem_euclid(12);
        let doy = (153 * mp + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }
    let mut it = date.split('-');
    let (y, m, d) = match (it.next(), it.next(), it.next()) {
        (Some(y), Some(m), Some(d)) => (y, m, d),
        _ => {
            return Err(Error::Config(format!(
                "bad date '{date}' (want YYYY-MM-DD)"
            )))
        }
    };
    let (y, m, d): (i64, i64, i64) = match (y.parse(), m.parse(), d.parse()) {
        (Ok(y), Ok(m), Ok(d)) => (y, m, d),
        _ => return Err(Error::Config(format!("bad date numbers in '{date}'"))),
    };
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return Err(Error::Config(format!("date out of range '{date}'")));
    }
    Ok(days_from_civil(y, m, d))
}

/// Inverse of [`days_from_ymd`] (Hinnant's civil_from_days).
fn civil_from_days(days: i64) -> String {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

/// Substitutes rolling date tokens in a source URL against `today`
/// (`YYYY-MM-DD`): `{{today}}` → today, `{{today-Nd}}` → today − N days
/// (N = 0..=400). An optional `:day`, `:month` or `:year` suffix emits
/// the date component (e.g. `{{today-7d:month}}` → `12`) for forms that
/// take separate date fields (Companies House advanced search). Unknown
/// tokens fail closed with a named error — a silently-unsubstituted URL
/// would fetch a wrong window forever.
///
/// # Errors
/// [`Error::Config`] for unterminated/unknown tokens or bad offsets.
fn substitute_today(url: &str, today: &str) -> Result<String> {
    let base = days_from_ymd(today)?;
    let mut out = String::with_capacity(url.len());
    let mut rest = url;
    while let Some(start) = rest.find("{{") {
        let Some(end_off) = rest[start..].find("}}") else {
            return Err(Error::Config(format!(
                "unterminated '{{{{' token in url: {url}"
            )));
        };
        let end = start + end_off + 2;
        out.push_str(&rest[..start]);
        let token = &rest[start..end];
        let inner = &token[2..token.len() - 2];
        let (expr, part) = match inner.rsplit_once(':') {
            Some((e, p @ ("day" | "month" | "year"))) => (e, Some(p)),
            _ => (inner, None),
        };
        let date = if expr == "today" {
            today.to_string()
        } else if let Some(off) = expr
            .strip_prefix("today-")
            .and_then(|s| s.strip_suffix('d'))
        {
            let n: i64 = off.parse().map_err(|_| {
                Error::Config(format!("bad offset in token {token} (want today-Nd)"))
            })?;
            if !(0..=400).contains(&n) {
                return Err(Error::Config(format!(
                    "offset out of range in {token} (0..=400)"
                )));
            }
            civil_from_days(base - n)
        } else {
            return Err(Error::Config(format!(
                "unknown token {token} in url: {url} (supported: {{{{today}}}}, {{{{today-Nd}}}}, with optional :day/:month/:year)"
            )));
        };
        match part {
            Some("year") => out.push_str(&date[..4]),
            Some("month") => out.push_str(&date[5..7]),
            Some("day") => out.push_str(&date[8..10]),
            _ => out.push_str(&date),
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    Ok(out)
}

fn default_cadence() -> String {
    "daily".to_string()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    fn minimal_sources(extra: &str) -> String {
        format!(
            r#"
[[sources]]
id = "s1"
class = "complaint-thread"
company = "Acme"
url = "https://hn.algolia.com/api/v1/search_by_date?query=acme"
format = "hn_search"
{extra}
"#
        )
    }

    fn config_dir(files: &[(&str, &str)]) -> std::path::PathBuf {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "pm-config-{}-{}",
            std::process::id(),
            N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("rubric")).unwrap();
        for (name, body) in files {
            let p = dir.join(name);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, body).unwrap();
        }
        dir
    }

    #[test]
    fn rolling_tokens_substitute() {
        assert_eq!(
            substitute_today(
                "https://x/Search?publishedFrom={{today-21d}}T00:00:00&publishedTo={{today}}T00:00:00",
                "2026-12-27",
            )
            .unwrap(),
            "https://x/Search?publishedFrom=2026-12-06T00:00:00&publishedTo=2026-12-27T00:00:00"
        );
        // Month boundary + no-token passthrough.
        assert_eq!(
            substitute_today("https://x/?from={{today-27d}}", "2026-01-05").unwrap(),
            "https://x/?from=2025-12-09"
        );
        assert_eq!(
            substitute_today("https://plain.example/no-tokens", "2026-12-27").unwrap(),
            "https://plain.example/no-tokens"
        );
        // Date-component suffixes for multi-field forms.
        assert_eq!(
            substitute_today(
                "https://x/?fromDay={{today-7d:day}}&fromMonth={{today-7d:month}}&fromYear={{today-7d:year}}&toDay={{today:day}}&toMonth={{today:month}}&toYear={{today:year}}",
                "2027-01-02",
            )
            .unwrap(),
            "https://x/?fromDay=26&fromMonth=12&fromYear=2026&toDay=02&toMonth=01&toYear=2027"
        );
    }

    #[test]
    fn rolling_unknown_token_fails_closed() {
        let err = format!(
            "{}",
            substitute_today("https://x/{{yesterday}}", "2026-12-27").unwrap_err()
        );
        assert!(err.contains("unknown token"), "{err}");
        let err = format!(
            "{}",
            substitute_today("https://x/{{today-500d}}", "2026-12-27").unwrap_err()
        );
        assert!(err.contains("out of range"), "{err}");
        let err = format!(
            "{}",
            substitute_today("https://x/{{today-1d", "2026-12-27").unwrap_err()
        );
        assert!(err.contains("unterminated"), "{err}");
    }

    fn rubric_toml(label: &str) -> String {
        format!(
            r#"
risk_value = 0.2
risk_note = "public ToS-compliant source"

[[patterns]]
id = "pain"
label = "{label}"
tier = "base"
regex = "we (built|maintain) in.house"
"#
        )
    }

    fn full_dir(extra_sources: &str, extra_files: &[(&str, &str)]) -> std::path::PathBuf {
        let mut files: Vec<(String, String)> = vec![
            ("sources.toml".into(), minimal_sources(extra_sources)),
            (
                "deny.toml".into(),
                "deny_hosts = [\"glassdoor.com\"]".into(),
            ),
            ("estate-fit.toml".into(), "".into()),
            (
                "rubric/job-posting.toml".into(),
                rubric_toml("internal tooling gap"),
            ),
            (
                "rubric/complaint-thread.toml".into(),
                rubric_toml("workflow pain"),
            ),
            (
                "rubric/public-tracker.toml".into(),
                rubric_toml("tracker pain"),
            ),
            (
                "rubric/tender.toml".into(),
                r#"
risk_value = 0.2
risk_note = "public OGL procurement data"

[[patterns]]
id = "tender-facilities"
label = "tender: facilities services"
tier = "base"
regex = "cleaning services"
"#
                .into(),
            ),
            (
                "rubric/registry-delta.toml".into(),
                r#"
risk_value = 0.2
risk_note = "public Companies House register data"

[[patterns]]
id = "registry-cleaning-company"
label = "registry-delta: newly incorporated cleaning company"
tier = "base"
regex = "sic codes - 81210"
"#
                .into(),
            ),
        ];
        files.extend(
            extra_files
                .iter()
                .map(|(n, b)| (n.to_string(), b.to_string())),
        );
        let refs: Vec<(&str, &str)> = files
            .iter()
            .map(|(n, b)| (n.as_str(), b.as_str()))
            .collect();
        config_dir(&refs)
    }

    #[test]
    fn three_classes_parse_and_load() {
        let dir = full_dir(
            r#"
[[sources]]
id = "s2"
class = "job-posting"
company = "Who Is Hiring"
url = "https://hn.algolia.com/api/v1/items/1"
format = "hn_item"
max_pages = 3

[[sources]]
id = "s3"
class = "public-tracker"
company = "Grafana"
url = "https://api.github.com/repos/grafana/grafana/issues"
format = "gh_issues"
"#,
            &[],
        );
        let cfg = Config::load(&dir).unwrap();
        assert_eq!(cfg.sources.len(), 3);
        assert_eq!(cfg.sources[1].class, SourceClass::JobPosting);
        assert_eq!(cfg.sources[2].class, SourceClass::PublicTracker);
        assert_eq!(cfg.sources[1].max_pages, 3);
        for class in SourceClass::ALL {
            assert_eq!(cfg.rubric(class).patterns.len(), 1);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tender_class_parses_as_fourth_class() {
        // REQ-1 extension (2026-12-26, need-radar spec §6 note 5): the
        // `tender` class loads with its own rubric file; the label is
        // "tender".
        let dir = full_dir(
            r#"
[[sources]]
id = "cfs-tender"
class = "tender"
company = "Contracts Finder"
url = "https://www.contractsfinder.service.gov.uk/Published/Notices/OCDS/Search?stages=tender&limit=100"
format = "cfs_ocds_search"
kind = "api"
"#,
            &[],
        );
        let cfg = Config::load(&dir).unwrap();
        assert_eq!(cfg.sources[1].class, SourceClass::Tender);
        assert_eq!(cfg.sources[1].class.as_str(), "tender");
        assert_eq!(cfg.sources[1].format, SourceFormat::CfsOcdsSearch);
        assert_eq!(cfg.rubric(SourceClass::Tender).patterns.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn registry_delta_class_parses_as_fifth_class() {
        let dir = full_dir(
            r#"
[[sources]]
id = "ch-registry"
class = "registry-delta"
company = "Companies House"
url = "https://find-and-update.company-information.service.gov.uk/advanced-search/get-results?sicCodes=81210&page=1"
format = "companies_house_html"
fresh = true
max_pages = 2
"#,
            &[],
        );
        let cfg = Config::load(&dir).unwrap();
        assert_eq!(cfg.sources[1].class, SourceClass::RegistryDelta);
        assert_eq!(cfg.sources[1].class.as_str(), "registry-delta");
        assert_eq!(cfg.sources[1].format, SourceFormat::CompaniesHouseHtml);
        assert!(cfg.sources[1].fresh);
        assert_eq!(cfg.sources[1].max_pages, 2);
        assert_eq!(cfg.rubric(SourceClass::RegistryDelta).patterns.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unknown_class_fails_with_named_reason() {
        let dir = full_dir(
            r#"
[[sources]]
id = "bad"
class = "podcast-mention"
company = "Acme"
url = "https://example.com/x"
format = "hn_search"
"#,
            &[],
        );
        let err = format!("{}", Config::load(&dir).unwrap_err());
        assert!(
            err.contains("unknown variant") && err.contains("podcast-mention"),
            "{err}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rate_limit_below_floor_fails_named() {
        let dir = full_dir("[ratelimits]\ndefault = 1.5", &[]);
        let err = format!("{}", Config::load(&dir).unwrap_err());
        assert!(err.contains("hard floor"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn host_rate_limit_below_floor_fails_named() {
        let dir = full_dir("[ratelimits.hosts]\n\"api.github.com\" = 1.0", &[]);
        let err = format!("{}", Config::load(&dir).unwrap_err());
        assert!(err.contains("api.github.com"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rate_limit_above_floor_ok() {
        let dir = full_dir("[ratelimits.hosts]\n\"api.github.com\" = 4.0", &[]);
        let cfg = Config::load(&dir).unwrap();
        assert_eq!(cfg.ratelimits.hosts["api.github.com"], 4.0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_rubric_file_fails_named() {
        let dir = full_dir(
            "",
            &[("rubric/public-tracker.toml", "")], // empty = no patterns
        );
        let err = format!("{}", Config::load(&dir).unwrap_err());
        assert!(err.contains("no rubric patterns"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn uncompilable_regex_fails_named() {
        let dir = full_dir(
            "",
            &[(
                "rubric/job-posting.toml",
                r#"
risk_value = 0.2

[[patterns]]
id = "broken"
label = "broken"
tier = "base"
regex = "internal tool(s"
"#,
            )],
        );
        let err = format!("{}", Config::load(&dir).unwrap_err());
        assert!(err.contains("regex"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn empty_sources_fails_named() {
        let dir = config_dir(&[
            ("sources.toml", ""),
            ("deny.toml", "deny_hosts = []"),
            ("estate-fit.toml", ""),
            ("rubric/job-posting.toml", "todo"),
            ("rubric/complaint-thread.toml", "todo"),
            ("rubric/public-tracker.toml", "todo"),
        ]);
        let err = format!("{}", Config::load(&dir).unwrap_err());
        assert!(err.contains("deny-by-default"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn api_kind_defaults_to_scrape_and_parses_explicit() {
        let dir = full_dir(
            r#"
[[sources]]
id = "explicit-api"
class = "public-tracker"
company = "Grafana"
url = "https://api.github.com/repos/grafana/grafana/issues"
format = "gh_issues"
kind = "api"
"#,
            &[],
        );
        let cfg = Config::load(&dir).unwrap();
        // No kind key → scrape (full robots posture); explicit "api" → Api.
        assert_eq!(cfg.sources[0].kind, SourceKind::Scrape);
        assert_eq!(cfg.sources[1].kind, SourceKind::Api);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn disabled_sources_parse_with_reason_and_stay_unreachable() {
        let dir = full_dir(
            r#"
[[disabled]]
id = "reddit-selfhosted-pain"
reason = "403 unauthenticated fetches from this network class; no v1 format"
"#,
            &[],
        );
        let cfg = Config::load(&dir).unwrap();
        assert_eq!(cfg.sources.len(), 1, "disabled entry is not a source");
        assert_eq!(cfg.disabled.len(), 1);
        assert_eq!(cfg.disabled[0].id, "reddit-selfhosted-pain");
        assert!(cfg.disabled[0].reason.contains("403"), "reason recorded");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn id_both_enabled_and_disabled_fails_load() {
        let dir = full_dir(
            r#"
[[disabled]]
id = "s1"
reason = "contradiction test"
"#,
            &[],
        );
        let err = format!("{}", Config::load(&dir).unwrap_err());
        assert!(
            err.contains("both enabled and disabled") && err.contains("s1"),
            "{err}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
