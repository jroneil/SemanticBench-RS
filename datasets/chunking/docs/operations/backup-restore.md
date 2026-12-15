# Backup and Restore

## Backup schedule

The database backup schedule depends on the recovery requirement for the
environment. A backup is not considered complete until the dump can be read and
its checksum can be verified.

| Environment | Backup type | Frequency | Retention |
| --- | --- | --- | --- |
| Production | Full database dump | Daily | 30 days |
| Production | Encrypted off-host copy | Daily | 90 days |
| Staging | Full database dump | Weekly | 14 days |
| Training | Snapshot | Monthly | 7 days |

## Restore drill

The restore drill is process OPS-512. Run the drill at least quarterly and after
any change to the backup tooling. Use a disposable database and never restore a
drill over the production database.

1. Choose a new disposable database name; do not pre-create it.
2. Run the restore utility against the selected dump.
3. Compare the migration count and checksum with the release baseline.
4. Start a disposable application server against the restored database.
5. Verify `/health`, `/ready` and a representative read-only workflow.
6. Record the checksum, restore duration, validation result and the name of the
   person who performed the drill.
7. Drop the disposable database after the evidence is recorded.

```sh
scripts/restore.sh /backups/forge_2026_11_30.dump forge_restore_drill
psql "$DRILL_DATABASE_URL" -c "select version from schema_history limit 1"
```

## Real restore

A real restore is executed only by an authorized operator with an approved
incident or change record. The objective is to recover the application state
without overwriting the failed database or losing the audit trail.

1. Take an online safety backup of the current database.
2. Restore the selected dump into a new database name. Never restore over the
   existing production database.
3. Start a disposable server against the restored database and verify the
   migration baseline, `/health`, `/ready` and representative business records.
4. Compare the restored counts for receipts, stock movements, work orders,
   inspections, shipments and ledger entries with the pre-incident evidence.
5. Record any differences and obtain operator approval before cutover.
6. Stop the production application processes, update the database connection to
   the restored database, start the processes and verify readiness and login.
7. Keep the original database and dump untouched until the restored service is
   accepted. Then retire them in a separate approved step.
8. Record the incident number, dump checksum, restore start and end time, the
   validation results and every approval.

The restore must not silently migrate or alter the recovered data beyond the
approved recovery plan. If validation finds a missing record or an unexpected
migration, stop and escalate instead of continuing the cutover.

## Failure handling

| Failure | Safe response |
| --- | --- |
| Dump is corrupt | Keep the current database, inspect the checksum and use the previous verified dump |
| Restore script fails | Retain the database volume and review the script log before retrying |
| Migration mismatch | Stop the restore and escalate; do not edit migration records manually |
| Readiness check fails | Keep production on the current database and investigate before cutover |
| Validation count differs | Record the difference and obtain incident approval before proceeding |

## Retention

Retain the incident record, dump checksum and restore validation evidence with
the recovery records. Retain the original database until the restored service is
accepted and the incident is closed. Backups must remain encrypted at rest and
must not be copied to a personal device or an unapproved cloud location.
