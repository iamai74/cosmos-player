// Module: admission
// Admission gate core for the global native worker slot pool: semaphore-style
// admission with permit-based slot release and a bounded FIFO wait queue
// (capacity 16, no priorities; §8.5).
// See docs/Architecture/CosmosPlayer_Architecture_and_API.md §8.5, §9.4
// See docs/implementation/C1-ImplementationPlan.md C1-01, C1-02
//
// These types are wired into the control executor in C1-task-06; until then
// they are only exercised by the module's tests below, so the `dead_code`
// lint is suppressed per item. Remove the `#[allow(dead_code)]` attributes
// once production code uses the gate.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, mpsc};

/// Maximum number of operations that may wait for a worker slot (§8.5).
#[allow(dead_code)]
pub(crate) const MAX_WAITERS: usize = 16;

/// Outcome of an admission attempt for one native worker slot.
///
/// `Admitted` carries the permit that holds the slot until it is dropped.
/// `Queued` carries a slot that is handed over when a slot is released;
/// dropping it without `wait()` cancels the wait. `Rejected` means every
/// slot is in use and the wait queue is full, so the call returns
/// synchronously.
#[allow(dead_code)]
pub(crate) enum AdmissionOutcome {
    Admitted(AdmissionPermit),
    Queued(AdmissionSlot),
    Rejected,
}

/// A single admitted worker slot.
///
/// Holds the gate behind an `Arc` so the gate stays alive until the permit
/// is dropped; dropping the permit releases the slot (§8.5).
///
/// Not `Clone`: a slot has a single owner.
#[derive(Debug)]
pub(crate) struct AdmissionPermit {
    gate: Arc<AdmissionGate>,
}

impl Drop for AdmissionPermit {
    fn drop(&mut self) {
        self.gate.release_slot();
    }
}

/// An operation waiting for a worker slot on the gate's FIFO queue.
///
/// `tx` is `Some` while the waiter is live; it is set to `None` when the
/// holder drops its `AdmissionSlot`, marking the waiter as cancelled.
#[derive(Debug)]
struct Waiter {
    id: u64,
    tx: Option<mpsc::Sender<()>>,
}

/// Handle for an operation that could not be admitted immediately and was
/// placed on the bounded FIFO wait queue (§8.5).
///
/// Waiting is established by `wait()`, which blocks until a slot is
/// released and hands over the permit. Dropping the slot before `wait()`
/// cancels the wait; the waiter is skipped on the next release.
///
/// `Send` but not `Sync`: the wait receiver is not shareable across
/// threads.
#[derive(Debug)]
pub(crate) struct AdmissionSlot {
    id: u64,
    rx: mpsc::Receiver<()>,
    gate: Arc<AdmissionGate>,
}

impl Drop for AdmissionSlot {
    fn drop(&mut self) {
        self.gate.cancel_waiter(self.id);
    }
}

#[allow(dead_code)]
impl AdmissionSlot {
    /// Blocks until a worker slot is released and returns the permit for it.
    ///
    /// Returns `Err(())` if the gate is dropped before the slot is released
    /// (the wait channel is closed); the wait is then abandoned without
    /// admitting the operation.
    pub(crate) fn wait(self) -> Result<AdmissionPermit, ()> {
        match self.rx.recv() {
            Ok(()) => Ok(AdmissionPermit {
                gate: Arc::clone(&self.gate),
            }),
            Err(_) => Err(()),
        }
    }
}

/// Admission gate for the global native worker slot pool (§8.5).
///
/// Admits operations up to a configurable limit of concurrent native calls.
/// When the limit is reached, excess `try_acquire` calls are placed on a
/// bounded FIFO wait queue (capacity `MAX_WAITERS`) instead of being
/// rejected; the call is rejected synchronously only when the queue is
/// full.
#[derive(Debug)]
pub(crate) struct AdmissionGate {
    limit: usize,
    state: Mutex<GateState>,
}

#[allow(dead_code)]
#[derive(Debug)]
struct GateState {
    in_use: usize,
    next_waiter_id: u64,
    waiters: VecDeque<Waiter>,
}

#[allow(dead_code)]
impl AdmissionGate {
    /// Creates a gate that admits up to `limit` concurrent native calls.
    ///
    /// The limit comes from `PlayerConfig::max_parallel_native_calls`
    /// (default 4, strictly greater than zero; §9.4). The process-wide
    /// scheduler supplies the value at scheduler initialization.
    pub(crate) fn new(limit: usize) -> Self {
        Self {
            limit,
            state: Mutex::new(GateState {
                in_use: 0,
                next_waiter_id: 0,
                waiters: VecDeque::new(),
            }),
        }
    }

    /// Attempts to acquire one worker slot.
    ///
    /// The gate must be used through an `Arc<AdmissionGate>` (the
    /// process-wide scheduler owns it): the permit returned on admission
    /// clones that `Arc` and keeps the gate alive until the native call
    /// physically completes and the permit is dropped.
    ///
    /// When the limit is reached, the operation is queued on the FIFO wait
    /// queue (capacity `MAX_WAITERS`) instead of being rejected; a full
    /// queue is the only case that returns `Rejected` (§8.5).
    pub(crate) fn try_acquire(self: &Arc<Self>) -> AdmissionOutcome {
        let mut state = self.state.lock().expect(
            "poisoned admission mutex: the critical section only increments \
             the counter and enqueues a waiter, so a panic cannot occur \
             while holding the lock",
        );
        if state.in_use < self.limit {
            state.in_use += 1;
            return AdmissionOutcome::Admitted(AdmissionPermit {
                gate: Arc::clone(self),
            });
        }
        if state.waiters.len() < MAX_WAITERS {
            let (tx, rx) = mpsc::channel();
            let id = state.next_waiter_id;
            state.next_waiter_id += 1;
            state.waiters.push_back(Waiter { id, tx: Some(tx) });
            return AdmissionOutcome::Queued(AdmissionSlot {
                id,
                rx,
                gate: Arc::clone(self),
            });
        }
        AdmissionOutcome::Rejected
    }

    /// Releases one worker slot.
    ///
    /// The slot is transferred to the first live waiter in FIFO order, if
    /// any; cancelled waiters (their `AdmissionSlot` was dropped) are
    /// skipped. Otherwise the slot simply becomes free.
    ///
    /// Guarded so `in_use` never goes below zero: a permit is dropped
    /// exactly once (single ownership) and a slot is only acquired while
    /// the counter is below the limit.
    fn release_slot(&self) {
        let mut state = self.state.lock().expect(
            "poisoned admission mutex: the critical section only decrements \
             the counter, pops a waiter and sends on its channel, so a panic \
             cannot occur while holding the lock",
        );
        state.in_use = state.in_use.saturating_sub(1);
        while let Some(waiter) = state.waiters.pop_front() {
            if let Some(tx) = waiter.tx {
                // The send happens while the lock is held: the standard
                // mpsc channel has an unbounded buffer, so it never blocks,
                // and the receiver is guaranteed to be alive because a
                // concurrent cancellation would block on this same lock.
                tx.send(()).expect(
                    "waiter channel closed: the receiver can only be dropped \
                     while holding this lock, so the send cannot fail",
                );
                state.in_use += 1;
                return;
            }
        }
    }

    /// Marks the waiter with `id` as cancelled by dropping its sender.
    ///
    /// Called from `AdmissionSlot::drop`; a waiter whose slot was dropped
    /// without `wait()` is skipped by `release_slot`. A no-op if the waiter
    /// was already admitted (popped) or unknown.
    fn cancel_waiter(&self, id: u64) {
        let mut state = self.state.lock().expect(
            "poisoned admission mutex: the critical section only clears a \
             waiter's sender, so a panic cannot occur while holding the lock",
        );
        for waiter in state.waiters.iter_mut() {
            if waiter.id == id {
                waiter.tx = None;
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    /// Compile-time assertion helpers.
    fn assert_send<T: Send>() {}

    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn admits_up_to_limit_then_queues() {
        // C1-01 test 1 (updated for C1-02): `try_acquire()` returns
        // `Admitted` up to `limit` times, then `Queued` while the wait
        // queue has space.
        let gate = Arc::new(AdmissionGate::new(3));
        let mut permits = Vec::new();
        for _ in 0..3 {
            match gate.try_acquire() {
                AdmissionOutcome::Admitted(permit) => permits.push(permit),
                _ => panic!("expected Admitted before limit reached"),
            }
        }
        assert!(matches!(gate.try_acquire(), AdmissionOutcome::Queued(_)));
    }

    #[test]
    fn release_one_permit_admits_again() {
        // C1-01 test 2 (updated for C1-02): releasing one permit admits the
        // queued waiter; a new `try_acquire()` is then queued as well.
        let gate = Arc::new(AdmissionGate::new(2));
        let permit_a = match gate.try_acquire() {
            AdmissionOutcome::Admitted(permit) => permit,
            _ => panic!("expected Admitted"),
        };
        let permit_b = match gate.try_acquire() {
            AdmissionOutcome::Admitted(permit) => permit,
            _ => panic!("expected Admitted"),
        };
        let slot = match gate.try_acquire() {
            AdmissionOutcome::Queued(slot) => slot,
            _ => panic!("expected Queued at limit"),
        };
        drop(permit_a);
        // The released slot is transferred to the queued waiter.
        let permit_c = slot.wait().expect("queued slot admitted after release");
        assert!(matches!(gate.try_acquire(), AdmissionOutcome::Queued(_)));
        drop(permit_b);
        drop(permit_c);
        assert!(matches!(gate.try_acquire(), AdmissionOutcome::Admitted(_)));
    }

    #[test]
    fn release_all_permits_admits_up_to_limit_again() {
        // C1-01 test 3 (updated for C1-02): releasing all permits re-admits
        // up to `limit` again.
        let gate = Arc::new(AdmissionGate::new(4));
        let mut permits = Vec::new();
        for _ in 0..4 {
            permits.push(match gate.try_acquire() {
                AdmissionOutcome::Admitted(permit) => permit,
                _ => panic!("expected Admitted"),
            });
        }
        let slot = match gate.try_acquire() {
            AdmissionOutcome::Queued(slot) => slot,
            _ => panic!("expected Queued at limit"),
        };
        for permit in permits.drain(..) {
            drop(permit);
        }
        // The first release transferred the slot to the queued waiter; the
        // remaining releases freed the other slots.
        let permit_c = slot.wait().expect("queued slot admitted after release");
        drop(permit_c);
        let mut re_admitted = Vec::new();
        for _ in 0..4 {
            re_admitted.push(match gate.try_acquire() {
                AdmissionOutcome::Admitted(permit) => permit,
                _ => panic!("expected Admitted after full release"),
            });
        }
        assert!(matches!(gate.try_acquire(), AdmissionOutcome::Queued(_)));
    }

    #[test]
    fn permit_drop_releases_slot() {
        // C1-01 test 4 (updated for C1-02): dropping the permit releases the
        // slot, so the queued waiter is admitted and a new `try_acquire()`
        // succeeds.
        let gate = Arc::new(AdmissionGate::new(1));
        let permit = match gate.try_acquire() {
            AdmissionOutcome::Admitted(permit) => permit,
            _ => panic!("expected Admitted"),
        };
        let slot = match gate.try_acquire() {
            AdmissionOutcome::Queued(slot) => slot,
            _ => panic!("expected Queued at limit"),
        };
        drop(permit);
        let permit_c = slot.wait().expect("queued slot admitted after release");
        drop(permit_c);
        assert!(matches!(gate.try_acquire(), AdmissionOutcome::Admitted(_)));
    }

    #[test]
    fn gate_is_send_sync() {
        // C1-01 test 5: compile-time assertion that `AdmissionGate: Send + Sync`.
        assert_send_sync::<AdmissionGate>();
    }

    #[test]
    fn at_limit_returns_queued_and_release_admits_slot() {
        // C1-02 test 1: at limit, `try_acquire()` returns `Queued`;
        // releasing a permit admits the waiting slot.
        let gate = Arc::new(AdmissionGate::new(1));
        let permit = match gate.try_acquire() {
            AdmissionOutcome::Admitted(permit) => permit,
            _ => panic!("expected Admitted"),
        };
        let slot = match gate.try_acquire() {
            AdmissionOutcome::Queued(slot) => slot,
            _ => panic!("expected Queued at limit"),
        };
        drop(permit);
        let admitted = slot.wait().expect("slot admitted after release");
        drop(admitted);
    }

    #[test]
    fn waiters_admitted_in_fifo_order() {
        // C1-02 test 2: multiple waiters are admitted in FIFO order on
        // sequential releases. Each waiter reports its index on admission
        // and then drops its permit; the admission chain makes the report
        // order deterministic (0, 1, 2).
        let gate = Arc::new(AdmissionGate::new(1));
        let permit = match gate.try_acquire() {
            AdmissionOutcome::Admitted(permit) => permit,
            _ => panic!("expected Admitted"),
        };
        let mut slots = Vec::new();
        for _ in 0..3 {
            slots.push(match gate.try_acquire() {
                AdmissionOutcome::Queued(slot) => slot,
                _ => panic!("expected Queued"),
            });
        }
        let (slot_a, slot_b, slot_c) = (slots.remove(0), slots.remove(0), slots.remove(0));
        let (tx, rx) = mpsc::channel();
        let (tx_a, tx_b, tx_c) = (tx.clone(), tx.clone(), tx.clone());
        let handle_a = std::thread::spawn(move || {
            let permit = slot_a.wait().expect("slot admitted");
            tx_a.send(0).expect("test receiver alive");
            drop(permit);
        });
        let handle_b = std::thread::spawn(move || {
            let permit = slot_b.wait().expect("slot admitted");
            tx_b.send(1).expect("test receiver alive");
            drop(permit);
        });
        let handle_c = std::thread::spawn(move || {
            let permit = slot_c.wait().expect("slot admitted");
            tx_c.send(2).expect("test receiver alive");
            drop(permit);
        });
        drop(tx);
        drop(permit);
        // The timeouts guard against hangs; the expected order is
        // deterministic, not timing-dependent.
        let deadline = std::time::Duration::from_secs(5);
        assert_eq!(rx.recv_timeout(deadline).ok(), Some(0));
        assert_eq!(rx.recv_timeout(deadline).ok(), Some(1));
        assert_eq!(rx.recv_timeout(deadline).ok(), Some(2));
        handle_a.join().expect("waiter thread");
        handle_b.join().expect("waiter thread");
        handle_c.join().expect("waiter thread");
    }

    #[test]
    fn dropped_slot_is_skipped_on_release() {
        // C1-02 test 3: dropping an `AdmissionSlot` without `wait()` cancels
        // the waiter; the next release admits the next non-cancelled waiter.
        let gate = Arc::new(AdmissionGate::new(1));
        let permit = match gate.try_acquire() {
            AdmissionOutcome::Admitted(permit) => permit,
            _ => panic!("expected Admitted"),
        };
        let slot_a = match gate.try_acquire() {
            AdmissionOutcome::Queued(slot) => slot,
            _ => panic!("expected Queued"),
        };
        let slot_b = match gate.try_acquire() {
            AdmissionOutcome::Queued(slot) => slot,
            _ => panic!("expected Queued"),
        };
        drop(slot_a);
        drop(permit);
        let admitted = slot_b
            .wait()
            .expect("slot admitted, cancelled waiter skipped");
        drop(admitted);
    }

    #[test]
    fn queue_full_rejects() {
        // C1-02 test 4: with the wait queue full (`MAX_WAITERS`),
        // `try_acquire()` returns `Rejected`.
        let gate = Arc::new(AdmissionGate::new(1));
        let permit = match gate.try_acquire() {
            AdmissionOutcome::Admitted(permit) => permit,
            _ => panic!("expected Admitted"),
        };
        let mut slots = Vec::new();
        for _ in 0..MAX_WAITERS {
            slots.push(match gate.try_acquire() {
                AdmissionOutcome::Queued(slot) => slot,
                _ => panic!("expected Queued before queue is full"),
            });
        }
        assert!(matches!(gate.try_acquire(), AdmissionOutcome::Rejected));
        drop(permit);
        // The first (FIFO) waiter is admitted by the release.
        let first = slots.remove(0);
        let admitted = first.wait().expect("first waiter admitted");
        drop(admitted);
        drop(slots);
    }

    #[test]
    fn slot_is_send() {
        // C1-02 test 5: compile-time assertion that `AdmissionSlot: Send`
        // (not `Sync`: the wait receiver is not shareable across threads).
        assert_send::<AdmissionSlot>();
    }
}
