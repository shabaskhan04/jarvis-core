# QUESTIONS
(Agents add ambiguities here with the chosen safe default.)

## Stage 00
- How can §5 be measured before the services exist? Keep estimates separate from actual no-op RSS. Measure each real workload when available and repeat on hardware.
- Which network targets and LAN peer are authorized? Default to no traffic. Accept an explicit HTTPS URL and defer A14 until a cooperating peer exists.
- Which TTS backend? Use §5 baseline espeak-ng. Native source trees are caller supplied.

## Stage 01
- Does portable JSON include secrets? Exclude vault and derived indexes, audit and sync state. Use a private SQLite snapshot for full recovery. Purge explicitly clears vault too.
- What goes into oplog before encrypted sync exists? Record only operation, time, table and ID. Retain audit across purge.
- How should ambiguous aliases and forget work? Reject collisions, use exact normalised names, delete whole fact chains and scrub matching messages. Never search messages by secret bytes.
