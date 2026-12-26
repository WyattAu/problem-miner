---
evidence: 0.2
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/metabase/metabase/issues/32483
class: public-tracker
company: Metabase
fetched: 2026-12-26
finding: pm-a2be9dd8e533b1e2
title: Metabase — manual workaround described
source_date: 2023-07-18
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# Metabase — manual workaround described

| field | value |
|---|---|
| evidence | 0.2 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | Metabase |
| source date | 2023-07-18 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> - WORKAROUND: Creating a saved question from the `Order + People Question Model` and adding it to the dashboard and connecting it to the filter works just fine.

Metabase's public-tracker at issue #32483 “Dashboard filters do not work with custom columns on saved questions used in models” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/metabase/metabase/issues/32483 (fetched 2026-12-26)
