#[cfg(test)]
mod setup;

use std::time::Duration;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

// BLOCKING — use std::thread::sleep to simulate a slow synchronous task
fn blocking_task(id: u32) {
    println!("Blocking task {} started", id);
    std::thread::sleep(Duration::from_millis(10));
    println!("Blocking task {} finished", id);
}

// NON-BLOCKING — use tokio::time::sleep().await so the runtime can run other tasks
async fn non_blocking_task(id: u32) {
    println!("Non-blocking task {} started", id);
    tokio::time::sleep(Duration::from_millis(10)).await;
    println!("Non-blocking task {} finished", id);
}

#[tokio::main]
async fn main() {
    println!("=== BLOCKING CODE ===");
    let start = std::time::Instant::now();

    // TODO: call blocking_task(1), (2), (3) sequentially
    println!("(Tasks not yet implemented)");

    println!("Total time: {:?}\n", start.elapsed());

    println!("=== NON-BLOCKING CODE ===");
    let start = std::time::Instant::now();

    // TODO: run all three non_blocking_task calls concurrently with tokio::join!
    println!("(Tasks not yet implemented)");

    println!("Total time: {:?}", start.elapsed());
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// sequential vs concurrent:
//   - Sequential: just call each function one after another
//   - Concurrent: tokio::join! takes multiple futures and drives them at the same time
//   - Look up: tokio::join! macro
