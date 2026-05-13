#[cfg(test)]
mod setup;

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn run_shared_printer() {
    println!("🖨️  Multiple Print Jobs Sharing a Network Printer!\n");

    // TODO: wrap shared data in Arc::new(Mutex::new(...))
    let printer = Arc::new(Mutex::new("Settings: Color".to_string()));
    let mut handles = vec![];

    for job_number in 1..=3 {
        // TODO: clone the Arc for this thread, lock the mutex inside the thread, modify via *config
        let my_printer = Arc::clone(&printer);

        let handle = thread::spawn(move || {
            let mut config = my_printer.lock().unwrap();
            println!("📄 Job {}: Got access! Printer {}!", job_number, config);
            thread::sleep(Duration::from_millis(100));
            *config = "Settings: Black & White".to_string();
            println!("📄 Job {}: Changed to {}!", job_number, config);
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("\n✅ All print jobs completed!");
}

fn count_print_jobs() -> i32 {
    // TODO: use Arc<Mutex<i32>> as a thread-safe counter, incrementing it in 10 threads
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter_clone = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter_clone.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let final_count = *counter.lock().unwrap();
    final_count
}

fn main() {
    run_shared_printer();
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// Arc + Mutex pattern:
//   - Arc gives shared ownership across threads; Mutex gives exclusive mutable access
//   - Clone the Arc (not the Mutex) before moving into each thread
//   - Look up: std::sync::{Arc, Mutex}, Arc::clone, MutexGuard, deref (*)
