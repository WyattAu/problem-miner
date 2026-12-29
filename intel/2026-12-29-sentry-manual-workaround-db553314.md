---
evidence: 0.3
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/getsentry/sentry/issues/102085
class: public-tracker
company: Sentry
fetched: 2026-12-29
finding: pm-db5533148e91cf07
title: Sentry — manual workaround described
source_date: 2025-10-24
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
| source date | 2025-10-24 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> Without the ability to write an alert this seems impossible and depends on manually searching issues periodically.

Sentry's public-tracker at issue #102085 “Allow creation of Issue alerts that can filter on archived state” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/getsentry/sentry/issues/102085 (fetched 2026-12-29)
