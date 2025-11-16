#[cfg(test)]
mod setup;

use std::thread;
use std::time::{Duration, Instant};

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("🎬 Film Post-Production Example\n");

    println!("--- Single Editor (Sequential) ---\n");
    single_editor();

    println!("\n========================================\n");

    println!("--- Production Team (Parallel) ---\n");
    production_team();
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

fn single_editor() {
    // TODO: Implement single_editor function
    // - Create an Instant to track start time
    // - Call edit_scene(), add_sound_effects(), and color_grade() sequentially
    // - Calculate elapsed time and print it
    // - Print a message about sequential execution being slow
    // Research: Instant::now(), .elapsed(), sequential execution
}

fn production_team() {
    // TODO: Implement production_team function using threads
    // - Create an Instant to track start time
    // - Use thread::spawn to create three threads, each calling one post-production function
    // - Use .join().unwrap() on each thread to wait for completion
    // - Calculate elapsed time and print it
    // - Print a message about parallel execution being faster
    // Research: thread::spawn, JoinHandle, .join(), parallel execution
}

fn edit_scene() {
    // TODO: Implement edit_scene function
    // - Print "🎞️  Editor 1: Starting to edit scene..."
    // - Use thread::sleep(Duration::from_secs(3)) to simulate editing
    // - Print "✅ Editor 1: Scene editing complete!"
    // Research: thread::sleep, Duration::from_secs
}

fn add_sound_effects() {
    // TODO: Implement add_sound_effects function
    // - Print "🔊 Editor 2: Starting to add sound effects..."
    // - Use thread::sleep(Duration::from_secs(4)) to simulate sound work
    // - Print "✅ Editor 2: Sound effects complete!"
    // Research: thread::sleep, Duration::from_secs
}

fn color_grade() {
    // TODO: Implement color_grade function
    // - Print "🎨 Editor 3: Starting to color grade..."
    // - Use thread::sleep(Duration::from_secs(2)) to simulate color grading
    // - Print "✅ Editor 3: Color grading complete!"
    // Research: thread::sleep, Duration::from_secs
}
