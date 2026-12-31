---
evidence: 0.2
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/getsentry/sentry/issues/79339
class: public-tracker
company: Sentry
fetched: 2026-12-31
finding: pm-3efc0dcf6ebad446
title: Sentry — manual workaround described
source_date: 2024-10-18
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
| source date | 2024-10-18 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> The current workaround is to search for multiple values of `release` instead.

Sentry's public-tracker at issue #79339 “Unable to search by multiple release versions” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/getsentry/sentry/issues/79339 (fetched 2026-12-31)
