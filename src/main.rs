// Структура для одной задачи
struct Task {
    id: usize,
    title: String,
    priority: u8,
    completed: bool,
}

// Структура для управления списком задач
struct TodoList {
    tasks: Vec<Task>,
    next_id: usize,
}

impl TodoList {
    // Создать новый список
    fn new() -> Self {
        TodoList {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    // Добавить задачу
    fn add(&mut self, title: String, priority: u8) {
        let new_task = Task {
            id: self.next_id,
            title,
            priority,
            completed: false,
        };
        self.tasks.push(new_task);
        self.next_id += 1;
        println!("✓ Задача добавлена");
    }

    // Удалить задачу по ID
    fn remove(&mut self, id: usize) -> Result<(), String> {
        if let Some(pos) = self.tasks.iter().position(|t| t.id == id) {
            self.tasks.remove(pos);
            println!("✓ Задача удалена");
            Ok(())
        } else {
            Err(format!("Задача с ID {} не найдена", id))
        }
    }

    // Изменить статус задачи
    fn toggle_status(&mut self, id: usize) -> Result<(), String> {
        if let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) {
            task.completed = !task.completed;
            println!("✓ Статус изменён");
            Ok(())
        } else {
            Err(format!("Задача с ID {} не найдена", id))
        }
    }

    // Показать все задачи
    fn show_all(&self) {
        if self.tasks.is_empty() {
            println!("Список задач пуст");
            return;
        }

        println!("\n=== Список задач ===");
        for task in &self.tasks {
            let status = if task.completed { "✓" } else { " " };
            println!("[{}] {} - {}, приоритет: {}", status, task.id, task.title, task.priority);
        }
        println!();
    }

    // Показать только невыполненные
    fn show_pending(&self) {
        let pending: Vec<_> = self.tasks.iter().filter(|t| !t.completed).collect();
        
        if pending.is_empty() {
            println!("Нет невыполненных задач!");
            return;
        }

        println!("\n=== Невыполненные задачи ===");
        for task in pending {
            println!("[ ] {} - {}, приоритет: {}", task.id, task.title, task.priority);
        }
        println!();
    }
}

fn main() {
    let mut todo_list = TodoList::new();
    
    loop {
        println!("\n=== TODO LIST ===");
        println!("1. Добавить задачу");
        println!("2. Удалить задачу");
        println!("3. Изменить статус");
        println!("4. Показать все задачи");
        println!("5. Показать невыполненные");
        println!("0. Выход");
        print!("\nВыберите действие: ");
        
        use std::io::{self, Write};
        io::stdout().flush().unwrap();
        
        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();
        
        match choice.trim() {
            "1" => {
                print!("Введите название задачи: ");
                io::stdout().flush().unwrap();
                
                let mut title = String::new();
                io::stdin().read_line(&mut title).unwrap();
                
                print!("Приоритет(1, 2, 3): ");
                io::stdout().flush().unwrap();
                
                let mut priority = String::new();
                io::stdin().read_line(&mut priority).unwrap();
                
                match priority.trim().parse::<u8>() {
                    Ok(p) if p >= 1 && p <= 3 => {
                        todo_list.add(title.trim().to_string(), p);
                    }
                    _ => println!("Неверный приоритет"),
                }
            }
            "2" => {
                print!("Введите ID задачи: ");
                io::stdout().flush().unwrap();
                
                let mut id = String::new();
                io::stdin().read_line(&mut id).unwrap();
                
                if let Ok(id) = id.trim().parse::<usize>() {
                    if let Err(e) = todo_list.remove(id) {
                        println!("Ошибка: {}", e);
                    }
                } else {
                    println!("Неверный формат ID");
                }
            }
            "3" => {
                print!("Введите ID задачи: ");
                io::stdout().flush().unwrap();
                
                let mut id = String::new();
                io::stdin().read_line(&mut id).unwrap();
                
                if let Ok(id) = id.trim().parse::<usize>() {
                    if let Err(e) = todo_list.toggle_status(id) {
                        println!("Ошибка: {}", e);
                    }
                } else {
                    println!("Неверный формат ID");
                }
            }
            "4" => todo_list.show_all(),
            "5" => todo_list.show_pending(),
            "0" => {
                println!("До свидания!");
                break;
            }
            _ => println!("Неверный выбор"),
        }
    }
}