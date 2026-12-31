---
evidence: 0.4
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/metabase/metabase/issues/87720
class: public-tracker
company: Metabase
fetched: 2026-12-31
finding: pm-11e4da11df62bcec
title: Metabase — manual workaround described
source_date: 2026-11-20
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
| source date | 2026-11-20 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> For admins who deliberately run a "deny by default, grant explicitly per group" model, this is an unsafe default: new tables must be remembered and manually corrected to "No" for All Users, and until then they are exposed to everyone.

Metabase's public-tracker at issue #87720 “Newly synced tables are automatically granted "Query builder" to the All Users group, even when all other tables are set to "No" (data exposure by default)” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/metabase/metabase/issues/87720 (fetched 2026-12-31)
