---
evidence: 0.4
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/PostHog/posthog/issues/105309
class: public-tracker
company: PostHog
fetched: 2026-12-31
finding: pm-b77654d89b5579da
title: PostHog — manual workaround described
source_date: 2026-09-23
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
| source date | 2026-09-23 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> So the only way to pick up a template change is to reopen every workflow that uses it and re-apply the template by hand.

PostHog's public-tracker at issue #105309 “Workflows: an email step keeps a copy of a library template, so template edits never reach it” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/PostHog/posthog/issues/105309 (fetched 2026-12-31)
