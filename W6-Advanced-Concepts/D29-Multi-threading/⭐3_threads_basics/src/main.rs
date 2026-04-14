use std::thread;
use std::time::{Duration, Instant};

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("📊 Single Thread - MUST wait for each task\n");

    let start = Instant::now();

    download_file(); // Takes 5 seconds - WAITING...
    process_data(); // Takes 3 seconds - WAITING...
    save_to_disk(); // Takes 2 seconds - WAITING...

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

fn download_file() {
    println!("📥 Downloading file... (5 seconds)");
    thread::sleep(Duration::from_secs(5));
    println!("✅ Download complete!");
}

fn process_data() {
    println!("⚙️  Processing data... (3 seconds)");
    thread::sleep(Duration::from_secs(3));
    println!("✅ Processing complete!");
}

fn save_to_disk() {
    println!("💾 Saving to disk... (2 seconds)");
    thread::sleep(Duration::from_secs(2));
    println!("✅ Save complete!");
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

fn multi_thread_example() {
    println!("🚀 Multi-Thread - All at same time!\n");

    let start = Instant::now();

    // Spawn all threads at once
    let handle1 = thread::spawn(|| {
        println!("📥 Downloading file... (5 seconds)");
        thread::sleep(Duration::from_secs(5));
        println!("✅ Download complete!");
    });

    let handle2 = thread::spawn(|| {
        println!("⚙️  Processing data... (3 seconds)");
        thread::sleep(Duration::from_secs(3));
        println!("✅ Processing complete!");
    });

    let handle3 = thread::spawn(|| {
        println!("💾 Saving to disk... (2 seconds)");
        thread::sleep(Duration::from_secs(2));
        println!("✅ Save complete!");
    });

    // Wait for all threads to finish
    handle1.join().unwrap();
    handle2.join().unwrap();
    handle3.join().unwrap();

    let elapsed = start.elapsed();
    println!("\n⏱️  Total time: {:.1} seconds", elapsed.as_secs_f64());
    println!("(Only 5 seconds - the longest task!)\n");
    println!("🎉 2x faster with threads!");
}
