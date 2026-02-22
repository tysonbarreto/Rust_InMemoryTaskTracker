# 🗂️ TaskStore — A Simple Rust Task Management System

TaskStore is a lightweight, in‑memory task management system implemented in Rust.  
It demonstrates several core Rust concepts:

- Custom types and enums  
- Error handling with `Result`  
- Implementing `Display` and `Debug`  
- Borrowing and lifetimes  
- HashMap‑based storage  
- Basic business‑logic validation (status transitions)

This project is ideal for learning Rust or experimenting with small state‑management patterns.

---

## ✨ Features

### ✔️ Task Management
Each task has:
- A unique `TaskId`
- A title
- A `Status` (`ToDo`, `InProgress`, `Done`)

### 🔄 Status Transitions
The system enforces valid transitions:

| From        | To           | Allowed |
|-------------|--------------|---------|
| ToDo        | InProgress   | ✅ Yes |
| InProgress  | Done         | ✅ Yes |
| ToDo        | Done         | ❌ No |
| Done        | Anything     | ❌ (implicitly discouraged) |

### 🧰 TaskStore Capabilities
- Add new tasks  
- Update task status  
- Fetch a task by ID  
- Filter tasks by custom predicates  
- Count tasks matching a condition  
- Retrieve all tasks with a given status  

### ⚠️ Error Handling
The system returns meaningful errors:
- `TaskAlreadyExists`
- `TaskNotFound`
- `InValidStatusTransition`

---

## 📦 Code Structure

```
src/
 └── main.rs        # Entry point and example usage
```

Core components:

- `TaskId` — wrapper around `u32`, implements `Display` and `Debug`
- `Status` — enum representing task state
- `Task` — struct containing id, title, and status
- `TaskStore` — HashMap‑backed task manager
- `TaskError` — error enum for invalid operations

---

## 🚀 Example Usage

The `main()` function demonstrates:

- Creating a `TaskStore`
- Adding tasks
- Handling duplicate task errors
- Updating statuses
- Counting tasks by status
- Filtering tasks
- Fetching a specific task

Running the program prints something like:

```
Updated TaskId(1) to IN PROGRESS
Failed to update TaskId(2): Cannot change status from TODO to DONE

InProgress count: 1

Done tasks:
 TaskId(3) [DONE] - Task number 3

Found task 2: TaskId(2) [TODO] - Task number 2
```

---

## 🛠️ Running the Project

Make sure you have Rust installed:

```
rustup update
```

Then run:

```
cargo run
```
