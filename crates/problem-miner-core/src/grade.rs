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
//! 1.0 when an estate-fit mapping exists; `risk` is per class from the
//! rubric config.

use crate::config::SourceClass;

/// One row of DESIGN.md §4's ladder, ascending.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GradeRow {
    /// Inference without quotable support — ≤0.3, labelled `guess`.
    /// Never emitted by the rubric (quote-or-reject, REQ-2) and never
    /// steps up under corroboration.
    Guess,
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
    "evaluate ", "evaluating ", "vendor", "procure", "procurement",
    "replace ", "replacing ", "migration off", "migrating off", "migrate off",
    "migrate from", "migrating from", "switch to", "switching to",
    "request for proposal", "rfp", "tender", "buy ", "buying ", "purchase",
    "roll out ", "rolling out", "adopt ", "adopting ", "source a",
];

/// Build markers — the role exists to make the capability, in-house.
const BUILD_MARKERS: &[&str] = &[
    "you will build", "build and own", "own and build", "build our",
    "building our", "grow the team", "we're hiring", "we are hiring",
    "0 to 1", "from zero to one", "build internal", "internal tools",
    "internal tooling", "greenfield", "you'll build", "build the",
];

/// Requirement markers — hands-on experience with the tooling class.
const REQUIREMENT_MARKERS: &[&str] = &[
    "experience with", "experience in", "experience required",
    "proficien", "strong background in", "hands-on", "deep knowledge of",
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
        assert_eq!(posting_row(PostingSignal::BuyingSignal), GradeRow::JobPosting);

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
    fn time_to_money_default_and_estate_fit() {
        assert!((time_to_money(false) - 0.5).abs() < f64::EPSILON);
        assert!((time_to_money(true) - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn risk_comes_from_class_rubric() {
        assert!((risk(&rubric_with_risk(0.2)) - 0.2).abs() < f64::EPSILON);
        assert!((risk(&rubric_with_risk(0.3)) - 0.3).abs() < f64::EPSILON);
    }
}
