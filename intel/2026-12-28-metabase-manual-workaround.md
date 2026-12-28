---
evidence: 0.2
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/metabase/metabase/issues/50776
class: public-tracker
company: Metabase
fetched: 2026-12-28
finding: pm-76376a881b046259
title: Metabase — manual workaround described
source_date: 2024-12-03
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
| source date | 2024-12-03 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> Can this be achieved through the data model settings or some other workaround?

Metabase's public-tracker at issue #50776 “Can't exclude specific rows (e.g., deleted items) from filter dropdowns” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/metabase/metabase/issues/50776 (fetched 2026-12-28)
