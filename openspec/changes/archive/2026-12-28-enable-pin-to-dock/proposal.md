# Enable Pin to Dock

## Why

Users running the standalone Linux executable need a desktop entry for Ubuntu to recognize LogLens as a pinnable app.

## What changes

Offer Enable Pin to Dock on the empty viewer when no launcher exists. Create the launcher on request and explain how to pin it.

## Capabilities

### Modified Capabilities

- `log-viewing` includes optional Linux desktop registration.

## Impact

The executable can create a per-user launcher without a separate download. Windows keeps its existing startup screen.
