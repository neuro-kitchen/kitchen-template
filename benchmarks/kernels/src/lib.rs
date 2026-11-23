//! Shared helpers of the kernel benchmarks (`tests/bench/`).

/// Gigabytes per second for `bytes` moved in `seconds`.
pub fn gb_per_s(bytes: usize, seconds: f64) -> f64 {
    bytes as f64 / seconds / 1e9
}
