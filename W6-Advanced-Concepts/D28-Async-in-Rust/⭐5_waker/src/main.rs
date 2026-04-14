use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

// Custom Future that needs to be polled 3 times
struct CountFuture {
    count: u32,
}

impl Future for CountFuture {
    type Output = String;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
        self.count += 1;
        println!("Poll #{}: count = {}", self.count, self.count);

        if self.count < 3 {
            // Not ready yet - tell runtime to poll again
            cx.waker().wake_by_ref();
            Poll::Pending
        } else {
            // Ready!
            Poll::Ready("Done!".to_string())
        }
    }
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

#[tokio::main]
async fn main() {
    println!("Starting future...\n");

    let future = CountFuture { count: 0 };
    let result = future.await;

    println!("\nResult: {}", result);
}
