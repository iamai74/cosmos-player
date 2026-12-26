// Module: c1_lifecycle
// C1 integration test suite (C1-task-12): end-to-end verification of the
// Player lifecycle and control executor through the public facade
// (`Player::new`, `Player::shutdown`, `Drop`) plus crate-internal access to
// the control executor (`player.inner.control`).
//
// Covered behaviors:
//   1. FIFO command ordering (§2.3).
//   2. Admission limits (§8.5).
//   3. Shutdown/admission races in both directed orders (§2.2, OQ-C1-02).
//   4. Idempotent repeated shutdown (§2.2).
//   5. Drop exits the executor thread (§2.2).
//   6. `Player: Send + Sync` (§2.2).
//   7. Deadlock-free shutdown with pending operations (§2.2, §2.3, §8.5).
//
// Event order is observed through the executor's recording ledger (the
// `Vec<OperationId>` the executor thread returns on exit) and through `mpsc`
// channels that direct the interleaving of racing operations. Synchronization
// is deterministic: `join()` and channel receives establish happens-before
// edges; no `sleep` is used for ordering (docs/TestingStrategy.md).
//
// See docs/Architecture/CosmosPlayer_Architecture_and_API.md §2.2, §2.3, §8.3, §8.5
// See docs/task/C1-task-12.md

use std::sync::Arc;
use std::sync::mpsc;
use std::thread;

use crate::Player;
use crate::PlayerConfig;
use crate::control::ControlCommand;
use crate::error::CommandError;
use crate::operations::OperationId;

/// Compile-time assertion helper (repo convention).
fn assert_send_sync<T: Send + Sync>() {}

/// Returns a valid `PlayerConfig` with the given native-call admission limit.
fn config(limit: usize) -> PlayerConfig {
    PlayerConfig {
        max_parallel_native_calls: limit,
        ..Default::default()
    }
}

/// A `Play` command carrying a placeholder operation ID. `submit_command()`
/// assigns its own `OperationId`, so this placeholder is never observed.
fn play() -> ControlCommand {
    ControlCommand::Play {
        op_id: OperationId::new(),
    }
}

#[test]
fn fifo_commands_are_processed_in_submission_order() {
    // C1-12 test 1: the control executor receives commands in the order they
    // were submitted (§2.3 FIFO). The executor thread records each received
    // `OperationId` in arrival order and returns the ledger when it exits, so
    // `join()` after `shutdown()` yields the full receipt order deterministically.
    let player = Player::new(config(4)).expect("Player::new should succeed");

    let mut submitted = Vec::new();
    for _ in 0..3 {
        let id = player
            .inner
            .control
            .submit_command(play())
            .expect("command submitted before shutdown is accepted");
        submitted.push(id);
    }

    // `shutdown()` enqueues `Shutdown` after the three commands on the same
    // FIFO channel, so the thread drains the commands first, then exits.
    player.shutdown();
    let handle = player
        .inner
        .control
        .take_join_handle()
        .expect("executor thread handle present");
    let ledger = handle.join().expect("executor thread exits");

    assert_eq!(
        ledger, submitted,
        "executor must process commands in submission order"
    );
}

#[test]
fn admission_limit_accepts_up_to_limit_then_rejects_one_more() {
    // C1-12 test 2: exactly `limit` commands are accepted; the next one is
    // rejected with `CommandError::PlayerUnavailable` (§8.5). Permits are held
    // in the executor registry until shutdown, so the limit stays saturated
    // and the outcome is deterministic.
    const LIMIT: usize = 3;
    let player = Player::new(config(LIMIT)).expect("Player::new should succeed");

    for _ in 0..LIMIT {
        player
            .inner
            .control
            .submit_command(play())
            .expect("commands up to the limit are accepted");
    }

    let result = player.inner.control.submit_command(play());
    assert!(
        matches!(result, Err(CommandError::PlayerUnavailable)),
        "the command beyond the admission limit must be rejected with PlayerUnavailable"
    );

    player.shutdown();
}

#[test]
fn race_submit_completing_before_shutdown_is_accepted() {
    // C1-12 test 3, directed order A: a command whose submission completes
    // before shutdown is accepted. The submit runs on a separate thread and
    // reports its outcome over an `mpsc` channel; the receive establishes the
    // happens-before edge that guarantees the submit finished before
    // `shutdown()` runs — a directed order, not a timing gamble.
    let player = Player::new(PlayerConfig::default()).expect("Player::new should succeed");
    let inner = Arc::clone(&player.inner);
    let (tx, rx) = mpsc::channel();

    let submitter = thread::spawn(move || {
        let result = inner.control.submit_command(play());
        tx.send(result).expect("result receiver alive");
    });

    let result = rx.recv().expect("submit outcome");
    submitter.join().expect("submitter thread completes");

    assert!(
        result.is_ok(),
        "a command submitted to completion before shutdown must be accepted"
    );

    player.shutdown();
}

#[test]
fn race_shutdown_winning_rejects_subsequent_submit() {
    // C1-12 test 3, directed order B: once shutdown has closed the terminal
    // lifecycle gate, a subsequent submission is rejected with
    // `CommandError::Shutdown` (§2.2, OQ-C1-02: shutdown takes priority).
    // Shutdown runs first on the main thread; the submit then runs on a
    // separate thread, so the order is directed and deterministic.
    let player = Player::new(PlayerConfig::default()).expect("Player::new should succeed");
    player.shutdown();

    let inner = Arc::clone(&player.inner);
    let (tx, rx) = mpsc::channel();
    let submitter = thread::spawn(move || {
        let result = inner.control.submit_command(play());
        tx.send(result).expect("result receiver alive");
    });

    let result = rx.recv().expect("submit outcome");
    submitter.join().expect("submitter thread completes");

    assert!(
        matches!(result, Err(CommandError::Shutdown)),
        "a command submitted after shutdown must be rejected with Shutdown"
    );
}

#[test]
fn repeated_shutdown_does_not_panic() {
    // C1-12 test 4: `shutdown()` is idempotent via the terminal lifecycle
    // gate; repeated calls do not panic (§2.2). Reaching the end of the test
    // without a panic is the assertion.
    let player = Player::new(PlayerConfig::default()).expect("Player::new should succeed");

    player.shutdown();
    player.shutdown();
    player.shutdown();
}

#[test]
fn drop_exits_the_executor_thread() {
    // C1-12 test 5: dropping the `Player` initiates shutdown and the executor
    // thread exits (§2.2: Drop does not block; the thread exits on `Shutdown`
    // or channel closure). The join handle is taken before the drop so the
    // test owns it and can prove the thread terminated.
    let player = Player::new(PlayerConfig::default()).expect("Player::new should succeed");
    let handle = player
        .inner
        .control
        .take_join_handle()
        .expect("executor thread handle present");

    drop(player);

    handle
        .join()
        .expect("executor thread must exit after the Player is dropped");
}

#[test]
fn player_is_send_sync() {
    // C1-12 test 6: compile-time assertion that `Player: Send + Sync` (§2.2):
    // the black-box facade can be shared across threads without `unsafe`.
    assert_send_sync::<Player>();
}

#[test]
fn shutdown_with_pending_commands_is_deadlock_free() {
    // C1-12 test 7: shutting down while commands are pending must not
    // deadlock. Every pending operation is cancelled (its admission permit
    // released) and the executor thread exits, so it can be joined (§2.2,
    // §2.3, §8.5).
    const LIMIT: usize = 4;
    let player = Player::new(config(LIMIT)).expect("Player::new should succeed");

    for _ in 0..LIMIT {
        player
            .inner
            .control
            .submit_command(play())
            .expect("commands up to the limit are accepted");
    }
    assert_eq!(
        player.inner.control.pending_operation_count(),
        LIMIT,
        "all submitted commands must be pending before shutdown"
    );

    // Shutdown while commands are pending.
    player.shutdown();

    // No deadlock: the executor thread exits and can be joined.
    let handle = player
        .inner
        .control
        .take_join_handle()
        .expect("executor thread handle present");
    handle
        .join()
        .expect("executor thread must exit without deadlock");

    // All pending operations were cancelled and their permits released.
    assert_eq!(
        player.inner.control.pending_operation_count(),
        0,
        "shutdown must cancel every pending operation"
    );
}
