// Module: player::facade
// See C0-02 for implementation

use std::sync::Arc;

/// The public black-box facade for CosmosPlayer.
///
/// `Player` is the public API surface. It wraps a private `PlayerInner` which
/// holds the engine, executor, and backend state. The `Engine` implementation
/// remains private to this crate (§2.1 of the architecture specification).
///
/// `Player` satisfies `Send + Sync`, guaranteed by synchronized internal state,
/// not by `unsafe` (§2.2).
pub struct Player {
    // C1 handoff: remove this `#[expect(dead_code)]` when `Player::new` or
    // other C1 code first reads `inner`; an unfulfilled expectation fails
    // `-D warnings` builds.
    #[expect(dead_code)]
    inner: Arc<crate::player::PlayerInner>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn player_is_send_sync() {
        // Compile-time assertion that Player: Send + Sync
        // This verifies the black-box facade can be shared across threads
        assert_send_sync::<Player>();
    }
}
