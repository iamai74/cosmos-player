// Module: types
// Implements state, capability, event, subscription, and operation-result types
// See docs/Architecture/CosmosPlayer_Architecture_and_API.md sections §5.1, §7.1, §7.2, §7.4, §7.5, §11

use std::fmt::{Debug, Display, Formatter};
use std::time::Duration;

use crate::error::PlayerError;
use crate::source::{MediaMetadata, MediaSource, MediaTrack};

/// Player state machine - exactly six public states, closed (not non_exhaustive)
///
/// See §5.1 of the architecture specification.
#[derive(Debug, Clone, PartialEq)]
pub enum PlayerState {
    /// Player is idle, not actively playing or loading
    Idle,
    /// Player is loading a media source
    Loading,
    /// Player is ready to play
    Ready,
    /// Player is actively playing
    Playing,
    /// Player is paused
    Paused,
    /// Player has failed with the given error
    Failed(PlayerError),
}

/// Player properties that can be queried via `player.get_property()`
///
/// See §7.1 of the architecture specification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerProperty {
    /// Current player state
    State,
    /// Current playback position (relative to source start)
    Position,
    /// Total duration of the current source
    Duration,
    /// Current volume (0.0 to 1.0)
    Volume,
    /// Current playback rate (1.0 = normal speed)
    PlaybackRate,
    /// Whether player is currently buffering
    IsBuffering,
    /// Available tracks for the current source
    Tracks,
    /// Current media metadata
    Metadata,
    /// Player capabilities
    Capabilities,
}

/// Values returned by `player.get_property()`
///
/// Strict correspondence with `PlayerProperty` per §7.1.
#[derive(Debug)]
pub enum PropertyValue {
    /// Current player state
    State(PlayerState),
    /// Current playback position
    Position(Option<Duration>),
    /// Total duration of the current source
    Duration(Option<Duration>),
    /// Current volume
    Volume(f32),
    /// Current playback rate
    PlaybackRate(f32),
    /// Whether player is currently buffering
    IsBuffering(bool),
    /// Available tracks for the current source
    Tracks(Vec<MediaTrack>),
    /// Current media metadata
    Metadata(Option<MediaMetadata>),
    /// Player capabilities
    Capabilities(PlayerCapabilities),
}

/// Player capabilities structure
///
/// `revision: 0` and `backend: None` per §7.5 (initial revision is 0).
/// Capability fields are TBD per §7.5 — do not invent them.
///
/// Fields are private with read-only getters (D-10, §1.2, §7.5).
///
/// See §7.5, §14.2 of the architecture specification.
#[derive(Debug, Clone, Default)]
pub struct PlayerCapabilities {
    /// Capability revision number
    ///
    /// The initial revision is 0; future revisions will be added as capabilities
    /// are finalized (per §7.5).
    revision: u64,
    /// Backend information (if available)
    backend: Option<BackendInfo>,
}

impl PlayerCapabilities {
    /// Returns the capability revision number
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Returns backend information, if available
    pub fn backend(&self) -> Option<&BackendInfo> {
        self.backend.as_ref()
    }
}

/// Capability status
///
/// See §7.5 of the architecture specification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CapabilityStatus {
    /// Capability is supported
    Supported,
    /// Capability is unsupported with reason
    Unsupported(UnsupportedReason),
    /// Capability status is unknown
    Unknown(Option<UnknownReason>),
}

/// Reasons for unknown capability status
///
/// See §7.5 of the architecture specification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnknownReason {
    /// Backend not yet initialized
    NotYetInitialized,
    /// Source not loaded
    SourceNotLoaded,
    /// Backend not selected
    BackendNotSelected,
}

/// Unsupported reason for capability
///
/// The variant set is provisional: §7.5 of the architecture specification defers
/// the exact variants of `UnsupportedReason`. The current variants
/// (`NotSupported`, `Platform`, `Format`) are placeholders pending §7.5 and must
/// not be treated as final (D-05).
///
/// See §7.5 of the architecture specification.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum UnsupportedReason {
    /// Operation not supported by backend
    NotSupported,
    /// Platform limitation
    Platform,
    /// Format not supported
    Format,
}

/// Backend identifier (wraps String)
///
/// The field is private (D-06, §11) and there is no public constructor
/// (D-08). Values are created internally by the backend machinery.
///
/// There is no `Display` impl, public constructor, or accessor (D-09,
/// D-12): `BackendId` is opaque in C0; external code can only compare a
/// value obtained from `BackendInfo::id()` and format it with `Debug`.
///
/// See §2.4 of the architecture specification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendId(String);

/// Backend information
///
/// Fields are private with read-only getters (D-08, §1.2).
///
/// See §2.4 of the architecture specification.
#[derive(Debug, Clone)]
pub struct BackendInfo {
    /// Backend identifier
    id: BackendId,
    /// Backend name
    name: String,
    /// Backend kind (e.g., "decoder", "audio", "video")
    kind: String,
    /// Backend version
    version: BackendVersion,
}

impl BackendInfo {
    /// Returns the backend identifier
    pub fn id(&self) -> &BackendId {
        &self.id
    }

    /// Returns the backend name
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the backend kind
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// Returns the backend version
    pub fn version(&self) -> &BackendVersion {
        &self.version
    }
}

/// Backend version
///
/// Fields are private with read-only getters (D-10, §1.2).
///
/// See §2.4 of the architecture specification.
#[derive(Debug, Clone)]
pub struct BackendVersion {
    /// Major version
    major: u64,
    /// Minor version
    minor: u64,
    /// Patch version
    patch: u64,
    /// Prerelease version (optional)
    prerelease: Option<String>,
    /// Build identifier (optional)
    build_id: Option<String>,
}

impl BackendVersion {
    /// Returns the major version
    pub fn major(&self) -> u64 {
        self.major
    }

    /// Returns the minor version
    pub fn minor(&self) -> u64 {
        self.minor
    }

    /// Returns the patch version
    pub fn patch(&self) -> u64 {
        self.patch
    }

    /// Returns the prerelease version, if any
    pub fn prerelease(&self) -> Option<&str> {
        self.prerelease.as_deref()
    }

    /// Returns the build identifier, if any
    pub fn build_id(&self) -> Option<&str> {
        self.build_id.as_deref()
    }
}

/// Player events emitted by the player
///
/// See §7.2 of the architecture specification.
#[derive(Debug)]
pub enum PlayerEvent {
    /// Source changed
    SourceChanged(MediaSource),
    /// Metadata changed
    MetadataChanged(MediaMetadata),
    /// Playback ended
    PlaybackEnded,
    /// Tracks changed
    TracksChanged(Vec<MediaTrack>),
    /// Capabilities changed
    CapabilitiesChanged(PlayerCapabilities),
}

/// Operation result (exhaustive, not non_exhaustive)
///
/// See §6.3, §8.2 of the architecture specification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationResult {
    /// Operation completed successfully
    Completed,
    /// Operation was cancelled
    Cancelled,
}

/// Property subscription shell (not Clone, per §7.4)
///
/// Subscription types are not Clone per §7.4.
/// `recv()` returns `pending()` — subscription machinery is C7.
#[derive(Debug)]
pub struct PropertySubscription {
    // Private fields
}

impl PropertySubscription {
    /// Receives the next property value
    ///
    /// Stub: the subscription machinery is implemented in C7. Until then this
    /// future never resolves and never returns.
    pub async fn recv(&self) -> Result<PropertyValue, SubscriptionError> {
        loop {
            std::future::pending::<()>().await;
        }
    }

    /// Unsubscribe from the property stream
    pub fn unsubscribe(&self) {
        // Stub: idempotent no-op until the subscription machinery (C7).
    }
}

/// Event subscription shell (not Clone, per §7.4)
///
/// Subscription types are not Clone per §7.4.
/// `recv()` returns `pending()` — subscription machinery is C7.
#[derive(Debug)]
pub struct EventSubscription {
    // Private fields
}

impl EventSubscription {
    /// Receives the next event
    ///
    /// Stub: the subscription machinery is implemented in C7. Until then this
    /// future never resolves and never returns.
    pub async fn recv(&self) -> Result<PlayerEvent, SubscriptionError> {
        loop {
            std::future::pending::<()>().await;
        }
    }

    /// Unsubscribe from the event stream
    pub fn unsubscribe(&self) {
        // Stub: idempotent no-op until the subscription machinery (C7).
    }
}

/// Subscription error
///
/// Exact variants are an implementation detail per §7.4.
#[derive(Debug)]
pub struct SubscriptionError {
    // Private fields
}

impl Display for SubscriptionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "Subscription error")
    }
}

impl std::error::Error for SubscriptionError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::{MediaLocation, TrackId};

    #[test]
    fn test_player_state_variants() {
        // Test all six variants
        let _ = PlayerState::Idle;
        let _ = PlayerState::Loading;
        let _ = PlayerState::Ready;
        let _ = PlayerState::Playing;
        let _ = PlayerState::Paused;
        let _ = PlayerState::Failed(PlayerError::Internal);
        let _ = PlayerState::Failed(PlayerError::Source);
    }

    #[test]
    fn test_player_property_variants() {
        // Test all nine variants
        let _ = PlayerProperty::State;
        let _ = PlayerProperty::Position;
        let _ = PlayerProperty::Duration;
        let _ = PlayerProperty::Volume;
        let _ = PlayerProperty::PlaybackRate;
        let _ = PlayerProperty::IsBuffering;
        let _ = PlayerProperty::Tracks;
        let _ = PlayerProperty::Metadata;
        let _ = PlayerProperty::Capabilities;
    }

    #[test]
    fn test_property_value_variants() {
        // Test all variants with their corresponding player property values
        let _ = PropertyValue::State(PlayerState::Idle);
        let _ = PropertyValue::Position(Some(Duration::from_secs(10)));
        let _ = PropertyValue::Position(None);
        let _ = PropertyValue::Duration(Some(Duration::from_secs(100)));
        let _ = PropertyValue::Duration(None);
        let _ = PropertyValue::Volume(0.5f32);
        let _ = PropertyValue::PlaybackRate(1.5f32);
        let _ = PropertyValue::IsBuffering(true);
        let _ = PropertyValue::IsBuffering(false);
        let _ = PropertyValue::Tracks(vec![MediaTrack {
            id: TrackId("track-1".into()),
            language: None,
            title: None,
            is_default: true,
        }]);
        let _ = PropertyValue::Metadata(Some(MediaMetadata::default()));
        let _ = PropertyValue::Metadata(None);
        let _ = PropertyValue::Capabilities(PlayerCapabilities::default());
    }

    #[test]
    fn test_player_capabilities_default() {
        let caps = PlayerCapabilities::default();
        assert_eq!(caps.revision(), 0);
        assert!(caps.backend().is_none());
    }

    #[test]
    fn test_capability_status_variants() {
        let _ = CapabilityStatus::Supported;
        let _ = CapabilityStatus::Unsupported(UnsupportedReason::NotSupported);
        let _ = CapabilityStatus::Unsupported(UnsupportedReason::Platform);
        let _ = CapabilityStatus::Unsupported(UnsupportedReason::Format);
        let _ = CapabilityStatus::Unknown(Some(UnknownReason::NotYetInitialized));
        let _ = CapabilityStatus::Unknown(Some(UnknownReason::SourceNotLoaded));
        let _ = CapabilityStatus::Unknown(Some(UnknownReason::BackendNotSelected));
        let _ = CapabilityStatus::Unknown(None);
    }

    #[test]
    fn test_unknown_reason_variants() {
        let _ = UnknownReason::NotYetInitialized;
        let _ = UnknownReason::SourceNotLoaded;
        let _ = UnknownReason::BackendNotSelected;
    }

    #[test]
    fn test_backend_id_creation() {
        // D-06: field is private. There is no public constructor (D-08); the
        // only construction path is in-crate tuple syntax. D-09: no Display
        // impl — the value is only compared, never formatted.
        let id = BackendId("backend-1".to_string());
        assert_eq!(id, BackendId("backend-1".to_string()));
    }

    #[test]
    fn test_backend_info_creation() {
        let version = BackendVersion {
            major: 1,
            minor: 2,
            patch: 3,
            prerelease: Some("beta".into()),
            build_id: Some("abc123".into()),
        };

        let info = BackendInfo {
            id: BackendId("decoder-backend".to_string()),
            name: "Decoder Backend".into(),
            kind: "decoder".into(),
            version,
        };

        assert_eq!(info.name(), "Decoder Backend");
        assert_eq!(info.kind(), "decoder");
        let version = info.version();
        assert_eq!(version.major(), 1);
        assert_eq!(version.minor(), 2);
        assert_eq!(version.patch(), 3);
        assert_eq!(version.prerelease(), Some("beta"));
        assert_eq!(version.build_id(), Some("abc123"));
    }

    #[test]
    fn test_player_event_variants() {
        let location = MediaLocation::Url(url::Url::parse("https://example.com/file.mp3").unwrap());
        let source = MediaSource::new(location);

        let _ = PlayerEvent::SourceChanged(source);
        let _ = PlayerEvent::MetadataChanged(MediaMetadata::default());
        let _ = PlayerEvent::PlaybackEnded;
        let _ = PlayerEvent::TracksChanged(vec![MediaTrack {
            id: TrackId("track-1".into()),
            language: None,
            title: None,
            is_default: true,
        }]);
        let _ = PlayerEvent::CapabilitiesChanged(PlayerCapabilities::default());
    }

    #[test]
    fn test_player_event_debug_redacts_source_headers() {
        let location = MediaLocation::Url(url::Url::parse("https://example.com/file.mp3").unwrap());
        let source = MediaSource::new(location)
            .with_header("Authorization", "Bearer super-secret-token")
            .unwrap();
        let event = PlayerEvent::SourceChanged(source);

        let output = format!("{event:?}");
        assert!(output.contains("SourceChanged"));
        assert!(!output.contains("super-secret-token"));
    }

    #[test]
    fn test_operation_result_variants() {
        let _ = OperationResult::Completed;
        let _ = OperationResult::Cancelled;
    }

    // `PropertySubscription` and `EventSubscription` are intentionally !Clone
    // (§7.4). Executable compile-fail checks live in
    // `tests/compile_fail.rs` / `tests/ui/*_not_clone.rs` (D-07).
}
