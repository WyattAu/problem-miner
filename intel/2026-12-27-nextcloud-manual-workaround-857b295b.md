---
evidence: 0.2
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/nextcloud/server/issues/30751
class: public-tracker
company: Nextcloud
fetched: 2026-12-27
finding: pm-857b295b0b8b411f
title: Nextcloud — manual workaround described
source_date: 2022-01-19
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
| source date | 2022-01-19 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> That means one would have to install (and update) it manually or use the version from Debian sid.

Nextcloud's public-tracker at issue #30751 “SMB shares on Windows not working as external storage when using smbclient” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/nextcloud/server/issues/30751 (fetched 2026-12-27)
