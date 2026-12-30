---
evidence: 0.3
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/metabase/metabase/issues/62076
class: public-tracker
company: Metabase
fetched: 2026-12-30
finding: pm-24ddd1c7ce8e53ff
title: Metabase — manual workaround described
source_date: 2025-08-12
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
| source date | 2025-08-12 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> An easy workaround should be to configure the Metabase report timezone to `Europe/Paris`, but our Metabase instance is connected to several databases, and we would like to override the report timezone for a few of them.

Metabase's public-tracker at issue #62076 “Postgres additional JDBC options TimeZone is not taken into account, it is overrided by the Report Timezone configuration” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/metabase/metabase/issues/62076 (fetched 2026-12-30)
