# SPEC — problem-miner

Status: **implemented** (2026-12-24) · Owner: operator · Build
contract: `need-radar/notes/monetization-pipeline/problem-miner.md`
(design doc R4, `idea-company-problem-miner`). This file is the in-repo
normative trace; the external doc remains authoritative for intent.

## Requirements → implementation map

| REQ | Behavior | Where | Oracle (tests) |
|---|---|---|---|
| REQ-1 | Exactly three source classes; unknown class rejected at load with a named reason; config-driven seed list | `config/sources.toml`, `crates/problem-miner-core/src/config.rs` (`SourceClass`, `Config::load`) | `config::tests::three_classes_parse_and_load`, `unknown_class_fails_with_named_reason` |
| REQ-2 | Quote-or-reject: verbatim quote + anchor; no quotable sentence → dropped; fabricated quote fails substring check | `crates/problem-miner-core/src/rubric.rs` + `config/rubric/<class>.toml` | `rubric::tests::*` (per-class fixture, no-quote rejected, fabricated fails) |
| REQ-3 | DESIGN §4 ladder incl. 0.6 replacement-gap row; corroboration steps one row capped 0.9; guesses never step; time_to_money 0.5/1.0; risk per class | `crates/problem-miner-core/src/grade.rs` | `grade::tests::*` (table-driven, cap, guess) |
| REQ-4 | One digest per signal, `YYYY-MM-DD-<company-slug>-<problem-slug>.md`, header fields verbatim, ≤3000-char body, one problem per file | `crates/problem-miner-core/src/digest.rs` | `digest::tests::*` (template, round-trip through the ingest splitter, lint) |
| REQ-5 | Deny-by-default, public-only (401/403 = skip+record), robots.txt 24h cache fail-closed, ≥2s per-host spacing, named UA | `crates/problem-miner-core/src/compliance.rs`, `config/deny.toml`, `scrape.rs` (`USER_AGENT`) | `compliance::tests::*` (deny, robots, 403 record, spacing) |
| REQ-6 | Fetch behind `Fetcher` trait; fetch-kit prod impl; `MockFetcher` in tests; Opportunity-shaped parse; no live HTTP in tests | `crates/problem-miner-core/src/scrape.rs` | `scrape::tests::*` (fixtures parse; MockFetcher offline) |
| REQ-7 | estate.data v1 crawl state + findings index via `estate-data-kit`; wrong kind hard-error; newer ver loud-empty; crash-resume, no duplicate digests | `crates/problem-miner-core/src/state.rs`, `run.rs` | `envelope::tests` → `state::tests::*`; resume: `run::tests::offline_pipeline_over_mock_fetcher_writes_and_resumes` |
| REQ-8 | `run --cap N` (default 40, operator decision 2026-12-24), deterministic top-N ordering, dry-run without fetching, no-op success, twice-daily timer units shipped | `crates/problem-miner-core/src/run.rs`, `crates/problem-miner/src/main.rs`, `deploy/problem-miner.timer` | `run::tests::cap_enforced_with_deterministic_order`, `empty_run_is_a_no_op_success`, `pagination_appends_page_param` |
| REQ-9 | Stable finding id = hash(class, url, company-problem slug); handoff is a one-line `intel_globs` addition (operator step); re-runs idempotent | `crates/problem-miner-core/src/ids.rs`, `run.rs` | `ids::tests::short_id_is_stable_and_prefixed`; idempotence in the offline resume test |
| REQ-10 | Outreachkit drafts only; contacts from public business-contact scope; outreachkit gates (junk/role/shape) with named reasons; no send path | `crates/problem-miner-core/src/handoff.rs` | `handoff::tests::*` (gate reasons, gated-only draft, no send) |

## Notes

- Digest files carry the machine front-matter need-radar's scorer reads
  (`evidence` / `time_to_money` / `risk` / `pointer`) **and** the REQ-4
  visible template exactly — mirroring need-radar's own intel digest
  writer (`need-radar-core/src/intel.rs`).
- Reddit (`complaint-thread`) is deferred in v1: public JSON 403s
  unauthenticated fetches; sources are config, no code change needed
  when that changes.
- The fleet timer lives in `deploy/`; installing it into the dotfiles
  host_vars is an operator step (this repo never edits other repos).

## Non-goals (unchanged from the build contract)

No authenticated scraping, no personal-data enrichment beyond public
business contacts, no automated sending, no LLM extraction in v1, no
scoring changes in need-radar.
