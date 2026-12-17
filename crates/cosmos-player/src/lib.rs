//! CosmosPlayer is a Rust media playback library.
//!
//! See `docs/Architecture/CosmosPlayer_Architecture_and_API.md` for the full specification.
//!
//! The public API surface is limited to the re-exports below. `Player` is the
//! public black-box entry point; `PlayerInner` and all internal machinery
//! (engine, control executor, admission gate, backends, message enums,
//! generation counters) remain private and are never re-exported
//! (§2.1, §17 of the architecture specification).

mod config;
mod error;
mod operations;
mod player;
mod source;
mod types;

// Re-exports for the approved public API surface (C0-ImplementationPlan §6.1).
//
// The metadata/track types are declared in the `source` module (not `types`),
// so they are re-exported from `source`. `Duration` (std::time::Duration) and
// `PathBuf` (std::path::PathBuf) appear in public signatures but are
// standard-library types used directly, not re-exported. `Url` (url::Url) and
// `Bytes` (bytes::Bytes) are external types used in public signatures.
pub use config::PlayerConfig;
pub use error::{
    CommandError, HeaderError, OperationError, Platform, PlayerCreationError, PlayerError,
    TimeoutScope,
};
pub use operations::{OperationHandle, OperationId};
pub use player::Player;
pub use source::{ArtworkData, MediaLocation, MediaMetadata, MediaSource, MediaTrack, TrackId};
pub use types::{
    BackendId, BackendInfo, BackendVersion, CapabilityStatus, EventSubscription, OperationResult,
    PlayerCapabilities, PlayerEvent, PlayerProperty, PlayerState, PropertySubscription,
    PropertyValue, SubscriptionError, UnknownReason, UnsupportedReason,
};

#[cfg(test)]
mod tests {
    use crate::{
        ArtworkData, BackendId, BackendInfo, BackendVersion, CapabilityStatus, CommandError,
        EventSubscription, HeaderError, MediaLocation, MediaMetadata, MediaSource, MediaTrack,
        OperationError, OperationHandle, OperationId, OperationResult, Platform, Player,
        PlayerCapabilities, PlayerConfig, PlayerCreationError, PlayerError, PlayerEvent,
        PlayerProperty, PlayerState, PropertySubscription, PropertyValue, SubscriptionError,
        TimeoutScope, TrackId, UnknownReason, UnsupportedReason,
    };
    use std::path::PathBuf;

    /// Compile-time assertion helper.
    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn player_is_send_sync() {
        // Compile-time assertion that `Player: Send + Sync` (§2.2): the
        // black-box facade can be shared across threads without `unsafe`.
        assert_send_sync::<Player>();
    }

    /// References every public export by name, proving each one is reachable
    /// from the crate root through the `pub use` re-exports.
    #[test]
    fn public_exports_are_reachable() {
        // Player facade (no public constructor; name reference only).
        assert_send_sync::<Player>();
        // Config.
        let _ = PlayerConfig::default();
        // Errors (no public constructors; name references only).
        assert_send_sync::<CommandError>();
        assert_send_sync::<HeaderError>();
        assert_send_sync::<PlayerCreationError>();
        assert_send_sync::<PlayerError>();
        assert_send_sync::<Platform>();
        assert_send_sync::<TimeoutScope>();
        assert_send_sync::<OperationError>();
        // State and property types.
        let _ = PlayerState::Idle;
        let _ = PlayerProperty::State;
        let _ = PropertyValue::State(PlayerState::Idle);
        let _ = PlayerCapabilities::default();
        let _ = CapabilityStatus::Supported;
        let _ = CapabilityStatus::Unsupported(UnsupportedReason::NotSupported);
        let _ = UnknownReason::NotYetInitialized;
        let backend_id = BackendId::new("test");
        assert_eq!(backend_id.to_string(), "test");
        let _ = BackendInfo {
            id: BackendId::new("test"),
            name: "test".into(),
            kind: "test".into(),
            version: BackendVersion {
                major: 0,
                minor: 0,
                patch: 0,
                prerelease: None,
                build_id: None,
            },
        };
        let _ = PlayerEvent::PlaybackEnded;
        let _ = OperationResult::Completed;
        // Source and metadata types.
        let _ = MediaLocation::File(PathBuf::from("/tmp/file.mp3"));
        let _ = MediaSource::new(MediaLocation::File(PathBuf::from("/tmp/file.mp3")));
        let _ = MediaMetadata::default();
        let _ = ArtworkData {
            data: bytes::Bytes::from_static(b""),
            mime_type: None,
        };
        let _ = TrackId("track-1".into());
        let _ = MediaTrack {
            id: TrackId("track-1".into()),
            language: None,
            title: None,
            is_default: true,
        };
        // Operations (no public constructors; name references only).
        assert_send_sync::<OperationId>();
        assert_send_sync::<OperationHandle>();
        // Subscriptions (no public constructors; name references only).
        assert_send_sync::<PropertySubscription>();
        assert_send_sync::<EventSubscription>();
        assert_send_sync::<SubscriptionError>();
    }

    // Negative visibility is enforced by compile-fail tests under
    // `tests/compile_fail.rs` (trybuild, D-07). The positive external
    // nameability check lives in `tests/public_api.rs`.
}
