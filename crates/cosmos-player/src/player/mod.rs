// Module: player
// See C0-02 for implementation, C1-task-07 for PlayerInner with all internal components

mod facade;
mod inner;

pub use facade::Player;
pub(crate) use inner::PlayerInner;
