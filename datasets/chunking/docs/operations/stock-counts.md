# Stock Count Availability and Approval

## Cycle count scheduling

Stock counts protect the reliability of inventory balances and are scheduled by
inventory class. A counts location must be frozen before counting begins. The
inventory manager may add an unscheduled count when a variance is reported or
when an audit requires evidence.

| Inventory class | Typical items | Frequency | Required scope |
| --- | --- | --- | --- |
| A | High-value or high-movement items | Weekly | Location and lot |
| B | Medium-value items | Monthly | Location |
| C | Low-value consumables | Quarterly | Location or sample |

## Approving a stock count

Only a posted count changes inventory. A count remains editable while it is in
draft, in review or awaiting approval. The approval control is SC-APP-01.

1. Open the count and verify the location, owner and count lines.
2. Confirm that every line has a counted quantity or a documented reason for
   being left uncounted.
3. Review the variance summary and compare any large differences with recent
   receipts, issues, transfers and production output.
4. Record a variance explanation for each line that exceeds the applicable
   threshold.
5. Submit the count for approval. The approver must have inventory authority
   for the location's company.
6. After approval, post the variance adjustment. The stock ledger must show the
   new balance and a reference to the approved count.

If a count is rejected, return it to the counter with a note that explains the
missing evidence. Do not post a rejected count and do not edit the ledger
directly. A posted count is a permanent audit record; a later correction is
made by a new count or by a controlled adjustment.

## Variance thresholds

Variance is calculated as the absolute difference between the counted quantity
and the system quantity, divided by the system quantity. When the system
quantity is zero, any positive count requires an explanation.

| Absolute variance | Required action |
| --- | --- |
| Up to 1% | Count and post with a short explanation |
| More than 1% and up to 5% | Document the cause and obtain supervisor approval |
| More than 5% | Recount, investigate transactions and obtain inventory-manager approval |

## Recounts and escalation

- Recount the affected lines before escalating a variance above 5%.
- Check receipts, issues, transfers and production output for the period since
  the last count.
- Escalate suspected theft, systematic posting errors or recurring variances to
  the inventory manager and the audit team.
- Keep the original count, the recount and the approval notes in the audit
  record.
