---
evidence: 0.3
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/calcom/cal.diy/issues/25009
class: public-tracker
company: Cal.com
fetched: 2026-12-27
finding: pm-d048e9a688069621
title: Cal.com — manual workaround described
source_date: 2025-11-07
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# Cal.com — manual workaround described

| field | value |
|---|---|
| evidence | 0.3 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | Cal.com |
| source date | 2025-11-07 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> This behavior **works correctly** when bookings are created manually through the Cal.

Cal.com's public-tracker at issue #25009 “API v2 POST /bookings creates ACCEPTED bookings but fails to sync to calendar or send emails - Regression of #16512” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/calcom/cal.diy/issues/25009 (fetched 2026-12-27)
