//! Integration test: proves `HeaderError` is nameable from an external crate.
//!
//! `MediaSource::with_header` returns `Result<Self, HeaderError>`, so external
//! code must be able to name the error type and match its variants. This file
//! is compiled as a separate crate against `cosmos_player`, which proves the
//! export works across the crate boundary (finding R-03).

use cosmos_player::{HeaderError, MediaLocation, MediaSource};

#[test]
// The matches below each have a single named arm plus a `_` catch-all, which
// is the required form for matching `#[non_exhaustive]` enums from an
// external crate; `single_match` does not recognize that intent.
#[allow(clippy::single_match)]
fn header_error_is_nameable_from_external_crate() {
    let location = MediaLocation::File("/tmp/a.mp3".into());

    // An empty header name is rejected with `HeaderError::InvalidName`. The
    // error is bound to a value of the public type `cosmos_player::HeaderError`,
    // which external code can only name if the export exists.
    let err: HeaderError = MediaSource::new(location).with_header("", "v").unwrap_err();

    // `HeaderError` is `#[non_exhaustive]`, so external code must match with a
    // catch-all arm.
    match &err {
        HeaderError::InvalidName(msg) => assert!(!msg.is_empty()),
        _ => {}
    }
    assert!(!format!("{err}").is_empty());

    // A header value containing CR is rejected with `HeaderError::InvalidValue`.
    let err: HeaderError = MediaSource::new(MediaLocation::File("/tmp/a.mp3".into()))
        .with_header("X-Test", "bad\rvalue")
        .unwrap_err();

    match &err {
        HeaderError::InvalidValue(msg) => assert!(!msg.is_empty()),
        _ => {}
    }
    assert!(!format!("{err}").is_empty());
}
