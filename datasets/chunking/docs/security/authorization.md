# Authorization Administration

## Built-in roles

Larkspur Works uses fixed system roles for normal administration. A system role
cannot be renamed or deleted. The role assignment table is the source of truth
for access approval.

| Role | Typical responsibilities |
| --- | --- |
| Administrator | Master data, users, roles and company configuration |
| Planner | Production planning, work orders and scheduling |
| Operator | Work-order execution and production output |
| Quality | Inspections, nonconformance and CAPA records |
| Receiver | Purchasing receipts and receiving inspection |
| Shipper | Shipments and delivery exceptions |
| User | Read-only operational reporting |

## Permission model

Permissions describe one action on one resource, such as reading a stock count
or approving a purchase order. Roles collect permissions. A user receives a
role through a role assignment, and a role assignment can be limited to a
company or an organization. The effective permission is the union of the
assignments that apply to the user in the active company.

Read permissions do not imply write permission. A role that can view a purchase
order cannot approve it or post a receipt. Administrative permissions are
separate from operational permissions and require a second approver when the
assignment grants access to company configuration or security settings.

## Assigning permissions

Permission assignment is performed through a role, never by editing a user
record directly. The assignment workflow is AUTH-402.

1. Confirm the request includes the user, role, company and business reason.
2. Check whether an existing role already provides the required permission.
   Prefer the least-privileged role that meets the need.
3. Create a role assignment with the effective-from date and, when required, an
   expiration date.
4. Record the approver and the reason for the assignment. A user cannot approve
   an assignment that grants the user a new privileged permission.
5. Save the assignment and verify the effective permissions for the target user.
6. Send the access confirmation to the user and the user's manager.

Assigning a built-in role for a temporary project must include an expiration
date. Removing an assignment does not delete the role or its permission
definition. If the request is for a custom role, stop the workflow and refer
the request to the product owner; custom roles are not part of the current
release.

The audit record must contain the request, the approver, the effectiveFrom and
expiration dates, the previous and new role assignments, and the reason. Do not
grant a permission by sharing an administrator account. Shared accounts do not
provide reliable attribution and are prohibited.

## Removing access

Access removal is AUTH-403. Removing a role assignment takes effect immediately
for new requests. Sessions that are already open must be revalidated before
their next write operation. When a user leaves the company, remove every role
assignment, disable the user and record the date and the administrator who
completed the change.

1. Open the user's role assignments.
2. End or remove every assignment that gives access to the company.
3. Disable the user account when the departure is permanent.
4. Confirm that the user no longer has an effective permission in any company.
5. Record the removal evidence in the access review log.

## Access review evidence

Quarterly access reviews use evidence reference AUTH-410. The review must show
the population of users, the roles assigned to each user, the reviewer, the
decision and the date the decision was recorded.

- Include all privileged roles and all users with company-scoped assignments.
- Document any exception and the approval for that exception.
- Remove stale or duplicate assignments before the review is closed.
- Retain the review evidence with the security records for the required period.
