---
evidence: 0.4
time_to_money: 0.5
risk: 0.2
pointer: https://find-and-update.company-information.service.gov.uk/company/17661610
class: registry-delta
company: CHAMPORA LTD
fetched: 2027-01-02
finding: pm-edb0cd90a466055b
title: CHAMPORA LTD — registry-delta: newly incorporated cleaning company
source_date: 2027-01-02
buyer: the newly incorporated company itself (registry-delta names the company)
---

# CHAMPORA LTD — registry-delta: newly incorporated cleaning company

| field | value |
|---|---|
| evidence | 0.4 (registry-delta; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public Companies House register data (Find and update company information, OGL)) |
| class | registry-delta |
| company | CHAMPORA LTD |
| source date | 2027-01-02 |
| buyer | the newly incorporated company itself (registry-delta names the company) |

## Signal
> CHAMPORA LTD (17661610) — Active Private limited company, incorporated on 2 January 2027, SIC codes - 47910, 49320, 62020, 81210.

CHAMPORA LTD's registry-delta at company 17661610 (incorporated 2027-01-02) matches the `registry-cleaning-company` problem pattern (registry-delta: newly incorporated cleaning company).
The quoted row is assembled verbatim from the register row's own fields (name, number, status, incorporation date, SIC codes) — quote-or-reject (REQ-2): rows without a resolvable quote are dropped, never guessed.
This is a Companies House registry event (Find and update company information): a newly incorporated company in a cleaning SIC code. The event is real and public, but no need is stated — the formalisation/VAT/billing demand is inferred from the life event, so the evidence row is 0.4, below stated pain.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://find-and-update.company-information.service.gov.uk/company/17661610 (fetched 2027-01-02)
