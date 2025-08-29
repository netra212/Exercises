#[cfg(test)]
mod tests {
    use std::process::Command;

    #[test]
    fn test_mut_variables_compiles() {
        #[cfg(solution_exists)]
        {
            // This test only runs when the solution exists
            let output = Command::new("cargo")
                .args(&["check", "--bin", "W1_D1_03_mut_variables"])
                .output()
                .expect("Failed to execute cargo check");

            assert!(
                output.status.success(),
                "Code should compile successfully. Error: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }

    #[test]
    fn test_mut_variables_output() {
        #[cfg(solution_exists)]
        {
            let output = Command::new("cargo")
                .args(&["run", "--bin", "W1_D1_03_mut_variables"])
                .output()
                .expect("Failed to execute cargo run");

            let stdout = String::from_utf8_lossy(&output.stdout);

            // Check for correct plant type and height progression
            assert!(stdout.contains("Sunflower is 5cm tall"));
            assert!(stdout.contains("Sunflower grew taller! Now 6cm tall"));
            assert!(stdout.contains("Sunflower thrived in good conditions and reached 8cm"));
        }
    }
}