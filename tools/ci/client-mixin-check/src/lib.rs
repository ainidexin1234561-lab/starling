//! Its mixins (`src/mixins/`) are compiled into copies of the client functions they patch.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

#[derive(Default)]
struct Mod;

#[mod_api::sunrise_mod]
impl mod_api::Hooks for Mod {}

static SEEN: AtomicU32 = AtomicU32::new(0);
/// Says once that a mixin ran.
pub fn note(bit: u32, what: &str) {
    if SEEN.fetch_or(bit, Relaxed) & bit == 0 {
        eprintln!("client mixin check: {what} ran");
    }
}
