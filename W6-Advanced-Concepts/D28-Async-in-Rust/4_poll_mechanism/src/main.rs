#[cfg(test)]
mod setup;

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

// Custom Future that counts to 3
struct CounterFuture {
    count: u32,
}

impl Future for CounterFuture {
    // TODO 1: Set the Output associated type to u32 instead of ()
    // Research: Future trait associated types
    type Output = u32;

    // TODO 2: Make sure poll method signature is correct with Pin<&mut Self> and cx: &mut Context
    // You need `mut self` to modify the count field
    // Research: Pin, Context, and mutable access in poll
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
        self.count += 1;
        println!("Polling... count is now {}", self.count);

        if self.count < 3 {
            // TODO 3: Use cx.waker().wake_by_ref() here to signal readiness
            // This tells the runtime to poll this future again
            // Research: Waker and wake_by_ref()

            // Without calling wake_by_ref(), the executor won't know to poll again
            Poll::Pending
        } else {
            // TODO 4: Return Poll::Ready with self.count when count >= 3
            // Research: Poll::Ready and returning values

            // Should return the final count value
            Poll::Ready(self.count)
        }
    }
}

#[tokio::main]
async fn main() {
    let future = CounterFuture { count: 0 };
    let result = future.await;
    println!("Final result: {:?}", result);
}
