---
evidence: 0.4
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/n8n-io/n8n/issues/37916
class: public-tracker
company: n8n
fetched: 2027-01-01
finding: pm-0f1bf8893ae4bd9a
title: n8n — feature request cluster
source_date: 2026-09-06
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# n8n — feature request cluster

| field | value |
|---|---|
| evidence | 0.4 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | n8n |
| source date | 2026-09-06 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> Related: #37915 (same report, auto-closed as a feature request; it is a defect with data loss, so re-filing on the bug template) and #37914 (`strict: true` passthrough, which would prevent the invalid calls at source for Anthropic but does not address the fatal handling).

n8n's public-tracker at issue #37916 “AI Agent (V1): a schema-invalid tool call from the model terminates the whole execution instead of being returned as a recoverable error” matches the `feature-request` problem pattern (feature request cluster).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/n8n-io/n8n/issues/37916 (fetched 2027-01-01)
