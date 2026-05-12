#[cfg(test)]
mod setup;

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

// TODO: define a CountFuture struct with a count: u32 field
struct CountFuture {
    count: u32,
}

impl Future for CountFuture {
    type Output = String;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
        // TODO: increment count, print it, wake if count < 3, else return Ready
        self.count += 1;
        println!("Poll #{}: count = {}", self.count, self.count);

        if self.count < 3 {
            // TODO: call wake_by_ref() so the runtime polls again
            Poll::Pending
        } else {
            Poll::Ready("Done!".to_string())
        }
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// poll / waker:
//   - Without wake_by_ref() the executor parks the future forever — it needs the signal
//   - Look up: cx.waker().wake_by_ref(), Waker, Poll enum

#[tokio::main]
async fn main() {
    println!("Starting future...\n");

    let future = CountFuture { count: 0 };
    let result = future.await;

    println!("\nResult: {}", result);
}
