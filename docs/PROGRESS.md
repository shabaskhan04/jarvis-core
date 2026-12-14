# PROGRESS
Stage 16 packaging and host checks implemented. Release sign-off pending the long soak and Android verification below.

## Current state
Stage 13 dashboard implemented. See the Stage 13 handoff and docs/stage-13.md.
Stage 12 host checks passed. See the Stage 12 handoff and docs/stage-12.md.
Stage 11 host acceptance passed. See the Stage 11 handoff and docs/stage-11.md.
Stage 10 host implementation added. Firmware recordings and phone checks pending. Stage 08 implemented on host. See the Stage 08 handoff below. Parallel Stage 14 host smoke passed with failed model quality gates. See both handoffs below. Phone checks remain open.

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

## Stage 02
Host acceptance passed including scripts/check.sh, secret canary, needle, release scan, LoCoMo category floors and QEMU AArch64 parity. Implemented deterministic routing, channel-gated vault retrieval, filtered hybrid search, resumable embedding and F0.5 tuning in jarvis-storage with loopback transport in jarvis-core. No new dependencies or migration. See docs/stage-02.md, QUESTIONS.md and metrics.md for safe defaults and reproducible measurements.

Only unique normalized vault names authorize a value after policy and integrity checks. Fuzzy and fragment results provide labels only. Next session must supply trusted per-request channel context, UTC time and tuned thresholds. Keep all query text private. Phone checks and live llama.cpp verification remain deferred. Reader accuracy and the owner's 200 hand-checked questions require readers and ingested data. Stage 03 has not started.

## Stage 03
Host acceptance complete. All four Stage 03 tests and scripts/check.sh passed including the canary. Added injected wall time and sleep, Android timezone lookup, English and numeric cron parsing, transactional ordered catch-up and independent channel retries. Existing Stage 01 schema suffices. See stage-03.md and QUESTIONS.md for DST and delivery choices.

Next session should preserve the single dispatcher and stable per-occurrence keys. Acknowledgement loss requires durable sink deduplication. Live transports, Android notifications and real suspend/NTP behavior remain unverified or deferred to their assigned stages. Stage 04 has not started.

## Stage 04
Nine host tests passed, including fake memory, time and pressure, process death, reaping, bounded replay and mock servers. scripts/check.sh passed with licenses and secret canary. Both Android ABIs passed cargo check only. See metrics.md for the idle release measurement.

Added jarvis-services, jarvisd, the Magisk watchdog and ci/governor.sh. Use the single synchronous manager and its local clients. Fail closed on unknown memory, expire unused hints after five seconds and never replay partially emitted text. See stage-04.md and QUESTIONS.md. A long request delays manager polling. The binary runs the heartbeat and monitor with optional startup hint. Event sources and actual model integrations remain outstanding. Verify the phone, privileges, endpoints, wrappers and thresholds per device-checklist.md before deployment. Stage 05 has not started.

## Stage 05
Implemented the mocked brain library with deterministic commands, validated fact extraction, generated router grammar, typed execution, bounded conversation, emergency retrieval, cited reader fallback, scripted recording/replay and a session cloud switch. Added storage helpers for bounded lists, cancellation, local questions and secret-byte checks. scripts/check.sh passed with loopback access, including the canary. See stage-05.md for syntax and integration and metrics.md for host evidence.

Next session should preserve trusted session boundaries and the separate vault reply type. Policy defaults are in QUESTIONS.md. Cloud starts off. Untrusted transcripts require clarification. Malformed routes cannot enqueue. Live model evaluation, confidence tuning and phone latency remain deferred in device-checklist.md. No live cloud transport, job dispatch or device controls implemented. Stage 06 has not started.

## 2026-12-14 · Security audit through Stage 05

See [security-audit.md](security-audit.md) for evidence and residual risks. Fixed public storage and export leaks, stale delivery, unauthorized fragment search, embedding and escaped prompt leaks, installer temporary files and the bundled SQLite memory advisory. Host scripts/check.sh and cargo deny check advisories passed. One release benchmark remains ignored. No new stage or transport implemented. Preserve the caller trust boundary until real authentication and transport checks exist. Private backups, existing copies and OS dump handling remain operational concerns.

## Stage 06 · 2026-12-14

Implemented jarvis-gateway, generated OpenAPI, scoped loopback and optional private-interface HTTP, Unix-socket CLI, persistent Telegram pairing, polling, update claims, outbox, Argon2id lockout, alerts and deletion. Extended storage for alias-preserving vault updates and queued question listings. Host scripts/check.sh passed with loopback access, including the canary, fake Bot API and real CLI socket round trip.

See stage-06.md and QUESTIONS.md for the permission model and limits. Telegram grants a one-time local reveal after PIN verification. Its temporary message contains only a notice. HTTP reveal stays denied. Keep the gateway database private and separate from portable recovery. The current brain adapter has no live model. Search falls back to lexical retrieval. SSE emits a completed reply. Voice, sync and MCP are authenticated unavailable routes. Device and live network validation are pending in device-checklist.md. Stage 07 has not started.

## Stage 07 handoff
Implemented jarvis-voice, local button and owner-only Telegram paths, sequential governor admission, local speech engines, privacy checks and optional public cloud adapters. Host gate and separate real Whisper measurement passed. See stage-07.md for activation and metrics.md for WER.
Speech uses restricted rules. Exact vault playback and cancellations require fresh local confirmation. Cloud is disconnected from private sources. No A10 results, live Telegram, cloud provider or real audio HAL verification. Recorded touch rejection and synthetic key tests need supplementing with owner traces. Next session should retain the voice privacy boundary and follow device-checklist.md. Stage 08 untouched.

## Stage 14 parallel training handoff

Host pipeline acceptance passed. The gateway jarvis binary exports the Rust contract. Training tools generate 23,000 synthetic examples, validate template-separated splits, train specialists or multi, resume checkpoints, convert PEFT to GGUF, score a local server and package versioned hashes. The CPU fixture passed the live Stage 5 clarification regression, 100 vault probes, packaging checks and scripts/check.sh including the canary. See docs/training-runbook.md and docs/metrics.md.

The tiny model failed quality gates. Do not deploy it. Use exported system messages as task tags, synthetic data only, exact cited spans for scoring, and keep smoke builds separate. Kaggle GPU training, optional API variation and Hub upload, production adapter quality, merged evaluation and phone checks remain unverified. Next training session should review synthetic diversity and action guards, run the production base on Kaggle, evaluate dev before test and retain the previous profile until device qualification. No Stage 15 work.

## Repository security review · 2026-12-14

Reviewed baseline 90c9794. [Findings and source evidence](security-review-2026-12-14.md) cover the seven requested boundaries. Fixed four high findings with regressions covering gateway process dumps, runtime directory ownership, voice confidence evidence and cross-origin forwarding of a training API key. No feature work. The CLI and daemon now require effective ownership and kernel dump controls. Host scripts/check.sh passed including the canary, all four training unit tests passed and cargo audit found no RustSec vulnerabilities. The loopback tests required an unrestricted host run. Android crash collection and real voice checks remain on the device checklist. Keep optional LAN disabled without transport encryption. No coding-agent runner exists to verify.

## Stage 08
Implemented the gateway cloud worker, two HTTPS provider formats, multi-target hysteresis, local masking and vault rejection, bounded agent tools and Android notification delivery. SQLite migration 002 adds persistent controls and budget reservations. The existing offline brain queue and Stage 07 speech traits are reused. No dependency changes.

Cloud starts disabled. Configure one provider and two HTTPS 204 targets as described in stage-08.md. Use one dispatcher per database. Ask mode requires an explicit job approval. Only rate-limit rejections retry automatically. Interrupted or ambiguous requests are surfaced as unknown. Completion and one notification are atomic in SQLite. A stable Android tag handles replay after a lost acknowledgement. Workspaces are ephemeral with optional read-only snapshots. See QUESTIONS.md for decisions.

Ten focused host tests and scripts/check.sh passed, including the canary scan. Live provider billing, device TLS, captive portals, mobile latency and Android tag replacement are unverified. See device-checklist.md and metrics.md. Keep the vault boundary and default-off controls intact. Stage 09 untouched.

## Stage 10 · Android control
Added jarvis-android, bounded Android Proc execution, owner-only device commands and common phrases, risk checks, dry runs, single-use confirmation, volume and brightness undo, local doctor probes and a scheduler notification adapter. The existing libc workspace dependency supplies nonblocking pipe flags without a new runtime. See stage-10.md for commands and limits.

The router suggests anchored actions only. Direct local requests alone can execute. Notifications use fixed text, screenshots are private and create-only, and no root escalation is attempted. Calls and SMS remain unavailable. The scheduler must select the adapter when running. Five host tests use representative responses. Real Android 11 recordings, permission checks, ROM-specific syntax and performance remain open in device-checklist.md. Do not infer capability from host tests or command help. Stage 11 untouched.

Host scripts/check.sh passed with loopback access, including the secret canary and licenses. jarvis-core passed cargo check for both Android ARM targets. No device execution.

## Repository security review · 2026-12-14

[Evidence and residual risks](security-review-current.md) cover all seven audit areas. Fixed decoded cloud tool arguments entering follow-up prompts and Telegram polling with a token subsequently stored in the vault. Both host regressions failed before repair and passed afterward. scripts/check.sh passed including the canary and licenses. Separate cargo audit found no advisories affecting 136 locked dependencies. No dependency changes. Android crash and notification checks remain deferred. A vault overlap suspends Telegram polling including pending deletes.

## Stage 09 MCP
Implemented the authenticated stdio and Streamable HTTP server, 12 tools, recent memory resource, bounded audit, external registry, subprocess and HTTPS clients, local router and cloud agent bridge. See stage-09.md for scopes, transport limits and commands. No new Rust dependencies. Local owner confirmation or explicit per-tool preapproval gates external side effects. Cloud access is separately opt-in. Reveal requires scoped local stdio plus confirmation and PIN. Cancellation is best effort for synchronous calls. Emergency lookup uses the existing pack.

Host MCP scope, malicious-output and offline tests passed. Python MCP SDK 2.3.0 exercised both transports and a laptop subprocess fixture. Live third-party HTTPS interoperability, native phone execution and two-client RSS remain unmeasured. Next session should read stage-09.md and device-checklist.md. Existing later-stage work was left in place. No Stage 10 work in this session.

Final host scripts/check.sh passed with loopback access, including lint, tests, licenses and canary scan.

## Stage 11 handoff
Manual address pairing with single-use code and mutual certificate pins, local revocation, per-request heartbeat, placement and local retry implemented in jarvis-services. Use the opt-in Cluster adapter or primary daemon pipe. Existing standalone callers remain local. B has no user database. Only explicitly transferable inference may leave A. Tier 2 requires benchmark approval and hard offline chat. No promotion or Stage 12 work.

scripts/check.sh passed including canary. ci/cluster.sh passed with two containers, synthetic embeddings, unpaired, wrong and expired certificate rejection, replay rejection, sensitive locality and mid-call B death. Real model performance, device health probes and two-phone testing remain open. See docs/stage-11.md and device-checklist.md.

## Stage 12 handoff
Implemented owner-scoped Supabase migration and Storage, gateway CLI, resumable encrypted checkpoints, recovery drill, mailbox polling with bounded Realtime wake-up, client-side chunk search and an optional selected pgvector mirror. scripts/check.sh passed including canary and licenses. Local Docker acceptance passed after restarting the scratch Kong proxy following a reset. CI has a separate backup workflow. See stage-12.md for exact commands, assumptions and retention.

The ID-only journal is checked against authenticated final row images. The encryption opt-out applies only to selected search data. Only status and snapshot commands are enabled. A scheduler must invoke sync and supply a current user JWT. No automatic token renewal, remote history pruning, continuous subscription or multiwriter merge. Browser logic tested under Node, interactive UI and real device measurements outstanding. See QUESTIONS.md and device-checklist.md. Stage 13 has not started.

## Stage 13 handoff
Next.js owner dashboard, RLS migration, authenticated encryption, production CSP, Playwright fake agent, and Lighthouse checks added. scripts/check.sh passed including the vault canary. Run dashboard/verify.sh separately from inside dashboard with disposable local Supabase fixtures per docs/stage-13.md.

Stage 12 devices, heartbeats and snapshots are readable. Other panels and edit requests depend on the new encrypted report and mailbox contract. Only a fake agent implements that contract so far. No production phone integration, hosted deployment, direct mode or automatic local vault provisioning. Keep API reveal denied. See QUESTIONS.md and device-checklist.md before connecting real data. No Stage 14 work.
Production build and Playwright passed on local Supabase with two accounts, including pending and result, RLS, XSS and local PIN checks. Lighthouse scores are in metrics.md. Test account tokens expire, so use fresh fixtures for later runs.

## Repository security audit through Stage 14
Reviewed 52363a5 across all seven requested areas in docs/security-review-current.md. Fixed high-risk crash dump exposure in backup/restore and storage CLI using shared fail-closed controls. Restore regression failed before and passed after. scripts/check.sh passed including canary with loopback access. npm audit clean. RustSec flagged nine transitive heapless warnings via faster-hex. Track upstream, review MCP preapprovals and dashboard response bounds, and verify Android crash collection per device checklist. No stage advanced.

### Stage 14 synthetic coverage follow-up

Expanded the generator to 100 split-disjoint families across four tasks, added --report and covered all 12 routes equally. Reader missing rate is 30%. Extractor no-fact evaluation now handles NOT_FOUND. Categories stay in family metadata as described in QUESTIONS.md. Rust schemas and runtime admission are unchanged. Full report, training unit tests and scripts/check.sh including the canary passed. Regenerate data before retraining. No adapter training or device measurements in this change.

### Stage 14 dataset quality fixes

Router now combines 30 constructions per tool with standalone fragments across ten domains. Reader values are shuffled before assigning names. The smallest Wi-Fi value was correct on 101 of 280 answerable pages in the generated bundle. Each split contains 150 birthday dates, with correction and document scenarios held out for dev and test. Five training tests passed. Updated the local bundle and checker, which now counts literal NOT_FOUND separately. Validated all 23,000 installed rows. No retraining or runtime changes.

### Stage 14 unattended Kaggle and dev exam

Added scripts/kaggle_train.sh and scripts/exam.sh, offline workflow tests, fp16 smoke/full trainer options, dev-only verification and a ranked dev report. The controller saves the active version for retries and stages only allowlisted bundle files. Synced the local bundle trainer. The exam prints a conditional packaging command only after both dev passes meet all four gates. Final test authorization remains separate. See docs/training-runbook.md and QUESTIONS.md.

Verified the local bundle including checkdata, both dry runs, 19 training tests with offline CLI/server doubles, ShellCheck and scripts/check.sh including the canary. No Kaggle submission, real model exam, test evaluation, packaging or device work. Real Kaggle permissions, mount layout, quota, checkpoint recovery and training performance remain unmeasured.

Stage 14 first upload — Kaggle returned 403 on missing dataset metadata. The controller now checks the authenticated owner search and permits private creation only on an explicit empty result. Read-only preflight passed and all 21 training tests passed. No upload or job submitted.

Stage 14 dataset versioning — Confirmed private status through read-only CLI metadata under info.isPrivate. Accept nested or flat explicit true, reject conflicting flags. All 16 workflow tests passed. The current Stage 15 SQLite changes blocked two schema tests, so all 21 tests and bundle verification were also run successfully against isolated committed Rust sources. No upload or GPU submission.

Recheck — The concurrent Rust build issue cleared. All 21 tests and the full bundle preflight now pass in the current checkout.

### Stage 15 — ingestion
Implemented laptop adapters, normalization, threading, temporal resolution, deduplication, entity rules, private candidate review, resumable embedding and v1 bundle publication. Storage CLI verifies and merges chunks transactionally with existing FTS and oplog triggers. See docs/ingestion.md for commands. The acceptance fixtures, 50k local run, 10k constrained import and scripts/check.sh including canary passed. See docs/metrics.md for measurements.
Keep private candidate data on the laptop. Approvals record owner decisions only. Use trusted transfer and matching local embedding profiles. No owner corpus was processed. Real embedding performance, Android import and own-data evaluation are pending in docs/device-checklist.md. Stage 16 untouched.

## Stage 16 — packaging and host verification, 2026-12-14

Built API 28 aarch64 and armv7 archives with pinned native sources, release profiles and diagnostics, manifest, SBOM, model fetch/resume, service.d install and uninstall. See OPERATIONS.md and SECURITY.md. No new Rust dependencies. ARMv7 uses NEON with llamafile disabled because upstream FP16 intrinsics failed to compile. S1 is opt-in, no automatic model downloads. Use 25 MB for size and idle RSS and 1 MiB fitted soak growth provisionally, as recorded in QUESTIONS.md.

Repository gate including canary and model downloader passed. Release workspace tests passed (90 plus the three ignored tests run separately with existing local fixtures). RustSec returned the same nine heapless warnings tracked in security-review-current.md. Both QEMU BusyBox installer tests passed with host binaries and Android command substitutes. Accelerated 10k persistence test passed. No real phone or full Android emulator result.

Pending for Stage 16 sign-off: run the full 24-hour soak and verify delivery separately, test both packages on Android with Magisk and the §20 checklist, measure Q4_K_M/Q4_0/Q5_K_M before choosing, and verify clean-machine reproducibility. The CLI wake lock covers foreground commands only. External capability checks remain manual where probes would require contact or credentials. Use service.d directly, no optional module zip. No Stage 17 work.

The full soak started as user unit jarvis-stage16-soak.service and was confirmed active. Inspect target/stage16-soak.log and the unit journal for completion before rerunning. Two builds with the same cache produced identical archive checksums.

### Repository security review after Stage 16

Reviewed 4cd5cb8 across all seven requested areas in docs/security-review-current.md. Fixed one high finding by restricting cloud MCP to discovery and owner-classified reads even when a local tool is preapproved. The regression failed before enforcement and passed afterward. scripts/check.sh passed with loopback access including licenses and canary. Cached RustSec data reported nine heapless warnings via faster-hex. Track upstream, browser response limits, tool classifications and the existing phone crash checks. No new dependencies or stage advancement.

### GitHub documentation — 2026-12-14

Replaced the build-kit README and added [the connection and flow guide](how-it-works.md). Verified gateway status and doctor in a temporary private directory on Linux using an ephemeral loopback port. scripts/check.sh passed with loopback access, including the canary. The Stage 16 soak was active at review. Check its final result and the outstanding Android, delivery, quantisation and reproducibility checks before sign-off. No runtime changes.
