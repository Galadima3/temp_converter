use std::io;

fn main() {
    loop {
        println!("--- Enter 1 to convert from Celsius to Fahrenheit ---");
        println!("--- Enter 2 to convert from Fahrenheit to Celsius ---");
        println!("--- Enter 3 to exit ---");

        let choice: u32 = match read_input().trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid choice! Please enter 1, 2, or 3");
                continue;
            }
        };

        match choice {
            1 => {
                println!("Enter temperature in Celsius:");
                let temp = read_temp();
                println!(
                    "Temperature in Fahrenheit: {:.2}°F",
                    celsius_to_fahrenheit(temp)
                );
            }
            2 => {
                println!("Enter temperature in Fahrenheit:");
                let temp = read_temp();
                println!(
                    "Temperature in Celsius: {:.2}°C",
                    fahrenheit_to_celsius(temp)
                );
            }
            3 => break,
            _ => {
                println!("Invalid Choice! Please enter 1, 2, or 3");
                continue;
            }
        }
    }
}

/// Reads a line from stdin (reusable input function)
fn read_input() -> String {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input.");
    input
}


/// Reads and parses a temperature (f64)
fn read_temp() -> f64 {
    loop {
        match read_input().trim().parse() {
            Ok(num) => return num,
            Err(_) => println!("Invalid temperature! Please enter a number"),
        }
    }
}

/// Converts Celsius to Fahrenheit: F = (C × 9/5) + 32
fn celsius_to_fahrenheit(c: f64) -> f64 {
    (c * 9.0 / 5.0) + 32.0
}

/// Converts Fahrenheit to Celsius: C = (F − 32) × 5/9
fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}
