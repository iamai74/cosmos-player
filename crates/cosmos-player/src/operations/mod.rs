// Module: operations
// Defines OperationId and OperationHandle
// See docs/Architecture/CosmosPlayer_Architecture_and_API.md sections §6.2, §8.2, §11

use std::fmt::Display;

use uuid::Uuid;

use crate::error::OperationError;
use crate::types::OperationResult;

/// Unique public identifier for an accepted operation.
///
/// Backed by a UUID v4; the canonical string format is the UUID itself.
/// `Display` is kept (D-09) so operation IDs can be used for correlation in
/// logs and events. The internal generation mechanism stays private — there
/// is no public constructor. See §8.2, §11, §17 of the architecture
/// specification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OperationId(Uuid);

impl OperationId {
    /// Creates a new operation ID with a randomly generated UUID v4.
    ///
    /// Internal only: the generation mechanism stays private per §17.
    #[allow(dead_code)]
    pub(crate) fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// Returns the underlying UUID (for in-crate use and testing only).
    #[allow(dead_code)]
    pub(crate) fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl Display for OperationId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Cloneable handle for an accepted operation.
///
/// The handle exposes the operation's `OperationId` and a repeatable
/// `wait()` for its terminal result. It does not provide `cancel()`
/// (excluded from MVP per §6.2). The completion cell is implemented in C2;
/// until then `wait()` never resolves.
#[derive(Clone)]
pub struct OperationHandle {
    operation_id: OperationId,
    // C2 fills the shared completion cell here.
}

impl OperationHandle {
    /// Creates a new handle for the given operation ID.
    ///
    /// Internal only: the handle is created by `Player` when an operation is
    /// accepted. There is no public constructor.
    #[allow(dead_code)]
    pub(crate) fn new(operation_id: OperationId) -> Self {
        Self { operation_id }
    }

    /// Returns the operation ID associated with this handle.
    pub fn id(&self) -> OperationId {
        self.operation_id
    }

    /// Awaits the terminal result of the operation.
    ///
    /// C0 shell: the completion cell is not yet implemented (C2), so this
    /// future never resolves and never returns.
    pub async fn wait(&self) -> Result<OperationResult, OperationError> {
        std::future::pending::<Result<OperationResult, OperationError>>().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_copy<T: Copy>() {}
    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn test_operation_id_uniqueness() {
        let id1 = OperationId::new();
        let id2 = OperationId::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_operation_id_is_uuid_v4() {
        let id = OperationId::new();
        assert_eq!(id.as_uuid().get_version(), Some(uuid::Version::Random));
        // Version nibble of byte 6 (0-indexed) must be 4.
        assert_eq!(id.as_uuid().as_bytes()[6] >> 4, 4);
    }

    #[test]
    fn test_operation_id_traits() {
        assert_copy::<OperationId>();
        assert_send_sync::<OperationId>();
    }

    #[test]
    fn test_operation_id_copy() {
        let id = OperationId::new();
        let id_copy = id;
        assert_eq!(id, id_copy);
    }

    #[test]
    fn test_operation_id_display() {
        // D-09: `Display for OperationId` is kept; the formatted string must
        // be the underlying UUID itself and round-trip through UUID parsing.
        let id = OperationId::new();
        let s = format!("{id}");
        assert_eq!(s, id.as_uuid().to_string());
        assert!(Uuid::parse_str(&s).is_ok());
    }

    #[test]
    fn test_operation_handle_id() {
        let id = OperationId::new();
        let handle = OperationHandle::new(id);
        assert_eq!(handle.id(), id);
    }

    #[test]
    fn test_operation_handle_clone_shares_id() {
        let id = OperationId::new();
        let handle = OperationHandle::new(id);
        let clone = handle.clone();
        assert_eq!(handle.id(), id);
        assert_eq!(clone.id(), id);
    }
}
