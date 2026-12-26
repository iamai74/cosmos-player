// Module: player::inner
// Implements PlayerInner with all C1 internal components: admission gate, control executor,
// lifecycle gate, state fields, capabilities, and operation registry.
// See docs/Architecture/CosmosPlayer_Architecture_and_API.md §2.1, §2.2, §5.1, §7.5

use std::sync::{Arc, Mutex};

use crate::admission::AdmissionGate;
use crate::config::PlayerConfig;
use crate::control::{ControlExecutor, LifecycleGate, OperationRegistry};
use crate::error::PlayerCreationError;
use crate::types::PlayerCapabilities;
use crate::types::PlayerState;

/// Internal player state container (engine boundary).
///
/// This type holds all C1 internal components: admission gate, control executor,
/// lifecycle gate, player state, capabilities, and operation registry. It is `pub(crate)`
/// so it can be used within the crate but not exposed to users of the library.
///
/// `PlayerInner` implements `Send + Sync` because all its fields are `Send + Sync`:
/// - `AdmissionGate` — see `admission/mod.rs` test C1-01/5
/// - `ControlExecutor` — contains thread-safe types only (`Arc`, `Mutex`, `mpsc`)
/// - `LifecycleGate` — `AtomicBool`, thread-safe by definition
/// - `PlayerState` — enum, cloneable and Send+Sync through its variants
/// - `PlayerCapabilities` — contains only `u64` and `Option<BackendInfo>`
/// - `OperationRegistry` — contains only thread-safe types (`Mutex`, `HashMap`)
///
/// See §2.1 (Player/Engine boundary) and §2.2 (Player facade) of the architecture spec.
#[derive(Debug)]
#[allow(dead_code)]
pub(crate) struct PlayerInner {
    pub(crate) admission: Arc<AdmissionGate>,
    pub(crate) control: ControlExecutor,
    pub(crate) lifecycle: Arc<LifecycleGate>,
    pub(crate) state: Mutex<PlayerState>,
    pub(crate) capabilities: PlayerCapabilities,
    pub(crate) operations: OperationRegistry,
}

impl PlayerInner {
    /// Creates a new `PlayerInner` instance with all C1 components initialized.
    ///
    /// The constructor initializes:
    /// - `AdmissionGate` with the limit from config (`max_parallel_native_calls`)
    /// - `ControlExecutor` background thread executor
    /// - `LifecycleGate` as an atomic shutdown flag
    /// - `PlayerState` initialized to `Idle` (per §5.1)
    /// - `PlayerCapabilities` with revision 0 and backend None (per §7.5)
    /// - `OperationRegistry` as an empty registry
    ///
    /// Validation of the configuration is done via `PlayerConfig::validate()`.
    /// Invalid configurations return `Err(PlayerCreationError::InvalidConfig)`.
    ///
    /// # Errors
    ///
    /// Returns `Err(PlayerCreationError::InvalidConfig)` if configuration validation fails.
    /// Returns `Err(PlayerCreationError::InitializationFailed)` if internal creation fails.
    #[allow(dead_code)]
    pub(crate) fn new(config: &PlayerConfig) -> Result<Self, PlayerCreationError> {
        // Validate configuration first (per §2.2 of architecture spec)
        config
            .validate()
            .map_err(|_| PlayerCreationError::InvalidConfig)?;

        let max_parallel_calls = config.max_parallel_native_calls();

        // Create lifecycle gate (terminal shutdown flag, §2.2). Wrapped in an
        // `Arc` and shared with the control executor so that `Player::shutdown()`
        // (which sets this gate) is observed by `submit_command()` (which checks
        // the same gate). A value clone would create an independent gate and the
        // executor would never see the shutdown (§2.2, §2.3).
        let lifecycle = Arc::new(LifecycleGate::new());

        // Create admission gate with the limit from config (§9.4, §8.5)
        let admission = Arc::new(AdmissionGate::new(max_parallel_calls));

        // Create control executor with the shared lifecycle gate and admission (§2.3)
        let control = match ControlExecutor::new(Arc::clone(&lifecycle), admission.clone()) {
            Ok(executor) => executor,
            Err(_) => return Err(PlayerCreationError::InitializationFailed),
        };

        // Initialize player state to Idle (per §5.1)
        let state = Mutex::new(PlayerState::Idle);

        // Create capabilities with revision 0 and backend None (per §7.5)
        let capabilities = PlayerCapabilities::default();

        // Create operation registry (§2.3, C1-task-05)
        let operations = OperationRegistry::new();

        Ok(PlayerInner {
            admission,
            control,
            lifecycle,
            state,
            capabilities,
            operations,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compile-time assertion helper.
    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn player_inner_new_with_valid_config_returns_ok() {
        // Test 1: PlayerInner::new() succeeds with valid config → Ok
        let config = PlayerConfig::default();
        let result = PlayerInner::new(&config);

        assert!(result.is_ok(), "valid config should return Ok");
    }

    #[test]
    fn player_inner_new_with_invalid_config_returns_err() {
        // Test 2: PlayerInner::new() fails with invalid config → Err(PlayerCreationError)
        let invalid_config = PlayerConfig {
            retry_delay: std::time::Duration::ZERO,
            ..Default::default()
        };

        let result = PlayerInner::new(&invalid_config);
        assert!(result.is_err(), "invalid config should return Err");
        assert_eq!(result.unwrap_err(), PlayerCreationError::InvalidConfig);
    }

    #[test]
    fn player_inner_initial_state_is_idle() {
        // Test 3: Initial state is Idle (per §5.1)
        let config = PlayerConfig::default();
        let inner = PlayerInner::new(&config).expect("valid config should succeed");
        let state = inner.state.lock().unwrap();

        assert_eq!(*state, PlayerState::Idle, "initial state must be Idle");
    }

    #[test]
    fn player_inner_initial_capabilities_revision_0_backend_none() {
        // Test 4: Initial capabilities revision 0, backend None (per §7.5)
        let config = PlayerConfig::default();
        let inner = PlayerInner::new(&config).expect("valid config should succeed");

        assert_eq!(
            inner.capabilities.revision(),
            0,
            "initial capabilities revision must be 0"
        );
        assert!(
            inner.capabilities.backend().is_none(),
            "initial capabilities backend must be None"
        );
    }

    #[test]
    fn player_inner_is_send_sync() {
        // Test 5: PlayerInner: Send + Sync compile assertion (per task spec)
        assert_send_sync::<PlayerInner>();
    }

    #[test]
    fn player_inner_fields_are_accessible_pub_crate() {
        // Verify all fields are pub(crate)
        let config = PlayerConfig::default();
        let inner = PlayerInner::new(&config).expect("valid config should succeed");

        // Check each field is accessible within crate context
        let _ = inner.admission;
        let _ = inner.control;
        let _ = inner.lifecycle;
        let _ = inner.state;
        let _ = inner.capabilities;
        let _ = inner.operations;
    }
}
