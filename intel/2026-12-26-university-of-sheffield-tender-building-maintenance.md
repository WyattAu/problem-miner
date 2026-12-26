---
evidence: 0.8
time_to_money: 1.0
risk: 0.2
pointer: https://www.contractsfinder.service.gov.uk/Notice/684f64ce-652f-428f-9b70-2390d7641481
class: tender
company: UNIVERSITY OF SHEFFIELD
fetched: 2026-12-26
finding: pm-ac078d18295e1168
title: UNIVERSITY OF SHEFFIELD — tender: building/grounds maintenance
source_date: 2026-11-16
buyer: the procuring authority itself (tender buyer = the authority)
---

# UNIVERSITY OF SHEFFIELD — tender: building/grounds maintenance

| field | value |
|---|---|
| evidence | 0.8 (tender; age×buyer calibrated) |
| time_to_money | 1.0 |
| risk | 0.2 (public OGL-licensed procurement data (Contracts Finder OCDS API)) |
| class | tender |
| company | UNIVERSITY OF SHEFFIELD |
| source date | 2026-11-16 |
| deadline | 2027-01-15 |
| buyer | the procuring authority itself (tender buyer = the authority) |

## Signal
> The Contractor will undertake all Planned Maintenance Activities and all reactive activities as required.

UNIVERSITY OF SHEFFIELD's tender at tender 5157/EFM/RH (ocd ocds-b5fd17-08c33953-687d-4aa7-b47c-654c5a40629d) matches the `tender-building-maintenance` problem pattern (tender: building/grounds maintenance).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
This is a published UK public-procurement tender (Contracts Finder) — money already allocated by the authority itself, evidence row 0.8. time_to_money follows the published close date: within 30 days → 1.0, further out → 0.5; expired tenders are never digested.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://www.contractsfinder.service.gov.uk/Notice/684f64ce-652f-428f-9b70-2390d7641481 (fetched 2026-12-26)
