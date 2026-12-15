# Work Center Configuration

## Configuration file example

A work center is defined by a configuration record. The example below uses
template CFG-701 and two shifts. Keep the configuration in source control and
review changes through the configuration approval process.

```yaml
work_center:
  code: WELD-01
  name: Welding Cell 1
  template: CFG-701
  capacity_per_shift: 480
  shift_calendar: STANDARD_TWO_SHIFT
  calendar:
    - day: Monday
      start: "06:00"
      end: "22:00"
    - day: Tuesday
      start: "06:00"
      end: "22:00"
```

The template identifies the default capacity and scheduling behavior. Changing
only the display name does not change capacity or the shift calendar.

## Capacity settings

| Field | Meaning | Example |
| --- | --- | --- |
| `capacity_per_shift` | Planned minutes available in one shift | 480 |
| `parallel_machines` | Number of machines that can run the same operation | 2 |
| `efficiency_percent` | Planning allowance for changeover and downtime | 85 |
| `shift_calendar` | Named calendar used to generate available time | STANDARD_TWO_SHIFT |

Capacity is a planning value, not a measurement of actual output. Actual
output and downtime are recorded against the work order and are not written
back into the work center configuration.

## Shift calendar

- The standard two-shift calendar runs Monday through Friday.
- Each shift has a planning break of 30 minutes.
- Holidays and planned shutdowns are maintained on the company calendar.
- A work center can use a different calendar only when the company has approved
  an exception.

## Changing an existing work center

1. Open the work center and copy the current configuration into the change
   record.
2. Confirm that no released work order is using the work center capacity for
   the affected dates.
3. Update only the fields required by the change.
4. Validate the configuration and preview the next available production slot.
5. Submit the change for approval and record the effective date.
6. After approval, verify that planning sees the new capacity and calendar.

Do not edit the configuration file directly in production. A direct file edit
bypasses validation, approval and the audit trail.
