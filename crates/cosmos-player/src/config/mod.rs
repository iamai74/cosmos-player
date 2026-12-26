// Module: config
// Implements PlayerConfig structure, defaults, and validation
// See docs/Architecture/CosmosPlayer_Architecture_and_API.md §9.4

use std::time::Duration;

use crate::error::PlayerCreationError;

/// Configuration for CosmosPlayer HTTP and retry behavior.
///
/// This struct holds all settings that affect HTTP source handling, retry policy,
/// and native concurrency limits. All fields are immutable for the life of the
/// `Player` instance. A non-default configuration is built with the `with_*`
/// builders and supplied to `Player::new` at creation time; the configuration
/// cannot be changed after the `Player` is created.
///
/// Configuration is validated when the `Player` is created. Invalid values are
/// rejected with `PlayerCreationError::InvalidConfig` — they are never
/// auto-corrected or substituted with defaults.
///
/// See §9.4 of the architecture specification for detailed requirements.
#[derive(Debug, Clone)]
pub struct PlayerConfig {
    /// Maximum number of retry attempts for failed HTTP requests.
    ///
    /// Default: 3
    /// Value of 0 disables retry behavior.
    pub(crate) max_attempts: usize,

    /// Delay between retry attempts.
    ///
    /// Default: 1 second
    /// Value must be greater than zero; rejected with validation error if zero.
    pub(crate) retry_delay: Duration,

    /// Maximum delay between retry attempts.
    ///
    /// Default: 30 seconds
    /// Value must be greater than zero; rejected with validation error if zero.
    pub(crate) max_retry_delay: Duration,

    /// Timeout for connection establishment.
    ///
    /// Default: 10 seconds
    /// Value must be greater than zero; rejected with validation error if zero.
    pub(crate) connect_timeout: Duration,

    /// Timeout for reading data from a connection.
    ///
    /// Default: 30 seconds
    /// Value must be greater than zero; rejected with validation error if zero.
    pub(crate) read_timeout: Duration,

    /// Timeout for individual attempt execution.
    ///
    /// Default: 120 seconds
    /// Value must be greater than zero; rejected with validation error if zero.
    pub(crate) attempt_timeout: Duration,

    /// Timeout for the entire operation.
    ///
    /// Default: 300 seconds
    /// Value must be greater than zero; rejected with validation error if zero.
    pub(crate) operation_timeout: Duration,

    /// Maximum number of parallel HTTP requests allowed.
    ///
    /// Default: 8
    /// Value must be greater than zero; rejected with validation error if zero.
    pub(crate) max_parallel_http_requests: usize,

    /// Maximum number of parallel native calls allowed.
    ///
    /// Default: 4 (must be strictly greater than zero per §8.5)
    /// Value must be greater than zero; rejected with validation error if zero.
    pub(crate) max_parallel_native_calls: usize,
}

impl Default for PlayerConfig {
    /// Returns a default configuration with all MVP defaults from §9.4.
    fn default() -> Self {
        Self {
            max_attempts: 3,
            retry_delay: Duration::from_secs(1),
            max_retry_delay: Duration::from_secs(30),
            connect_timeout: Duration::from_secs(10),
            read_timeout: Duration::from_secs(30),
            attempt_timeout: Duration::from_secs(120),
            operation_timeout: Duration::from_secs(300),
            max_parallel_http_requests: 8,
            max_parallel_native_calls: 4,
        }
    }
}

impl PlayerConfig {
    /// Sets the maximum number of retry attempts for failed HTTP requests.
    ///
    /// A value of `0` disables retry. The value is validated when the `Player`
    /// is created; invalid values are rejected, not corrected.
    pub fn with_max_attempts(mut self, value: usize) -> Self {
        self.max_attempts = value;
        self
    }

    /// Sets the delay between retry attempts.
    ///
    /// Must be greater than zero. The value is validated when the `Player` is
    /// created; invalid values are rejected, not corrected.
    pub fn with_retry_delay(mut self, value: Duration) -> Self {
        self.retry_delay = value;
        self
    }

    /// Sets the maximum delay between retry attempts.
    ///
    /// Must be greater than zero. The value is validated when the `Player` is
    /// created; invalid values are rejected, not corrected.
    pub fn with_max_retry_delay(mut self, value: Duration) -> Self {
        self.max_retry_delay = value;
        self
    }

    /// Sets the timeout for connection establishment.
    ///
    /// Must be greater than zero. The value is validated when the `Player` is
    /// created; invalid values are rejected, not corrected.
    pub fn with_connect_timeout(mut self, value: Duration) -> Self {
        self.connect_timeout = value;
        self
    }

    /// Sets the timeout for reading data from a connection.
    ///
    /// Must be greater than zero. The value is validated when the `Player` is
    /// created; invalid values are rejected, not corrected.
    pub fn with_read_timeout(mut self, value: Duration) -> Self {
        self.read_timeout = value;
        self
    }

    /// Sets the timeout for individual attempt execution.
    ///
    /// Must be greater than zero. The value is validated when the `Player` is
    /// created; invalid values are rejected, not corrected.
    pub fn with_attempt_timeout(mut self, value: Duration) -> Self {
        self.attempt_timeout = value;
        self
    }

    /// Sets the timeout for the entire operation.
    ///
    /// Must be greater than zero. The value is validated when the `Player` is
    /// created; invalid values are rejected, not corrected.
    pub fn with_operation_timeout(mut self, value: Duration) -> Self {
        self.operation_timeout = value;
        self
    }

    /// Sets the maximum number of parallel HTTP requests allowed.
    ///
    /// Must be greater than zero. The value is validated when the `Player` is
    /// created; invalid values are rejected, not corrected.
    pub fn with_max_parallel_http_requests(mut self, value: usize) -> Self {
        self.max_parallel_http_requests = value;
        self
    }

    /// Sets the maximum number of parallel native calls allowed.
    ///
    /// Must be greater than zero. The value is validated when the `Player` is
    /// created; invalid values are rejected, not corrected.
    pub fn with_max_parallel_native_calls(mut self, value: usize) -> Self {
        self.max_parallel_native_calls = value;
        self
    }

    /// Returns the maximum number of parallel native calls allowed.
    ///
    /// This is a `pub(crate)` accessor for internal use by `PlayerInner::new()`
    /// to create the `AdmissionGate` with the correct limit (§9.4, §8.5).
    #[allow(dead_code)]
    pub(crate) fn max_parallel_native_calls(&self) -> usize {
        self.max_parallel_native_calls
    }

    /// Validates the configuration for player creation.
    ///
    /// Returns `Ok(())` if all configuration values are valid.
    /// Returns `Err(PlayerCreationError::InvalidConfig)` if any value is invalid.
    ///
    /// Validation rules (D-11; plan R-06):
    /// - All `Duration` fields (`retry_delay`, `max_retry_delay`,
    ///   `connect_timeout`, `read_timeout`, `attempt_timeout`,
    ///   `operation_timeout`) must be greater than `Duration::ZERO`
    /// - `max_parallel_http_requests` must be greater than 0
    /// - `max_parallel_native_calls` must be greater than 0 (per §8.5)
    /// - `max_attempts` can be any `usize` (0 disables retry)
    ///
    /// Recorded conflict (D-11): §9.4 literally requires only timeout values
    /// to be greater than zero and asks the error to indicate the problematic
    /// parameter, while `PlayerCreationError::InvalidConfig` is a unit variant
    /// in §8.2/§11. The stricter plan R-06 rule is kept and the error carries
    /// no parameter detail.
    ///
    /// No auto-correction or default substitution is performed for invalid values.
    ///
    /// This is called by `Player::new` at creation time (C1). External callers
    /// may also call it to validate a configuration before passing it to
    /// `Player::new`.
    pub fn validate(&self) -> Result<(), PlayerCreationError> {
        // Validate all Duration fields must be > ZERO
        if self.retry_delay.is_zero() {
            return Err(PlayerCreationError::InvalidConfig);
        }
        if self.max_retry_delay.is_zero() {
            return Err(PlayerCreationError::InvalidConfig);
        }
        if self.connect_timeout.is_zero() {
            return Err(PlayerCreationError::InvalidConfig);
        }
        if self.read_timeout.is_zero() {
            return Err(PlayerCreationError::InvalidConfig);
        }
        if self.attempt_timeout.is_zero() {
            return Err(PlayerCreationError::InvalidConfig);
        }
        if self.operation_timeout.is_zero() {
            return Err(PlayerCreationError::InvalidConfig);
        }

        // Validate parallel limits
        if self.max_parallel_http_requests == 0 {
            return Err(PlayerCreationError::InvalidConfig);
        }
        if self.max_parallel_native_calls == 0 {
            return Err(PlayerCreationError::InvalidConfig);
        }

        // max_attempts: any usize is valid (0 disables retry)

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config_values() {
        let config = PlayerConfig::default();

        assert_eq!(config.max_attempts, 3);
        assert_eq!(config.retry_delay, Duration::from_secs(1));
        assert_eq!(config.max_retry_delay, Duration::from_secs(30));
        assert_eq!(config.connect_timeout, Duration::from_secs(10));
        assert_eq!(config.read_timeout, Duration::from_secs(30));
        assert_eq!(config.attempt_timeout, Duration::from_secs(120));
        assert_eq!(config.operation_timeout, Duration::from_secs(300));
        assert_eq!(config.max_parallel_http_requests, 8);
        assert_eq!(config.max_parallel_native_calls, 4);
    }

    #[test]
    fn test_valid_config_passes_validation() {
        assert!(PlayerConfig::default().validate().is_ok());
    }

    #[test]
    fn test_retry_delay_zero_fails() {
        assert!(
            PlayerConfig {
                retry_delay: Duration::ZERO,
                ..Default::default()
            }
            .validate()
            .is_err()
        );
    }

    #[test]
    fn test_max_retry_delay_zero_fails() {
        assert!(
            PlayerConfig {
                max_retry_delay: Duration::ZERO,
                ..Default::default()
            }
            .validate()
            .is_err()
        );
    }

    #[test]
    fn test_connect_timeout_zero_fails() {
        assert!(
            PlayerConfig {
                connect_timeout: Duration::ZERO,
                ..Default::default()
            }
            .validate()
            .is_err()
        );
    }

    #[test]
    fn test_read_timeout_zero_fails() {
        assert!(
            PlayerConfig {
                read_timeout: Duration::ZERO,
                ..Default::default()
            }
            .validate()
            .is_err()
        );
    }

    #[test]
    fn test_attempt_timeout_zero_fails() {
        assert!(
            PlayerConfig {
                attempt_timeout: Duration::ZERO,
                ..Default::default()
            }
            .validate()
            .is_err()
        );
    }

    #[test]
    fn test_operation_timeout_zero_fails() {
        assert!(
            PlayerConfig {
                operation_timeout: Duration::ZERO,
                ..Default::default()
            }
            .validate()
            .is_err()
        );
    }

    #[test]
    fn test_max_parallel_http_requests_zero_fails() {
        assert!(
            PlayerConfig {
                max_parallel_http_requests: 0,
                ..Default::default()
            }
            .validate()
            .is_err()
        );
    }

    #[test]
    fn test_max_parallel_native_calls_zero_fails() {
        assert!(
            PlayerConfig {
                max_parallel_native_calls: 0,
                ..Default::default()
            }
            .validate()
            .is_err()
        );
    }

    #[test]
    fn test_max_attempts_zero_is_valid() {
        // max_attempts = 0 is valid (disables retry)
        assert!(
            PlayerConfig {
                max_attempts: 0,
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
    }

    #[test]
    fn test_boundary_one_nanosecond_passes() {
        assert!(
            PlayerConfig {
                retry_delay: Duration::from_nanos(1),
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
        assert!(
            PlayerConfig {
                max_retry_delay: Duration::from_nanos(1),
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
        assert!(
            PlayerConfig {
                connect_timeout: Duration::from_nanos(1),
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
        assert!(
            PlayerConfig {
                read_timeout: Duration::from_nanos(1),
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
        assert!(
            PlayerConfig {
                attempt_timeout: Duration::from_nanos(1),
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
        assert!(
            PlayerConfig {
                operation_timeout: Duration::from_nanos(1),
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
        assert!(
            PlayerConfig {
                max_parallel_http_requests: 1,
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
        assert!(
            PlayerConfig {
                max_parallel_native_calls: 1,
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
    }

    #[test]
    fn test_invalid_values_not_auto_corrected() {
        // Verify that invalid values are not auto-corrected
        let config = PlayerConfig {
            retry_delay: Duration::ZERO,
            max_parallel_http_requests: 0,
            ..Default::default()
        };
        let result = config.validate();
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), PlayerCreationError::InvalidConfig);

        // This test verifies the config still has invalid values (not auto-corrected)
        assert_eq!(config.retry_delay, Duration::ZERO);
        assert_eq!(config.max_parallel_http_requests, 0);
    }

    #[test]
    fn test_builder_config_is_non_default_and_valid() {
        let config = PlayerConfig::default()
            .with_max_attempts(5)
            .with_retry_delay(Duration::from_secs(2))
            .with_max_retry_delay(Duration::from_secs(60))
            .with_connect_timeout(Duration::from_secs(20))
            .with_read_timeout(Duration::from_secs(45))
            .with_attempt_timeout(Duration::from_secs(60))
            .with_operation_timeout(Duration::from_secs(150))
            .with_max_parallel_http_requests(16)
            .with_max_parallel_native_calls(2);

        // The builder path sets every field to the requested non-default value.
        assert_eq!(config.max_attempts, 5);
        assert_eq!(config.retry_delay, Duration::from_secs(2));
        assert_eq!(config.max_retry_delay, Duration::from_secs(60));
        assert_eq!(config.connect_timeout, Duration::from_secs(20));
        assert_eq!(config.read_timeout, Duration::from_secs(45));
        assert_eq!(config.attempt_timeout, Duration::from_secs(60));
        assert_eq!(config.operation_timeout, Duration::from_secs(150));
        assert_eq!(config.max_parallel_http_requests, 16);
        assert_eq!(config.max_parallel_native_calls, 2);

        // The non-default configuration validates successfully.
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_builder_zero_duration_is_rejected() {
        let config = PlayerConfig::default().with_retry_delay(Duration::ZERO);
        assert_eq!(
            config.validate().unwrap_err(),
            PlayerCreationError::InvalidConfig
        );
    }

    #[test]
    fn test_builder_zero_parallelism_is_rejected() {
        let config = PlayerConfig::default().with_max_parallel_http_requests(0);
        assert_eq!(
            config.validate().unwrap_err(),
            PlayerCreationError::InvalidConfig
        );

        let config = PlayerConfig::default().with_max_parallel_native_calls(0);
        assert_eq!(
            config.validate().unwrap_err(),
            PlayerCreationError::InvalidConfig
        );
    }
}
