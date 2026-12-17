// Module: player
// See C0-02 for implementation

mod facade;

pub use facade::Player;

/// Internal player state container (engine boundary).
/// This type is private and will hold the engine, executor, and backend state.
#[allow(dead_code)]
pub(crate) struct PlayerInner;
