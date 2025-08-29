+++
title = "06 Iter Zip"
description = "Learn how to combine iterators using the zip() method."
+++


## Background & Objectives

Learn how to combine two iterators element-wise using the `zip()` method to create paired iterations.

## Specs

Complete the TODOs in `src/main.rs` to make the tests pass:

1. **Fix the books vector**: Replace placeholder values with `["1984", "Dune", "Hobbit"]`
2. **Fix the pages vector**: Replace zeros with `[328, 688, 310]`
3. **Use zip() method**: Combine iterators with `books.iter().zip(pages.iter()).collect()`
4. **Fix the for loop**: Destructure tuples with `for (book, page_count) in zipped`
5. **Fix the print format**: Use `println!("{}: {} pages", book, page_count)`

### Run the Program

```bash
cargo run
```

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- Zip combines elements from two iterators into tuples
- Useful for parallel processing of related data sequences
- Iterator zip() creates pairs from corresponding elements