//! Evidence grading per need-radar DESIGN.md §4's ladder (REQ-3).
//!
//! Ladder (paying customer > tender > job posting > forum complaint >
//! guess): `PaysToday 0.9 > Tender 0.8 > JobPosting 0.7 >
//! ReplacementGap 0.6 > PainStated 0.5 > Guess ≤0.3 labelled guess`.
//! Job postings are sub-classified (hiring-vs-buying, 2026-12-24):
//! explicit buy/evaluate/replace language keeps `JobPosting 0.7`; a
//! requirement naming the tooling class is `PainStated 0.5` (they
//! employ people to fight this pain); everything else — including a
//! role built to do the capability in-house — is `HiringToBuild 0.3`,
//! which never steps up (headcount evidence is not tooling demand;
//! observed false positive: a PM posting graded 0.7 and ranked #1).
//! Independent corroboration (same company × problem from ≥2 source
//! classes) steps the grade up one row, capped at 0.9; guesses and
//! hiring-to-build never step up. `time_to_money` defaults 0.5 and is
//! 1.0 when an estate-fit mapping exists; for tenders it is also 1.0
//! when the published close date is within 30 days (fixed close date —
//! money moves on a schedule, 2026-12-26). `risk` is per class from
//! the rubric config.

use crate::config::SourceClass;

/// One row of DESIGN.md §4's ladder, ascending.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GradeRow {
    /// Inference without quotable support — ≤0.3, labelled `guess`.
    /// Never emitted by the rubric (quote-or-reject, REQ-2) and never
    /// steps up under corroboration.
    Guess,
    /// Companies House registry event (newly incorporated company in a
    /// target SIC code, 2027-01-02): the event is real and public, but
    /// no need is stated — the formalisation/billing demand is inferred
    /// from the life event, so it sits below stated pain (0.4).
    RegistryDelta,
    /// Forum complaint / tracker issue, pain stated without a named
    /// replacement.
    PainStated,
    /// Forum complaint naming a concrete replacement gap (tool/workflow
    /// tried, what failed).
    ReplacementGap,
    /// Job posting with explicit buy/evaluate/replace/procure language
    /// for the tooling class (this miner's core class, buying side).
    JobPosting,
    /// Job posting whose role exists to build or operate the capability
    /// in-house — headcount evidence, not tooling demand. 0.3, labelled
    /// `hiring-to-build`; never steps up, like [`GradeRow::Guess`].
    HiringToBuild,
    /// Tender/RFP.
    Tender,
    /// Company states it pays for a solution today.
    PaysToday,
}

impl GradeRow {
    /// The row's evidence value.
    #[must_use]
    pub const fn value(self) -> f64 {
        match self {
            GradeRow::Guess => 0.3,
            GradeRow::RegistryDelta => 0.4,
            GradeRow::PainStated => 0.5,
            GradeRow::ReplacementGap => 0.6,
            GradeRow::JobPosting => 0.7,
            GradeRow::HiringToBuild => 0.3,
            GradeRow::Tender => 0.8,
            GradeRow::PaysToday => 0.9,
        }
    }

    /// Ladder label (`guess`, or the class-style label the digest
    /// table shows).
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            GradeRow::Guess => "guess",
            GradeRow::RegistryDelta => "registry-delta",
            GradeRow::PainStated => "pain stated",
            GradeRow::ReplacementGap => "replacement gap",
            GradeRow::JobPosting => "job-posting",
            GradeRow::HiringToBuild => "hiring-to-build",
            GradeRow::Tender => "tender",
            GradeRow::PaysToday => "pays-today",
        }
    }

    /// One row up the ladder, capped at [`GradeRow::PaysToday`]
    /// (corroboration step-up). Guesses and hiring-to-build never step
    /// up: headcount evidence is not tooling demand.
    #[must_use]
    pub const fn stepped_up(self) -> Self {
        match self {
            GradeRow::Guess => GradeRow::Guess,
            GradeRow::HiringToBuild => GradeRow::HiringToBuild,
            GradeRow::RegistryDelta => GradeRow::PainStated,
            GradeRow::PainStated => GradeRow::ReplacementGap,
            GradeRow::ReplacementGap => GradeRow::JobPosting,
            GradeRow::JobPosting => GradeRow::Tender,
            GradeRow::Tender | GradeRow::PaysToday => GradeRow::PaysToday,
        }
    }
}

/// Job-posting sub-classification (hiring-vs-buying, 2026-12-24).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostingSignal {
    /// Explicit vendor/procure/replace/migrate/evaluate language in the
    /// quote — the company is shopping, not staffing.
    BuyingSignal,
    /// The posting requires hands-on experience with the tooling class —
    /// they employ people to fight this pain. A lead, not proof.
    StackPain,
    /// Default: the role exists to build or operate the capability
    /// in-house (or nothing discriminating either way). Headcount
    /// evidence, not tooling demand.
    HiringToBuild,
}

/// Buying markers — explicit procurement language. Deliberately
/// conservative: "migrate" alone is infra work, so it only counts with
/// "off/from" (leaving a tool) or an explicit object. Keep quoted text
/// honest via REQ-2 regardless.
const BUYING_MARKERS: &[&str] = &[
    "evaluate ",
    "evaluating ",
    "vendor",
    "procure",
    "procurement",
    "replace ",
    "replacing ",
    "migration off",
    "migrating off",
    "migrate off",
    "migrate from",
    "migrating from",
    "switch to",
    "switching to",
    "request for proposal",
    "rfp",
    "tender",
    "buy ",
    "buying ",
    "purchase",
    "roll out ",
    "rolling out",
    "adopt ",
    "adopting ",
    "source a",
];

/// Build markers — the role exists to make the capability, in-house.
const BUILD_MARKERS: &[&str] = &[
    "you will build",
    "build and own",
    "own and build",
    "build our",
    "building our",
    "grow the team",
    "we're hiring",
    "we are hiring",
    "0 to 1",
    "from zero to one",
    "build internal",
    "internal tools",
    "internal tooling",
    "greenfield",
    "you'll build",
    "build the",
];

/// Requirement markers — hands-on experience with the tooling class.
const REQUIREMENT_MARKERS: &[&str] = &[
    "experience with",
    "experience in",
    "experience required",
    "proficien",
    "strong background in",
    "hands-on",
    "deep knowledge of",
];

/// Classify a job-posting quote (hiring-vs-buying). Buying language
/// wins over build language; the default is hiring-to-build — a
/// posting is headcount evidence unless it says otherwise.
#[must_use]
pub fn classify_posting(text: &str) -> PostingSignal {
    let t = text.to_lowercase();
    if BUYING_MARKERS.iter().any(|m| t.contains(m)) {
        return PostingSignal::BuyingSignal;
    }
    if BUILD_MARKERS.iter().any(|m| t.contains(m)) {
        return PostingSignal::HiringToBuild;
    }
    if REQUIREMENT_MARKERS.iter().any(|m| t.contains(m)) {
        return PostingSignal::StackPain;
    }
    PostingSignal::HiringToBuild
}

/// Ladder row for a classified job posting (REQ-3's refined table).
#[must_use]
pub const fn posting_row(signal: PostingSignal) -> GradeRow {
    match signal {
        PostingSignal::BuyingSignal => GradeRow::JobPosting,
        PostingSignal::StackPain => GradeRow::PainStated,
        PostingSignal::HiringToBuild => GradeRow::HiringToBuild,
    }
}

/// Who would actually buy a fix for this signal. Vendor-downstream
/// (a tracker issue on an OSS product) means the sufferer is one of
/// many users, not the named company — weaker demand than a team
/// speaking for itself (2026-12-24 calibration). A tender's buyer is
/// the procuring authority itself (2026-12-26) — HiringCompany-
/// equivalent: the published buyer *is* the organisation with the
/// allocated budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuyerScope {
    /// OSS tracker issue: the sufferer is downstream users of the named
    /// vendor, not the vendor.
    VendorDownstream,
    /// Complaint thread: the commenter speaks for their own team.
    CommentingTeam,
    /// Job posting: the company itself.
    HiringCompany,
    /// Tender: the published buyer is the procuring authority itself —
    /// money already allocated by that exact organisation
    /// (HiringCompany-equivalent, factor 1.0).
    ProcuringAuthority,
    /// Registry delta: the newly incorporated company itself — the
    /// life event names the exact organisation (factor 1.0).
    NewlyIncorporated,
}

/// Buyer factor per scope.
#[must_use]
pub const fn buyer_factor(scope: BuyerScope) -> f64 {
    match scope {
        BuyerScope::VendorDownstream => 0.8,
        BuyerScope::CommentingTeam
        | BuyerScope::HiringCompany
        | BuyerScope::ProcuringAuthority
        | BuyerScope::NewlyIncorporated => 1.0,
    }
}

/// Buyer scope for a source class.
#[must_use]
pub const fn buyer_scope(class: crate::config::SourceClass) -> BuyerScope {
    match class {
        crate::config::SourceClass::PublicTracker => BuyerScope::VendorDownstream,
        crate::config::SourceClass::ComplaintThread => BuyerScope::CommentingTeam,
        crate::config::SourceClass::JobPosting => BuyerScope::HiringCompany,
        crate::config::SourceClass::Tender => BuyerScope::ProcuringAuthority,
        crate::config::SourceClass::RegistryDelta => BuyerScope::NewlyIncorporated,
    }
}

/// Digest-table label for a buyer scope.
#[must_use]
pub const fn buyer_label(scope: BuyerScope) -> &'static str {
    match scope {
        BuyerScope::VendorDownstream => "vendor-downstream (sufferers are users, not the vendor)",
        BuyerScope::CommentingTeam => "commenting team (speaks for its own pain)",
        BuyerScope::HiringCompany => "the company itself",
        BuyerScope::ProcuringAuthority => {
            "the procuring authority itself (tender buyer = the authority)"
        }
        BuyerScope::NewlyIncorporated => {
            "the newly incorporated company itself (registry-delta names the company)"
        }
    }
}

/// Age decay on the source item's own date (REQ-3, 2026-12-24: a 2021
/// issue must not outrank a 2026 complaint). `source_date`/`today` are
/// `YYYY-MM-DD`. Unknown age is penalized conservatively (0.75) so
/// undated sources cannot outrank fresh ones.
#[must_use]
pub fn age_factor(source_date: Option<&str>, today: &str) -> f64 {
    let Some(d) = source_date else {
        return 0.75;
    };
    let days = match civil_days(d, today) {
        Some(n) => n,
        None => return 0.75,
    };
    if days < 0 {
        // Future-dated source: parsing quirk — treat as fresh.
        return 1.0;
    }
    match days {
        0..=180 => 1.0,
        181..=365 => 0.9,
        366..=730 => 0.75,
        _ => 0.5,
    }
}

/// Whole days between two `YYYY-MM-DD` dates (None on unparseable
/// input). Days-based civil arithmetic — no time library in this crate.
#[must_use]
pub fn civil_days(from: &str, to: &str) -> Option<i64> {
    fn ymd(s: &str) -> Option<(i64, i64, i64)> {
        let mut it = s.split('-');
        let y = it.next()?.parse::<i64>().ok()?;
        let m = it.next()?.parse::<i64>().ok()?;
        let d = it.next()?.parse::<i64>().ok()?;
        Some((y, m, d))
    }
    let (y1, m1, d1) = ymd(from)?;
    let (y2, m2, d2) = ymd(to)?;
    // Hinnant's civil_from_days inverse, compressed. m is 1..=12 so
    // `m + 9` is always positive; rem_euclid keeps the invariant
    // sign-safe regardless.
    const fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
        let y = if m <= 2 { y - 1 } else { y };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let mp = (m + 9).rem_euclid(12);
        let doy = (153 * mp + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }
    Some(days_from_civil(y2, m2, d2) - days_from_civil(y1, m1, d1))
}

/// Map a rubric match onto the ladder's base row (REQ-3's table, incl.
/// the 0.6 row for complaints naming a concrete replacement gap).
#[must_use]
pub fn base_row(class: SourceClass, tier: crate::config::Tier) -> GradeRow {
    use crate::config::Tier;
    match (class, tier) {
        (SourceClass::JobPosting, _) => GradeRow::JobPosting,
        (SourceClass::ComplaintThread, Tier::Strong) => GradeRow::ReplacementGap,
        (SourceClass::ComplaintThread, Tier::Base) => GradeRow::PainStated,
        (SourceClass::PublicTracker, Tier::Strong) => GradeRow::ReplacementGap,
        (SourceClass::PublicTracker, Tier::Base) => GradeRow::PainStated,
        // A tender is money already allocated: the row, whatever the
        // matched pattern's tier (2026-12-26).
        (SourceClass::Tender, _) => GradeRow::Tender,
        // A registry event is real but does not state a need; the row
        // sits below stated pain regardless of pattern tier.
        (SourceClass::RegistryDelta, _) => GradeRow::RegistryDelta,
    }
}

/// Corroboration: the graded rows of findings sharing (company,
/// problem) across **distinct source classes**. `distinct_classes >= 2`
/// steps the best row up one row, capped at 0.9; all-guess groups stay
/// guesses (REQ-3).
#[must_use]
pub fn corroborate(rows: &[GradeRow], distinct_classes: usize) -> GradeRow {
    let best = rows.iter().copied().max().unwrap_or(GradeRow::Guess);
    if distinct_classes >= 2 {
        best.stepped_up()
    } else {
        best
    }
}

/// `time_to_money` per digest (REQ-3): 1.0 when the fix maps onto an
/// existing estate capability sellable as an S1 artifact within days
/// (an estate-fit mapping exists), 0.5 otherwise.
#[must_use]
pub fn time_to_money(estate_fit: bool) -> f64 {
    if estate_fit {
        1.0
    } else {
        0.5
    }
}

/// `time_to_money` with the tender close-date rule (2026-12-26): a
/// tender has a fixed close date — money moves on a schedule — so when
/// the published closing date is within 30 days of today,
/// time_to_money is 1.0; more than 30 days out (or unknown/unparseable,
/// or the tender already closed) keeps 0.5. Closeness must be
/// *published*, never guessed: an absent deadline never earns 1.0.
/// Estate fit still lifts to 1.0 for every class, as before.
#[must_use]
pub fn time_to_money_with_deadline(
    class: SourceClass,
    estate_fit: bool,
    deadline: Option<&str>,
    today: &str,
) -> f64 {
    if estate_fit {
        return 1.0;
    }
    if class == SourceClass::Tender {
        if let Some(d) = deadline {
            if let Some(days_out) = civil_days(today, d) {
                if (0..=30).contains(&days_out) {
                    return 1.0;
                }
            }
        }
    }
    0.5
}

/// `risk` per source class from the rubric config (REQ-3: the
/// ToS/regulatory note rides along; all v1 classes are public
/// ToS-compliant sources).
#[must_use]
pub fn risk(rubric: &crate::config::Rubric) -> f64 {
    rubric.risk_value
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use crate::config::Tier;

    fn rubric_with_risk(v: f64) -> crate::config::Rubric {
        crate::config::Rubric {
            risk_value: v,
            risk_note: "public ToS-compliant source".into(),
            patterns: Vec::new(),
        }
    }

    #[test]
    fn table_driven_base_rows_match_design_s4() {
        // REQ-3 oracle: table-driven grading, every ladder row.
        let cases = [
            (
                SourceClass::JobPosting,
                Tier::Base,
                GradeRow::JobPosting,
                0.7,
            ),
            (
                SourceClass::ComplaintThread,
                Tier::Strong,
                GradeRow::ReplacementGap,
                0.6,
            ),
            (
                SourceClass::ComplaintThread,
                Tier::Base,
                GradeRow::PainStated,
                0.5,
            ),
            (
                SourceClass::PublicTracker,
                Tier::Strong,
                GradeRow::ReplacementGap,
                0.6,
            ),
            (
                SourceClass::PublicTracker,
                Tier::Base,
                GradeRow::PainStated,
                0.5,
            ),
        ];
        for (class, tier, row, value) in cases {
            let got = base_row(class, tier);
            assert_eq!(got, row, "{class:?} {tier:?}");
            assert!(
                (got.value() - value).abs() < f64::EPSILON,
                "{got:?} → {}",
                got.value()
            );
        }
    }

    #[test]
    fn guess_is_labelled_and_capped_at_0_3() {
        // REQ-3 oracle: guess labelled and ≤0.3.
        assert_eq!(GradeRow::Guess.label(), "guess");
        assert!(GradeRow::Guess.value() <= 0.3);
    }

    #[test]
    fn corroboration_steps_one_row() {
        // Same company × problem seen from two classes: 0.6 → 0.7.
        let rows = [GradeRow::ReplacementGap, GradeRow::ReplacementGap];
        assert_eq!(corroborate(&rows, 2), GradeRow::JobPosting);
        // 0.5 + 0.6 across two classes steps from the best row: 0.6 → 0.7.
        let rows = [GradeRow::PainStated, GradeRow::ReplacementGap];
        assert_eq!(corroborate(&rows, 2), GradeRow::JobPosting);
        // Single class: no step.
        assert_eq!(
            corroborate(&[GradeRow::ReplacementGap], 1),
            GradeRow::ReplacementGap
        );
    }

    #[test]
    fn corroboration_caps_at_0_9() {
        // REQ-3 oracle: corroboration cap — even a 0.8 tender corroborated
        // across classes stops at 0.9.
        let rows = [GradeRow::Tender, GradeRow::PainStated];
        assert_eq!(corroborate(&rows, 2), GradeRow::PaysToday);
        let rows = [GradeRow::PaysToday];
        assert_eq!(corroborate(&rows, 2), GradeRow::PaysToday);
    }

    #[test]
    fn guesses_never_step_up() {
        // REQ-3 oracle: guesses never step up, whatever the class count.
        let rows = [GradeRow::Guess, GradeRow::Guess];
        assert_eq!(corroborate(&rows, 3), GradeRow::Guess);
        assert_eq!(corroborate(&[], 2), GradeRow::Guess);
    }

    #[test]
    fn hiring_vs_buying_classification() {
        // Hiring-vs-buying refinement (2026-12-24): the observed false
        // positive — a PM posting listing "things you built yourself"
        // — must grade hiring-to-build 0.3, never job-posting 0.7.
        let pm_posting = "Things you built yourself that you can walk us \
                          through: prototypes, internal tools, or merged PRs";
        assert_eq!(
            classify_posting(pm_posting),
            PostingSignal::HiringToBuild,
            "role-mention of internal tools is headcount, not demand"
        );
        assert_eq!(
            posting_row(PostingSignal::HiringToBuild),
            GradeRow::HiringToBuild
        );
        assert!((GradeRow::HiringToBuild.value() - 0.3).abs() < f64::EPSILON);

        // Buying language keeps the 0.7 row.
        assert_eq!(
            classify_posting("we are evaluating vendors for our BI stack"),
            PostingSignal::BuyingSignal
        );
        assert_eq!(
            posting_row(PostingSignal::BuyingSignal),
            GradeRow::JobPosting
        );

        // Requirement naming the tooling class: a lead at 0.5.
        assert_eq!(
            classify_posting("experience with embedded linux device fleets required"),
            PostingSignal::StackPain
        );
        assert_eq!(posting_row(PostingSignal::StackPain), GradeRow::PainStated);
    }

    #[test]
    fn hiring_to_build_never_steps_up() {
        // Like guesses: headcount evidence is not tooling demand, so
        // corroboration must not lift it.
        let rows = [GradeRow::HiringToBuild, GradeRow::HiringToBuild];
        assert_eq!(corroborate(&rows, 3), GradeRow::HiringToBuild);
    }

    #[test]
    fn age_decay_table() {
        // REQ-3 calibration (2026-12-24): a 2021 tracker issue must not
        // outrank a 2026 complaint.
        let today = "2026-12-24";
        assert!((age_factor(Some("2026-12-01"), today) - 1.0).abs() < f64::EPSILON);
        assert!((age_factor(Some("2026-07-01"), today) - 1.0).abs() < f64::EPSILON);
        assert!((age_factor(Some("2026-01-15"), today) - 0.9).abs() < f64::EPSILON);
        assert!((age_factor(Some("2025-06-01"), today) - 0.75).abs() < f64::EPSILON);
        assert!((age_factor(Some("2021-09-13"), today) - 0.5).abs() < f64::EPSILON);
        // Unknown age: conservative 0.75 — undated never beats fresh.
        assert!((age_factor(None, today) - 0.75).abs() < f64::EPSILON);
        // Unparseable date: same conservative treatment.
        assert!((age_factor(Some("not-a-date"), today) - 0.75).abs() < f64::EPSILON);
    }

    #[test]
    fn buyer_scope_and_factor() {
        use crate::config::SourceClass;
        assert_eq!(
            buyer_scope(SourceClass::PublicTracker),
            BuyerScope::VendorDownstream
        );
        assert_eq!(
            buyer_scope(SourceClass::ComplaintThread),
            BuyerScope::CommentingTeam
        );
        assert_eq!(
            buyer_scope(SourceClass::JobPosting),
            BuyerScope::HiringCompany
        );
        assert!((buyer_factor(BuyerScope::VendorDownstream) - 0.8).abs() < f64::EPSILON);
        assert!((buyer_factor(BuyerScope::CommentingTeam) - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn stale_tracker_issue_decays_below_fresh_complaint() {
        // The observed defect: grafana#43347 (2021) ranked #1. Row 0.5
        // (pain stated) × age 0.5 (>2y) × buyer 0.8 (vendor-downstream)
        // = 0.20 — below a fresh complaint's 0.5.
        let stale = GradeRow::PainStated.value()
            * age_factor(Some("2021-09-13"), "2026-12-24")
            * buyer_factor(BuyerScope::VendorDownstream);
        let fresh = GradeRow::PainStated.value()
            * age_factor(Some("2026-12-01"), "2026-12-24")
            * buyer_factor(BuyerScope::CommentingTeam);
        assert!((stale - 0.2).abs() < 1e-9, "stale = {stale}");
        assert!((fresh - 0.5).abs() < f64::EPSILON);
        assert!(fresh > stale);
    }

    #[test]
    fn time_to_money_default_and_estate_fit() {
        assert!((time_to_money(false) - 0.5).abs() < f64::EPSILON);
        assert!((time_to_money(true) - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn tender_class_grades_the_tender_row() {
        // REQ-1 extension (2026-12-26): the tender class lands on the
        // pre-existing GradeRow::Tender (0.8), whatever the matched
        // pattern tier; buyer scope is the procuring authority itself
        // at factor 1.0 (HiringCompany-equivalent).
        for tier in [Tier::Base, Tier::Strong] {
            let row = base_row(SourceClass::Tender, tier);
            assert_eq!(row, GradeRow::Tender);
            assert!((row.value() - 0.8).abs() < f64::EPSILON);
            assert_eq!(row.label(), "tender");
        }
        assert_eq!(
            buyer_scope(SourceClass::Tender),
            BuyerScope::ProcuringAuthority
        );
        assert!(
            (buyer_factor(BuyerScope::ProcuringAuthority) - 1.0).abs() < f64::EPSILON,
            "procuring authority is HiringCompany-equivalent"
        );
        assert_eq!(
            buyer_label(BuyerScope::ProcuringAuthority),
            "the procuring authority itself (tender buyer = the authority)"
        );
    }

    #[test]
    fn tender_time_to_money_follows_close_date() {
        // 2026-12-26 rule: published close ≤30 days out → 1.0; further
        // out, unknown, or already closed → 0.5. Estate fit still wins.
        let today = "2026-12-26";
        let t = SourceClass::Tender;
        assert!(
            (time_to_money_with_deadline(t, false, Some("2027-01-20"), today) - 1.0).abs()
                < f64::EPSILON,
            "25 days out → 1.0"
        );
        assert!(
            (time_to_money_with_deadline(t, false, Some("2027-01-25"), today) - 1.0).abs()
                < f64::EPSILON,
            "exactly 30 days out → 1.0"
        );
        assert!(
            (time_to_money_with_deadline(t, false, Some("2027-01-26"), today) - 0.5).abs()
                < f64::EPSILON,
            "31 days out → 0.5"
        );
        assert!(
            (time_to_money_with_deadline(t, false, Some("2027-02-28"), today) - 0.5).abs()
                < f64::EPSILON,
            "far out → 0.5"
        );
        assert!(
            (time_to_money_with_deadline(t, false, None, today) - 0.5).abs() < f64::EPSILON,
            "unpublished deadline never earns 1.0"
        );
        assert!(
            (time_to_money_with_deadline(t, false, Some("2026-12-01"), today) - 0.5).abs()
                < f64::EPSILON,
            "already closed → 0.5"
        );
        assert!(
            (time_to_money_with_deadline(t, true, Some("2027-06-01"), today) - 1.0).abs()
                < f64::EPSILON,
            "estate fit wins regardless"
        );
        // Non-tender classes keep the original rule.
        assert!(
            (time_to_money_with_deadline(
                SourceClass::JobPosting,
                false,
                Some("2027-01-01"),
                today
            ) - 0.5)
                .abs()
                < f64::EPSILON
        );
    }

    #[test]
    fn risk_comes_from_class_rubric() {
        assert!((risk(&rubric_with_risk(0.2)) - 0.2).abs() < f64::EPSILON);
        assert!((risk(&rubric_with_risk(0.3)) - 0.3).abs() < f64::EPSILON);
    }
}
