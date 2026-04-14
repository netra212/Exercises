#[cfg(test)]
mod setup;

use tokio::time::{sleep, Duration};

async fn long_running_task(id: u32) {
    println!("Task {} started", id);

    for i in 1..=10 {
        sleep(Duration::from_millis(500)).await;
        println!("Task {} - step {}", id, i);
    }

    println!("Task {} completed", id);
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

#[tokio::main]
async fn main() {
    println!("=== Without Cancellation ===");
    long_running_task(1).await;
    println!();

    println!("=== With Cancellation ===");

    // TODO: spawn long_running_task(2) with tokio::spawn and store the JoinHandle
    let task = tokio::spawn(async {});

    // Let it run for a bit
    sleep(Duration::from_secs(2)).await;

    // TODO: cancel the task by calling .abort() on the handle
    println!("Cancelling task 2...");

    // TODO: await the task and match Ok / Err(cancelled) / Err(other)
    let _ = task.await;
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// tokio::spawn + abort:
//   - tokio::spawn returns a JoinHandle — call .abort() on it to cancel
//   - Look up: JoinHandle::abort, JoinError::is_cancelled
