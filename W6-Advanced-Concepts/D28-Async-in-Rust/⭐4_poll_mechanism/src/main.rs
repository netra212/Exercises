use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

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
            // Not ready yet - wake ourselves to be polled again
            cx.waker().wake_by_ref();
            Poll::Pending
        } else {
            // Ready!
            Poll::Ready(self.count)
        }
    }
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

#[tokio::main]
async fn main() {
    let future = CounterFuture { count: 0 };
    let result = future.await;
    println!("Final result: {}", result);
}
