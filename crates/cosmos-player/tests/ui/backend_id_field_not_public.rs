fn main() {
    // `BackendId`'s field is private (D-06 / §11). External code cannot
    // construct it directly by tuple-field syntax, nor read `.0`.
    let id = cosmos_player::BackendId("test".to_string());
    let _ = id.0;
}
