use std::io;

fn main() {
    println!("Simple Calculator");
    println!("Enter the first number:");

    let mut num1 =  String::new();
    io::stdin().read_line(&mut num1).expect("Failed to read line!");
    let num1: f64 = num1.trim().parse().expect("Please enter a valid number");

    println!("Enter operation (+, -, *, /):");
    let mut operation = String::new();
    io::stdin().read_line(&mut operation).expect("Failed to read line");
    let operation = operation.trim();

    println!("Enter second number:");
    let mut num2 = String::new();
    io::stdin().read_line(&mut num2).expect("Failed to read line!");
    let num2: f64 = num2.trim().parse().expect("Please enter a valid number");

    let result = match operation {
        "+" => num1 + num2,
        "-" => num1 - num2,
        "*" => num1 * num2,
        "/" => num1 / num2,
        _ => {
            println!("Invalid operation!");
            return;
        }
    };
    println!("Results: {}", result)
}
