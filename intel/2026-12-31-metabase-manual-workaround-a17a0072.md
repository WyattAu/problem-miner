---
evidence: 0.4
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/metabase/metabase/issues/82569
class: public-tracker
company: Metabase
fetched: 2026-12-31
finding: pm-a17a007285ffe250
title: Metabase — manual workaround described
source_date: 2026-09-16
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
| source date | 2026-09-16 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> Running an equivalent query manually with the primary key subquery explicitly materialized using `WITH .

Metabase's public-tracker at issue #82569 “PostgreSQL metadata sync can use an extremely slow execution plan for primary key detection” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/metabase/metabase/issues/82569 (fetched 2026-12-31)
