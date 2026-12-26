---
evidence: 0.8
time_to_money: 1.0
risk: 0.2
pointer: https://www.contractsfinder.service.gov.uk/Notice/438a378b-71b0-4dc7-869f-8306aa085229
class: tender
company: UNITE PROCUREMENT UK LIMITED
fetched: 2026-12-26
finding: pm-1cc3a5438f555e77
title: UNITE PROCUREMENT UK LIMITED — tender: building/grounds maintenance
source_date: 2026-12-09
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
| source date | 2026-12-09 |
| deadline | 2027-01-11 |
| buyer | the procuring authority itself (tender buyer = the authority) |

## Signal
> Interested suppliers should register their interest by contacting Unite Procurement UK Limited and provide details of their product range, modification capabilities, and maintenance services.

UNITE PROCUREMENT UK LIMITED's tender at tender 0078 (ocd ocds-b5fd17-9220c687-e7b0-4907-8f60-0fd75001fd47) matches the `tender-building-maintenance` problem pattern (tender: building/grounds maintenance).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
This is a published UK public-procurement tender (Contracts Finder) — money already allocated by the authority itself, evidence row 0.8. time_to_money follows the published close date: within 30 days → 1.0, further out → 0.5; expired tenders are never digested.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://www.contractsfinder.service.gov.uk/Notice/438a378b-71b0-4dc7-869f-8306aa085229 (fetched 2026-12-26)
