# problem-miner

Scheduled miner turning **public signals of company pain** — job
postings about internal tooling, HN/Reddit complaint threads, public
issue trackers of target companies — into **need-radar-compatible
digests**. One signal per file into `intel/`, where need-radar's
`intel_globs` picks it up. v1 is deterministic only: no LLM extraction,
quote-or-reject on every digest (a digest without a verbatim quote is
dropped, never guessed).

```
problem-miner run                 # mine + emit top-40 digests (default cap 40)
problem-miner run --dry-run       # planned top-N from the index, no fetch/write
problem-miner run --cap 10
problem-miner handoff --finding pm-<id>   # outreachkit-ready draft; sends nothing
problem-miner lint                # template check over intel/ digests
```

## Design

- **Ingest contract first** (need-radar `ingest.rs:53-73`): one signal
  per file, filename stem is the signal title, `---` front-matter
  carries `evidence` / `time_to_money` / `risk` / `pointer` (the R2
  scorer reads them), body under 3000 chars (ingest truncates
  silently).
- **Quote-or-reject (REQ-2)**: every digest quotes source text
  verbatim, mechanically verified as a substring of the fetched body —
  policylens' grounding invariant applied to demand claims.
- **Grading per need-radar DESIGN §4** (REQ-3): pays-today 0.9 > tender
  0.8 > job posting 0.7 > complaint naming a replacement gap 0.6 >
  pain stated 0.5; corroboration (same company × problem across ≥2
  classes) steps one row, capped 0.9; guesses never step.
- **Compliance posture (REQ-5)**: deny-by-default (`config/sources.toml`
  is the only reachable set; `config/deny.toml` overrides), public-data
  only (401/403 = skip and record), robots.txt cached per host (24h
  TTL, fail closed), 2s hard rate-limit floor per host, UA
  `problem-miner (+https://forgejo.wyattau.com/WyattAu/problem-miner)`.
- **Fetch behind a trait (REQ-6)**: opphub's `Fetcher` pattern —
  fetch-kit in prod, `MockFetcher` fixtures in tests, zero live HTTP in
  `cargo test`.
- **estate.data v1 state (REQ-7)**: crawl state and findings index via
  the dogfooded `estate-data-kit` (atomic writes, kind validation,
  forward-version rejection, deterministic BTreeMap bytes). A crashed
  run resumes from its cursor; unchanged content never re-digests.
- **Advisory boundary**: the miner edits only this repo. need-radar
  picks digests up through a one-line glob addition (REQ-9, operator
  step); outreachkit receives operator-approved drafts only — nothing
  is ever sent from here (REQ-10).

## Config

| File | Role |
|---|---|
| `config/sources.toml` | fetch targets + per-host rate limits (≥2s) |
| `config/deny.toml` | hard deny-list, overrides everything |
| `config/rubric/<class>.toml` | deterministic patterns per class (`base`/`strong` tiers) |
| `config/estate-fit.toml` | pattern → estate capability (time_to_money 1.0) |

Reddit is deferred in v1: its public JSON 403s unauthenticated fetches;
the class is supported in code and the source can be added when
fetchability changes (see the comment in `sources.toml`).

## Gates

```console
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
