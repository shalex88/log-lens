# Desktop appearance

Use the native preference first. On Linux, start a single GNOME color scheme monitor when System needs a fallback. Read the initial value with `gsettings get` because the monitor can stay silent until the first change. Read both outputs on a background thread and request a repaint on each update. Stop the monitor when the viewer closes or switches to a manual theme.

Explicit choices take priority. Missing or unrecognized preferences resolve to Light. This keeps desktop access out of the rendering loop and avoids periodic checks.
