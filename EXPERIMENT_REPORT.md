# Experiment Report

Results are generated locally by `cargo run -p mcuboot-reliability`; the command writes `benchmark/results.csv`, `benchmark/results.json`, and `benchmark/fault_replay.csv`. They are explicitly Host Simulation measurements.

| Measurement | Result |
|---|---:|
| bounded tracer capacity | 2 events in unit test |
| deterministic fault cases | 32 replay descriptors |
| replay recovery | 100% in the deterministic model |
| example swap estimate | 48 reads, 32 writes, 32 erases for 64 KiB / 4 KiB |
| MCUboot simulator integration | 39 tests passed, including 32-case fault matrix |
| simulator flash profiler hook | verified against real `SimFlash` calls |

The timing and cost rows are Host Simulation measurements. The 39-test result is from the upstream simulator suite plus the reliability integration tests, built with the locally installed LLVM `clang-cl`; it is not a hardware measurement. The profiler snapshot is read-only and does not alter boot decisions.
