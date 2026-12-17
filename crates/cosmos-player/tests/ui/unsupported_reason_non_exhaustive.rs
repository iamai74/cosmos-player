// `UnsupportedReason` is `#[non_exhaustive]` (variants are provisional per D-05),
// so an external exhaustive match without a wildcard must fail to compile.

fn check(reason: cosmos_player::UnsupportedReason) {
    let _ = match reason {
        cosmos_player::UnsupportedReason::NotSupported => {}
        cosmos_player::UnsupportedReason::Platform => {}
        cosmos_player::UnsupportedReason::Format => {}
    };
}

fn main() {
    let _ = check;
}
