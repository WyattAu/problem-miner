---
evidence: 0.4
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/getsentry/sentry/issues/105914
class: public-tracker
company: Sentry
fetched: 2027-01-02
finding: pm-c2aab9ab24eaee7d
title: Sentry — manual workaround described
source_date: 2026-01-07
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# Sentry — manual workaround described

| field | value |
|---|---|
| evidence | 0.4 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | Sentry |
| source date | 2026-01-07 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> In order to achieve this, SDK users must manually create a tag from some context as part of the API call.

Sentry's public-tracker at issue #105914 “Allow a piece of Context to be "Promoted" to a Tag in Sentry UI” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/getsentry/sentry/issues/105914 (fetched 2027-01-02)
