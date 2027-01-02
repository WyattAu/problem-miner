---
evidence: 0.2
time_to_money: 0.5
risk: 0.2
pointer: https://github.com/grafana/grafana/issues/78526
class: public-tracker
company: Grafana Labs
fetched: 2027-01-02
finding: pm-bf4aa5a988dc2157
title: Grafana Labs — manual workaround described
source_date: 2023-11-22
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
| source date | 2023-11-22 |
| buyer | vendor-downstream (sufferers are users, not the vendor) |

## Signal
> In the current state they need to manually flip the switch 'Apply panel transformations' to benefit from them.

Grafana Labs's public-tracker at issue #78526 “Change default values of data options in panel inspector” matches the `manual-workaround` problem pattern (manual workaround described).
The quoted sentence is verbatim source text — quote-or-reject (REQ-2): digests without a resolvable verbatim quote are dropped, never guessed.
No estate mapping is declared yet — default time_to_money 0.5; declare one in config/estate-fit.toml when it exists.

## Estate fit
_not mapped — operator review_.

## Pointer
https://github.com/grafana/grafana/issues/78526 (fetched 2027-01-02)
