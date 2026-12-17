//! Integration test: proves the approved public API is nameable from an external
//! crate (R-08 / D-07 positive visibility check).
//!
//! This file is compiled as a separate crate against `cosmos_player`, so every
//! path here is resolved through the crate's public re-exports.

use cosmos_player::{
    ArtworkData, BackendId, BackendInfo, BackendVersion, CapabilityStatus, CommandError,
    EventSubscription, HeaderError, MediaLocation, MediaMetadata, MediaSource, MediaTrack,
    OperationError, OperationHandle, OperationId, OperationResult, Platform, Player,
    PlayerCapabilities, PlayerConfig, PlayerCreationError, PlayerError, PlayerEvent,
    PlayerProperty, PlayerState, PropertySubscription, PropertyValue, SubscriptionError,
    TimeoutScope, TrackId, UnknownReason, UnsupportedReason,
};
use std::fmt::Display;
use std::path::PathBuf;
use std::time::Duration;

fn assert_send_sync<T: Send + Sync>() {}
fn assert_display<T: Display>() {}

#[test]
fn public_exports_are_nameable_externally() {
    assert_send_sync::<Player>();

    let _config = PlayerConfig::default()
        .with_max_attempts(1)
        .with_retry_delay(Duration::from_secs(1))
        .with_max_retry_delay(Duration::from_secs(1))
        .with_connect_timeout(Duration::from_secs(1))
        .with_read_timeout(Duration::from_secs(1))
        .with_attempt_timeout(Duration::from_secs(1))
        .with_operation_timeout(Duration::from_secs(1))
        .with_max_parallel_http_requests(1)
        .with_max_parallel_native_calls(1);

    assert_send_sync::<CommandError>();
    assert_send_sync::<HeaderError>();
    assert_send_sync::<PlayerCreationError>();
    assert_send_sync::<PlayerError>();
    assert_send_sync::<Platform>();
    // Platform: Display is public and uses stable lowercase values (§8.2).
    assert_eq!(format!("{}", Platform::MacOS), "macos");
    assert_eq!(format!("{}", Platform::IOS), "ios");
    assert_eq!(format!("{}", Platform::TvOS), "tvos");
    assert_eq!(format!("{}", Platform::Unknown), "unknown");
    assert_send_sync::<TimeoutScope>();
    assert_send_sync::<OperationError>();

    let _ = PlayerState::Idle;
    let _ = PlayerProperty::State;
    let _ = PropertyValue::State(PlayerState::Idle);
    let _ = PlayerCapabilities::default();
    let _ = CapabilityStatus::Supported;
    let _ = CapabilityStatus::Unsupported(UnsupportedReason::NotSupported);
    let _ = UnknownReason::NotYetInitialized;
    // BackendId has a private field and no public constructor (D-06 / D-08);
    // BackendInfo fields are private with read-only getters (D-08).
    // Name references only.
    assert_send_sync::<BackendId>();
    assert_send_sync::<BackendInfo>();
    assert_send_sync::<BackendVersion>();
    let _ = PlayerEvent::PlaybackEnded;
    let _ = OperationResult::Completed;

    let _ = MediaLocation::File(PathBuf::from("/tmp/file.mp3"));
    let source = MediaSource::new(MediaLocation::File(PathBuf::from("/tmp/file.mp3")));
    let _ = source.with_header("X-Test", "value");

    // MediaMetadata::duration is std::time::Duration (R-01 / spec §10.1, §11).
    let _metadata: MediaMetadata = MediaMetadata {
        duration: Some(Duration::from_millis(1500)),
        ..Default::default()
    };

    let _ = ArtworkData {
        data: bytes::Bytes::from_static(b""),
        mime_type: None,
    };
    // TrackId(pub String) is spec-approved (§11); the field stays public.
    let _ = TrackId("track-1".to_string());
    let _ = MediaTrack {
        id: TrackId("track-1".to_string()),
        language: None,
        title: None,
        is_default: true,
    };

    assert_send_sync::<OperationId>();
    // OperationId: Display is kept (D-09) for operation correlation in
    // logs and events. BackendId has no Display impl (D-09).
    assert_display::<OperationId>();
    assert_send_sync::<OperationHandle>();
    assert_send_sync::<PropertySubscription>();
    assert_send_sync::<EventSubscription>();
    assert_send_sync::<SubscriptionError>();
}
