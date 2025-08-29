extern crate chrono;
use std::time::{Duration, Instant};

use chrono::{Local, NaiveDate, Utc, Weekday};

pub fn main() {
    time_with_std();
    println!();
    time_with_chrono();
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


// 1.
fn time_with_std() {
    println!("1️⃣ time_with_std");
    // 1. DURATION
    let dur1 = Duration::from_secs(15);
    println!("dur1: {:?} in milliseconds", dur1.as_millis());

    let dur2 = Duration::from_millis(150);

    let overflow_dur = Duration::from_millis(1500000);
    // └──> Too much duration would overflow 🤯😄 (cause it returns only uints)

    let dur3 = dur1 - dur2;
    println!("dur3: {:?} in milliseconds", dur3.as_millis());

    let dur4 = dur1.checked_sub(overflow_dur);
    println!(
        "dur4: {:?} in milliseconds",
        dur4.unwrap_or_default().as_millis()
    );
    // └──> This does not panick ! 😱 (Option with Some or None)

    //
    // 2. INSTANT
    let now = Instant::now();

    std::thread::sleep(Duration::from_secs(1));

    let elapsed = now.elapsed();
    println!("elapsed: {:?} in milliseconds", elapsed.as_millis());
}

// 2.
fn time_with_chrono() {
    println!("2️⃣ time_with_chrono");

    let now = Local::now();
    println!("now: {:?}", now);

    let utc_now_formatted = Utc::now().format("%Y-%m-%d %H:%M:%S");
    println!("{} [utc_now_formatted]", utc_now_formatted);

    let local_time_formatted = Local::now().format("%Y-%m-%d %H:%M:%S");
    println!("{} [local_time_formatted]", local_time_formatted);

    println!("---");

    let naive_date = NaiveDate::from_isoywd_opt(2024, 1, Weekday::Sun).unwrap();
    println!("{:?} -> [naive_date] [2024 W1 Sun]", naive_date);

    let birthday = NaiveDate::parse_from_str("2024|||03|||08", "%Y|||%m|||%d").unwrap();
    println!("{:?} -> [parse_str] [2024|||03|||08]", birthday);
}
