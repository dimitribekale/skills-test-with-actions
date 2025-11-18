fn main(){
    println!("=== Exercise 1: Move vs Borrow ===");

    let s1 = String::from("Hello");
    let s2 = s1;
    // println!("{}", s1)
    println!("{}", s2);

    println!("=== Exercise 2: Borrowing ===");
    let s3 = String::from("World");
    let s4 = &s3;
    let s5 = &s3;
    println!("{}", s3);
    println!("{}", s4);
    println!("{}", s5);
}