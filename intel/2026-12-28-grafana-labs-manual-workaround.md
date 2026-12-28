---
evidence: 0.2
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/grafana/grafana/issues/25237
class: public-tracker
company: Grafana Labs
fetched: 2026-12-28
finding: pm-08b476ec1ed68650
title: Grafana Labs — manual workaround described
source_date: 2020-05-30
buyer: vendor-downstream (sufferers are users, not the vendor)
---

# Grafana Labs — manual workaround described

| field | value |
|---|---|
| evidence | 0.2 (public-tracker; age×buyer calibrated) |
| time_to_money | 0.5 |
| risk | 0.2 (public ToS-compliant source) |
| class | public-tracker |
| company | Grafana Labs |
| source date | 2020-05-30 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> To easily express the thresholds in MB/GB/KB etc if underline metric is in bytes without manually converting the thresholds.

Grafana Labs's public-tracker at issue #25237 “Panel Thresholds: Allow Units while applying thresholds ” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/grafana/grafana/issues/25237 (fetched 2026-12-28)
