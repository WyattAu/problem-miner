---
evidence: 0.4
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/PostHog/posthog/issues/108253
class: public-tracker
company: PostHog
fetched: 2026-12-27
finding: pm-69139de60a7c7f37
title: PostHog — manual workaround described
source_date: 2026-09-29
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
| source date | 2026-09-29 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> Also confirmed via the UI that **project secret API keys don't expose an "Insight" permission at all** (checked the "Create project secret API key" scope list — only Endpoint, Feature flag, Account, Loop, Experiment, Offline evaluation ingestion), so that's not a viable workaround either — `psak_allowed_actions` isn't set on `InsightViewSet` and defaults to empty.

PostHog's public-tracker at issue #108253 “POST /api/projects/{id}/insights/ rejects personal API key with "does not support personal API key access" despite insight:write scope selected” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/PostHog/posthog/issues/108253 (fetched 2026-12-27)
