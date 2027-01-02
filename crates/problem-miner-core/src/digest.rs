//! Digest emission and template lint (REQ-4).
//!
//! One signal per file into `intel/`, filename grammar
//! `YYYY-MM-DD-<company-slug>-<problem-slug>.md` (the stem keeps ids
//! stable across re-runs). The human-readable need statement rides in
//! the `title` front-matter field, which need-radar's ingest override
//! reads (`ingest.rs:60-63`); without it the ingest falls back to the
//! filename stem as the need statement — machine-sortable, not
//! decision-grade. The file carries:
//!
//! 1. a `---` front-matter block with the machine fields need-radar's
//!    scorer reads (`evidence`, `time_to_money`, `risk` — parsed by
//!    `factor_meta`, `ingest.rs:199-201` — plus `pointer`, `class`,
//!    `company`), mirroring need-radar's own intel digest writer;
//! 2. the SPEC REQ-4 template exactly (heading, field table, Signal /
//!    Estate fit / Pointer sections); tender digests additionally carry
//!    the published close date as a prominent `| deadline |` table row
//!    (2026-12-26 — an operator can only bid before it).
//!
//! Constraints enforced by [`lint`]: fields present, quote present,
//! body ≤ [`BODY_CAP`] chars (ingest.rs:88 truncates silently at 3000 —
//! a digest that relies on its tail is wrong by construction), exactly
//! one `## Signal` section (one company-problem per file).

use crate::error::{Error, Result};
use crate::grade;
use crate::rubric::Matched;
use crate::state::Finding;
use serde::Deserialize;
use std::fmt::Write as _;

/// Body char budget (need-radar ingest.rs:88 truncates at 3000).
pub const BODY_CAP: usize = 3000;

/// The rendered digest: front-matter text, template body, target
/// filename.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendered {
    /// `YYYY-MM-DD-<company-slug>-<problem-slug>.md`.
    pub filename: String,
    /// Full file content: front-matter + template.
    pub content: String,
    /// Body char count (post-front-matter), for the cap check.
    pub body_chars: usize,
}

/// Everything the digest needs, already graded.
pub struct DigestInput<'a> {
    /// The finding (company, slugs, url, anchor, quote).
    pub finding: &'a Finding,
    /// The rubric match (quote + label + tier).
    pub matched: &'a Matched,
    /// Graded ladder row (after corroboration).
    pub row: grade::GradeRow,
    /// Estate fit when the pattern maps onto an existing estate
    /// capability (time_to_money 1.0).
    pub estate_fit: Option<&'a crate::config::EstateFit>,
    /// Rubric risk value + note for this class.
    pub risk_value: f64,
    /// Risk note (e.g. "public ToS-compliant source").
    pub risk_note: String,
    /// Final evidence after the age-decay × buyer-scope calibration
    /// (2026-12-24). The front-matter `evidence:` the need-radar scorer
    /// reads — the ladder row alone is the pre-calibration value.
    pub evidence_final: f64,
    /// Buyer-scope note (who would buy the fix).
    pub buyer_note: String,
}

/// Render the digest file content.
#[must_use]
pub fn render(input: &DigestInput) -> Rendered {
    let f = input.finding;
    let filename = format!("{}-{}-{}.md", f.fetched_on, f.company_slug, f.problem_slug);
    // Final calibrated evidence (age × buyer) — see DigestInput docs.
    let evidence = input.evidence_final;
    // time_to_money (REQ-3 + 2026-12-26 tender rule): estate fit lifts
    // to 1.0 for every class; a tender additionally earns 1.0 when its
    // *published* close date is within 30 days of the fetch — a fixed
    // close date means money moves on a schedule. Closeness must be
    // published, never guessed.
    let ttm = grade::time_to_money_with_deadline(
        f.class,
        input.estate_fit.is_some(),
        f.deadline.as_deref(),
        &f.fetched_on,
    );
    let class = f.class.as_str();

    // Machine front-matter: need-radar's scorer reads evidence /
    // time_to_money / risk via factor_meta (ingest.rs:199-201) and
    // pointer via meta (ingest.rs:80-82). Bare numbers only — the
    // parentheticals live in the visible table below.
    let mut fm = String::from("---\n");
    let _ = writeln!(fm, "evidence: {evidence:.1}");
    let _ = writeln!(fm, "time_to_money: {ttm:.1}");
    let _ = writeln!(fm, "risk: {:.1}", input.risk_value);
    let _ = writeln!(fm, "pointer: {}", f.url);
    let _ = writeln!(fm, "class: {class}");
    let _ = writeln!(fm, "company: {}", f.company);
    let _ = writeln!(fm, "fetched: {}", f.fetched_on);
    let _ = writeln!(fm, "finding: {}", f.id);
    let _ = writeln!(fm, "title: {} — {}", f.company, input.matched.label);
    if let Some(sd) = &f.source_date {
        let _ = writeln!(fm, "source_date: {sd}");
    }
    let _ = writeln!(fm, "buyer: {}", input.buyer_note);
    let _ = writeln!(fm, "---\n");

    // Visible template per SPEC REQ-4, exactly.
    let mut body = String::new();
    let _ = writeln!(body, "# {} — {}", f.company, input.matched.label);
    let _ = writeln!(body);
    let _ = writeln!(body, "| field | value |");
    let _ = writeln!(body, "|---|---|");
    let _ = writeln!(
        body,
        "| evidence | {evidence:.1} ({class}; age×buyer calibrated) |"
    );
    let _ = writeln!(body, "| time_to_money | {ttm:.1} |");
    let _ = writeln!(
        body,
        "| risk | {:.1} ({}) |",
        input.risk_value, input.risk_note
    );
    let _ = writeln!(body, "| class | {class} |");
    let _ = writeln!(body, "| company | {} |", f.company);
    if let Some(sd) = &f.source_date {
        let _ = writeln!(body, "| source date | {sd} |");
    }
    // Tender deadline is decision-grade (2026-12-26): an operator can
    // only bid before it — show it prominently in the table.
    if let Some(d) = &f.deadline {
        let _ = writeln!(body, "| deadline | {d} |");
    }
    let _ = writeln!(body, "| buyer | {} |", input.buyer_note);
    let _ = writeln!(body);
    let _ = writeln!(body, "## Signal");
    let _ = writeln!(body, "> {}", input.matched.quote);
    let _ = writeln!(body);
    for line in rationale(input) {
        let _ = writeln!(body, "{line}");
    }
    let _ = writeln!(body);
    let _ = writeln!(body, "## Estate fit");
    match input.estate_fit {
        Some(fit) => {
            let _ = writeln!(body, "{} (`{}`).", fit.capability, fit.pointer);
        }
        None => {
            let _ = writeln!(body, "_not mapped — operator review_.");
        }
    }
    let _ = writeln!(body);
    let _ = writeln!(body, "## Pointer");
    let _ = writeln!(body, "{} (fetched {})", f.url, f.fetched_on);

    let body_chars = body.chars().count();
    Rendered {
        filename,
        content: format!("{fm}{body}"),
        body_chars,
    }
}

/// Deterministic 2-4 sentence rationale: why this is a paying-problem,
/// not a wish. Structured facts only — no inference beyond the ladder
/// (ADR-D1: auditable grades).
#[must_use]
fn rationale(input: &DigestInput) -> Vec<String> {
    let f = input.finding;
    let class = f.class.as_str();
    let mut out = Vec::new();
    out.push(format!(
        "{}'s {} at {} matches the `{}` problem pattern ({}).",
        f.company, class, f.anchor, f.pattern_id, input.matched.label
    ));
    if f.class != crate::config::SourceClass::RegistryDelta {
        out.push(
            "The quoted sentence is verbatim source text — quote-or-reject (REQ-2): \
             digests without a resolvable verbatim quote are dropped, never guessed."
                .to_string(),
        );
    }
    if f.class == crate::config::SourceClass::Tender {
        // 2026-12-26 tender facts: the quote comes from the published
        // notice; the buyer is the procuring authority with the budget
        // already allocated; the close date governs time_to_money.
        out.push(
            "This is a published UK public-procurement tender (Contracts Finder) — \
             money already allocated by the authority itself, evidence row 0.8. \
             time_to_money follows the published close date: within 30 days → 1.0, \
             further out → 0.5; expired tenders are never digested."
                .to_string(),
        );
    }
    if f.class == crate::config::SourceClass::RegistryDelta {
        // 2027-01-02 registry-delta facts: a Companies House
        // incorporation is a real public event, not a stated problem —
        // the need is inferred from the life event (new business
        // setting up VAT/MTD, bookkeeping and billing).
        out.push(
            "The quoted row is assembled verbatim from the register row's own \
             fields (name, number, status, incorporation date, SIC codes) — \
             quote-or-reject (REQ-2): rows without a resolvable quote are \
             dropped, never guessed."
                .to_string(),
        );
        out.push(
            "This is a Companies House registry event (Find and update company \
             information): a newly incorporated company in a cleaning SIC code. \
             The event is real and public, but no need is stated — the \
             formalisation/VAT/billing demand is inferred from the life event, \
             so the evidence row is 0.4, below stated pain."
                .to_string(),
        );
    }
    if f.corroborated {
        out.push(
            "Corroborated: the same company × problem appears in ≥2 source classes; \
             the evidence grade stepped one row per DESIGN §4, capped at 0.9."
                .to_string(),
        );
    }
    match input.estate_fit {
        Some(fit) => out.push(format!(
            "An existing estate capability maps onto it (`{}`) — sellable as an S1 \
             artifact within days, so time_to_money is 1.0.",
            fit.pointer
        )),
        None => out.push(
            "No estate mapping is declared yet — default time_to_money 0.5; \
             declare one in config/estate-fit.toml when it exists."
                .to_string(),
        ),
    }
    out
}

/// Split a leading `---` front-matter block from the body — the same
/// algorithm as need-radar's `split_frontmatter` (ingest.rs:172-195),
/// mirrored locally so lint tests the exact consumer contract.
#[must_use]
pub fn split_frontmatter(text: &str) -> (std::collections::BTreeMap<String, String>, String) {
    let mut meta = std::collections::BTreeMap::new();
    let mut lines = text.lines();
    if lines.next().map(str::trim) != Some("---") {
        return (meta, text.to_string());
    }
    let mut body = String::new();
    let mut in_meta = true;
    for line in lines {
        if line.trim() == "---" {
            in_meta = false;
            continue;
        }
        if in_meta {
            if let Some((k, v)) = line.split_once(':') {
                meta.insert(k.trim().to_string(), v.trim().to_string());
            }
        } else {
            body.push_str(line);
            body.push('\n');
        }
    }
    (meta, body)
}

/// Parsed factors the scorer would read.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
pub struct Factors {
    /// evidence value (REQ-3).
    #[allow(dead_code)]
    pub evidence: Option<f64>,
    /// time_to_money value (REQ-3).
    #[allow(dead_code)]
    pub time_to_money: Option<f64>,
    /// risk value (REQ-3).
    #[allow(dead_code)]
    pub risk: Option<f64>,
    /// pointer URL (REQ-4).
    #[allow(dead_code)]
    pub pointer: Option<String>,
}

/// Parse the scorer factors the way need-radar's `factor_meta` does
/// (unparsable → undeclared).
#[must_use]
pub fn factors(meta: &std::collections::BTreeMap<String, String>) -> Factors {
    let get = |k: &str| meta.get(k).and_then(|v| v.trim().parse::<f64>().ok());
    Factors {
        evidence: get("evidence"),
        time_to_money: get("time_to_money"),
        risk: get("risk"),
        pointer: meta.get("pointer").cloned(),
    }
}

/// Template lint (REQ-4 oracle): fields present and numeric, quote
/// present, body under the cap, exactly one `## Signal` section
/// (one-problem rule), Pointer section carries the fetch date.
///
/// # Errors
///
/// [`Error::DigestLint`] listing every violation found.
pub fn lint(content: &str) -> Result<()> {
    let mut problems: Vec<String> = Vec::new();
    let (meta, body) = split_frontmatter(content);
    let factors = factors(&meta);
    for (name, value) in [
        ("evidence", factors.evidence),
        ("time_to_money", factors.time_to_money),
        ("risk", factors.risk),
    ] {
        if value.is_none() {
            problems.push(format!("front-matter '{name}' missing or not numeric"));
        }
    }
    if factors.pointer.as_ref().is_none_or(|p| p.trim().is_empty()) {
        problems.push("front-matter 'pointer' missing".to_string());
    }
    if !meta.contains_key("title") {
        problems.push("front-matter 'title' missing (need-radar's ingest override — without it the filename stem becomes the need statement)".to_string());
    }
    if !body.contains("## Signal") {
        problems.push("'## Signal' section missing".to_string());
    }
    if body.matches("## Signal").count() != 1 {
        problems.push(format!(
            "found {} '## Signal' sections — one company-problem per file (REQ-4)",
            body.matches("## Signal").count()
        ));
    }
    let has_quote = body
        .lines()
        .any(|l| l.trim_start().starts_with("> ") && l.trim_start_matches('>').trim().len() > 10);
    if !has_quote {
        problems.push("no verbatim quote line ('> …') under Signal".to_string());
    }
    if !body.contains("## Estate fit") {
        problems.push("'## Estate fit' section missing".to_string());
    }
    if !body.contains("## Pointer") {
        problems.push("'## Pointer' section missing".to_string());
    }
    if !body.contains("(fetched ") {
        problems.push("Pointer section lacks '(fetched YYYY-MM-DD)'".to_string());
    }
    let chars = body.chars().count();
    if chars > BODY_CAP {
        problems.push(format!(
            "body is {chars} chars, over the {BODY_CAP} cap (ingest.rs:88 truncates silently)"
        ));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(Error::DigestLint(problems.join("; ")))
    }
}

/// Parse a digest filename back into (date, company-slug,
/// problem-slug) — the grammar of REQ-4 (`YYYY-MM-DD-<company>-<problem>`,
/// with the company slug up to the first dash after the date).
#[must_use]
pub fn parse_filename(name: &str) -> Option<(String, String, String)> {
    let stem = name.strip_suffix(".md").unwrap_or(name);
    let b = stem.as_bytes();
    if stem.len() < 13 || b[4] != b'-' || b[7] != b'-' || b[10] != b'-' {
        return None;
    }
    let date = &stem[..10];
    if !date.chars().all(|c| c.is_ascii_digit() || c == '-') {
        return None;
    }
    let rest = &stem[11..];
    let (company, problem) = rest.split_once('-')?;
    if company.is_empty() || problem.is_empty() {
        return None;
    }
    Some((date.to_string(), company.to_string(), problem.to_string()))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use crate::config::{EstateFit, SourceClass, Tier};
    use crate::ids;

    fn finding() -> Finding {
        Finding {
            id: ids::short_id(&["complaint-thread", "https://news.ycombinator.com/item?id=381001", "acme-replacement-gap"]),
            class: SourceClass::ComplaintThread,
            source_id: "hn-acme-pain".into(),
            company: "Acme".into(),
            company_slug: "acme".into(),
            problem_slug: "replacement-gap".into(),
            problem_label: "replacement gap".into(),
            url: "https://news.ycombinator.com/item?id=381001".into(),
            anchor: "hn 381001".into(),
            quote: "We tried Grafana Cloud for alerting but switched back to cron scripts after the pricing change.".into(),
            pattern_id: "replacement-gap".into(),
            tier: Tier::Strong,
            fetched_on: "2026-12-24".into(),
            source_date: None,
            deadline: None,
            status: crate::state::FindingStatus::Candidate,
            digest_file: None,
            corroborated: false,
            first_seen: "2026-12-24T00:00:00Z".into(),
            contacts: vec![],
        }
    }

    fn matched() -> Matched {
        Matched {
            pattern_id: "replacement-gap".into(),
            label: "replacement gap".into(),
            tier: Tier::Strong,
            quote: "We tried Grafana Cloud for alerting but switched back to cron scripts after the pricing change.".into(),
        }
    }

    fn input<'a>(f: &'a Finding, m: &'a Matched) -> DigestInput<'a> {
        DigestInput {
            finding: f,
            matched: m,
            row: grade::base_row(f.class, m.tier),
            estate_fit: None,
            risk_value: 0.2,
            risk_note: "public ToS-compliant source".into(),
            evidence_final: 0.6,
            buyer_note: grade::buyer_label(grade::buyer_scope(
                crate::config::SourceClass::ComplaintThread,
            ))
            .to_string(),
        }
    }

    #[test]
    fn render_follows_spec_template_exactly() {
        // REQ-4: heading, field table with the §4 names verbatim,
        // Signal / Estate fit / Pointer sections, filename grammar.
        let f = finding();
        let m = matched();
        let r = render(&input(&f, &m));
        assert_eq!(r.filename, "2026-12-24-acme-replacement-gap.md");
        let body = split_frontmatter(&r.content).1;
        assert!(body.trim_start().starts_with("# Acme — replacement gap\n"));
        for row in [
            "| evidence | 0.6 (complaint-thread; age×buyer calibrated) |",
            "| time_to_money | 0.5 |",
            "| risk | 0.2 (public ToS-compliant source) |",
            "| class | complaint-thread |",
            "| company | Acme |",
            "| buyer | commenting team (speaks for its own pain) |",
        ] {
            assert!(body.contains(row), "missing row: {row}");
        }
        assert!(body.contains("## Signal"));
        assert!(body.contains(&format!("> {}", m.quote)));
        assert!(body.contains("## Estate fit"));
        assert!(body.contains("## Pointer"));
        assert!(body.contains("(fetched 2026-12-24)"));
        assert!(r.body_chars <= BODY_CAP);
    }

    #[test]
    fn rendered_digest_round_trips_through_ingest_split() {
        // Digest-emission-shape oracle: parse the produced digest back
        // through the (mirrored) ingest splitter; the scorer must read
        // the declared factors and the title stem must be the filename.
        let f = finding();
        let m = matched();
        let r = render(&input(&f, &m));
        lint(&r.content).expect("lint passes");
        let (meta, body) = split_frontmatter(&r.content);
        let factors = factors(&meta);
        assert_eq!(factors.evidence, Some(0.6));
        assert_eq!(factors.time_to_money, Some(0.5));
        assert_eq!(factors.risk, Some(0.2));
        assert_eq!(factors.pointer.as_deref(), Some(f.url.as_str()));
        // Ingest builds the signal title from the file stem.
        let stem = r.filename.strip_suffix(".md").unwrap();
        assert_eq!(stem, "2026-12-24-acme-replacement-gap");
        // One problem, one quote.
        assert_eq!(body.matches("## Signal").count(), 1);
    }

    #[test]
    fn estate_fit_lifts_time_to_money_to_one() {
        let f = finding();
        let m = matched();
        let fit = EstateFit {
            pattern_id: "replacement-gap".into(),
            capability: "alerting kit".into(),
            pointer: "alert-kit".into(),
        };
        let mut i = input(&f, &m);
        i.estate_fit = Some(&fit);
        let r = render(&i);
        let body = split_frontmatter(&r.content).1;
        assert!(body.contains("| time_to_money | 1.0 |"));
        let (meta, _) = split_frontmatter(&r.content);
        assert_eq!(factors(&meta).time_to_money, Some(1.0));
    }

    #[test]
    fn corroborated_digest_notes_the_step_up() {
        let mut f = finding();
        f.corroborated = true;
        let m = matched();
        let i = input(&f, &m);
        let r = render(&i);
        assert!(r.content.contains("Corroborated:"));
        assert!(r.content.contains("capped at 0.9"));
    }

    #[test]
    fn tender_digest_carries_deadline_and_close_date_ttm() {
        // 2026-12-26 tender digest conformance: title "<Authority> —
        // tender: <short>", deadline prominent in the table, ttm 1.0
        // when the close date is ≤30 days out (0.5 beyond), buyer = the
        // procuring authority, evidence row 0.8 (tender).
        let mut f = finding();
        f.class = SourceClass::Tender;
        f.company = "NCFE".into();
        f.company_slug = "ncfe".into();
        f.problem_slug = "tender-robotics-automation".into();
        f.problem_label = "tender: robotics/automation in assessment".into();
        f.deadline = Some("2027-01-08".into()); // 13 days after fetched_on 2026-12-26
        f.fetched_on = "2026-12-26".into();
        f.source_date = Some("2026-12-20".into());
        let mut m = matched();
        m.label = f.problem_label.clone();
        m.quote =
            "The platform requires robotic process automation for assessment marking workflows."
                .into();
        f.quote = m.quote.clone();
        let mut i = input(&f, &m);
        i.row = grade::GradeRow::Tender;
        i.evidence_final = 0.8;
        i.buyer_note = grade::buyer_label(grade::buyer_scope(SourceClass::Tender)).to_string();
        let r = render(&i);
        let body = split_frontmatter(&r.content).1;
        let (meta, _) = split_frontmatter(&r.content);
        // Title grammar: "<Authority> — tender: <short>".
        assert!(body.contains("# NCFE — tender: robotics/automation in assessment"));
        assert!(meta.get("title").is_some_and(|t| t.contains("tender:")));
        // Deadline row, prominent.
        assert!(body.contains("| deadline | 2027-01-08 |"));
        // ttm 1.0: close date 13 days out; evidence 0.8.
        assert!(body.contains("| time_to_money | 1.0 |"));
        assert_eq!(factors(&meta).time_to_money, Some(1.0));
        assert!(body.contains("| evidence | 0.8 (tender;"));
        assert!(body.contains("the procuring authority itself"));
        // Tender rationale sentence documents the ttm rule.
        assert!(r.content.contains("money already allocated"));
        assert!(r.content.contains("within 30 days"));
        // The tender row set renders as a well-formed template.
        lint(&r.content).expect("tender digest passes lint");

        // Same tender closing >30 days out → ttm 0.5, deadline still shown.
        f.deadline = Some("2027-02-28".into());
        let i2 = input(&f, &m);
        let r2 = render(&i2);
        let (meta2, body2) = split_frontmatter(&r2.content);
        assert!(body2.contains("| deadline | 2027-02-28 |"));
        assert_eq!(factors(&meta2).time_to_money, Some(0.5));
        lint(&r2.content).expect("far-out tender digest passes lint");
    }

    #[test]
    fn lint_rejects_missing_fields_and_two_problems() {
        lint("# X\n## Signal\n> quote here\n").unwrap_err();
        let good = render(&input(&finding(), &matched())).content;
        // One-problem rule: a second Signal section fails.
        let two = format!("{good}\n\n## Signal\n> another problem quote\n");
        let err = format!("{}", lint(&two).unwrap_err());
        assert!(err.contains("one company-problem per file"), "{err}");
        // Missing quote line fails.
        let no_quote = good.replace(&format!("> {}", matched().quote), "paraphrase");
        assert!(lint(&no_quote).is_err());
    }

    #[test]
    fn lint_rejects_overlong_body() {
        let f = finding();
        let m = matched();
        let mut r = render(&input(&f, &m));
        // Pad past the cap.
        let pad = format!("\n\n<!-- {} -->", "x".repeat(3100));
        r.content.push_str(&pad);
        r.body_chars += pad.chars().count();
        let err = format!("{}", lint(&r.content).unwrap_err());
        assert!(err.contains("over the 3000 cap"), "{err}");
    }

    #[test]
    fn split_frontmatter_matches_ingest_semantics() {
        let (meta, body) = split_frontmatter("---\nevidence: 0.7\npointer: https://x\n---\n\nBODY");
        assert_eq!(meta.get("evidence").map(String::as_str), Some("0.7"));
        assert_eq!(meta.get("pointer").map(String::as_str), Some("https://x"));
        assert!(body.starts_with('\n'));
        assert!(body.contains("BODY"));
        // No front-matter → whole text is body.
        let (meta, body) = split_frontmatter("no fences here");
        assert!(meta.is_empty());
        assert_eq!(body, "no fences here");
    }

    #[test]
    fn filename_grammar_parses() {
        let (d, c, p) = parse_filename("2026-12-24-acme-replacement-gap.md").unwrap();
        assert_eq!(
            (d.as_str(), c.as_str(), p.as_str()),
            ("2026-12-24", "acme", "replacement-gap")
        );
        assert!(parse_filename("not-a-date").is_none());
    }

    #[test]
    fn lint_requires_title_frontmatter() {
        // Regression: without `title`, need-radar's ingest falls back to the
        // filename stem as the need statement (observed 2026-12-24: need
        // statement was "2026-12-24-grafana-labs-manual-workaround").
        let with_title = "---\nevidence: 0.6\ntime_to_money: 0.5\nrisk: 0.2\npointer: https://example.com/x\ntitle: Acme — replacement gap named\n---\n\n# Acme — replacement gap named\n\n## Signal\n\n> we tried every BI tool and bolted exports onto spreadsheets\n\nquote source line\n\n## Estate fit\n\nfit\n\n## Pointer\n\nhttps://example.com/x (fetched 2026-12-24)\n";
        if let Err(e) = lint(with_title) {
            panic!("with_title fixture failed lint: {e}");
        }
        let no_title = with_title.replace("title: Acme — replacement gap named\n", "");
        let err = lint(&no_title).unwrap_err().to_string();
        assert!(err.contains("'title' missing"), "got: {err}");
    }
}
