#[derive(Debug)]
enum TrafficLight {
    Red,
    Yellow,
    Green,
}

#[derive(Debug)]
enum Result2 {
    Success(String),
    Error(String),
}

fn main(){
    println!("=== Exercise 1: Basic match ===");
    let light = TrafficLight::Red;
    match light {
        TrafficLight::Red => println!("Stop!!"),
        TrafficLight::Yellow => println!("Slow down!"),
        TrafficLight::Green => println!("Go!"),
    }
    println!("\n=== Exercise 2: match with data ===");

    let result = Result2::Success(String::from("Operation was successful!"));
    match result {
        Result2::Success(msg) => println!("Success: {}", msg),
        Result2::Error(msg) => println!("Error: {}", msg),
    }
    println!("\n=== Exercise 3: Option (Some vs None) ===");
    let maybe_value: Option<i32> = Some(42);

    match maybe_value {
        Some(n) => println!("Found number: {}", n),
        None => println!("No value"),
    }
    let no_value: Option<i32> = None;
    match no_value {
        Some(n) => println!("Found number: {}", n),
        None => println!("No value"),
    }

    println!("\n=== Exercise 4: if let (Cleaner syntax) ===");
    let maybe_name = Some("Alice");
    if let Some(name) = maybe_name {
        println!("Hello, {}!", name);
    }
    println!("\n=== Exercise 5: if let with else ===");
    let x = Some(5);

    if let Some(n) = x {
        println!("x is: {}", n);
    } else {
        println!("x is None");
    }

    println!("\n=== Exercise 6: Pattern matching with guards ===");
    let age = 25;
    match age {
        n if n < 13 => println!("Child"),
        n if n < 18 => println!("Teen"),
        n if n < 65 => println!("Child"),
        _ => println!("Senior"),
    }

    println!("\n=== Exercise 7: Destructuring in match ===");
    let person = ("Alice", 30);
    match person {
        (name, age) => println!("{} is {} years old", name, age), 
    }
}