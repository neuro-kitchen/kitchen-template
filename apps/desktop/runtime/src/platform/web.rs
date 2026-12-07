//! A browser tab: web workers, the files the user picks.

/// Where this runs, for the title bar's remote menu.
pub fn host_label() -> &'static str {
    "This browser"
}

/// Compute threads: the page computes in its engine worker or on its server.
pub fn compute_workers() -> usize {
    1
}
