use std::time::Duration;

// BLOCKING - stops everything, waits doing nothing
fn blocking_task(id: u32) {
    println!("Blocking task {} started", id);
    std::thread::sleep(Duration::from_secs(2));  // Thread is frozen for 2 seconds
    println!("Blocking task {} finished", id);
}

// NON-BLOCKING - gives control back while waiting
async fn non_blocking_task(id: u32) {
    println!("Non-blocking task {} started", id);
    tokio::time::sleep(Duration::from_secs(2)).await;  // Other tasks can run during this
    println!("Non-blocking task {} finished", id);
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

#[tokio::main]
async fn main() {
    println!("=== BLOCKING CODE ===");
    let start = std::time::Instant::now();

    blocking_task(1);
    blocking_task(2);
    blocking_task(3);

    println!("Total time: {:?}\n", start.elapsed());
    // Each task waits, one after another = 6 seconds total

    println!("=== NON-BLOCKING CODE ===");
    let start = std::time::Instant::now();

    // Run all tasks concurrently
    tokio::join!(
        non_blocking_task(1),
        non_blocking_task(2),
        non_blocking_task(3)
    );

    println!("Total time: {:?}", start.elapsed());
    // All tasks run at the same time = only 2 seconds total!
}
