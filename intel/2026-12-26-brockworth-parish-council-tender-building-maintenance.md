---
evidence: 0.8
time_to_money: 0.5
risk: 0.2
pointer: https://www.contractsfinder.service.gov.uk/Notice/772cf0ac-ed28-499c-a9c0-938d833f9db0
class: tender
company: Brockworth Parish Council
fetched: 2026-12-26
finding: pm-7607dc3c87646e07
title: Brockworth Parish Council — tender: building/grounds maintenance
source_date: 2026-12-10
buyer: the procuring authority itself (tender buyer = the authority)
---

# Brockworth Parish Council — tender: building/grounds maintenance

| field | value |
|---|---|
| evidence | 0.8 (tender; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public OGL-licensed procurement data (Contracts Finder OCDS API)) |
| class | tender |
| company | Brockworth Parish Council |
| source date | 2026-12-10 |
| deadline | 2027-01-28 |
| buyer | the procuring authority itself (tender buyer = the authority) |

## Signal
> Brockworth Parish Council invites tenders for the grounds maintenance of a range of sites in Brockworth, Gloucestershire, for a three-year period commencing on 1 April 2027 and ending on 31 March 2030.

Brockworth Parish Council's tender at tender BPC/2701 (ocd ocds-b5fd17-48031ed5-506c-48a3-b7f5-81e606292f3b) matches the `tender-building-maintenance` problem pattern (tender: building/grounds maintenance).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
This is a published UK public-procurement tender (Contracts Finder) — money already allocated by the authority itself, evidence row 0.8. time_to_money follows the published close date: within 30 days → 1.0, further out → 0.5; expired tenders are never digested.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://www.contractsfinder.service.gov.uk/Notice/772cf0ac-ed28-499c-a9c0-938d833f9db0 (fetched 2026-12-26)
