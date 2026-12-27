# Follow Linux system appearance

## Why

Ubuntu reports a dark preference while the Linux window backend supplies no theme. Log Lens consequently displays Light in System mode.

## What changes

Read GNOME appearance on Linux when the window backend has no preference. Follow desktop changes while the viewer is open.

## Capabilities

### Modified Capabilities

- `log-viewing` covers desktop appearance detection and manual overrides.

## Impact

Linux uses the optional desktop `gsettings` command. Windows uses its native window events.
