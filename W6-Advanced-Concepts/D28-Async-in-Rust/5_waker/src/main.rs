#[cfg(test)]
mod setup;

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

// TODO: Define a CountFuture struct with a count field of type u32
// Research: How to define structs in Rust
struct CountFuture {
    count: u32,
}

impl Future for CountFuture {
    type Output = String;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
        // TODO: Implement the poll method for CountFuture
        // - Increment the count field
        // - Print the current poll number and count
        // - If count < 3: call cx.waker().wake_by_ref() and return Poll::Pending
        // - Otherwise: return Poll::Ready("Done!".to_string())
        // Research: Poll enum, waker().wake_by_ref(), Poll::Pending vs Poll::Ready
        self.count += 1;
        println!("Poll #{}: count = {}", self.count, self.count);

        if self.count < 3 {
            // TODO: Use the waker to tell the runtime to poll again
            // Research: cx.waker().wake_by_ref()
            Poll::Pending
        } else {
            Poll::Ready("Done!".to_string())
        }
    }
}

#[tokio::main]
async fn main() {
    println!("Starting future...\n");

    let future = CountFuture { count: 0 };
    let result = future.await;

    println!("\nResult: {}", result);
}
