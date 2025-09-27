// Cli TODO list
// The idea is use a loop with user input for certan words to add to list which we will print out each time
use std::io;
enum Commands {
        Add,
        Remove,
        List,
        Quit,
    }
fn main() {
    println!("TODOrs");
    let mut todo : Vec<String> = Vec::new();
    loop {
        let mut command = String::new(); 
        println!("Enter command: Add, Remove, List, Quit:");
        io::stdin()
            .read_line(&mut command)
            .expect("Invaild Input");
        let command = command.trim();
        let command = parse_command(command);
        match command {
            Some(Commands::Add)=>{
                let mut item: String = String::new();
                println!("What do you want to add?:");
                io::stdin()
                    .read_line(&mut item)
                    .expect("Invalid Input");
                let item = item.trim().to_string();
                if todo.contains(&item) {
                    println!("Error list already contains {item}!")
                } else {
                todo.push(item);
                println!("Added Sucsessfully!")
                }
            },
            Some(Commands::Remove)=>{
                let mut item: String = String::new();
                println!("What do you want to remove?:");
                io::stdin()
                    .read_line(&mut item)
                    .expect("Invalid Input");
                let item = item.trim().to_string();
                if !todo.contains(&item) {
                    println!("Error list does not contain {item}")
                } else {
                    todo.retain(|x| x != &item);
                    println!("Removed Sucsessfully!")
                }
            },
            Some(Commands::List)=>{
                for (i, item) in todo.iter().enumerate() {
                    println!("{i}. {item}")
                }
                },
            Some(Commands::Quit)=>{
                return
            },
            None=>continue
            };
        };
    }
fn parse_command(input: &str) -> Option<Commands> {
    match input.trim().to_lowercase().as_str() {
        "add" => Some(Commands::Add),
        "remove" => Some(Commands::Remove),
        "list" => Some(Commands::List),
        "quit" => Some(Commands::Quit),
        _ => None,
    }
}