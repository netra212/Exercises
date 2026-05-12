#[cfg(test)]
mod setup;

use std::sync::Mutex;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("🖨️  Network Printer - Shared Settings!\n");

    // TODO: create a Mutex wrapping "Settings: Color"
    let printer = todo!();

    // Print Job 1
    {
        // TODO: lock the mutex with .lock().unwrap() and modify the value via *config
        let mut config = todo!();
        println!("📄 Job 1: Current printer {}!", config);
        todo!(); // assign "Settings: Black & White" via dereference
        println!("📄 Job 1: Changed to {}!", config);
    }

    println!("🔓 Printer settings unlocked!\n");

    // Print Job 2
    {
        // TODO: lock again and read the updated value
        let config = todo!();
        println!("📄 Job 2: Found printer {}!", config);
    }

    println!("🔓 Printer settings unlocked again!");
    println!("\n✅ All print jobs used the printer safely!");
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// Mutex basics:
//   - Mutex::new(value) wraps any value; .lock().unwrap() returns a MutexGuard
//   - Dereference the guard with * to read or assign a new value
//   - The lock is released automatically when the guard goes out of scope
//   - Look up: std::sync::Mutex, MutexGuard, deref coercion
