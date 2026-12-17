// `PlayerConfig` fields are private (D-01), so external struct-literal
// construction must fail to compile.

fn main() {
    let config = cosmos_player::PlayerConfig {
        max_attempts: 5,
        ..Default::default()
    };
    let _ = config;
}
