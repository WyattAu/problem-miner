---
evidence: 0.2
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/getsentry/sentry/issues/30398
class: public-tracker
company: Sentry
fetched: 2026-12-28
finding: pm-24a59ea5642699b2
title: Sentry — manual workaround described
source_date: 2021-12-03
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
| source date | 2021-12-03 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> Right now, I need to set each project's email routing manually, one-by-one.

Sentry's public-tracker at issue #30398 “Ability to set org-wide email routing” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/getsentry/sentry/issues/30398 (fetched 2026-12-28)
