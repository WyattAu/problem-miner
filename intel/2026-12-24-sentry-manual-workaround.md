---
evidence: 0.3
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/getsentry/sentry/issues/101582
class: public-tracker
company: Sentry
fetched: 2026-12-24
finding: pm-fadb2f0084859bf8
title: Sentry — manual workaround described
source_date: 2025-10-16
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
| source date | 2025-10-16 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> The workaround at the moment, in extreme cases, is to delete the entire project in Sentry.

Sentry's public-tracker at issue #101582 “Add option to delete logs” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/getsentry/sentry/issues/101582 (fetched 2026-12-24)
