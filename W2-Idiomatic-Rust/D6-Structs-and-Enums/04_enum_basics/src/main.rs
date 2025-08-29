#[cfg(test)]
mod setup;

enum OrderStatus {
    Pending,
    Processing,
    Shipped,
    Delivered,
}

fn process_order_status(_status: OrderStatus) -> String {
    // TODO: Use pattern matching to return appropriate status messages
    // Research: match expressions and enum pattern matching in Rust
    String::new()
}

fn categorize_status_type(_status: &OrderStatus) -> String {
    // TODO: Group statuses into categories: "active", "in_transit", "complete"
    // Pending/Processing = "active", Shipped = "in_transit", Delivered = "complete"
    // Research: How to match on enum references
    String::new()
}

fn check_status_transition(_from: &OrderStatus, _to: &OrderStatus) -> bool {
    // TODO: Return true if the status transition is valid
    // Valid: Pending->Processing->Shipped->Delivered (only forward transitions)
    // Research: How to compare enum variants
    false
}

fn count_orders_by_status(_orders: &[OrderStatus]) -> (u32, u32, u32, u32) {
    // TODO: Count how many orders are in each status
    // Return (pending_count, processing_count, shipped_count, delivered_count)
    // Research: How to iterate and match on collections of enums
    (0, 0, 0, 0)
}

fn main() {
    println!("=== Order Status Enum Matching ===");

    // Test your implementations
    let pending = OrderStatus::Pending;
    let processing = OrderStatus::Processing;
    let _shipped = OrderStatus::Shipped;
    let _delivered = OrderStatus::Delivered;

    println!("Status: {}", process_order_status(pending));
    println!("Category: {}", categorize_status_type(&processing));

    println!("Can transition Pending->Processing? {}",
             check_status_transition(&OrderStatus::Pending, &OrderStatus::Processing));
    println!("Can transition Shipped->Pending? {}",
             check_status_transition(&OrderStatus::Shipped, &OrderStatus::Pending));

    let orders = vec![
        OrderStatus::Pending,
        OrderStatus::Processing,
        OrderStatus::Pending,
        OrderStatus::Shipped,
        OrderStatus::Delivered,
    ];

    let counts = count_orders_by_status(&orders);
    println!("Order counts: {:?}", counts);
}