# AGENTS.md — problem-miner

Scheduled miner: public signals of company pain → need-radar-compatible
digests in `intel/` (one signal per file). Normative behavior: SPEC.md;
build contract: `need-radar/notes/monetization-pipeline/problem-miner.md`.

## Commands

- `cargo fmt --all`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `cargo run -q -p problem-miner -- run --dry-run` (planned top-N, no fetch)
- `cargo run -q -p problem-miner -- run --cap 40` (live fetch; manual/timer)
- `cargo run -q -p problem-miner -- lint` (template check over intel/)

## Hard rules

1. **Advisory only.** This repo writes only into itself
   (`intel/`, `state/`, `handoff/`). It never edits need-radar,
   outreachkit, or any other repo (need-radar AGENTS.md hard rule 1;
   SPEC REQ-9/REQ-10).
2. **Quote-or-reject.** Every digest carries a verbatim quote that is a
   mechanical substring of the fetched body (REQ-2). A finding without
   a resolvable quote is dropped, never guessed into shape. No LLM
   extraction in v1 (ADR-D1).
3. **No network in tests.** Fetching sits behind the `Fetcher` trait;
   unit tests wire `MockFetcher` fixtures (REQ-6). Live fetch is a bin
   command run manually or by the fleet timer, never `cargo test`.
4. **Compliance is a gate, not a preference (REQ-5).** Deny-by-default
   (`sources.toml` is the only reachable set; `deny.toml` overrides),
   public-data only — a 401/403 is "skip and record", robots.txt
   fail-closed, ≥2s spacing per host. Never weaken these.
5. **estate.data v1 state.** `state/` files are envelopes through
   `estate-data-kit` (`problemminer.crawl-state.v1`,
   `problemminer.findings-index.v1`), atomic, BTreeMap-deterministic.
   Digests in `intel/` are artifacts (plain markdown), not state.
6. **Idempotent ids.** Finding id = hash of (source class, source URL,
   company-problem slug) (REQ-9). Re-runs must not duplicate digests or
   change ids.
7. **Sending is operator-gated, always.** `handoff` emits a draft file;
   there is no send path in this crate (REQ-10).

## Config notes

- Sources: `config/sources.toml` (deny-by-default). Rate limits per
  host may raise the 2s floor, never lower it.
- Rubric patterns: `config/rubric/<class>.toml`; `tier = "strong"`
  marks a named replacement gap (the 0.6 row). First match in config
  order wins.
- The `job-posting` whoishiring source pins a monthly thread id — bump
  it monthly or retire the source; no discovery crawl in v1.
