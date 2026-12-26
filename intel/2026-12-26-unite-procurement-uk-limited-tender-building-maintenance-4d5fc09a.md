---
evidence: 0.8
time_to_money: 1.0
risk: 0.2
pointer: https://www.contractsfinder.service.gov.uk/Notice/db64edb7-2274-48cf-b0cd-ae67da4ff84f
class: tender
company: UNITE PROCUREMENT UK LIMITED
fetched: 2026-12-26
finding: pm-4d5fc09a40c584aa
title: UNITE PROCUREMENT UK LIMITED — tender: building/grounds maintenance
source_date: 2026-12-14
buyer: the procuring authority itself (tender buyer = the authority)
---

# UNITE PROCUREMENT UK LIMITED — tender: building/grounds maintenance

| field | value |
|---|---|
| evidence | 0.8 (tender; age×buyer calibrated) |
| time_to_money | 1.0 |
| risk | 0.2 (public OGL-licensed procurement data (Contracts Finder OCDS API)) |
| class | tender |
| company | UNITE PROCUREMENT UK LIMITED |
| source date | 2026-12-14 |
| deadline | 2027-01-04 |
| buyer | the procuring authority itself (tender buyer = the authority) |

## Signal
> Interested suppliers should register their interest by contacting Unite Procurement UK Limited and provide details of their product range, modification capabilities, and maintenance services.

UNITE PROCUREMENT UK LIMITED's tender at tender 0079 (ocd ocds-b5fd17-5d6afb42-0b0b-4bf0-944c-17829bc54af9) matches the `tender-building-maintenance` problem pattern (tender: building/grounds maintenance).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
This is a published UK public-procurement tender (Contracts Finder) — money already allocated by the authority itself, evidence row 0.8. time_to_money follows the published close date: within 30 days → 1.0, further out → 0.5; expired tenders are never digested.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://www.contractsfinder.service.gov.uk/Notice/db64edb7-2274-48cf-b0cd-ae67da4ff84f (fetched 2026-12-26)
