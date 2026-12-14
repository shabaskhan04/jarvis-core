# Repository security audit, 2026-12-14

Reviewed 52363a5 and the changes below through Stage 14. Rust references use gateway/lib.rs for crates/jarvis-gateway/src/lib.rs and likewise for other crates. Host source review and tests cover application boundaries. No phone, live provider, browser penetration test or exhaustive input fuzzing. Earlier findings remain in security-review-2026-12-14.md and security-audit.md.

## High risk fixed

Backup and restore bypassed gateway CLI hardening (gateway/bin/jarvis.rs:18–27). The storage utility opened the database directly (storage/bin/jarvis.rs:6–12). Inherited dump settings could expose decrypted snapshots, vault records and recovery credentials after a crash. Both now fail closed before opening data, using the same Linux controls as the gateway (gateway/backup.rs:255–257, gateway/cli.rs:120, storage/bin/jarvis.rs:7, core/lib.rs:77–91). The isolated restore regression at gateway/cli.rs:275–299 failed before the fix with dumpability enabled and passed afterward. It checks PR_GET_DUMPABLE and the hard core limit even when configuration fails. This does not protect against root, external processes, Android-specific crash collectors or previously saved dumps.

## 1. Vault disclosure

* No direct vault-to-log, trace or error flow found. Gateway reports fixed errors and numeric audit results (gateway/bin/jarvis.rs:21–39, gateway/telegram.rs:44–45,114–116, gateway/mcp/client.rs:258–270). Secret masks Debug and Display (core/lib.rs:24–33). **Plaintext exists** in authorized local replies, including MCP (gateway/lib.rs:498–510, gateway/mcp.rs:128,190–210). Those JSON values are printable, and a client could log or forward them to a model. Keep reveal clients trusted. No automatic model forwarding found.
* Sensitive messages use placeholders. Public insert triggers reject matching bytes, and vault writes scrub earlier matching messages (storage/lib.rs:224–233,286–292,368–376, storage/archive.rs:55–77). Oplog triggers record metadata (storage/lib.rs:105–112). Sync seals snapshots and row payloads (storage/sync.rs:94–106,166,231–240). Optional plaintext search uses selected public tables and checks serialized rows (storage/sync.rs:523–556, gateway/backup.rs:293–302). Previously uploaded public data cannot be recalled by later vault insertion.
* Prompt and provider checks cover decoded input and serialized requests (brain/lib.rs:322–354, gateway/cloud/mod.rs:221–246). Scheduled notifications check at enqueue and delivery (storage/scheduler.rs:69–76,126–130). Telegram requests local confirmation (gateway/telegram.rs:110–128). No direct plaintext vault flow found to these sinks. Exact byte matching cannot establish provenance of transformed or split data. Public speech APIs rely on caller classification (voice/lib.rs:363–402). Encrypted backups leave the device. The canary test only covers scanned files and captured logs (scripts/check.sh:24–39).

## 2. External inputs

Validation is partial. Telegram checks IDs, owner, chat and file paths (gateway/telegram.rs:53–110,185–212). HTTP caps concurrent work and body reads and parses route fields (gateway/lib.rs:284–308,366–430). MCP checks JSON-RPC shape, scopes, arguments, response sizes and secrets (gateway/mcp.rs:25–55,109–145, gateway/mcp/client.rs:38–105,192–225,241–256). External tool arguments have no universal per-tool semantic schema. Ogg/Opus marker checks delegate full decoding to bounded ffmpeg (voice/lib.rs:173–208). Time input has a 128-byte cap and grammar checks (storage/time.rs:55–78,132–161). Model JSON checks depend on the action below. None of these establishes complete rejection of malformed data.

## 3. Model authority

Router parsing and user intent checks precede dispatch (brain/router.rs:44–56, brain/lib.rs:175–232). Reader text stays data (brain/lib.rs:395–473). Free prose has no general factual validator. Tool results can influence later model calls (gateway/cloud/agent.rs:96–124). **Preapproved actions remain possible** on cloud-enabled MCP servers. Each call still checks configured risk and confirmation or preapproval (gateway/cloud/mod.rs:321–348, gateway/mcp/client.rs:19–35,272–300). A malicious result could steer use of existing authority. No evidence it can grant itself authority. Treat registry permissions, especially preapproved writes, as trusted. Voice confirmation relies on transcript input (gateway/voice.rs:16–69), which does not establish speaker identity.

## 4. Credentials

Telegram PINs use salted Argon2id with library digest verification and escalating 30–3840 second lockouts (gateway/telegram.rs:5–45). Random 32-byte bearer tokens use SHA-256 and SQLite lookup with 60 requests per minute per valid token (gateway/lib.rs:131–139,189–222). No constant-time SQL guarantee or invalid-token lockout. Dashboard vault unlocking derives a key locally from passphrase and PIN (dashboard/app/crypto.ts:5–16, vault.tsx:78–90). Offline guesses have no server lockout. Supabase bearer credentials must remain usable in memory (gateway/backup.rs:70–75).

## 5. Network limits

No universal guarantee. Cloud, Telegram, remote MCP, public voice and backup use deadlines, bounded response reads and rustls with bundled roots (gateway/cloud/http.rs:13–32,91–122, gateway/telegram.rs:185–245,392–400, gateway/mcp/client.rs:192–225,294–301, voice/lib.rs:363–385, gateway/backup.rs:53–125, gateway/Cargo.toml:22–23, voice/Cargo.toml:10–11). Request limits vary, particularly public speech. Loopback model HTTP and local Supabase use plaintext (services/clients.rs:10–39,57–146, gateway/backup.rs:57). Realtime uses socket timeouts and bounded WebSocket messages (gateway/backup.rs:420–452). Dashboard fetch has a 15-second deadline but unbounded response.json() and browser trust roots (dashboard/app/dashboard.tsx:56–70). Laptop generation uses urllib and system trust (training/gen_dataset.py:35–46).

## 6. Coding runner

No host path traversal, symlink resolution or shell dispatch found in the virtual workspace. Single-component ASCII filenames, immutable snapshots, write quotas and simulated ls/wc restrict operations (gateway/cloud/agent.rs:1–61,96–116). The separate MCP stdio launcher executes configured host programs with cleared environment (gateway/mcp/client.rs:129–155). It is outside this sandbox.

## 7. Dependencies and proof

No additions. SQLite and bundled jiff timezone data support offline storage and time parsing. Argon2, XChaCha20-Poly1305 and ring support key derivation, encryption and authentication (storage/Cargo.toml:8–16). Axum, Tokio, Hyper, ureq, rustls and tungstenite provide gateway HTTP, TLS and realtime transport (gateway/Cargo.toml:7–26). Dashboard Next/React and Noble provide UI and local cryptography (dashboard/package.json:10–18). Transformers, PEFT, Accelerate and GGUF support laptop training and export (training/requirements.txt:1–6).

RustSec scanned 162 locked dependencies and returned nine unsoundness warnings for heapless 0.8.0 (RUSTSEC-2026-0574 through 0582). cargo tree shows faster-hex 0.10.1 with alloc enabled. Jarvis uses hex conversion (gateway/backup.rs:41,217). No affected collection operations identified in these calls. Track upstream updates. Dashboard npm audit reported zero vulnerabilities. Python and native system tools were not advisory-scanned. scripts/check.sh passed including licenses and canary after allowing loopback tests.
