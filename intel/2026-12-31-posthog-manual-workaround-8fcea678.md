---
evidence: 0.4
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/PostHog/posthog/issues/123138
class: public-tracker
company: PostHog
fetched: 2026-12-31
finding: pm-8fcea67886c9f000
title: PostHog — manual workaround described
source_date: 2026-10-25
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
| source date | 2026-10-25 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> ## Workaround in place

PostHog's public-tracker at issue #123138 “Sentry source: `sentry_app_installations` always fails with integration-token auth, error blames the org slug” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/PostHog/posthog/issues/123138 (fetched 2026-12-31)
