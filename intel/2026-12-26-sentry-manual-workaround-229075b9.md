---
evidence: 0.4
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/getsentry/sentry/issues/106873
class: public-tracker
company: Sentry
fetched: 2026-12-26
finding: pm-229075b90c673044
title: Sentry — manual workaround described
source_date: 2026-01-23
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# Sentry — manual workaround described

| field | value |
|---|---|
| evidence | 0.4 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | Sentry |
| source date | 2026-01-23 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> Current Workaround Gaps

Sentry's public-tracker at issue #106873 “Metric alerts - Support equations/formulas in Metric Alerts to calculate derived metrics like failure rate” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/getsentry/sentry/issues/106873 (fetched 2026-12-26)
