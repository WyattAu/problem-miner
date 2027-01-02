---
evidence: 0.2
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/nextcloud/server/issues/46988
class: public-tracker
company: Nextcloud
fetched: 2027-01-02
finding: pm-981bb9872b11b088
title: Nextcloud — manual workaround described
source_date: 2024-08-02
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
| source date | 2024-08-02 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> Whether the password is optional (activated manually by clicking on the checkbox), proposed by default or even imposed, one step is often overlooked: recovering the password before it is hashed and irrecoverable.

Nextcloud's public-tracker at issue #46988 “Password protected public link shares : time to improve password protection UI to avoid a trap that many users fall into” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/nextcloud/server/issues/46988 (fetched 2027-01-02)
