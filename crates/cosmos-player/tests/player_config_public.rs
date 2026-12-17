//! Integration test: proves `PlayerConfig` is configurable from an external crate.
//!
//! D-01 chose private fields plus public builders, so external code cannot name
//! the fields directly — it must use the `with_*` builders. This file is compiled
//! as a separate crate against `cosmos_player`, which proves the builder path works
//! across the crate boundary (finding R-05).
//!
//! D-02 keeps `validate()` public; external callers can validate a configuration
//! before passing it to `Player::new` (C1).

use cosmos_player::{PlayerConfig, PlayerCreationError};
use std::time::Duration;

#[test]
fn non_default_config_is_buildable_externally() {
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

    // A non-default configuration validates successfully.
    assert!(config.validate().is_ok());
}

#[test]
fn zero_duration_is_rejected_externally() {
    // A zero duration is rejected with `PlayerCreationError::InvalidConfig`.
    let config = PlayerConfig::default().with_retry_delay(Duration::ZERO);
    // `PlayerCreationError` is `#[non_exhaustive]`, so an external crate must
    // match with a catch-all arm rather than construct the variant.
    match config.validate() {
        Ok(()) => panic!("expected validation error for zero retry_delay"),
        Err(PlayerCreationError::InvalidConfig) => {}
        Err(_) => panic!("expected InvalidConfig, got another error"),
    }
}

#[test]
fn zero_parallelism_limit_is_rejected_externally() {
    // A zero parallelism limit is rejected with `PlayerCreationError::InvalidConfig`.
    let config = PlayerConfig::default().with_max_parallel_http_requests(0);
    match config.validate() {
        Ok(()) => panic!("expected validation error for zero parallelism"),
        Err(PlayerCreationError::InvalidConfig) => {}
        Err(_) => panic!("expected InvalidConfig, got another error"),
    }

    let config = PlayerConfig::default().with_max_parallel_native_calls(0);
    match config.validate() {
        Ok(()) => panic!("expected validation error for zero parallelism"),
        Err(PlayerCreationError::InvalidConfig) => {}
        Err(_) => panic!("expected InvalidConfig, got another error"),
    }
}
