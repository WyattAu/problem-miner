---
evidence: 0.4
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/metabase/metabase/issues/79702
class: public-tracker
company: Metabase
fetched: 2026-12-27
finding: pm-d358638ad8adbaa1
title: Metabase — manual workaround described
source_date: 2026-08-11
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# Metabase — manual workaround described

| field | value |
|---|---|
| evidence | 0.4 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | Metabase |
| source date | 2026-08-11 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> I don't know how to fix this and there the interface don't allow me to manually configure the y axis scale if there are more than one scale.

Metabase's public-tracker at issue #79702 “Autoscaling with two y axis scales and a goal line breaks when a "Mutliply by number"/"scale parameter" is set” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/metabase/metabase/issues/79702 (fetched 2026-12-27)
