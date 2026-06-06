# Actom

Actom (Actor Model) is a proc-macro-based actor framework for rust built on top of tokio.It autogenerate the boilerplate for actor model(handle,message,dispatch) so you don't have to hassle writing code and focus on core business logic.

> **Status:** This project is built for personal use and if it's suitable for your usecase feel free to use and contribute.

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
actom = { path = "path/to/actom" }
tokio = { version = "1", features = ["full"] }
```

> Note: edition = "2024" is required. Actom only works with Tokio as the
> async runtime.

## Usage

Mark your struct with #[actor] and its impl block with #[actor_impl]:
use actom::{actor, actor_impl};

```rust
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
```

The macros generate a message enum, a handle struct, a dispatch function, and a
spawn() method. Calling .spawn() runs the actor in a background Tokio task:

```rust
#[tokio::main]
async fn main() {
    let handle = Counter { count: 24 }.spawn();
    handle.increment().await;
    handle.increment().await;
    let count = handle.get_count().await;
    println!("Count: {count}");
}
```

The handle exposes the same async methods as your impl block. No manual message
creation, channel wiring, or dispatch matching is needed.
Control signals
The handle also provides pause/resume/stop control:
```rust
handle.pause().await; // buffers incoming messages
handle.resume().await; // drains buffer and resumes processing
handle.stop().await; // stops the actor task
```

## How it works
Under the hood, #[actor] and #[actor_impl] generate:
- An enum of message variants (one per method)
- A handle struct with a Sender<Message> and a Sender<ControlSignal>
- A dispatch function that matches messages and calls the corresponding method
- A spawn method that creates two MPSC channels, spawns a Tokio task with a message loop, and returns the handle

Oneshot channels are used for methods that return values, enabling async
request/response semantics.

## Examples

See examples/counter.rs (examples/counter.rs) for a complete working example.
License
MIT or Apache-2.0, at your option
