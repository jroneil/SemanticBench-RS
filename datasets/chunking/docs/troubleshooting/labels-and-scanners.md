# Label and Scanner Troubleshooting

## Labels print blank

A blank label usually means that the print job reached the printer but the
printer did not receive a usable template or darkness setting. Check the label
size, template and media settings before reprinting.

1. Confirm that the selected template matches the installed label size.
2. Print a configuration label from the printer's own menu.
3. Check the darkness and sensor settings in the label service configuration.
4. Confirm that the label file is present in the configured template directory.
5. Reprint one label and inspect it before sending the remaining queue.

```yaml
label_printer:
  template: WAREHOUSE_4X6
  darkness: 12
  speed: 4
```

## Barcode scanner not recognized

The scanner troubleshooting code is TS-620. A scanner that is not recognized by
the workstation usually appears as an unknown USB device or as a keyboard that
does not emit a complete barcode.

1. Disconnect and reconnect the scanner on a direct USB port.
2. Confirm that the workstation detects the scanner as a keyboard or serial
   device.
3. Test the scanner in a plain text window outside the application.
4. Verify that the scanner is configured for the same barcode types used on the
   labels.
5. Restart the workstation application and scan one known-good label.
6. If the scanner still fails, record TS-620 and replace the scanner from the
   spare pool.

Do not change the barcode type settings to mask a configuration mismatch. A
scanner that reads the wrong code type can silently accept the wrong lot.

## Printer queue stuck

1. Pause the print queue and cancel any job that has failed three times.
2. Confirm that the printer is online and that no paper or ribbon error is
   displayed.
3. Check the printer's spooler status.
4. Start one test label from the printer service, not from a business screen.
5. Resume the business queue only after the test label succeeds.

```sh
lpstat -t
cancel -a WAREHOUSE_LABEL
```

## Network label printer offline

Check the network cable, the printer's IP address and the print service health.
If the printer responds to ping but the queue remains offline, restart the
print service and confirm that the configured printer name matches the
workstation's spooler name. Do not reinstall the printer driver unless the
device is absent from the spooler.
