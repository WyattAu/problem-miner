---
evidence: 0.2
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/nextcloud/server/issues/7288
class: public-tracker
company: Nextcloud
fetched: 2026-12-27
finding: pm-87a2fc25fd094668
title: Nextcloud — manual workaround described
source_date: 2017-11-25
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# Nextcloud — manual workaround described

| field | value |
|---|---|
| evidence | 0.2 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | Nextcloud |
| source date | 2017-11-25 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> Although the twofactor_u2f app has been installed and an external U2F key has been registered, the login password need to be entered manually instead of requesting a confirmation via the available U2F key.

Nextcloud's public-tracker at issue #7288 “Allow 2fa instead of password confirmation” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/nextcloud/server/issues/7288 (fetched 2026-12-27)
