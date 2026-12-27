---
evidence: 0.2
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/getsentry/sentry/issues/47323
class: public-tracker
company: Sentry
fetched: 2026-12-27
finding: pm-8b8b9fa3de8d1e9d
title: Sentry — feature request cluster
source_date: 2023-04-13
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# Sentry — feature request cluster

| field | value |
|---|---|
| evidence | 0.2 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | Sentry |
| source date | 2023-04-13 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> It would be great if the warning above would explain that the user might need to upload dSYMs with a link to the relevant platform docs.

Sentry's public-tracker at issue #47323 “Required debug information missing message should be actionable” matches the `feature-request` problem pattern (feature request cluster).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/getsentry/sentry/issues/47323 (fetched 2026-12-27)
