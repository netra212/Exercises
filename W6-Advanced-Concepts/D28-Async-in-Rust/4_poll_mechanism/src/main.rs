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
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
        self.count += 1;
        println!("Polling... count is now {}", self.count);

        if self.count < 3 {
            // TODO: signal the runtime to poll again using the waker
            Poll::Pending
        } else {
            // TODO: return the final count wrapped in Poll::Ready
            Poll::Ready(self.count)
        }
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// poll method:
//   - Without calling wake_by_ref(), the executor never polls again and the future stalls
//   - Look up: cx.waker().wake_by_ref(), Poll::Pending, Poll::Ready

#[tokio::main]
async fn main() {
    let future = CounterFuture { count: 0 };
    let result = future.await;
    println!("Final result: {:?}", result);
}
