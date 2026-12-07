//! The desktop: the system's threads, the disk.

/// Where this runs, for the title bar's remote menu.
pub fn host_label() -> &'static str {
    "This computer"
}

/// Compute threads for the project's runtime: one per core, less one for the window.
pub fn compute_workers() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(1).max(1))
}
