# Device checklist (deferred checks)
(Agents append items per stage. Final run order is in spec Section 20.)

## Stage 00
- [ ] Run tools/probe.sh on the A10 in the intended execution context. Review the JSON for private identifiers before committing it as `docs/probe/a10-<serial>.json`. Update docs/assumptions.md for A1–A14 using actual evidence.
- [ ] Confirm ABI selection, executable paths, root and SELinux service permissions, cgroups, memory after boot, swap, CPU topology, battery and thermal readings. Test input keys, playback and capture in practice.
- [ ] Repeat with an approved HTTPS target, a cooperating LAN peer and a large non-sensitive local file. Verify sustained cold reads separately.
- [ ] Re-measure the baseline and each available §5 service on the A10. Check actual native builds and instruction compatibility before deployment.
