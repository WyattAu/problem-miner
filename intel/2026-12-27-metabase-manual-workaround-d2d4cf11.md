---
evidence: 0.4
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/metabase/metabase/issues/89545
class: public-tracker
company: Metabase
fetched: 2026-12-27
finding: pm-d2d4cf11817dc81b
title: Metabase — manual workaround described
source_date: 2026-12-08
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# Metabase — manual workaround described

| field | value |
|---|---|
| evidence | 0.4 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | Metabase |
| source date | 2026-12-08 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> Blocking accurate dashboard view-count reporting for anyone using API-based metadata/lineage crawlers or automation (no workaround, since `GET /api/dashboard/:id` is the only endpoint that exposes dashcards).

Metabase's public-tracker at issue #89545 “GET /api/dashboard/:id unconditionally increments report_dashboard.view_count on metadata-only API calls” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/metabase/metabase/issues/89545 (fetched 2026-12-27)
