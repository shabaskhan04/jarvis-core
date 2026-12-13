# PROGRESS

## Current state
Stage 00 laptop acceptance passed on branch stage-00. No tag created. Stage 01 results follow below.

## Done
- Rust workspace, CI, license gate, Secret redaction and platform adapters with fakes.
- Linux and ARM QEMU probe JSON checks, static API 28 hello on both Android targets, native engine build script and constrained no-op RSS measurement. See docs/stage-00.md for commands.

## Decisions and outstanding work
- See docs/QUESTIONS.md. Network probes require explicit targets. Audio uses completed PCM files. All A10 assumptions remain unverified.
- The native source trees were unavailable. The engine script still needs real builds against selected revisions. CI has only been exercised locally.
- Section 5 service workloads and Android boot memory are unavailable. Keep estimates until measured. See docs/metrics.md and docs/device-checklist.md.

## Next session
Read the assigned stage brief first after AGENTS.md and this file. Use the platform traits and preserve canary redaction. Do not use QEMU for performance or infer A10 capabilities from laptop output.

## Stage 01
Laptop acceptance passed on stage-01. Added jarvis-storage, numbered migration, FTS and oplog triggers, repositories, fact history, exact vault lookup with hash checks, forget, snapshot and portable archive CLI. Seven storage tests cover 500 seeded operations, canary isolation, migration/reopen, SIGKILL inside supersession, snapshot recovery, malformed import rollback and byte-identical portable round trips. scripts/check.sh passed.

Next session should read docs/stage-01.md and docs/QUESTIONS.md. Classify sensitive commands before logging or storage. JSON deliberately excludes vault data. Purge clears it. Full private snapshots preserve it. Oplog records IDs and operations without payloads. Real A10 validation remains in docs/device-checklist.md. Stage 02 has not started.
