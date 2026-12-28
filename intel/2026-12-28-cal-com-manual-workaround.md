---
evidence: 0.4
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/calcom/cal.diy/issues/29410
class: public-tracker
company: Cal.com
fetched: 2026-12-28
finding: pm-8b49fb040d344e83
title: Cal.com — manual workaround described
source_date: 2026-05-19
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# Cal.com — manual workaround described

| field | value |
|---|---|
| evidence | 0.4 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | Cal.com |
| source date | 2026-05-19 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> Today the only workaround is to move all-day events to a separate sub-calendar and uncheck that sub-calendar in `Settings → Calendars → Check for conflicts`.

Cal.com's public-tracker at issue #29410 “Feature: option to ignore all-day events from availability checks (global default + per event-type override)” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/calcom/cal.diy/issues/29410 (fetched 2026-12-28)
