---
evidence: 0.8
time_to_money: 1.0
risk: 0.2
pointer: https://www.contractsfinder.service.gov.uk/Notice/02b72d36-cf38-45b0-a596-c7c5f3a50566
class: tender
company: Sizewell C Limited
fetched: 2026-12-26
finding: pm-ff22b3f505fa6787
title: Sizewell C Limited — tender: building/grounds maintenance
source_date: 2026-12-18
buyer: the procuring authority itself (tender buyer = the authority)
---

# Sizewell C Limited — tender: building/grounds maintenance

| field | value |
|---|---|
| evidence | 0.8 (tender; age×buyer calibrated) |
| time_to_money | 1.0 |
| risk | 0.2 (public OGL-licensed procurement data (Contracts Finder OCDS API)) |
| class | tender |
| company | Sizewell C Limited |
| source date | 2026-12-18 |
| deadline | 2027-01-08 |
| buyer | the procuring authority itself (tender buyer = the authority) |

## Signal
> The Contractor shall be responsible for the provision, management and operation of a fully managed catering service, including, the provision of suitably qualified and trained personnel, procurement of food and consumables, food preparation, cooking and service, administration of cashless or other agreed payment systems, operational cleaning, servicing and maintenance of all equipment plus providing all compliance records.

Sizewell C Limited's tender at tender C4N125587051 (ocd ocds-b5fd17-6d81ea72-94f9-4ab8-81d9-92f12fc0373a) matches the `tender-building-maintenance` problem pattern (tender: building/grounds maintenance).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
This is a published UK public-procurement tender (Contracts Finder) — money already allocated by the authority itself, evidence row 0.8. time_to_money follows the published close date: within 30 days → 1.0, further out → 0.5; expired tenders are never digested.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://www.contractsfinder.service.gov.uk/Notice/02b72d36-cf38-45b0-a596-c7c5f3a50566 (fetched 2026-12-26)
