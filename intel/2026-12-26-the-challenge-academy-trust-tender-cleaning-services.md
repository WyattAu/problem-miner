---
evidence: 0.8
time_to_money: 1.0
risk: 0.2
pointer: https://www.contractsfinder.service.gov.uk/Notice/40600295-f065-456b-bbec-9414a8dbc0a7
class: tender
company: The Challenge Academy Trust
fetched: 2026-12-26
finding: pm-3400740138f6caf2
title: The Challenge Academy Trust — tender: cleaning services
source_date: 2026-12-07
buyer: the procuring authority itself (tender buyer = the authority)
---

# The Challenge Academy Trust — tender: cleaning services

| field | value |
|---|---|
| evidence | 0.8 (tender; age×buyer calibrated) |
| time_to_money | 1.0 |
| risk | 0.2 (public OGL-licensed procurement data (Contracts Finder OCDS API)) |
| class | tender |
| company | The Challenge Academy Trust |
| source date | 2026-12-07 |
| deadline | 2027-01-15 |
| buyer | the procuring authority itself (tender buyer = the authority) |

## Signal
> The Challenge Academy Trust requires one supplier to fulfil their Building Cleaning Services requirement across thirteen sites.

The Challenge Academy Trust's tender at tender 50548f76-fedd-4805-be04-cc17e961859d (ocd ocds-b5fd17-8465ff32-8d1e-46a3-80fd-f868e56548b0) matches the `tender-cleaning-services` problem pattern (tender: cleaning services).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
This is a published UK public-procurement tender (Contracts Finder) — money already allocated by the authority itself, evidence row 0.8. time_to_money follows the published close date: within 30 days → 1.0, further out → 0.5; expired tenders are never digested.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://www.contractsfinder.service.gov.uk/Notice/40600295-f065-456b-bbec-9414a8dbc0a7 (fetched 2026-12-26)
