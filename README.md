# Jarvis-Core

An offline-first personal assistant in Rust for a rooted Samsung Galaxy A10 with 2 GB of RAM running LineageOS 18.1.

Jarvis keeps personal records in SQLite on the phone. You can look up a saved fact, manage reminders or check the device without a cloud account. Rules handle exact answers. If Jarvis can't find the requested value, it says so. A separate vault keeps secrets out of model prompts.

**Status — Stage 16, release validation in progress.** Both ARM64 and ARMv7 packages have been built. Host tests and QEMU installer exercises are recorded in [metrics](docs/metrics.md). The 24-hour soak, delivery checks, Android and Magisk validation, model comparison and a clean-machine rebuild still need sign-off. Treat this as an experimental build.

[Explore the connection map and flowcharts](docs/how-it-works.md) · [Read the progress log](docs/PROGRESS.md) · [Check device readiness](docs/device-checklist.md)

## Try it on Linux

Use stable Rust, Cargo and a native C toolchain. From the repository root, build the gateway and start it in a fresh private directory. No phone or model weights are needed for this check.

```bash
cargo build --locked -p jarvis-gateway --bin jarvis
bin="$PWD/target/debug/jarvis"
work=$(mktemp -d)
printf 'Working directory is %s\n' "$work"
(cd "$work" && "$bin" serve)
```

In a second terminal at the repository root, substitute the printed directory below.

```bash
bin="$PWD/target/debug/jarvis"
cd /path/printed/above
"$bin" status
"$bin" doctor
```

Both commands contact the running gateway through its private socket. Stop the server with Ctrl+C. The directory retains its databases. Keep it private and use synthetic data while testing.

## Choose what to connect

| Goal | Guide |
| --- | --- |
| Use the CLI, HTTP API or Telegram | [Gateway](docs/stage-06.md) · [OpenAPI](docs/openapi.json) |
| Add voice or device commands | [Voice](docs/stage-07.md) · [Android](docs/stage-10.md) |
| Run model services or pair another node | [Supervisor](docs/stage-04.md) · [Cluster](docs/stage-11.md) |
| Enable cloud requests or connect tools | [Cloud policy](docs/stage-08.md) · [MCP](docs/stage-09.md) |
| Import records, back up or restore | [Ingestion](docs/ingestion.md) · [Recovery](docs/stage-12.md) · [Dashboard](docs/stage-13.md) |
| Build and install Android packages | [Operations](docs/OPERATIONS.md) |

## Privacy and development

The local socket grants owner privileges. Keep LAN access off unless an encrypted network protects HTTP traffic. Cloud requests start disabled. Optional search uploads can expose selected plaintext. Read the [security notes](docs/SECURITY.md) and [latest review](docs/security-review-current.md) before connecting real accounts.

The Rust workspace lives in [crates](crates). Python tools run on the laptop. Start with the [specification](docs/spec/JARVIS_CORE_SPEC.md) and [contributor instructions](AGENTS.md). Run `scripts/check.sh` before submitting changes. The tests need local loopback access.
