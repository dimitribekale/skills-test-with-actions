
// Define the data structures

struct Task {
    id: usize,
    description: String,
    completed: bool,
}

struct TaskManager {
    tasks: Vec<Task>,
    next_id: usize,
}

impl TaskManager {
    fn new() -> Self {
        TaskManager{
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    fn add_task(&mut self, description: String) {
        let task = Task {
            id: self.next_id,
            description,
            completed: false,
        };
        self.tasks.push(task);
        self.next_id += 1;
        println!("Task added!");
    }

    fn delete_task(&mut self, id: usize) {
        if self.tasks.is_empty() {
            println!("Sorry, empty task list. No task to be deleted");
            return;
        }
        if let Some(pos) = self.tasks.iter_mut().position(|t| t.id == id){
            self.tasks.remove(pos);
            println!("Task deleted!");
        } else {
            println!("Task with ID {} not found!", id)
        }
        
    }

    fn list_tasks(&self) {
        if self.tasks.is_empty() {
            println!("No tasks!");
            return;
        }

        for task in &self.tasks {
            let status = if task.completed {"[Done]"} else {"[ ]"};
            println!("{} {} - {}", status, task.id, task.description);
        }
    }

    fn complete_task(&mut self, id: usize) {
        if let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) {
            task.completed = true;
            println!("Task completed!");
        } else {
            println!("Task not found!");
        }
    }
}

// Main loop

use std::io;

fn main() {

    let mut manager = TaskManager :: new();

    loop {
        println!("\n1. Add task");
        println!("2. List tasks");
        println!("3. Complete task");
        println!("4. Delete task");
        println!("5. Exit");

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).expect("Failed to read.");

        match choice.trim() {
            "1" => {
                println!("Please enter a task description:");
                let mut desc = String::new();
                io::stdin().read_line(&mut desc).expect("Failed to read.");
                manager.add_task(desc.trim().to_string());
            }
            "2" => manager.list_tasks(),
            "3" => {
                println!("Please enter a task ID:");
                let mut id = String::new();
                io::stdin().read_line(&mut id).expect("Failed to read");
                if let Ok(id) = id.trim().parse::<usize>() {
                    manager.complete_task(id);
                }
            }
            "4" => {
                println!("Please enter the ID of the task you wish to delete:");
                let mut id = String::new();
                io::stdin().read_line(&mut id).expect("Failed to read");
                if let Ok(id) = id.trim().parse::<usize>(){
                    manager.delete_task(id);
                }
            }
            "5" => {
                println!("Thanks for trying out our app, see you next time!");
                break;
            },
            _ => println!("Invalid choice!"), 
        }
    }
}
