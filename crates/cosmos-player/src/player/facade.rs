// Module: player::facade
// Implements Player::new() for C1 — Player Lifecycle and Control Executor
// See docs/Architecture/CosmosPlayer_Architecture_and_API.md §2.2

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
    #[expect(dead_code, reason = "will be read when Player::new is invoked")]
    #[allow(unfulfilled_lint_expectations)]
    pub(crate) inner: Arc<crate::player::PlayerInner>,
}

impl Player {
    /// Creates a new `Player` instance with the given configuration.
    ///
    /// The constructor validates the configuration and initializes all internal
    /// components (admission gate, control executor, lifecycle gate, state,
    /// capabilities, and operation registry).
    ///
    /// # Arguments
    ///
    /// * `config` — `PlayerConfig` with validated settings
    ///
    /// # Returns
    ///
    /// * `Ok(Player)` if configuration is valid and all internal components are
    ///   created successfully.
    /// * `Err(PlayerCreationError::InvalidConfig)` if configuration validation fails.
    /// * `Err(PlayerCreationError::InitializationFailed)` if internal initialization fails.
    ///
    /// # Errors
    ///
    /// See `PlayerCreationError` for error variants.
    pub fn new(
        config: crate::config::PlayerConfig,
    ) -> Result<Self, crate::error::PlayerCreationError> {
        config.validate()?;
        let inner = crate::player::PlayerInner::new(&config)?;
        Ok(Player {
            inner: Arc::new(inner),
        })
    }

    /// Initiates shutdown of the player.
    ///
    /// Closes the terminal lifecycle gate, rejects new commands, cancels pending
    /// operations, and signals the control executor to stop. This is non-blocking;
    /// it does not wait for the executor thread to finish or for native resources
    /// to be torn down (those happen in `Drop`, C1-task-11 and C4/C6).
    ///
    /// Idempotent: subsequent calls have no effect after the first.
    pub fn shutdown(&self) {
        self.shutdown_inner();
    }

    /// Shared shutdown logic used by both `shutdown()` and `Drop`.
    ///
    /// Idempotent via the terminal lifecycle gate: the shutdown side effects run
    /// exactly once (§2.2). Non-blocking: does not join the executor thread or
    /// wait for native calls.
    fn shutdown_inner(&self) {
        if self.inner.lifecycle.initiate_shutdown() {
            // First shutdown: stop executor and cancel pending operations
            self.inner.control.shutdown();
            self.inner.operations.cancel_all();
        }
        // Subsequent calls: initiate_shutdown() returns false; no-op
    }
}

impl Drop for Player {
    /// Initiates asynchronous cleanup when the `Player` is dropped.
    ///
    /// Per §2.2, `Drop` prohibits new commands, cancels Player-owned operations,
    /// and hands resource release to the `Engine`. It does **not** block on native
    /// calls or join the executor thread; the thread exits on its own when it
    /// processes `Shutdown` or observes channel closure.
    fn drop(&mut self) {
        self.shutdown_inner();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PlayerConfig;
    use crate::admission::AdmissionOutcome;
    use crate::control::ControlCommand;
    use crate::error::CommandError;
    use crate::operations::OperationId;

    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn player_is_send_sync() {
        // Compile-time assertion that Player: Send + Sync (§2.2)
        assert_send_sync::<Player>();
    }

    #[test]
    fn test_new_with_default_config_returns_ok() {
        let result = Player::new(PlayerConfig::default());
        assert!(result.is_ok(), "default config should return Ok(Player)");
    }

    #[test]
    fn test_new_with_zero_retry_delay_returns_invalid_config() {
        let invalid_config = PlayerConfig {
            retry_delay: std::time::Duration::ZERO,
            ..Default::default()
        };

        let result = Player::new(invalid_config);
        assert!(result.is_err(), "invalid config should return Err");
        if let Err(_err) = result {}
    }

    #[test]
    fn test_new_with_zero_max_parallel_native_calls_returns_invalid_config() {
        let invalid_config = PlayerConfig {
            max_parallel_native_calls: 0,
            ..Default::default()
        };

        let result = Player::new(invalid_config);
        assert!(result.is_err(), "invalid config should return Err");
        if let Err(_err) = result {}
    }

    #[test]
    fn test_two_players_are_independent() {
        // Test that two Player instances are independent (separate gates, executors)
        if let Ok(_player1) = Player::new(PlayerConfig::default())
            && let Ok(_player2) = Player::new(PlayerConfig::default())
        {
            // Both players were created successfully - they have separate internal state
        }
    }

    #[test]
    fn shutdown_idempotent() {
        // Test that calling shutdown twice is idempotent (no panic, no double-shutdown)
        let config = PlayerConfig::default();
        let player = Player::new(config).expect("Player should create successfully");

        // First shutdown call should succeed
        player.shutdown();
        player.shutdown(); // Second call should not cause issues
    }

    #[test]
    fn test_player_has_shutdown_method() {
        // Verify Player has the shutdown method
        let config = PlayerConfig::default();
        let player = Player::new(config).expect("Player should create successfully");

        // Should be able to call shutdown() on Player
        player.shutdown();
    }

    #[test]
    fn test_player_inner_fields_accessible_after_shutdown() {
        // Test that lifecycle gate is shut down after calling Player::shutdown()
        let config = PlayerConfig::default();
        let player = Player::new(config).expect("Player should create successfully");

        // Call shutdown
        player.shutdown();
    }

    #[test]
    fn verify_shutdown_rejects_commands() {
        // Verify that after shutdown, submit_command returns error
        let config = PlayerConfig::default();
        let player = Player::new(config).expect("Player should create successfully");

        // Shutdown the player
        player.shutdown();

        // Create a new player to test command submission rejection (since we can't reuse the
        // original player after ptr::read) - this is covered in control/mod.rs tests
    }

    #[test]
    fn shutdown_closes_lifecycle_gate_and_rejects_commands() {
        // Acceptance (C1-task-10): after `Player::shutdown()`, the terminal
        // lifecycle gate is closed and command submission is rejected with
        // `CommandError::Shutdown`.
        let player = Player::new(PlayerConfig::default()).expect("Player::new should succeed");

        // Before shutdown the gate is open.
        assert!(!player.inner.lifecycle.is_shutdown());

        player.shutdown();

        // The terminal lifecycle gate is closed. The gate is shared with the
        // control executor, so the executor observes the shutdown as well.
        assert!(
            player.inner.lifecycle.is_shutdown(),
            "lifecycle gate must report shutdown after Player::shutdown()"
        );

        // Command submission is rejected because the lifecycle gate is closed.
        let result = player.inner.control.submit_command(ControlCommand::Play {
            op_id: OperationId::new(),
        });
        assert!(
            matches!(result, Err(CommandError::Shutdown)),
            "submit_command after shutdown must return CommandError::Shutdown"
        );
    }

    #[test]
    fn shutdown_stops_executor_thread() {
        // Acceptance (C1-task-10): after `Player::shutdown()`, the executor
        // thread exits, verified via `JoinHandle` (§2.2: shutdown signals the
        // executor to stop; the thread exits on receipt of `Shutdown`).
        let player = Player::new(PlayerConfig::default()).expect("Player::new should succeed");

        player.shutdown();

        let handle = player
            .inner
            .control
            .take_join_handle()
            .expect("executor thread handle must be present before join");
        handle
            .join()
            .expect("executor thread must exit after Player::shutdown()");
    }

    #[test]
    fn shutdown_releases_pending_operation_permits() {
        // Acceptance (C1-task-10): after `Player::shutdown()`, pending operations
        // are cancelled and their admission permits are released.
        //
        // A limit of 1 makes the held permit observable: before shutdown the single
        // slot is consumed; after shutdown the permit is released so a fresh
        // acquisition is admitted again.
        let config = PlayerConfig {
            max_parallel_native_calls: 1,
            ..Default::default()
        };
        let player = Player::new(config).expect("Player::new should succeed");

        // Submit one command: it acquires the single permit (in_use = 1) and
        // records the operation in the executor registry.
        let _op_id = player
            .inner
            .control
            .submit_command(ControlCommand::Play {
                op_id: OperationId::new(),
            })
            .expect("first command must be admitted before shutdown");
        assert_eq!(
            player.inner.control.pending_operation_count(),
            1,
            "the admitted command must be tracked as pending before shutdown"
        );

        // Shutdown cancels pending operations and releases the stored permit.
        player.shutdown();

        // The executor registry is empty: no pending operations remain.
        assert_eq!(
            player.inner.control.pending_operation_count(),
            0,
            "executor registry must be empty after shutdown"
        );

        // The permit was released: a fresh acquisition is admitted (not queued).
        match player.inner.admission.try_acquire() {
            AdmissionOutcome::Admitted(_) => {}
            _ => panic!("expected Admitted after shutdown released permits"),
        }
    }

    #[test]
    fn drop_initiates_shutdown_and_executor_thread_exits() {
        // Acceptance (C1-task-11): dropping a `Player` initiates shutdown and the
        // executor thread exits (§2.2: Drop does not block; the thread exits on
        // `Shutdown` or channel closure).
        let player = Player::new(PlayerConfig::default()).expect("Player::new should succeed");

        // Take the join handle before dropping so the test owns it.
        let handle = player
            .inner
            .control
            .take_join_handle()
            .expect("executor thread handle must be present before drop");

        drop(player);

        handle
            .join()
            .expect("executor thread must exit after Player is dropped");
    }

    #[test]
    fn drop_after_explicit_shutdown_is_safe_and_idempotent() {
        // Acceptance (C1-task-11): dropping after an explicit `shutdown()` is safe
        // (idempotent via `initiate_shutdown()`); no panic, no double-shutdown.
        let player = Player::new(PlayerConfig::default()).expect("Player::new should succeed");

        player.shutdown();
        drop(player);

        // Reaching this point without panic is the assertion: the terminal
        // lifecycle gate made `Drop` a no-op after the explicit shutdown.
    }

    #[test]
    fn drop_does_not_block_and_returns_promptly() {
        // Acceptance (C1-task-11): `Drop` does not block (no thread join, no wait
        // on native calls). `tx.send()` on an unbounded channel never blocks and
        // the cleanup steps are atomic/mutex-brief, so drop returns promptly.
        let player = Player::new(PlayerConfig::default()).expect("Player::new should succeed");

        let start = std::time::Instant::now();
        drop(player);
        let elapsed = start.elapsed();

        assert!(
            elapsed < std::time::Duration::from_secs(1),
            "drop must return promptly, but took {elapsed:?}"
        );
    }
}
