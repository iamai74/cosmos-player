// Module: control
// Per-Player serialized control executor: a background thread processes
// `ControlCommand`s from an `mpsc` channel in FIFO order (§2.3). Command
// processing is a no-op placeholder in C1; real handlers arrive in C2/C7.
// See docs/Architecture/CosmosPlayer_Architecture_and_API.md §2.3
// See docs/implementation/C1-ImplementationPlan.md C1-03
//
// These types are wired into the `Player` facade in C1-task-07 and later;
// until then they are only exercised by the module's tests below, so the
// `dead_code` lint is suppressed per item. Remove the `#[allow(dead_code)]`
// attributes once production code uses the executor.

use std::sync::{Mutex, mpsc};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::operations::OperationId;
use crate::source::{MediaMetadata, MediaSource, TrackId};

/// A command queued on the control executor channel.
///
/// Each variant carries the data needed by the (future) command handler;
/// `op_id` is assigned by `submit_command()` (C1-task-04). The `Shutdown`
/// variant stops the executor thread.
///
/// The variant shapes are fixed by C1-task-03; `large_enum_variant` is
/// suppressed because the large `SetSource` payload is spec-mandated.
#[allow(dead_code, clippy::large_enum_variant)]
pub(crate) enum ControlCommand {
    SetSource {
        source: MediaSource,
        metadata: Option<MediaMetadata>,
        op_id: OperationId,
    },
    Play {
        op_id: OperationId,
    },
    Pause {
        op_id: OperationId,
    },
    Stop {
        op_id: OperationId,
    },
    Seek {
        position: Duration,
        op_id: OperationId,
    },
    SelectTrack {
        track_id: TrackId,
        op_id: OperationId,
    },
    Shutdown,
}

/// Per-Player serialized control executor.
///
/// Owns the sender of the channel to the executor's background thread and
/// that thread's `JoinHandle`. Commands are processed sequentially (FIFO,
/// non-reentrant) on the executor thread; blocking work never runs here
/// (§2.3). The executor is `Send + Sync` so the facade can submit commands
/// from any thread.
#[allow(dead_code)]
pub(crate) struct ControlExecutor {
    tx: mpsc::Sender<ControlCommand>,
    handle: Mutex<Option<JoinHandle<()>>>,
}

#[allow(dead_code)]
impl ControlExecutor {
    /// Spawns the executor's background thread and returns the executor.
    ///
    /// The thread loops on the command channel, processes each command
    /// sequentially (C1: receipt only, no-op), and exits on `Shutdown` or
    /// when the channel closes.
    ///
    /// # Errors
    ///
    /// Returns `Err(())` if the background thread cannot be spawned.
    pub(crate) fn new() -> Result<Self, ()> {
        let (tx, rx) = mpsc::channel();
        // `thread::spawn` panics instead of returning an error when it
        // cannot start the thread, so the spawn is wrapped to turn that
        // failure into `Err(())`.
        let handle = std::panic::catch_unwind(|| {
            std::thread::spawn(move || {
                for cmd in rx {
                    if matches!(cmd, ControlCommand::Shutdown) {
                        break;
                    }
                }
            })
        });
        match handle {
            Ok(handle) => Ok(Self {
                tx,
                handle: Mutex::new(Some(handle)),
            }),
            Err(_) => Err(()),
        }
    }

    /// Sends a command to the executor thread, preserving FIFO order.
    ///
    /// # Errors
    ///
    /// Returns `Err(())` if the channel is closed (executor thread exited).
    pub(crate) fn submit(&self, cmd: ControlCommand) -> Result<(), ()> {
        match self.tx.send(cmd) {
            Ok(_) => Ok(()),
            Err(_) => Err(()),
        }
    }

    /// Signals the executor thread to exit.
    ///
    /// Sends the `Shutdown` command; send failures (thread already exited)
    /// are ignored, so repeated calls are safe.
    pub(crate) fn shutdown(&self) {
        let _ = self.tx.send(ControlCommand::Shutdown);
    }
}

impl Clone for ControlExecutor {
    fn clone(&self) -> Self {
        Self {
            tx: self.tx.clone(),
            handle: Mutex::new(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compile-time assertion helper.
    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn new_spawns_background_thread() {
        let executor = ControlExecutor::new().unwrap();
        assert!(
            executor.handle.lock().unwrap().is_some(),
            "executor thread handle must be present after `new()`"
        );
        // The channel receiver lives on the executor thread: a successful
        // send proves the thread is alive.
        executor
            .submit(ControlCommand::Pause {
                op_id: OperationId::new(),
            })
            .unwrap();
        executor.shutdown();
        let handle = executor.handle.lock().unwrap().take().unwrap();
        handle.join().unwrap();
    }

    #[test]
    fn command_is_received_by_executor_thread() {
        let executor = ControlExecutor::new().unwrap();
        let handle = executor.handle.lock().unwrap().take().unwrap();
        executor
            .submit(ControlCommand::Play {
                op_id: OperationId::new(),
            })
            .unwrap();
        executor.shutdown();
        // FIFO: the executor processes the `Play` command before `Shutdown`,
        // so the thread can only exit after the command was received.
        handle.join().unwrap();
    }

    #[test]
    fn shutdown_stops_executor_thread() {
        let executor = ControlExecutor::new().unwrap();
        executor.shutdown();
        let handle = executor.handle.lock().unwrap().take().unwrap();
        handle.join().unwrap();
    }

    #[test]
    fn dropping_all_senders_closes_channel() {
        let executor = ControlExecutor::new().unwrap();
        let clone = executor.clone();
        let handle = executor.handle.lock().unwrap().take().unwrap();
        drop(executor);
        drop(clone);
        // All senders are dropped, the channel closes, and the thread exits.
        handle.join().unwrap();
    }

    #[test]
    fn submit_after_shutdown_returns_error() {
        let executor = ControlExecutor::new().unwrap();
        executor.shutdown();
        let handle = executor.handle.lock().unwrap().take().unwrap();
        handle.join().unwrap();
        assert!(
            executor
                .submit(ControlCommand::Play {
                    op_id: OperationId::new(),
                })
                .is_err(),
            "submit must fail once the executor thread has exited"
        );
    }

    #[test]
    fn executor_is_send_sync() {
        assert_send_sync::<ControlExecutor>();
    }
}
