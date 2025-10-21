use std::io;

fn main() {
    println!("Hello, user!");
    println!("Welcome to Nagumo!");
    println!("A modern todo list app!\nNote : All tasks are not saved!");
    println!("Enter your all tasks you need to \n>");
    let mut tasks = String::new();

    io::stdin()
        .read_line(&mut tasks);

        println!("Tasks you need to do :\n\n\t {tasks}\t");
}
