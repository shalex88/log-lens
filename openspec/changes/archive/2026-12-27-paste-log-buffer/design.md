## Context

The viewer uses a cancellable job to index a source before replacing the current log. File reads validate identity and metadata. Sessions embed the original bytes.

## Goals / Non-Goals

Support a read-only clipboard snapshot on Linux and Windows through the same analysis pipeline. Exclude live updates and automatic persistence.

## Decisions

- Route egui paste events to the viewer only outside focused editors. The toolbar reads text on the worker using arboard, already used by eframe, to report clipboard errors.
- Represent a clipboard source with an owned string. Share byte indexing, line decoding and session streaming with file sources. Only file sources need identity checks.
- Use the existing replacement job and normal log initialization. Save the source name as Clipboard and suggest Clipboard.loglens.

## Risks / Trade-offs

Clipboard text occupies memory for the lifetime of the log. Move the string into the worker and avoid a second full copy during indexing. The native clipboard provider can normalize line endings before delivery.
