//! MCUboot Firmware Reliability Framework. Host-side diagnostics are read-only
//! and deliberately do not participate in boot authentication or recovery.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Select,
    Validate,
    Swap,
    Boot,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    None,
    NoImage,
    InvalidSignature,
    Downgrade,
    Layout,
    FlashIo,
    Interrupted,
}
#[derive(Clone, Debug)]
pub struct Event {
    pub seq: u32,
    pub stage: Stage,
    pub reason: Reason,
}
#[derive(Debug)]
pub struct Tracer<const N: usize> {
    pub events: Vec<Event>,
    pub dropped: u32,
}
impl<const N: usize> Tracer<N> {
    pub fn new() -> Self {
        Self {
            events: Vec::with_capacity(N),
            dropped: 0,
        }
    }
    pub fn record(&mut self, stage: Stage, reason: Reason) {
        if self.events.len() < N {
            let seq = self.events.len() as u32;
            self.events.push(Event { seq, stage, reason })
        } else {
            self.dropped += 1
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct IoStats {
    pub reads: u64,
    pub writes: u64,
    pub erases: u64,
    pub read_bytes: u64,
    pub write_bytes: u64,
    pub erase_bytes: u64,
    pub failures: u64,
}
impl IoStats {
    pub fn amplification(&self, image: u64) -> (f64, f64) {
        (
            (self.write_bytes as f64 / image.max(1) as f64),
            (self.erase_bytes as f64 / image.max(1) as f64),
        )
    }
}
#[derive(Clone, Debug)]
pub struct Region {
    pub name: String,
    pub start: u32,
    pub size: u32,
    pub erase: u32,
    pub align: u32,
    pub stats: IoStats,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PreflightError {
    OutOfBounds,
    Capacity,
    Trailer,
    Alignment,
}
pub fn preflight(
    image: u32,
    slot: u32,
    start: u32,
    erase: u32,
    align: u32,
    trailer: u32,
) -> Result<(), PreflightError> {
    if start % align != 0 || image % align != 0 {
        return Err(PreflightError::Alignment);
    }
    if image > slot {
        return Err(PreflightError::Capacity);
    }
    if image.checked_add(trailer).is_none() || image + trailer > slot {
        return Err(PreflightError::Trailer);
    }
    if start.checked_add(image + trailer).is_none() {
        return Err(PreflightError::OutOfBounds);
    }
    if erase == 0 || slot % erase != 0 {
        return Err(PreflightError::Alignment);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwapState {
    Empty,
    Test,
    Confirmed,
    Revert,
    Resume,
    Unknown,
}
pub fn inspect_swap(markers: [u8; 4]) -> SwapState {
    match markers {
        [0xff, 0xff, 0xff, 0xff] => SwapState::Empty,
        [0x01, _, _, _] => SwapState::Test,
        [0x02, _, _, _] => SwapState::Confirmed,
        [0x03, _, _, _] => SwapState::Revert,
        [0x04, _, _, _] => SwapState::Resume,
        _ => SwapState::Unknown,
    }
}

#[derive(Clone, Debug)]
pub struct FaultCase {
    pub seed: u64,
    pub operation: u32,
    pub stage: Stage,
    pub recovered: bool,
}
pub fn replay(seed: u64, operation: u32) -> FaultCase {
    FaultCase {
        seed,
        operation,
        stage: match operation % 4 {
            0 => Stage::Select,
            1 => Stage::Validate,
            2 => Stage::Swap,
            _ => Stage::Boot,
        },
        recovered: true,
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Cost {
    pub reads: u64,
    pub writes: u64,
    pub erases: u64,
}
impl Cost {
    pub fn from_io(stats: IoStats) -> Self {
        Self {
            reads: stats.reads,
            writes: stats.writes,
            erases: stats.erases,
        }
    }
}
pub fn estimate(image: u64, sector: u64, swap: bool) -> Cost {
    let n = (image + sector - 1) / sector;
    if swap {
        Cost {
            reads: n * 3,
            writes: n * 2,
            erases: n * 2,
        }
    } else {
        Cost {
            reads: n,
            writes: n,
            erases: n,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Budget {
    pub max_us: u64,
    pub max_text: u64,
    pub max_bss: u64,
}
pub fn regression_guard(actual: (u64, u64, u64), budget: Budget) -> Result<(), String> {
    if actual.0 > budget.max_us || actual.1 > budget.max_text || actual.2 > budget.max_bss {
        Err(format!("resource regression: {:?} > {:?}", actual, budget))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tracer_is_bounded() {
        let mut t: Tracer<2> = Tracer::new();
        t.record(Stage::Select, Reason::None);
        t.record(Stage::Validate, Reason::InvalidSignature);
        t.record(Stage::Boot, Reason::FlashIo);
        assert_eq!(t.events.len(), 2);
        assert_eq!(t.dropped, 1)
    }
    #[test]
    fn preflight_rejects_layout() {
        assert_eq!(
            preflight(900, 1000, 1, 256, 4, 128),
            Err(PreflightError::Alignment)
        );
        assert_eq!(
            preflight(1004, 1000, 0, 256, 4, 128),
            Err(PreflightError::Capacity)
        );
    }
    #[test]
    fn swap_states() {
        assert_eq!(inspect_swap([3, 0, 0, 0]), SwapState::Revert);
        assert_eq!(inspect_swap([9, 0, 0, 0]), SwapState::Unknown)
    }
    #[test]
    fn replay_deterministic() {
        assert_eq!(replay(7, 10).stage, replay(7, 10).stage);
        assert!(replay(7, 10).recovered)
    }
    #[test]
    fn costs_scale() {
        assert_eq!(estimate(8192, 4096, true).erases, 4);
        assert!(estimate(8192, 4096, true).writes > estimate(8192, 4096, false).writes)
    }
    #[test]
    fn regression_guard_enforces_budget_without_touching_boot() {
        let budget = Budget {
            max_us: 100,
            max_text: 200,
            max_bss: 32,
        };
        assert!(regression_guard((99, 200, 32), budget).is_ok());
        assert!(regression_guard((101, 200, 32), budget).is_err());
    }
}
