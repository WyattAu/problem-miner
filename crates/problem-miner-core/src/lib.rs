//! problem-miner-core: turn public signals of company pain (job
//! postings, HN/Reddit complaint threads, public issue trackers) into
//! need-radar-compatible digests (SPEC REQ-1..REQ-10, design doc
//! `idea-company-problem-miner` R4).
//!
//! Module map:
//! - [`config`] — sources.toml / deny.toml / rubric/<class>.toml / estate-fit.toml
//! - [`compliance`] — deny-by-default, public-only, robots, rate limits (REQ-5)
//! - [`scrape`] — Fetcher seam (fetch-kit prod, MockFetcher tests) + parsers (REQ-6)
//! - [`rubric`] — deterministic quote-or-reject (REQ-2)
//! - [`grade`] — DESIGN §4 evidence ladder incl. corroboration (REQ-3)
//! - [`digest`] — REQ-4 emission + template lint
//! - [`state`] — estate.data v1 crawl state + findings index (REQ-7)
//! - [`run`] — the pipeline: cap, dry-run, resume (REQ-8/9)
//! - [`handoff`] — outreachkit drafts, never sends (REQ-10)

pub mod compliance;
pub mod config;
pub mod digest;
pub mod error;
pub mod grade;
pub mod handoff;
pub mod ids;
pub mod rubric;
pub mod run;
pub mod scrape;
pub mod state;

pub use error::{Error, Result};
