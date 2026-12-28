---
evidence: 0.4
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/n8n-io/n8n/issues/44762
class: public-tracker
company: n8n
fetched: 2026-12-28
finding: pm-2fd088d84a337792
title: n8n — manual workaround described
source_date: 2026-11-21
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# n8n — manual workaround described

| field | value |
|---|---|
| evidence | 0.4 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | n8n |
| source date | 2026-11-21 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> A parent execution waiting on a sub-workflow (Execute Workflow, "wait for sub-workflow completion") stayed `waiting` for about 12 hours after the child finished successfully, until I stopped it by hand.

n8n's public-tracker at issue #44762 “Parent execution stays `waiting` forever when its sub-execution finishes during the parked-parent sweep and the child's row is already deleted” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/n8n-io/n8n/issues/44762 (fetched 2026-12-28)
