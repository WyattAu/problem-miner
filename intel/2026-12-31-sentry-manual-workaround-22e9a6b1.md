---
evidence: 0.2
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/getsentry/sentry/issues/34464
class: public-tracker
company: Sentry
fetched: 2026-12-31
finding: pm-22e9a6b10f9f34c0
title: Sentry — manual workaround described
source_date: 2022-05-11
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
| source date | 2022-05-11 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> Currently I can only find out the currently remaining issues by manually filtering the assignee by all the members of a team + the team itself.

Sentry's public-tracker at issue #34464 “Filter assigned to team or its members directly” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/getsentry/sentry/issues/34464 (fetched 2026-12-31)
