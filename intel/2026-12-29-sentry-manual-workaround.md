---
evidence: 0.3
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/getsentry/sentry/issues/94731
class: public-tracker
company: Sentry
fetched: 2026-12-29
finding: pm-810c620f00cd77c3
title: Sentry — manual workaround described
source_date: 2025-07-01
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
| source date | 2025-07-01 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> I am interested in scoping it to only accept events for some projects, but have to manually do that through the terminal.

Sentry's public-tracker at issue #94731 “Internal integrations - Add input for scoping webhooks per project” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/getsentry/sentry/issues/94731 (fetched 2026-12-29)
