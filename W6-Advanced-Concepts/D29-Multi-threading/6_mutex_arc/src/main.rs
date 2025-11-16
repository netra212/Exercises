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

    // TODO: Wrap shared data in Arc::new(Mutex::new())
    // Research: Why do we need both Arc and Mutex? What does each provide?
    let printer = Arc::new(Mutex::new("Settings: Color".to_string()));
    let mut handles = vec![];

    // Each print job wants to use the printer
    for job_number in 1..=3 {
        // TODO: Use Arc::clone() to create a reference for this thread
        // Research: What's the difference between Arc::clone() and .clone()?
        let my_printer = Arc::clone(&printer);

        let handle = thread::spawn(move || {
            // TODO: Acquire the mutex lock with .lock().unwrap()
            // Research: What happens if another thread holds the lock?
            let mut config = my_printer.lock().unwrap();

            println!("📄 Job {}: Got access! Printer {}!", job_number, config);

            // Print job processes for a while
            thread::sleep(Duration::from_millis(100));

            // TODO: Use dereference operator (*) to modify the locked data
            // Research: Why do we need to dereference to modify the value?
            *config = "Settings: Black & White".to_string();

            println!("📄 Job {}: Changed to {}!", job_number, config);

            // When config is dropped here, the printer lock is released!
        });

        handles.push(handle);
    }

    // Wait for all print jobs to finish
    for handle in handles {
        handle.join().unwrap();
    }

    println!("\n✅ All print jobs completed!");
}

fn count_print_jobs() -> i32 {
    // TODO: Create a thread-safe counter using Arc<Mutex<i32>>
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        // TODO: Clone the Arc for each thread
        let counter_clone = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            // TODO: Lock the mutex and increment the counter
            let mut num = counter_clone.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    // TODO: Return the final counter value
    let final_count = *counter.lock().unwrap();
    final_count
}

fn main() {
    run_shared_printer();
}
