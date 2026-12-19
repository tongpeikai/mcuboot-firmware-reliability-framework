# MCUboot Firmware Reliability Framework

The `reliability` crate is an independent, host-side diagnostic layer. It is read-only with respect to boot metadata and does not replace image authentication, anti-rollback, or recovery. It provides bounded decision events, flash accounting data structures, layout preflight, trailer-state inspection, deterministic fault-case descriptors, cost estimation, and budget gates.

The existing `sim` crate remains the source of truth for MCUboot boot/swap semantics and its upstream integration tests. The new layer consumes simulator observations; it does not change the boot decision.

## Scope

Host Simulation only. No claim is made about physical flash latency, endurance, or a particular MCU configuration.
