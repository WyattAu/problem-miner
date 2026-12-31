//! Durable state as estate.data v1 envelopes (REQ-7), persisted through
//! the dogfooded `estate-data-kit` crate (the extracted reference
//! implementation) — never a hand-rolled envelope. Kinds:
//! `problemminer.crawl-state.v1` and `problemminer.findings-index.v1`.
//! Payload maps are `BTreeMap` (deterministic bytes); writes are atomic
//! (tmp + rename inside the kit, via atomic-write-kit).
//!
//! Loader policy (REQ-7 oracle): missing → silent `Ok(None)` (fresh
//! start); wrong `fmt`/`kind` → **hard error** (loud rejection, the run
//! aborts); newer `ver` → loud empty start (logged, never guessed);
//! corrupt → loud empty start. A run that crashes resumes from the last
//! cursor; unchanged content (same hash) never re-digests.

use crate::config::SourceClass;
use crate::config::Tier;
use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// Envelope kind: crawl state (robots cache, seen URLs, cursors).
pub const CRAWL_KIND: &str = "problemminer.crawl-state.v1";

/// Envelope kind: findings index (candidates, skips, digest links).
pub const COUNTERS_KIND: &str = "problemminer.scan-counters.v1";
const INDEX_KIND: &str = "problemminer.findings-index.v1";

/// One robots.txt rule (`allow = true` for an `Allow:` line).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RobotRule {
    /// `true` for `Allow:`, `false` for `Disallow:`.
    pub allow: bool,
    /// Path prefix the rule applies to.
    pub path: String,
}

/// Cached robots.txt for one host (REQ-5: TTL 24h).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RobotsEntry {
    /// RFC 3339 fetch time (TTL reference).
    pub fetched_at: String,
    /// Parsed rules.
    pub rules: Vec<RobotRule>,
}

/// Per-source pagination cursor: a run that crashes resumes from the
/// last completed page (REQ-7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cursor {
    /// Next page to fetch for this source.
    pub page: u64,
    /// RFC 3339 time the cursor moved.
    pub updated_at: String,
}

/// Crawl state — kind [`CRAWL_KIND`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrawlState {
    /// host → cached robots rules.
    pub robots: BTreeMap<String, RobotsEntry>,
    /// URL → content hash; unchanged content never re-digests (REQ-7).
    pub seen: BTreeMap<String, String>,
    /// source id → pagination cursor.
    pub cursors: BTreeMap<String, Cursor>,
    /// source id → last successful fetch date (YYYY-MM-DD); drives the
    /// cadence tiers.
    #[serde(default)]
    pub last_fetch: BTreeMap<String, String>,
}

/// Finding lifecycle (REQ-8/REQ-10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingStatus {
    /// Fetched and graded, not yet digested.
    Candidate,
    /// Digest written to `intel/` (this run or a previous one).
    Digested,
    /// Operator-accepted — eligible for `handoff` (REQ-10).
    Accepted,
}

/// One graded problem signal in the index.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    /// Stable id (REQ-9): hash of (source class, source URL,
    /// company-problem slug) — re-runs are idempotent.
    pub id: String,
    /// Source class (REQ-1).
    pub class: SourceClass,
    /// Source id (traceability to sources.toml).
    pub source_id: String,
    /// Company (digest `company` field).
    pub company: String,
    /// Kebab slugs (filename grammar, REQ-4).
    pub company_slug: String,
    /// Problem slug = rubric pattern id.
    pub problem_slug: String,
    /// Human problem label (digest heading).
    pub problem_label: String,
    /// Signal URL (digest pointer).
    pub url: String,
    /// Anchor: thread title, issue id, posting section (REQ-2).
    pub anchor: String,
    /// Verbatim quote (REQ-2) — substring of the fetched body.
    pub quote: String,
    /// Rubric pattern that matched.
    pub pattern_id: String,
    /// Evidence tier contributed by the match.
    pub tier: Tier,
    /// Fetch date `YYYY-MM-DD` (ordering within a run).
    pub fetched_on: String,
    /// Source item's own date `YYYY-MM-DD` when declared (HN/GitHub
    /// `created_at`); None when the format does not declare one.
    /// Feeds the evidence age decay (REQ-3, 2026-12-24).
    #[serde(default)]
    pub source_date: Option<String>,
    /// The item's own hard close date `YYYY-MM-DD` when the source
    /// declares one (tender `tenderPeriod.endDate`, 2026-12-26); None
    /// otherwise. Feeds the expired-skip (parser) and the tender
    /// time_to_money rule (≤30 days out → 1.0). Additive field with a
    /// serde default — old index payloads (ver 1) keep loading.
    #[serde(default)]
    pub deadline: Option<String>,
    /// Lifecycle stage.
    pub status: FindingStatus,
    /// Digest filename once written.
    pub digest_file: Option<String>,
    /// Corroborated across ≥2 classes (grade stepped one row, REQ-3).
    pub corroborated: bool,
    /// RFC 3339 first-seen time.
    pub first_seen: String,
    /// Contact candidates extracted from the public source page only
    /// (contact-miner's public-business-contact scope, REQ-10); gated
    /// at handoff time.
    pub contacts: Vec<String>,
}

/// One recorded policy skip (REQ-5: policy is per-source and recorded).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkipRecord {
    /// Source id the skip belongs to.
    pub source_id: String,
    /// URL or host the skip concerns.
    pub target: String,
    /// Named reason (deny-list, robots, 401/403, fail-closed robots).
    pub reason: String,
    /// RFC 3339 time of the skip.
    pub at: String,
}

/// Findings index — kind [`INDEX_KIND`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FindingsIndex {
    /// finding id → finding (BTreeMap for deterministic bytes).
    pub findings: BTreeMap<String, Finding>,
    /// Source id → recorded skips.
    pub skips: BTreeMap<String, Vec<SkipRecord>>,
}

fn save_envelope<T: Serialize>(path: &Path, kind: &str, payload: &T) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
    }
    estate_data_kit::save(path, kind, payload).map_err(|e| Error::State(e.to_string()))
}

fn load_envelope<T: for<'de> Deserialize<'de>>(path: &Path, kind: &str) -> Result<Option<T>> {
    match estate_data_kit::load::<T>(path, kind) {
        Ok(v) => Ok(v),
        Err(estate_data_kit::DataFmtError::NewerVersion { found, known }) => {
            // Loud empty start (REQ-7): surface, never guess.
            eprintln!(
                "problem-miner: state {} is schema v{found}, newer than supported v{known} — starting empty (loud)",
                path.display()
            );
            Ok(None)
        }
        Err(estate_data_kit::DataFmtError::Corrupt(why)) => {
            eprintln!(
                "problem-miner: corrupt state {} ({why}) — starting empty (loud)",
                path.display()
            );
            Ok(None)
        }
        Err(e) => Err(Error::State(e.to_string())),
    }
}

/// Save crawl state (atomic, envelope `problemminer.crawl-state.v1`).
///
/// # Errors
///
/// [`Error::State`] on envelope or write failure.
pub fn save_crawl(path: &Path, state: &CrawlState) -> Result<()> {
    save_envelope(path, CRAWL_KIND, state)
}

/// Load crawl state; `Ok(None)` when missing/newer/corrupt (loud in the
/// latter two cases), hard error on wrong fmt/kind.
///
/// # Errors
///
/// [`Error::State`] when the file is not a crawl-state envelope.
pub fn load_crawl(path: &Path) -> Result<Option<CrawlState>> {
    load_envelope(path, CRAWL_KIND)
}

/// Save findings index (atomic, envelope `problemminer.findings-index.v1`).
///
/// # Errors
///
/// [`Error::State`] on envelope or write failure.
pub fn save_index(path: &Path, index: &FindingsIndex) -> Result<()> {
    save_envelope(path, INDEX_KIND, index)
}

/// Load findings index; policy as [`load_crawl`].
///
/// # Errors
///
/// [`Error::State`] when the file is not an index envelope.
pub fn load_index(path: &Path) -> Result<Option<FindingsIndex>> {
    load_envelope(path, INDEX_KIND)
}

/// Save the run's per-source aperture counters (atomic, envelope
/// `problemminer.scan-counters.v1`).
///
/// # Errors
///
/// [`Error::State`] on envelope or write failure.
pub fn save_counters(path: &Path, counters: &crate::run::ScanCounters) -> Result<()> {
    save_envelope(path, COUNTERS_KIND, counters)
}

/// Load scan counters; policy as [`load_crawl`].
///
/// # Errors
///
/// [`Error::State`] when the file is not a counters envelope.
pub fn load_counters(path: &Path) -> Result<Option<crate::run::ScanCounters>> {
    load_envelope(path, COUNTERS_KIND)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    fn tmp(name: &str) -> std::path::PathBuf {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "pm-state-{}-{}",
            std::process::id(),
            N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join(name)
    }

    #[test]
    fn round_trip_preserves_state() {
        let path = tmp("crawl.json");
        let mut state = CrawlState::default();
        state.seen.insert("https://x".into(), "abc".into());
        state.cursors.insert(
            "s1".into(),
            Cursor {
                page: 2,
                updated_at: "2026-12-24T00:00:00Z".into(),
            },
        );
        state.robots.insert(
            "x.example".into(),
            RobotsEntry {
                fetched_at: "2026-12-24T00:00:00Z".into(),
                rules: vec![RobotRule {
                    allow: false,
                    path: "/p".into(),
                }],
            },
        );
        save_crawl(&path, &state).unwrap();
        let loaded = load_crawl(&path).unwrap().unwrap();
        assert_eq!(loaded, state);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn same_stamp_produces_identical_bytes() {
        let path = tmp("crawl-stamp.json");
        let state = CrawlState::default();
        estate_data_kit::save_with_stamp(&path, CRAWL_KIND, &state, "2026-12-24T00:00:00Z")
            .unwrap();
        let a = std::fs::read(&path).unwrap();
        estate_data_kit::save_with_stamp(&path, CRAWL_KIND, &state, "2026-12-24T00:00:00Z")
            .unwrap();
        let b = std::fs::read(&path).unwrap();
        assert_eq!(a, b, "equal state must serialize to equal bytes");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn wrong_kind_rejected_loudly() {
        // REQ-7 oracle: wrong kind rejected loudly.
        let path = tmp("index.json");
        save_index(&path, &FindingsIndex::default()).unwrap();
        let err = load_crawl(&path).unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("kind mismatch"), "{msg}");
        assert!(msg.contains("problemminer.findings-index.v1"), "{msg}");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn wrong_fmt_rejected_loudly() {
        let path = tmp("notestate.json");
        std::fs::write(&path, r#"{"fmt":"something-else","ver":1,"kind":"problemminer.crawl-state.v1","updated_at":"","data":{}}"#).unwrap();
        let err = format!("{}", load_crawl(&path).unwrap_err());
        assert!(err.contains("not estate data"), "{err}");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn newer_ver_starts_empty_but_loud() {
        // REQ-7 oracle: newer `ver` starts empty — loudly.
        let path = tmp("future.json");
        std::fs::write(
            &path,
            r#"{"fmt":"estate.data","ver":2,"kind":"problemminer.crawl-state.v1","updated_at":"","data":{}}"#,
        )
        .unwrap();
        let loaded = load_crawl(&path).unwrap(); // Ok(None), loud on stderr
        assert!(loaded.is_none());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn corrupt_starts_empty_but_loud() {
        let path = tmp("corrupt.json");
        std::fs::write(&path, "{not json").unwrap();
        assert!(load_crawl(&path).unwrap().is_none());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn missing_is_silent_none() {
        let path = tmp("absent.json");
        let _ = std::fs::remove_file(&path);
        assert!(load_crawl(&path).unwrap().is_none());
        assert!(load_index(&path).unwrap().is_none());
    }

    #[test]
    fn index_round_trip() {
        let path = tmp("index-rt.json");
        let mut index = FindingsIndex::default();
        let f = Finding {
            id: "pm-deadbeef".into(),
            class: SourceClass::ComplaintThread,
            source_id: "s1".into(),
            company: "Acme".into(),
            company_slug: "acme".into(),
            problem_slug: "replacement-gap".into(),
            problem_label: "replacement gap".into(),
            url: "https://news.ycombinator.com/item?id=1".into(),
            anchor: "hn 1".into(),
            quote: "we built it in-house".into(),
            pattern_id: "replacement-gap".into(),
            tier: Tier::Strong,
            fetched_on: "2026-12-24".into(),
            source_date: Some("2026-12-01".into()),
            deadline: None,
            status: FindingStatus::Candidate,
            digest_file: None,
            corroborated: false,
            first_seen: "2026-12-24T00:00:00Z".into(),
            contacts: vec![],
        };
        index.findings.insert(f.id.clone(), f);
        save_index(&path, &index).unwrap();
        let loaded = load_index(&path).unwrap().unwrap();
        assert_eq!(loaded, index);
        let _ = std::fs::remove_file(&path);
    }
}
