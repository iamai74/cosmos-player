// Module: error
// Implements all public error types for CosmosPlayer
// See docs/Architecture/CosmosPlayer_Architecture_and_API.md sections §6.4, §8.2, §11, §17

use std::error::Error;
use std::fmt::{Debug, Display, Formatter};
use std::hash::Hash;
use std::time::Duration;

use crate::operations;

/// Platform identifiers for capability detection and backend selection.
///
/// Represents the platform on which CosmosPlayer is running.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
#[non_exhaustive]
pub enum Platform {
    /// macOS platform
    MacOS,
    /// iOS platform
    IOS,
    /// tvOS platform
    TvOS,
    /// Unknown or unspecified platform
    Unknown,
}

impl Platform {
    /// Returns a lowercase string representation of the platform.
    pub fn as_str(&self) -> &'static str {
        match self {
            Platform::MacOS => "macos",
            Platform::IOS => "ios",
            Platform::TvOS => "tvos",
            Platform::Unknown => "unknown",
        }
    }
}

impl Display for Platform {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Errors that occur during command admission (synchronous command validation).
///
/// These errors are distinct from `PlayerError` and `OperationError`.
/// See §6.4 and §8.2 of the architecture specification.
#[derive(Debug)]
#[non_exhaustive]
pub enum CommandError {
    /// Command received while player is shutting down
    Shutdown,
    /// Command argument is invalid
    InvalidArgument,
    /// Command received in invalid player state
    InvalidState,
    /// Operation is not supported by the current backend/platform
    Unsupported,
    /// Player is unavailable for command execution
    PlayerUnavailable,
}

impl Display for CommandError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            CommandError::Shutdown => write!(f, "Command rejected: player is shutting down"),
            CommandError::InvalidArgument => write!(f, "Command rejected: invalid argument"),
            CommandError::InvalidState => write!(f, "Command rejected: invalid player state"),
            CommandError::Unsupported => write!(f, "Command rejected: operation not supported"),
            CommandError::PlayerUnavailable => write!(f, "Command rejected: player unavailable"),
        }
    }
}

impl Error for CommandError {}

/// Errors that occur during player initialization and creation.
///
/// These errors are distinct from `CommandError` and `PlayerError`.
/// See §8.2 and §11 of the architecture specification.
///
/// Recorded conflict (D-11): §9.4 asks an invalid-configuration error to
/// indicate the problematic parameter, but the §8.2/§11 error shape has only
/// the unit `InvalidConfig` variant; no parameter detail is carried in C0.
#[derive(Debug, PartialEq)]
#[non_exhaustive]
pub enum PlayerCreationError {
    /// Configuration is invalid for player creation
    InvalidConfig,
    /// The requested platform is unavailable on this system
    PlatformUnavailable {
        /// The requested platform
        platform: Platform,
    },
    /// Player initialization failed after configuration was accepted
    InitializationFailed,
}

impl Display for PlayerCreationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            PlayerCreationError::InvalidConfig => {
                write!(f, "Player creation failed: invalid configuration")
            }
            PlayerCreationError::PlatformUnavailable { platform } => {
                write!(
                    f,
                    "Player creation failed: platform {} unavailable",
                    platform.as_str()
                )
            }
            PlayerCreationError::InitializationFailed => {
                write!(f, "Player creation failed: initialization failed")
            }
        }
    }
}

impl Error for PlayerCreationError {}

/// Stable public error categories for player errors.
///
/// These are the high-level error categories that may be returned by player operations.
/// See §8.2 and §11 of the architecture specification.
#[derive(Debug, PartialEq, Clone)]
#[non_exhaustive]
pub enum PlayerError {
    /// Error related to media source handling
    Source,
    /// Network-related error
    Network,
    /// Format/container/codec error
    Format,
    /// Decoder error
    Decode,
    /// Audio/video output error
    Output,
    /// Internal error
    Internal,
}

impl Display for PlayerError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            PlayerError::Source => write!(f, "Player error: source error"),
            PlayerError::Network => write!(f, "Player error: network error"),
            PlayerError::Format => write!(f, "Player error: format error"),
            PlayerError::Decode => write!(f, "Player error: decode error"),
            PlayerError::Output => write!(f, "Player error: output error"),
            PlayerError::Internal => write!(f, "Player error: internal error"),
        }
    }
}

impl Error for PlayerError {}

/// Timeout scopes for operation timeout handling.
///
/// See §8.2 and §11 of the architecture specification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TimeoutScope {
    /// Timeout during connection establishment
    Connect,
    /// Timeout during attempt execution
    Attempt,
    /// Timeout for the entire operation
    Operation,
}

/// Errors that occur during asynchronous operation execution.
///
/// This type wraps `PlayerError` and provides additional diagnostic information.
/// In C0, getters return defaults; full diagnostics are implemented in C1+/C2.
///
/// The `PlayerError` category is exposed through `kind()`. The underlying cause
/// is exposed through the standard `std::error::Error::source()` chain; in C0
/// no cause is produced yet, so `source()` returns `None`.
/// See §8.2 of the architecture specification.
#[derive(Debug)]
pub struct OperationError {
    /// The underlying player error (private, no public constructor)
    kind: PlayerError,
    /// Number of retry attempts (private)
    _retry_attempts: u32,
    /// Elapsed time (private)
    _elapsed: Duration,
    /// Operation ID (private)
    _operation_id: Option<operations::OperationId>,
    /// Timeout scope (private)
    _timeout_scope: Option<TimeoutScope>,
    /// Retry after duration (private)
    _retry_after: Option<Duration>,
    /// Content type (private)
    _content_type: Option<String>,
    /// Content length (private)
    _content_length: Option<u64>,
}

impl OperationError {
    /// Creates a new `OperationError` with the given player error kind.
    ///
    /// This is a `pub(crate)` constructor for internal use only.
    #[allow(dead_code)]
    pub(crate) fn new(kind: PlayerError) -> Self {
        Self {
            kind,
            _retry_attempts: 0,
            _elapsed: Duration::ZERO,
            _operation_id: None,
            _timeout_scope: None,
            _retry_after: None,
            _content_type: None,
            _content_length: None,
        }
    }

    /// Returns the underlying player error kind.
    pub fn kind(&self) -> &PlayerError {
        &self.kind
    }

    /// Returns the number of retry attempts (C0 shell returns 0).
    pub fn retry_attempts(&self) -> u32 {
        self._retry_attempts
    }

    /// Returns the elapsed time (C0 shell returns zero).
    pub fn elapsed(&self) -> Duration {
        self._elapsed
    }

    /// Returns the operation ID (C0 shell returns None).
    pub fn operation_id(&self) -> Option<operations::OperationId> {
        self._operation_id
    }

    /// Returns the timeout scope (C0 shell returns None).
    pub fn timeout_scope(&self) -> Option<TimeoutScope> {
        self._timeout_scope
    }

    /// Returns the retry after duration (C0 shell returns None).
    pub fn retry_after(&self) -> Option<Duration> {
        self._retry_after
    }

    /// Returns the content type (C0 shell returns None).
    pub fn content_type(&self) -> Option<&str> {
        self._content_type.as_deref()
    }

    /// Returns the content length (C0 shell returns None).
    pub fn content_length(&self) -> Option<u64> {
        self._content_length
    }
}

impl Display for OperationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "Operation error: {}", self.kind)
    }
}

impl Error for OperationError {
    /// Returns the underlying cause of this operation error, if one is present.
    ///
    /// The `PlayerError` category is exposed via `kind()`, not here. In C0 no
    /// underlying cause is produced yet, so this returns `None`.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        None
    }
}

/// Errors related to HTTP header parsing and validation.
///
/// Used by `MediaSource::with_header` in C0-05.
/// Per decision D-03 (`docs/implementation/C0-Review-Decisions.md`), the
/// approved C0 minimal variants are `InvalidName` and `InvalidValue`; the
/// enum remains `#[non_exhaustive]` for future extension.
#[derive(Debug)]
#[non_exhaustive]
pub enum HeaderError {
    /// Header name is not a valid RFC 7230 token (including an empty name)
    InvalidName(String),
    /// Header value is invalid
    InvalidValue(String),
}

impl Display for HeaderError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            HeaderError::InvalidName(msg) => {
                write!(f, "Header error: invalid name - {}", msg)
            }
            HeaderError::InvalidValue(msg) => {
                write!(f, "Header error: invalid value - {}", msg)
            }
        }
    }
}

impl Error for HeaderError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_enum_variants_distinguishable() {
        // Test CommandError variants
        let _ = CommandError::Shutdown;
        let _ = CommandError::InvalidArgument;
        let _ = CommandError::InvalidState;
        let _ = CommandError::Unsupported;
        let _ = CommandError::PlayerUnavailable;

        // Test PlayerCreationError variants
        let _ = PlayerCreationError::InvalidConfig;
        let _ = PlayerCreationError::PlatformUnavailable {
            platform: Platform::MacOS,
        };
        let _ = PlayerCreationError::InitializationFailed;

        // Test PlayerError variants
        let _ = PlayerError::Source;
        let _ = PlayerError::Network;
        let _ = PlayerError::Format;
        let _ = PlayerError::Decode;
        let _ = PlayerError::Output;
        let _ = PlayerError::Internal;

        // Test TimeoutScope variants
        let _ = TimeoutScope::Connect;
        let _ = TimeoutScope::Attempt;
        let _ = TimeoutScope::Operation;

        // Test Platform variants
        let _ = Platform::MacOS;
        let _ = Platform::IOS;
        let _ = Platform::TvOS;
        let _ = Platform::Unknown;

        // Test HeaderError variants
        let _ = HeaderError::InvalidName("test".to_string());
        let _ = HeaderError::InvalidValue("test".to_string());
    }

    #[test]
    fn test_platform_as_str() {
        assert_eq!(Platform::MacOS.as_str(), "macos");
        assert_eq!(Platform::IOS.as_str(), "ios");
        assert_eq!(Platform::TvOS.as_str(), "tvos");
        assert_eq!(Platform::Unknown.as_str(), "unknown");
    }

    #[test]
    fn test_display_output() {
        assert!(!format!("{}", CommandError::Shutdown).is_empty());
        assert!(!format!("{}", PlayerCreationError::InvalidConfig).is_empty());
        assert!(!format!("{}", PlayerError::Source).is_empty());
        // TimeoutScope does not implement Display in the current API;
        // its Debug output is still non-empty.
        assert!(!format!("{:?}", TimeoutScope::Connect).is_empty());
        // Platform: Display uses stable lowercase values matching as_str();
        // Debug keeps the standard variant names.
        assert_eq!(format!("{}", Platform::MacOS), "macos");
        assert_eq!(format!("{}", Platform::IOS), "ios");
        assert_eq!(format!("{}", Platform::TvOS), "tvos");
        assert_eq!(format!("{}", Platform::Unknown), "unknown");
        assert_eq!(format!("{:?}", Platform::MacOS), "MacOS");
        assert_eq!(format!("{:?}", Platform::IOS), "IOS");
        assert_eq!(format!("{:?}", Platform::TvOS), "TvOS");
        assert_eq!(format!("{:?}", Platform::Unknown), "Unknown");
        assert!(!format!("{}", HeaderError::InvalidName("x".to_string())).is_empty());
        assert!(!format!("{}", HeaderError::InvalidValue("x".to_string())).is_empty());
    }

    #[test]
    fn test_error_source_returns_none() {
        let cmd_err = CommandError::Shutdown;
        let creation_err = PlayerCreationError::InvalidConfig;
        let player_err = PlayerError::Source;
        let header_err = HeaderError::InvalidName("test".to_string());

        assert!(cmd_err.source().is_none());
        assert!(creation_err.source().is_none());
        assert!(player_err.source().is_none());
        assert!(header_err.source().is_none());
    }

    #[test]
    fn test_operation_error_source_does_not_expose_kind() {
        let op_err = OperationError::new(PlayerError::Decode);
        // In C0 no underlying cause is produced yet, so source() is None.
        // The PlayerError category is exposed via kind(), not source().
        assert!(op_err.source().is_none());
        assert_eq!(*op_err.kind(), PlayerError::Decode);
    }

    #[test]
    fn test_operation_error_display() {
        let op_err = OperationError::new(PlayerError::Decode);
        assert!(!format!("{}", op_err).is_empty());
    }

    #[test]
    fn test_operation_error_getters_return_defaults() {
        let op_err = OperationError::new(PlayerError::Network);

        assert_eq!(op_err.retry_attempts(), 0);
        assert_eq!(op_err.elapsed(), Duration::ZERO);
        assert!(op_err.operation_id().is_none());
        assert!(op_err.timeout_scope().is_none());
        assert!(op_err.retry_after().is_none());
        assert!(op_err.content_type().is_none());
        assert!(op_err.content_length().is_none());
    }

    #[test]
    fn test_operation_error_kind() {
        let kind = PlayerError::Decode;
        let op_err = OperationError::new(kind.clone());
        assert_eq!(*op_err.kind(), kind);
        assert_eq!(op_err.kind(), &kind);
    }

    #[test]
    fn test_platform_trait_bounds() {
        // Verify Platform implements required traits
        fn requires_copy<T: Copy>(_t: T) {}
        fn requires_clone<T: Clone>(_t: T) {}
        fn requires_partial_eq<T: PartialEq>(_t1: T, _t2: T) {}
        fn requires_eq<T: Eq>(_t1: T, _t2: T) {}
        fn requires_hash<T: Hash>(_t: T) {}

        requires_copy(Platform::MacOS);
        requires_clone(Platform::MacOS);
        requires_partial_eq(Platform::MacOS, Platform::MacOS);
        requires_eq(Platform::MacOS, Platform::MacOS);
        requires_hash(Platform::MacOS);
    }
}
