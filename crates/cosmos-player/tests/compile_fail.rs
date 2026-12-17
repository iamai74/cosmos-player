//! Compile-fail checks for C0 visibility and `!Clone` (R-08, D-07).
//!
//! These tests run via trybuild and prove that:
//! - internal engine types are not nameable from outside the crate
//! - subscription types are not `Clone`

#[test]
fn compile_fail() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/*.rs");
}
