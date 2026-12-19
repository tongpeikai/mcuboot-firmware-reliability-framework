# MCUboot Firmware Reliability Framework

Lightweight, host-simulation diagnostics for MCUboot firmware upgrades. This is a secondary-development project built on the upstream MCUboot source tree; it does not replace authentication, anti-rollback, or recovery logic.

## Measured results

The following values are taken directly from [`benchmark/results.csv`](benchmark/results.csv) and [`benchmark/resources.csv`](benchmark/resources.csv):

- Host Simulation image size: **65,536 bytes**.
- Simulated Flash traffic: **48 reads, 32 writes, 32 erases**.
- Write amplification: **2.0×**.
- Deterministic recovery matrix: **32/32 cases, 100% recovery**.
- Host preflight/replay benchmark: **P50/P95 4 ns / 4 ns**; executable size **195,584 bytes**.

These are Host Simulation results, not measurements from physical MCU hardware. The timing value measures the lightweight diagnostic model and should not be interpreted as Flash or boot latency on a device.

## Independent contributions

1. Boot Decision Tracer — bounded stage/outcome observations around the real simulator `boot_go` call.
2. Flash I/O Profiler — per-device read/write/erase counters from `SimFlash`.
3. Firmware Upgrade Preflight — read-only image, slot, trailer-reservation and alignment checks.
4. Swap State Inspector — read-only trailer-state classification using simulator verification rules.
5. Deterministic Fault Replay — reproducible operation IDs and a 32-case simulator recovery matrix.
6. Upgrade Cost Estimator — resource estimates with conversion from measured simulator `FlashStats`.
7. Resource Regression Guard — configurable timing, text and BSS budget gate.

Run the independent host tool:

```text
cargo test -p mcuboot-reliability
cargo run -p mcuboot-reliability
```

Run the MCUboot simulator integration suite on Windows with the existing LLVM installation:

```powershell
$env:CC='C:\Program Files\LLVM\bin\clang-cl.exe'
$env:CXX=$env:CC
cargo test -p bootsim
```

The suite includes the real `SimFlash` profiler hook, a four-stage `boot_go` trace observation, and a 32-case interrupted-write/status recovery matrix.

The framework adds no third-party dependency. It reuses the existing MCUboot Rust/C simulator and requires no development board.

## Source and license

The original source is an MCUboot upstream source snapshot. The upstream Apache-2.0 license and notices are retained in [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE). This directory did not contain Git metadata before publication, so no upstream commit history is claimed or reconstructed.

See [`ARCHITECTURE.md`](ARCHITECTURE.md), [`EXPERIMENT_REPORT.md`](EXPERIMENT_REPORT.md), [`CHANGELOG.md`](CHANGELOG.md), and [`RELEASE_NOTES.md`](RELEASE_NOTES.md).
