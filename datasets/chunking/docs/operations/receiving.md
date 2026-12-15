# Receiving and Receipt Reversal

## Receiving workflow

Receive deliveries at the inbound dock and compare the packing slip against the
purchase order before moving material into the inspection area. If a shipment
does not reference an approved purchase order, create an exception and notify
purchasing rather than posting a receipt.

1. Scan the carrier tracking number and select the purchase order.
2. Confirm the supplier, ship-to location and line items.
3. Record the received quantity for each line and note any damage.
4. Move the material to an inspection location and leave the receipt in draft.

| Receipt status | Meaning | Next action |
| --- | --- | --- |
| Draft | Quantities are being entered and no stock has moved | Complete the review and post, or discard the draft |
| Posted | Stock and ledger balances have been updated | Continue to inspection or reverse with approval |
| Reversed | The posting has been offset and stock restored | Retain the audit record and review the reason code |

The standard receiving policy is RCV-101. A receipt must not be posted for a
supplier that is on hold, and material without a valid purchase order must be
held as an exception.

## Receiving inspection

Incoming material remains in the inspection location until its sampling plan is
complete. Use the plan attached to the purchased item, record every required
measurement, and enter a passing or failing result. Missing samples or missing
measurements fail closed: the receiver cannot post a purchase-order receipt
without an accepted inspection.

- Verify the certificate of conformance where the item requires one.
- Record the lot, serial or batch reference for every measured unit.
- Quarantine rejected material and notify the quality team.
- Do not release stock to production until inspection is accepted.

## Reversing a posted receipt

A posted receipt can be reversed when the material has not been consumed or
transferred to another location. The reversal policy is RCV-204. Reversal is a
controlled correction, not a way to edit a receipt that is still in draft.

Before opening a reversal, reconcile the receipt against the inspection record,
the current stock balance and any open quality hold. If the receipt created lots
or serial records, confirm that those records can be restored or marked as
reversed without losing their history. Reversal requires a reason code and a
second approver when the receipt value exceeds the authorization limit.

1. Open the posted receipt and select **Reverse**.
2. Choose the reason code: wrong quantity, wrong supplier, duplicate receipt,
   rejected material or posting error.
3. Record a note explaining the correction and reference the original receipt.
4. Submit the reversal for approval. The approver must not be the person who
   posted the receipt.
5. After approval, confirm that stock returns to its previous balance and that
   lot or serial history shows the reversal.
6. Attach any evidence required by the reason code, such as a return
   authorization or an inspection failure record.

| Reversal reason | Example | Required evidence |
| --- | --- | --- |
| Wrong quantity | 120 units received instead of 100 | Packing slip or count sheet |
| Duplicate receipt | Same delivery posted twice | Original receipt reference |
| Rejected material | Inspection failed after posting | Inspection failure record |
| Posting error | Wrong purchase order selected | Corrected purchase order |

Do not create a new receipt to correct an old one without reversing the old
record. A reversal that leaves the original receipt active creates a duplicate
stock balance. After the reversal is accepted, review the affected lots, stock
balances and open purchase orders, then notify purchasing if the correction
changes a supplier commitment. The reversal record must remain linked to the
original receipt, the reason code, the approver and any evidence attached to the
case.

## Returning rejected material

Rejected material that is being sent back to a supplier uses return
authorization RMA-311. Create the return authorization from the rejected
receipt, attach the inspection failure record and confirm the supplier's return
instructions. The return shipment is a separate logistics transaction and does
not replace the receipt reversal. After the supplier receives the return, apply
the supplier credit to the purchase order unless the material is being replaced.
