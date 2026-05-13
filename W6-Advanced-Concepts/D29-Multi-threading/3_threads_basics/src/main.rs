#[cfg(test)]
mod setup;

use std::thread;
use std::time::{Duration, Instant};

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("📦 Sequential - One worker doing all tasks\n");

    let start = Instant::now();

    package_item(); // Takes 5 seconds - WAITING...
    print_label(); // Takes 3 seconds - WAITING...
    update_inventory(); // Takes 2 seconds - WAITING...

    let elapsed = start.elapsed();
    println!("\n⏱️  Total time: {:.1} seconds", elapsed.as_secs_f64());
    println!("(5 + 3 + 2 = 10 seconds)\n");

    println!("========================================\n");
    println!("========================================\n");
    println!("========================================\n");

    multi_thread_example();
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

fn package_item() {
    println!("📦 Packaging item... (5 seconds)");
    thread::sleep(Duration::from_secs(5));
    println!("✅ Packaging complete!");
}

fn print_label() {
    println!("🏷️  Printing shipping label... (3 seconds)");
    thread::sleep(Duration::from_secs(3));
    println!("✅ Label printed!");
}

fn update_inventory() {
    println!("📊 Updating inventory system... (2 seconds)");
    thread::sleep(Duration::from_secs(2));
    println!("✅ Inventory updated!");
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

fn multi_thread_example() {
    println!("🚀 Parallel - Warehouse team working together!\n");

    let start = Instant::now();

    // TODO: spawn three threads (one per task) and join them all before measuring elapsed
    let _handle1 = todo!();

    let _handle2 = todo!();

    let _handle3 = todo!();

    // TODO: join all three handles
    todo!();

    let elapsed = start.elapsed();
    println!("\n⏱️  Total time: {:.1} seconds", elapsed.as_secs_f64());
    println!("(Only 5 seconds - the longest task!)\n");
    println!("🎉 2x faster with warehouse team!");
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// thread::spawn / join:
//   - Pass a closure to thread::spawn; the closure captures what it needs by move
//   - Call .join().unwrap() on each JoinHandle to wait for that thread to finish
//   - Look up: std::thread::spawn, JoinHandle::join
