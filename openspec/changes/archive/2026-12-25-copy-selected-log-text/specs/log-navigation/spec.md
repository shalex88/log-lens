# Log navigation

## ADDED Requirements

### Requirement: Copy selected log text
Ctrl+C SHALL copy the exact selected text from a log line to the system clipboard on Windows and Linux, preserving the selection and current search. When an editor has focus, its own text selection SHALL take precedence. With no selected text the shortcut SHALL leave the clipboard intact.

#### Scenario: Copy part of a line
- **WHEN** the user selects `[CPU.é]` within a line and presses Ctrl+C
- **THEN** pasting into another application yields only `[CPU.é]` and Ctrl+F can still use the selection

#### Scenario: Copy from a focused editor
- **WHEN** the user selects text in Find in view while a log selection exists and presses Ctrl+C
- **THEN** the copied text comes from the editor
