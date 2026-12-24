//! Quote-or-reject rubric (REQ-2): deterministic pattern matching over
//! candidate bodies, sentence extraction, and the mechanical verbatim
//! substring check. A signal that matches a rubric pattern but yields
//! no quotable sentence is dropped, never guessed into shape. This is
//! the policylens grounding invariant (`policylens/docs/adr/
//! 0003-grounded-findings-quote-or-reject.md`) applied to demand claims.

use crate::config::{CompiledPattern, Rubric, Tier};
use serde::{Deserialize, Serialize};

/// A quote must carry at least this many words to count as a quotable
/// sentence (a bare token match — inside a URL, a field name — is not
/// quotable prose).
const MIN_QUOTE_WORDS: usize = 3;

/// Longest acceptable quote (chars). Longer sentences are capped at a
/// word boundary — still a verbatim substring.
const MAX_QUOTE_CHARS: usize = 500;

/// What one pattern match produced, ready for grading and digest
/// emission.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Matched {
    /// Pattern id that matched (becomes the problem slug).
    pub pattern_id: String,
    /// Human label from the pattern.
    pub label: String,
    /// Evidence tier the pattern contributes (`base` or `strong`).
    pub tier: Tier,
    /// Verbatim sentence containing the match — a substring of the
    /// candidate body, mechanically verified.
    pub quote: String,
}

/// Is `quote` a verbatim substring of `body`? The mechanical check
/// behind quote-or-reject (REQ-2: a fabricated "quote" that is not a
/// substring of the fetched page fails).
#[must_use]
pub fn verify_quote(quote: &str, body: &str) -> bool {
    !quote.trim().is_empty() && body.contains(quote.trim())
}

/// The sentence in `body` containing the first regex match, or `None`
/// when no match, the match sits inside a URL/long token (not prose),
/// or no quotable sentence results. First match in config order wins
/// (deterministic).
#[must_use]
fn sentence_containing(body: &str, regex: &regex::Regex) -> Option<String> {
    let mat = regex.find(body)?;
    let start = mat.start();
    let end = mat.end();

    // Reject matches inside a URL or any long unbroken token: those are
    // structure, not quotable prose.
    let token_start = body[..start]
        .rfind(char::is_whitespace)
        .map_or(0, |i| i + 1);
    let token_end = end
        + body[end..]
            .find(char::is_whitespace)
            .unwrap_or(body.len() - end);
    let token = &body[token_start..token_end];
    if token.contains("://") || token.chars().count() > 80 {
        return None;
    }

    // Sentence boundaries before the match: previous terminator (or
    // newline) plus its trailing space.
    let before = &body[..start];
    let mut quote_start = before
        .rfind(['.', '!', '?', '\n'])
        .map(|i| i + 1)
        .unwrap_or(0);
    quote_start += before[quote_start..].len() - before[quote_start..].trim_start().len();

    // Sentence boundary after the match: next terminator (or end).
    let after = &body[end..];
    let quote_end = end
        + after
            .find(['.', '!', '?', '\n'])
            .map_or(after.len(), |i| i + 1);

    let quote = body[quote_start..quote_end].trim();
    if quote.is_empty() || quote.split_whitespace().count() < MIN_QUOTE_WORDS {
        return None; // matches a rubric pattern but no quotable sentence → drop
    }
    Some(cap_at_word(quote, MAX_QUOTE_CHARS))
}

/// Trim `s` to at most `n` chars, cutting at the last word boundary so
/// the result stays a verbatim substring.
#[must_use]
fn cap_at_word(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        return s.to_string();
    }
    let cut: String = s.chars().take(n).collect();
    match cut.rfind(' ') {
        Some(i) if i > 0 => cut[..i].to_string(),
        _ => cut,
    }
}

/// Evaluate one candidate body against its class rubric.
///
/// Returns [`Matched`] when a pattern matches AND a quotable verbatim
/// sentence can be extracted; `None` means reject (no match, or match
/// without quotable prose). Mechanical, no LLM (ADR-D1).
#[must_use]
pub fn evaluate(body: &str, rubric: &Rubric) -> Option<Matched> {
    for compiled in &rubric.patterns {
        let CompiledPattern { pattern, regex } = compiled;
        if let Some(quote) = sentence_containing(body, regex) {
            if !verify_quote(&quote, body) {
                // Defensive: construction guarantees this; a failure
                // here means the extraction broke — reject, never guess.
                continue;
            }
            return Some(Matched {
                pattern_id: pattern.id.clone(),
                label: pattern.label.clone(),
                tier: pattern.tier,
                quote,
            });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use crate::config::{Pattern, Rubric};

    fn rubric(patterns: &[(&str, &str, Tier, &str)]) -> Rubric {
        Rubric {
            risk_value: 0.2,
            risk_note: "public ToS-compliant source".into(),
            patterns: patterns
                .iter()
                .map(|(id, label, tier, regex)| CompiledPattern {
                    pattern: Pattern {
                        id: (*id).into(),
                        label: (*label).into(),
                        tier: *tier,
                        regex: (*regex).into(),
                    },
                    regex: regex::RegexBuilder::new(regex)
                        .case_insensitive(true)
                        .build()
                        .unwrap(),
                })
                .collect(),
        }
    }

    const COMPLAINT_BODY: &str = "We tried Grafana Cloud for alerting but switched back to cron scripts after the pricing change. Now we maintain our own in-house dashboards and the manual process eats a day per week.";

    #[test]
    fn complaint_fixture_passes_with_verbatim_quote() {
        // REQ-2 oracle: a fixture per class passes.
        let rub = rubric(&[
            (
                "replacement-gap",
                "replacement gap",
                Tier::Strong,
                "we tried .* but switched",
            ),
            (
                "in-house",
                "in-house",
                Tier::Base,
                "maintain our own in.house",
            ),
        ]);
        let m = evaluate(COMPLAINT_BODY, &rub).expect("strong pattern matches first");
        assert_eq!(m.pattern_id, "replacement-gap");
        assert_eq!(m.tier, Tier::Strong);
        // Quote is a verbatim substring of the fetched body.
        assert!(verify_quote(&m.quote, COMPLAINT_BODY));
        assert!(m.quote.starts_with("We tried"));
        assert!(m.quote.contains("switched back"));
    }

    #[test]
    fn job_posting_fixture_passes() {
        let rub = rubric(&[(
            "internal-tooling",
            "internal tooling gap",
            Tier::Base,
            "internal tool(s|ing)",
        )]);
        let body = "Acme Robotics | Rust engineer | Berlin\nYou will build the internal tooling our ops team runs on: ETL pipelines, admin dashboards, replacing the spreadsheet-driven manual process.";
        let m = evaluate(body, &rub).expect("matches");
        assert_eq!(m.pattern_id, "internal-tooling");
        assert_eq!(m.tier, Tier::Base);
        assert!(verify_quote(&m.quote, body));
        assert!(m.quote.contains("internal tooling"));
    }

    #[test]
    fn tracker_fixture_passes() {
        let rub = rubric(&[("how-do-i", "unanswered how-do-I", Tier::Base, "how do i")]);
        let body = "how do I ingest nested JSON?\n\nAsked three times on the forum with no answer.";
        let m = evaluate(body, &rub).expect("matches");
        assert!(verify_quote(&m.quote, body));
        assert_eq!(m.quote, "how do I ingest nested JSON?");
    }

    #[test]
    fn no_match_is_rejected() {
        let rub = rubric(&[("internal-tooling", "x", Tier::Base, "internal tool(s|ing)")]);
        assert!(evaluate("Senior backend engineer, payments platform, Paris.", &rub).is_none());
    }

    #[test]
    fn match_without_quotable_sentence_is_rejected() {
        // REQ-2 oracle: matches the pattern but the match sits inside a
        // URL token — structure, not quotable prose → dropped, never
        // guessed into shape.
        let rub = rubric(&[("internal-tooling", "x", Tier::Base, "internal-tools")]);
        let body = "docs: https://example.com/internal-tools and nothing else here";
        assert!(evaluate(body, &rub).is_none());
        // And a too-short sentence run (fewer than 3 words).
        assert!(evaluate("internal-tools spec", &rub).is_none());
    }

    #[test]
    fn fabricated_quote_fails_substring_check() {
        // REQ-2 oracle: a fabricated "quote" that is not a substring of
        // the fetched page fails the substring check.
        let body = "We maintain our own in-house dashboards.";
        assert!(!verify_quote("We maintain our very own dashboards.", body));
        assert!(!verify_quote("", body));
        assert!(verify_quote("our own in-house dashboards", body));
    }

    #[test]
    fn long_sentence_capped_at_word_boundary_still_verbatim() {
        let rub = rubric(&[("in-house", "x", Tier::Base, "in.house")]);
        let mut long = "We maintain our own in-house dashboards ".to_string();
        long.push_str(&"and the pain never stops ".repeat(60));
        long.push('.');
        let m = evaluate(&long, &rub).expect("matches");
        assert!(m.quote.chars().count() <= MAX_QUOTE_CHARS);
        assert!(verify_quote(&m.quote, &long));
    }

    #[test]
    fn first_pattern_in_config_order_wins() {
        let rub = rubric(&[
            ("aaa", "a", Tier::Base, "spreadsheet"),
            ("bbb", "b", Tier::Strong, "manual process"),
        ]);
        let body = "Everything is a spreadsheet and the manual process is killing us.";
        let m = evaluate(body, &rub).expect("matches");
        assert_eq!(m.pattern_id, "aaa");
    }
}
