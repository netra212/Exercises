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

    // Create a task handle
    let task = tokio::spawn(long_running_task(2));

    // Let it run for a bit
    sleep(Duration::from_secs(2)).await;

    // Cancel the task by dropping it
    println!("Cancelling task 2...");
    task.abort();

    // Check if cancelled
    match task.await {
        Ok(_) => println!("Task completed normally"),
        Err(e) if e.is_cancelled() => println!("Task was cancelled!"),
        Err(e) => println!("Task failed: {}", e),
    }
}
