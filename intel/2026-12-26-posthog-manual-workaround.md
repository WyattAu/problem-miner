---
evidence: 0.4
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/PostHog/posthog/issues/123088
class: public-tracker
company: PostHog
fetched: 2026-12-26
finding: pm-49311aa0e3553238
title: PostHog — manual workaround described
source_date: 2026-10-24
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# PostHog — manual workaround described

| field | value |
|---|---|
| evidence | 0.4 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | PostHog |
| source date | 2026-10-24 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> That causes the most consumer workarounds (`R2 X`).

PostHog's public-tracker at issue #123088 “quill-charts improvements: simplify, clean up api, performance bugs etc” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/PostHog/posthog/issues/123088 (fetched 2026-12-26)
