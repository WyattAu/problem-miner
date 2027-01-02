---
evidence: 0.4
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/getsentry/sentry/issues/124896
class: public-tracker
company: Sentry
fetched: 2027-01-02
finding: pm-22f9a17f743eb247
title: Sentry — manual workaround described
source_date: 2026-09-18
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
| source date | 2026-09-18 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> For now I was able to fix those errors manually, but in doing so I noticed, that there were a few tables in the postgres instance, that had data present which was 2+ years old - which I don't think is necessary to keep.

Sentry's public-tracker at issue #124896 “Cleanup old data” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/getsentry/sentry/issues/124896 (fetched 2027-01-02)
