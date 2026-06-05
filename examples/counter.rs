use actom::{actor, actor_impl};

#[actor]
pub struct Counter {
    count: u32,
}

#[actor_impl]
impl Counter {
    async fn increment(&mut self) {
        self.count += 1;
    }

    async fn get_count(&self) -> u32 {
        self.count
    }
}

#[tokio::main]
async fn main() {
    let handle = Counter { count: 24 }.spawn();
    handle.increment().await;
    handle.increment().await;
    let count = handle.get_count().await;
    println!("Count: {count}");

    drop(handle);
}
