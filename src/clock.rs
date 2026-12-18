//! The time of day from the system: in a browser the page provides it, since WebAssembly on
//! its own has no clock.

/// Milliseconds since the Unix epoch.
#[cfg(not(target_arch = "wasm32"))]
pub fn unix_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Milliseconds since the Unix epoch.
#[cfg(target_arch = "wasm32")]
pub fn unix_ms() -> u64 {
    #[link(wasm_import_module = "env")]
    unsafe extern "C" {
        /// `Date.now()`, from the page.
        fn c2q_now_ms() -> f64;
    }
    // SAFETY: a plain function the page provides, with no arguments and no memory access.
    let ms = unsafe { c2q_now_ms() };
    if ms.is_finite() && ms > 0.0 {
        ms as u64
    } else {
        0
    }
}

/// Seconds since the Unix epoch.
pub fn unix_secs() -> u64 {
    unix_ms() / 1000
}
