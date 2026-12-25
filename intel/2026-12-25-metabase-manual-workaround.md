---
evidence: 0.2
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/metabase/metabase/issues/44064
class: public-tracker
company: Metabase
fetched: 2026-12-25
finding: pm-9ca7efe492cfd2ea
title: Metabase — manual workaround described
source_date: 2024-06-12
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# Metabase — manual workaround described

| field | value |
|---|---|
| evidence | 0.2 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | Metabase |
| source date | 2024-06-12 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> The workaround suggested in some online chat was to use "Field Filters" but then field filters dont allow searching a metabase question to populate the values- can only select from a model!

Metabase's public-tracker at issue #44064 “No option to select multiple values in dropdown filter when there are more than 1000 unique values for that column” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/metabase/metabase/issues/44064 (fetched 2026-12-25)
