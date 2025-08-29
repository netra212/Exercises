+++
title = "Optional 02 Choose Destination"
description = "Build a travel itinerary planner using control flow in Rust"
+++

## Background & Objectives

Planning a trip can be exciting! In this exercise, you'll build a travel itinerary planner that allows users to select destinations and calculate the total cost of their trip.

This exercise combines multiple concepts you've learned:
- Control flow with loops and conditionals
- Working with modules (`destination.rs` and `itinerary.rs`)
- User input and validation
- HashMaps for storing destination data
- String manipulation

## Specs

### Project Structure

The project has three main files:
- `src/main.rs` - Main program that handles user interaction
- `src/destination.rs` - Destination struct and methods
- `src/itinerary.rs` - Itinerary struct for managing travel plans

### Your Tasks

#### In `src/destination.rs`:
1. **TODO 1**: Implement `get_destinations()` to return a HashMap with available destinations and their costs
2. **TODO 2**: Implement `is_available()` to check if a destination exists

#### In `src/itinerary.rs`:
1. **TODO 1**: Implement `add_destination()` to add a destination to the itinerary
2. **TODO 2**: Implement `to_string()` to format the itinerary display
3. **TODO 3**: Implement `total_cost()` to calculate the total trip cost

#### Available Destinations:
- Paris: 250€
- Rome: 300€
- Barcelona: 220€
- Amsterdam: 180€
- Berlin: 200€

### How It Should Work

When you run the program:
1. User sees available destinations
2. User can enter destination names (one at a time)
3. Program validates each destination
4. User presses Enter on empty line to finish
5. Program displays itinerary and total cost

## Run & Test

### Run the Program

```bash
cargo run
```

Try adding multiple destinations to test your implementation!

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- **Modules**: Organizing code into separate files (`mod destination`, `mod itinerary`)
- **User Input**: Reading from stdin with `io::stdin().read_line()`
- **Validation**: Checking user input against available options
- **HashMaps**: Storing key-value pairs for destinations and costs
- **Control Flow**: Using loops, conditionals, and break statements
- **String Methods**: Working with `.trim()`, `.to_lowercase()`, `.is_empty()`
