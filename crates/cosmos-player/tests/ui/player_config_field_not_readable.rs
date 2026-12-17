// `PlayerConfig` fields are private (D-01), so external field access must fail
// to compile.

fn read(config: &cosmos_player::PlayerConfig) -> usize {
    config.max_attempts
}

fn main() {
    let _ = read;
}
