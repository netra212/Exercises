+++
title = "Optional 01 Sales Analysis"
description = "Build a sales data analysis pipeline using Rust iterators"
+++

## Background & Objectives

Build a complete sales data analysis system that processes transaction data using powerful iterator methods. This exercise teaches you to chain multiple iterator operations to transform and analyze data functionally.

This exercise integrates iterator concepts you've learned:
- Creating and consuming iterators
- Transforming data with `map()`
- Filtering data with `filter()`
- Aggregating with `fold()` and `sum()`
- Chaining multiple iterator methods together
- Working with HashMaps and iterator methods
- Collecting results in various forms

## Specs

### Your Tasks

#### In `src/main.rs`:

1. **Transaction Struct**: Complete the struct with all fields (product, category, amount, customer)

2. **Basic Analysis Functions**:
   - `calculate_total_revenue()` - Sum all transaction amounts
   - `filter_by_category()` - Filter transactions by category
   - `revenue_by_category()` - Calculate revenue for a specific category

3. **Advanced Analysis Functions**:
   - `top_products()` - Find top N products by revenue (requires fold + sort)
   - `average_transaction_amount()` - Calculate average transaction value
   - `high_value_customers()` - Find customers who spent above threshold

4. **Data Aggregation Functions**:
   - `count_by_category()` - Count transactions per category
   - `get_unique_products()` - Get list of unique product names
   - `filter_by_amount_range()` - Find transactions in price range
   - `revenue_per_customer()` - Calculate total spending per customer

### Sample Data

The program uses 10 sample transactions across 2 categories:
- **Electronics**: Laptop ($1200), Mouse ($25), Keyboard ($75), Monitor ($300), Headphones ($150), Webcam ($80)
- **Furniture**: Desk ($350), Chair ($200), Lamp ($45), Bookshelf ($180)

Customers: Alice, Bob, Charlie

### How It Should Work

When you run the program, it will display:
1. Total revenue across all transactions
2. Revenue breakdown by category
3. Top 3 products by revenue
4. Average transaction amount
5. High-value customers (>$500 total)
6. Transaction counts per category
7. List of unique products
8. Transactions in $50-$200 range
9. Total spending per customer

## Run & Test

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- **Iterator Chains**: Combining multiple iterator methods (`filter().map().collect()`)
- **fold()**: Powerful accumulator for building HashMaps and complex aggregations
- **Lazy Evaluation**: Iterators only execute when consumed (collect, sum, etc.)
- **Functional Programming**: Transforming data without mutation
- **HashMap with Iterators**: Using `entry()` API for accumulation
- **Sorting Collections**: Converting HashMap to Vec for sorting
- **Generic Collections**: HashSet for uniqueness, Vec for ordering

## Learning Goals

This exercise teaches you to:
1. Chain multiple iterator methods fluently
2. Use `fold()` for complex aggregations
3. Build and manipulate HashMaps with iterators
4. Filter and transform data functionally
5. Avoid loops in favor of iterator methods
6. Think in data pipelines and transformations
7. Handle borrowed data with lifetimes in filters
