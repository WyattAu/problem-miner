---
evidence: 0.2
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/getsentry/sentry/issues/55745
class: public-tracker
company: Sentry
fetched: 2026-12-25
finding: pm-b9760de0376e81b5
title: Sentry — manual workaround described
source_date: 2023-09-06
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# Sentry — manual workaround described

| field | value |
|---|---|
| evidence | 0.2 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | Sentry |
| source date | 2023-09-06 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> This creates a lot of extra work for our on-call engineers because they've to manually resolve each Issue Alert triggered by Sentry even though the issue's volume has gone down below the threshold it got triggered for.

Sentry's public-tracker at issue #55745 “Add PagerDuty auto resolution for Issue Alerts” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/getsentry/sentry/issues/55745 (fetched 2026-12-25)
