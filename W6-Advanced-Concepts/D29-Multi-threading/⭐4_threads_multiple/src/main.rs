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
    let start = Instant::now();

    cook_burger();
    cook_pasta();
    cook_salad();

    let elapsed = start.elapsed();
    println!("\n⏱️  Total time: {:.1} seconds", elapsed.as_secs_f64());
    println!("One chef doing everything takes a long time!");
}

fn multiple_chefs() {
    let start = Instant::now();

    // Multiple chefs cooking at the same time
    let chef1 = thread::spawn(|| cook_burger());
    let chef2 = thread::spawn(|| cook_pasta());
    let chef3 = thread::spawn(|| cook_salad());

    chef1.join().unwrap();
    chef2.join().unwrap();
    chef3.join().unwrap();

    let elapsed = start.elapsed();
    println!("\n⏱️  Total time: {:.1} seconds", elapsed.as_secs_f64());
    println!("🎉 Orders are completed faster, and customers are happier!");
}

fn cook_burger() {
    println!("👨‍🍳 Chef 1: Starting to cook burger...");
    thread::sleep(Duration::from_secs(3));
    println!("🍔 Chef 1: Burger is ready!");
}

fn cook_pasta() {
    println!("👨‍🍳 Chef 2: Starting to cook pasta...");
    thread::sleep(Duration::from_secs(4));
    println!("🍝 Chef 2: Pasta is ready!");
}

fn cook_salad() {
    println!("👨‍🍳 Chef 3: Starting to cook salad...");
    thread::sleep(Duration::from_secs(2));
    println!("🥗 Chef 3: Salad is ready!");
}
