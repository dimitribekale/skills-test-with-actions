use std::io::{self, Read, Write};
use std::fs::File;
use serde::{Serialize, Deserialize};

// Define the data structures
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
enum Priority{
    Low,
    Medium,
    High,
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Priority::Low => write!(f, "Low"),
            Priority::Medium => write!(f, "Medium"),
            Priority::High => write!(f, "High"),
        }
    }
}
#[derive(Serialize, Deserialize)]
struct Task {
    id: usize,
    description: String,
    completed: bool,
    priority: Priority,
}

#[derive(Serialize, Deserialize)]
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

    fn add_task(&mut self, description: String, priority: Priority) {
        let task = Task {
            id: self.next_id,
            description,
            completed: false,
            priority,
        };
        self.tasks.push(task);
        self.next_id += 1;
        println!("Task added!");
    }

    fn save_tasks(&self, filename: &str) -> Result<(), std::io::Error> {
        let json_data = serde_json::to_string_pretty(&self)
            .expect("Failed to serialize TaskManager.");

        let mut file = File::create(filename)?;
        file.write_all(json_data.as_bytes())?;

        Ok(())
    }

    fn load_or_new(filename: &str) -> Self {
        match File::open(filename) {
            Ok(mut file) => {
                let mut json_data = String::new();
                if file.read_to_string(&mut json_data).is_ok() {
                    match serde_json::from_str(&json_data) {
                        Ok(manager) => {
                            println!("Task loaded successfully from {}!", filename);
                            return manager;
                        },
                        Err(e) => {
                            println!("Failed to parse {}. Starting new list. Error: {}", filename, e);
                        }
                    }
                } else {
                    println!("Could not read {}. Starting new list.", filename);
                }
            },
            Err(_) => {
                println!("No save file found. Starting new task list.")
            }
        }
        TaskManager::new()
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
            println!("{} {} [{}]- {}", status, task.id, task.priority, task.description);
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
use std::fmt;

fn main() {

    const FILENAME: &str = "tasks.json";

    let mut manager = TaskManager::load_or_new(FILENAME);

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
                let priority = loop {
                    println!("Enter priority (1: Low, 2: Medium, 3: High):");
                    let mut pri_choice = String::new();
                    io::stdin().read_line(&mut pri_choice).expect("Failed to read priority.");

                    match pri_choice.trim() {
                        "1" => break Priority::Low,
                        "2" => break Priority::Medium,
                        "3" => break Priority::High,
                        _ => {
                            println!("Invalid choice. Please enter 1, 2, or 3.");
                        }
                    } 
                };

                manager.add_task(desc.trim().to_string(), priority);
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
                if let Err(e) = manager.save_tasks(FILENAME) {
                    println!("Warning: Could not save tasks. Error: {}", e);
                } else {
                    println!("Tasks saved!")
                }
                println!("Thanks for trying out our app, see you next time!");
                break;
            },
            _ => println!("Invalid choice!"), 
        }
    }
}
