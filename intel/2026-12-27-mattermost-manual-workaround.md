---
evidence: 0.2
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/mattermost/mattermost/issues/26823
class: public-tracker
company: Mattermost
fetched: 2026-12-27
finding: pm-4ef42b52b0710243
title: Mattermost — manual workaround described
source_date: 2024-04-19
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# Mattermost — manual workaround described

| field | value |
|---|---|
| evidence | 0.2 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | Mattermost |
| source date | 2024-04-19 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> As a workaround, I'm subscribed to this repo's release notifications, but that requires a filter to prevent being bombarded about versions I won't deploy.

Mattermost's public-tracker at issue #26823 “Patch release notifications” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/mattermost/mattermost/issues/26823 (fetched 2026-12-27)
