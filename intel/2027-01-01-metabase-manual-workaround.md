---
evidence: 0.3
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/metabase/metabase/issues/58912
class: public-tracker
company: Metabase
fetched: 2027-01-01
finding: pm-979a3d92ea1ff18d
title: Metabase — manual workaround described
source_date: 2025-06-04
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# Metabase — manual workaround described

| field | value |
|---|---|
| evidence | 0.3 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | Metabase |
| source date | 2025-06-04 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> - SQL queries still work manually

Metabase's public-tracker at issue #58912 “ClassCastException when syncing fields from Apache Doris (MySQL-compatible)” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/metabase/metabase/issues/58912 (fetched 2027-01-01)
