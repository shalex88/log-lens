# Restore file drops on Ubuntu

## Why

The current Wayland backend does not forward file drops to LogLens on Ubuntu.

## What changes

Use the X11 backend with XWayland when available so a desktop file drop reaches the existing log and session loader.

## Capabilities

### Modified Capabilities

- `log-viewing` covers desktop file drops.

## Impact

Linux sessions with both displays use XWayland for the viewer window. Wayland-only sessions retain native startup. Windows uses its existing window backend.
