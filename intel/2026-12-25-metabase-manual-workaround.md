---
evidence: 0.2
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/metabase/metabase/issues/32822
class: public-tracker
company: Metabase
fetched: 2026-12-25
finding: pm-92d7b55b290dee1d
title: Metabase — manual workaround described
source_date: 2023-08-02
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
| source date | 2023-08-02 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> After debugging, I know it’s because there is a `defmethod to-json :model/Database` that manually `dissoc :details`.

Metabase's public-tracker at issue #32822 “Hidden behaviors with `metabase.models.interface/to-json` method” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/metabase/metabase/issues/32822 (fetched 2026-12-25)
