#[cfg(test)]
mod setup;

use std::time::Duration;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

// TODO: Implement a blocking task that uses std::thread::sleep
// Research: How std::thread::sleep blocks the entire thread
// BLOCKING - stops everything, waits doing nothing
fn blocking_task(id: u32) {
    println!("Blocking task {} started", id);
    // Replace this placeholder with std::thread::sleep(Duration::from_secs(2))
    std::thread::sleep(Duration::from_millis(10));
    println!("Blocking task {} finished", id);
}

// TODO: Implement an async non-blocking task that uses tokio::time::sleep
// Research: How tokio::time::sleep().await yields control back to the runtime
// NON-BLOCKING - gives control back while waiting
async fn non_blocking_task(id: u32) {
    println!("Non-blocking task {} started", id);
    // Replace this placeholder with tokio::time::sleep(Duration::from_secs(2)).await
    tokio::time::sleep(Duration::from_millis(10)).await;
    println!("Non-blocking task {} finished", id);
}

#[tokio::main]
async fn main() {
    println!("=== BLOCKING CODE ===");
    let start = std::time::Instant::now();

    // TODO: Run three blocking tasks sequentially
    // Research: Sequential execution means one task runs after another completes
    // Call blocking_task(1), blocking_task(2), and blocking_task(3)
    println!("(Tasks not yet implemented)");

    println!("Total time: {:?}\n", start.elapsed());
    // Each task waits, one after another = 6 seconds total

    println!("=== NON-BLOCKING CODE ===");
    let start = std::time::Instant::now();

    // TODO: Run three non-blocking tasks concurrently using tokio::join!
    // Research: tokio::join! macro for running multiple async tasks at the same time
    // Use: tokio::join!(non_blocking_task(1), non_blocking_task(2), non_blocking_task(3))
    println!("(Tasks not yet implemented)");

    println!("Total time: {:?}", start.elapsed());
    // All tasks run at the same time = only 2 seconds total!
}
