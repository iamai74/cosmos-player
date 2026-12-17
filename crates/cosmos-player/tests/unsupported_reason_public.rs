//! Integration test: proves `UnsupportedReason` is nameable from an external crate.
//!
//! `CapabilityStatus::Unsupported` carries an `UnsupportedReason` payload, so external
//! code must be able to name the type and match its variants (finding R-06).
//! This file is compiled as a separate crate against `cosmos_player`, which proves
//! the export works across the crate boundary.
//!
//! The variant set is provisional: §7.5 of the architecture specification defers the
//! exact variants (D-05).

use cosmos_player::{CapabilityStatus, UnsupportedReason};

#[test]
fn unsupported_reason_is_nameable_from_external_crate() {
    let status = CapabilityStatus::Unsupported(UnsupportedReason::NotSupported);
    assert!(matches!(status, CapabilityStatus::Unsupported(_)));

    let status = CapabilityStatus::Unsupported(UnsupportedReason::Platform);
    assert!(matches!(status, CapabilityStatus::Unsupported(_)));

    let status = CapabilityStatus::Unsupported(UnsupportedReason::Format);
    assert!(matches!(status, CapabilityStatus::Unsupported(_)));
}

#[test]
fn unsupported_reason_matches_externally_with_wildcard() {
    fn describe(reason: UnsupportedReason) -> &'static str {
        match reason {
            UnsupportedReason::NotSupported => "not supported",
            UnsupportedReason::Platform => "platform",
            UnsupportedReason::Format => "format",
            _ => "other",
        }
    }

    assert_eq!(describe(UnsupportedReason::NotSupported), "not supported");
    assert_eq!(describe(UnsupportedReason::Platform), "platform");
    assert_eq!(describe(UnsupportedReason::Format), "format");
}
