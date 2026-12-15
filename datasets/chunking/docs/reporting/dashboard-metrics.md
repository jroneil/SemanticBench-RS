# Operations Dashboard Metrics

## On-time delivery

On-time delivery is the percentage of shipped orders that left by the promised
ship date. The calculation is completed orders on time divided by completed
orders, multiplied by 100. Orders that have not shipped are excluded from the
denominator.

| Period | Orders shipped | Orders on time | On-time delivery |
| --- | ---: | ---: | ---: |
| November | 240 | 222 | 92.5% |
| December | 260 | 247 | 95.0% |

A shipment is late when the carrier pickup is recorded after the promised ship
date. A delivery exception does not change the original promise date unless the
order was formally re-promised and the change was approved.

## First-pass yield

First-pass yield is the percentage of units that completed production without
rework, scrap or a nonconformance disposition. Calculate it as accepted units
at the first completion divided by units started, multiplied by 100. Do not
count units that required rework as first-pass accepted.

## Inventory turns

Inventory turns measure how many times the inventory balance was consumed and
replenished during a period. Use the cost of goods sold for the period divided
by the average inventory value. Use the same cost basis and valuation method in
the numerator and denominator.

## Data refresh schedule

The dashboard refresh schedule is RPT-808. Inventory and production figures
refresh every 15 minutes. Financial figures refresh nightly after the costing
run. Security and access-review counts refresh daily.

| Dataset | Refresh | Source |
| --- | --- | --- |
| Inventory balances | Every 15 minutes | Stock ledger |
| Work-order execution | Every 15 minutes | Production transactions |
| Cost and margin | Nightly | Costing run |
| Access-review counts | Daily | Security records |

## Scorecard interpretation

Use the scorecard to identify a trend or a question, not to assign blame.
Compare a metric with its prior period, its target and the size of the
underlying sample. A single late shipment can change a small monthly on-time
percentage more than a large one. Record the investigation and decision
alongside the scorecard when a metric drives an action.
