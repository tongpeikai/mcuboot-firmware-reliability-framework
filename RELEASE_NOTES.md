# MCUboot Firmware Reliability Framework v1.0.0

## Highlights

- Added bounded boot decision tracing and simulator-side stage observation.
- Added real `SimFlash` I/O counters and per-device statistics.
- Added read-only upgrade preflight and trailer-based swap inspection.
- Added deterministic fault replay descriptors and a 32-case MCUboot simulator recovery matrix.
- Added upgrade cost estimation, resource regression budgets, CSV/JSON benchmark output, and lightweight CI.

## Verification

- `mcuboot-reliability`: 6 tests passed.
- `simflash`: 7 tests passed.
- `bootsim`: 39 tests passed.
- Host Simulation measurements: 65,536-byte image, 48 reads, 32 writes, 32 erases, 2.0× write amplification, 32/32 recovery.
- No physical MCU hardware testing is claimed.

## Provenance and security

This release is based on an MCUboot upstream source snapshot and retains the upstream Apache-2.0 license and notices. No upstream commit history is fabricated. The framework does not weaken image signature verification, anti-rollback checks, or power-loss recovery semantics.
