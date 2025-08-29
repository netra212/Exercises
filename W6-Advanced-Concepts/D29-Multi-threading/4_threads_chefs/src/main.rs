#[cfg(test)]
mod setup;

use std::thread;
use std::time::{Duration, Instant};

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("🍽️  Restaurant Kitchen Example\n");

    println!("--- Single Chef (Sequential) ---\n");
    single_chef();

    println!("\n========================================\n");

    println!("--- Multiple Chefs (Parallel) ---\n");
    multiple_chefs();
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

fn single_chef() {
    // TODO: Implement single_chef function
    // - Create an Instant to track start time
    // - Call cook_burger(), cook_pasta(), and cook_salad() sequentially
    // - Calculate elapsed time and print it
    // - Print a message about sequential execution being slow
    // Research: Instant::now(), .elapsed(), sequential execution
}

fn multiple_chefs() {
    // TODO: Implement multiple_chefs function using threads
    // - Create an Instant to track start time
    // - Use thread::spawn to create three threads, each calling one cook function
    // - Use .join().unwrap() on each thread to wait for completion
    // - Calculate elapsed time and print it
    // - Print a message about parallel execution being faster
    // Research: thread::spawn, JoinHandle, .join(), parallel execution
}

fn cook_burger() {
    // TODO: Implement cook_burger function
    // - Print "👨‍🍳 Chef 1: Starting to cook burger..."
    // - Use thread::sleep(Duration::from_secs(3)) to simulate cooking
    // - Print "🍔 Chef 1: Burger is ready!"
    // Research: thread::sleep, Duration::from_secs
}

fn cook_pasta() {
    // TODO: Implement cook_pasta function
    // - Print "👨‍🍳 Chef 2: Starting to cook pasta..."
    // - Use thread::sleep(Duration::from_secs(4)) to simulate cooking
    // - Print "🍝 Chef 2: Pasta is ready!"
    // Research: thread::sleep, Duration::from_secs
}

fn cook_salad() {
    // TODO: Implement cook_salad function
    // - Print "👨‍🍳 Chef 3: Starting to cook salad..."
    // - Use thread::sleep(Duration::from_secs(2)) to simulate cooking
    // - Print "🥗 Chef 3: Salad is ready!"
    // Research: thread::sleep, Duration::from_secs
}
