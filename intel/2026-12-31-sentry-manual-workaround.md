---
evidence: 0.4
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/getsentry/sentry/issues/112664
class: public-tracker
company: Sentry
fetched: 2026-12-31
finding: pm-af1b66aac792b643
title: Sentry — manual workaround described
source_date: 2026-04-10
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
| source date | 2026-04-10 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> Manually construct a Discover query using `user.

Sentry's public-tracker at issue #112664 “Clickable user profile view from issue/event detail page” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/getsentry/sentry/issues/112664 (fetched 2026-12-31)
