# todo_list

A small command-line to-do list written in Rust. It runs in the terminal and keeps tasks in memory while the program is open.

## Demo
<!-- TODO: add a screenshot or GIF -->

## Features
- Add a task with a title and a priority (1, 2 or 3)
- Remove a task by its ID
- Toggle a task between done and not done
- Show all tasks, or only the tasks that are not done yet
- Basic input checks (invalid menu choice, invalid ID, priority outside 1-3)

Limitations: this is a small learning project. Tasks are not saved to disk, so the list is empty each time you start the program. The menu text is in Russian.

## Tech stack
- Rust (2024 edition), standard library only (no external crates)

## How to run
1. Install Rust from https://rustup.rs (the 2024 edition needs a recent Rust version).
2. Run:
   ```bash
   cargo run
   ```
3. Choose an action from the numbered menu (`0` exits).

No environment variables or configuration are needed.

## What I learned
<!-- TODO: write 2-4 sentences in your own words -->
