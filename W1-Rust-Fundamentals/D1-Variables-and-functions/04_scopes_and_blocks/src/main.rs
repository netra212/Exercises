#[cfg(test)]
mod setup;

fn main() {
    // TODO: Create a variable called 'temperature' and assign it the value 20
    let temperature = 0;
    println!("Room temperature: {}°C", temperature);

    {
        // Start of inner block (scope)
        // TODO: Create a variable called 'humidity' and assign it the value 65
        let humidity = 0;

        // TODO: Shadow the 'temperature' variable with the value 25
        let temperature = 0;

        println!("Sensor reading - Temperature: {}°C, Humidity: {}%", temperature, humidity);
    } // End of inner block — humidity is dropped here

    // Back to outer scope
    println!("Back to room temperature: {}°C", temperature);
    // println!("Humidity: {}%", humidity); // This would cause an error! humidity doesn't exist here
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// main (scopes):
//   - Variables only live within the block `{}` where they are declared
//   - Look up: scope, block expressions, variable shadowing
