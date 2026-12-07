//! The clock behind the optional timing metrics.
//!
//! `std::time::Instant::now()` panics on `wasm32-unknown-unknown`, which has no
//! clock without a host API, so every render panicked in the browser. On that
//! target this clock always reads zero instead. The timings are diagnostics
//! only: nothing in parsing, layout or rendering depends on them.

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
pub(crate) use std::time::Instant;

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
#[derive(Clone, Copy, Debug)]
pub(crate) struct Instant;

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
impl Instant {
    pub(crate) fn now() -> Self {
        Instant
    }

    pub(crate) fn elapsed(&self) -> std::time::Duration {
        std::time::Duration::ZERO
    }
}
