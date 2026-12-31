---
evidence: 0.4
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/metabase/metabase/issues/83341
class: public-tracker
company: Metabase
fetched: 2026-12-31
finding: pm-c6495ff8e9a4a84f
title: Metabase — manual workaround described
source_date: 2026-09-30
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
| source date | 2026-09-30 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> - Affected queries can't run at all for non-admin users; the only workaround is shrinking the SQL.

Metabase's public-tracker at issue #83341 “Impersonated native queries fail with "Python execution timed out after 30000ms" for large SQL (GraalPy interpreter-only is 40x+ slower than CPython)” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/metabase/metabase/issues/83341 (fetched 2026-12-31)
