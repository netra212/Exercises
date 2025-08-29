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

    // TODO: Spawn a task using tokio::spawn() with long_running_task(2)
    // Research: tokio::spawn returns a JoinHandle that can be used to control the task
    let task = tokio::spawn(async {});

    // Let it run for a bit
    sleep(Duration::from_secs(2)).await;

    // TODO: Cancel the task by calling .abort() on the task handle
    // Research: JoinHandle::abort() method for task cancellation

    println!("Cancelling task 2...");

    // TODO: Await the task result and match on the Result
    // - Ok(_) => Task completed normally
    // - Err(e) if e.is_cancelled() => Task was cancelled
    // - Err(e) => Task failed with other error
    // Research: JoinError methods (is_cancelled(), is_panic())
    let _ = task.await;
}
