# Larkspur Backup and Restore Runbook

This fictional runbook describes a restore drill and a real restore. The same
commands are used in both cases, but the surrounding procedure differs.

## Restore drill

Stop the target service and replace the data directory. Start a disposable
server with the restored files and open the login page. Run the smoke query
and compare the row count with the backup manifest. Do not point the drill at
the production port. Keep the production service running while the drill is on
a separate host. Record the backup timestamp and the row count in the drill
report. The drill is complete when the login page and the smoke query both
work. Remove the disposable server after the report is filed. If the restore
fails, keep the backup file and the server log for review. The drill does not
change the production database.

Start the disposable server and verify the login page.

## Real restore

Stop the target service and replace the data directory. Start the replacement
server with the restored files and open the login page. Run the smoke query
and compare the row count with the backup manifest. The service owner must
approve the restore before the port is reopened to users. Keep the previous
data directory in a protected location until the replacement has passed the
smoke check. Record the restore window, the backup timestamp, and the row count
in the incident record. If the restore fails, keep the logs and escalate to
the database owner. The real restore is complete only after the service owner
signs the incident record.

Verify the login page.

## Backup verification

Compare the backup size and the checksum with the backup manifest. Run a test
restore on a disposable host at least once per quarter. Record the result in
the backup log. The verification does not replace the drill. The backup log is
reviewed by the service owner every month. Keep the manifest with the backup
file. Do not delete the previous backup until the new backup has passed the
verification.

## Restore emergency stop

Stop the restore job and leave the target service offline.
