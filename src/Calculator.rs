use std::io;

fn main() {
    enum Operands {
        Add(i64, i64),
        Sub(i64, i64),
        Mult(i64, i64),
        Div(i64, i64),
    }

    let mut stdinval = String::new();
    io::stdin().read_line(&mut stdinval).expect("Failed to read line");
    let mut stringsliced = stdinval.split_whitespace();

    let parts: [&str; 3] = [
        stringsliced.next().expect("Missing operator"),
        stringsliced.next().expect("Missing first number"),
        stringsliced.next().expect("Missing second number"),
    ];

    let op = parts[0];
    let a: i64 = parts[1].parse().expect("Invalid integer for first number");
    let b: i64 = parts[2].parse().expect("Invalid integer for second number");

    let operand = match op {
        "Add" => Operands::Add(a, b),
        "Sub" => Operands::Sub(a, b),
        "Mult" => Operands::Mult(a, b),
        "Div" => Operands::Div(a, b),
        _ => panic!("Invalid Operand."),
    };

    let result = match operand {
        Operands::Add(a, b) => a + b,
        Operands::Sub(a, b) => a - b,
        Operands::Mult(a, b) => a * b,
        Operands::Div(_, 0) => panic!("Division by zero"),
        Operands::Div(a, b) => a / b,
    };

    println!("{result}");
}
