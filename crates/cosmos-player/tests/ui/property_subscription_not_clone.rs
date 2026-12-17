fn assert_clone<T: Clone>() {}

fn main() {
    assert_clone::<cosmos_player::PropertySubscription>();
}
