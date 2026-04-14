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
    // TODO: call the three post-production functions sequentially and measure total time
    todo!()
}

fn production_team() {
    // TODO: spawn a thread per function, join all of them, and measure total time
    todo!()
}

fn edit_scene() {
    // TODO: print a start message, sleep 3 seconds, print a done message
    todo!()
}

fn add_sound_effects() {
    // TODO: print a start message, sleep 4 seconds, print a done message
    todo!()
}

fn color_grade() {
    // TODO: print a start message, sleep 2 seconds, print a done message
    todo!()
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// single_editor vs production_team:
//   - Sequential: call each function one after another, total time = sum of sleeps
//   - Parallel: spawn each function in a thread — total time = longest sleep
//   - Look up: thread::spawn, JoinHandle::join, Instant::now, elapsed
