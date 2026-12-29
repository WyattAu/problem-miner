---
evidence: 0.3
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/getsentry/sentry/issues/94055
class: public-tracker
company: Sentry
fetched: 2026-12-29
finding: pm-9c006174a7842149
title: Sentry — feature request cluster
source_date: 2025-06-23
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# Sentry — feature request cluster

| field | value |
|---|---|
| evidence | 0.3 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | Sentry |
| source date | 2025-06-23 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> It would be great if there was a separate API for attaching information to a user ID.

Sentry's public-tracker at issue #94055 “Allow setting properties of user outside of events” matches the `feature-request` problem pattern (feature request cluster).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/getsentry/sentry/issues/94055 (fetched 2026-12-29)
