# Metrics
(Measured numbers only. Replace every estimate from spec Section 5 here.)

## Stage 00 laptop

The x86_64 release no-op process recorded **1,832 KiB and 1,912 KiB peak RSS** in two Docker runs with a 900 MiB memory limit, two CPUs and read-only root. Measured with Linux wait4 via `ci/limits.sh target/release/noop`. To be re-measured on device. The result covers process startup and may include launcher overhead.

No service RSS measurements yet. The §5 estimates for jarvisd, chat, embedding, STT, espeak-ng and Piper remain estimates until the actual binaries and workloads exist. Measure each on the laptop first and repeat on device. Post-boot Android memory needs a real boot. A container limit cannot measure it.

## Stage 01
Laptop x86_64 debug CLI, empty schema v1 after close, measured with stat. Both jarvis.db and its VACUUM INTO snapshot were 249,856 bytes each, mode 0600. This excludes transient WAL/SHM files. The 4 MiB page cache is a configured target. Actual cache use and eMMC latency remain unmeasured.
