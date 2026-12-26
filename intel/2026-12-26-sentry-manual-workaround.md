---
evidence: 0.2
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/getsentry/sentry/issues/72379
class: public-tracker
company: Sentry
fetched: 2026-12-26
finding: pm-aaa84a3e00f204a7
title: Sentry — manual workaround described
source_date: 2024-06-09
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
| source date | 2024-06-09 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> This workaround is problematic because multiple users may use a single Cloudflare account, and they may want to integration with different Sentry orgs for different projects.

Sentry's public-tracker at issue #72379 “Integrations Platform OAuth flow external install can only initiate once” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/getsentry/sentry/issues/72379 (fetched 2026-12-26)
