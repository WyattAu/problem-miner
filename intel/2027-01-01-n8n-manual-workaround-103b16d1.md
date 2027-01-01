---
evidence: 0.3
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/n8n-io/n8n/issues/19877
class: public-tracker
company: n8n
fetched: 2027-01-01
finding: pm-103b16d1df290a33
title: n8n — manual workaround described
source_date: 2025-09-22
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# n8n — manual workaround described

| field | value |
|---|---|
| evidence | 0.3 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | n8n |
| source date | 2025-09-22 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> To recover, I must restart the workflow, and in many cases this restart needs to be done manually.

n8n's public-tracker at issue #19877 “RabbitMQ Trigger stops consuming messages intermittently in n8n 1.111.1 (requires manual workflow restart)” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/n8n-io/n8n/issues/19877 (fetched 2027-01-01)
