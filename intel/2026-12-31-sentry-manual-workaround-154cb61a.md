---
evidence: 0.3
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/getsentry/sentry/issues/85063
class: public-tracker
company: Sentry
fetched: 2026-12-31
finding: pm-154cb61aceb1322f
title: Sentry — manual workaround described
source_date: 2025-02-12
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# Sentry — manual workaround described

| field | value |
|---|---|
| evidence | 0.3 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | Sentry |
| source date | 2025-02-12 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> My workaround has been to create a new team called `#sentry-analytics`, which is has no members and acts as the default assignee for all issues.

Sentry's public-tracker at issue #85063 “Issue Stats Without Assignee” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/getsentry/sentry/issues/85063 (fetched 2026-12-31)
