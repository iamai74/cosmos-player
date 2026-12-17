fn main() {
    // `BackendId`'s field is private (D-06 / §11). External code cannot
    // read the inner `String` via `.0`.
    #[allow(unreachable_code)]
    {
        let id: cosmos_player::BackendId = todo!();
        let _ = id.0;
    }
}
