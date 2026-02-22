
use std::collections::HashMap;
use std::fmt::{self, Error, format};
use std::os::linux::raw::stat;

#[derive(Copy, Clone, PartialEq, Eq, Hash)]
struct TaskId(u32);

impl fmt::Display for TaskId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "TaskId({})", self.0)
    }
}

impl fmt::Debug for TaskId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter,"TaskId({})",self.0)
    }
}



#[derive(Debug,Copy, Clone, Eq, PartialEq,)]
enum Status {
    ToDo,
    InProgress,
    Done
}

impl fmt::Display for Status {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Status::ToDo => "TODO",
            Status::Done => "DONE",
            Status::InProgress => "IN PROGRESS"
        };
        write!(formatter,"{}",label)
    }
}

impl fmt::Display for Task {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter,"{0} [{1}] - {2}",self.id, self.status, self.title)
    }
}

#[derive(Debug)]
enum TaskError {
    TaskAlreadyExists(TaskId),
    TaskNotFound(TaskId),
    InValidStatusTransition{ from: Status, to: Status, }
}

impl fmt::Display for TaskError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskError::TaskAlreadyExists(id) => write!(formatter, "Task with id {} already exists",id),
            TaskError::TaskNotFound(id) => write!(formatter, "Task with id {} not found",id),
            TaskError::InValidStatusTransition { from:from, to:to } => write!(formatter, "Cannot change status from {} to {}",from, to),
        }
        
    }
}

struct Task{
    id: TaskId,
    title: String,
    status: Status
}

struct TaskStore{
    tasks: HashMap<TaskId, Task>,
}
impl TaskStore {
    fn new()->Self{
        Self {
            tasks: HashMap::new()
        }
    }
    fn add_task(&mut self, id:TaskId, title:String)->Result<&str,TaskError>{
        if self.tasks.contains_key(&id){
            return Result::Err(TaskError::TaskAlreadyExists(id));
        }

        let task = Task{
            id,
            title,
            status:Status::ToDo,
        };
        self.tasks.insert(id,task);
        Ok("Task with {id} has been successfully added to the TaskStore")
    }

    fn set_status(&mut self, id:TaskId, new_status:Status)->Result<(),TaskError>{
        let task = self.tasks.get_mut(&id).ok_or(TaskError::TaskNotFound(id))?;
        if !Self::is_valid_transition(task.status, new_status){
            return Err(TaskError::InValidStatusTransition { from: task.status, to: new_status });
        }
        task.status = new_status;
        Ok(())
    }

    fn get_task(&self, id:TaskId)->Result<&Task,TaskError> {
       self.tasks.get(&id).ok_or(TaskError::TaskNotFound(id))
    }

    fn is_valid_transition(from:Status, to:Status)->bool {
        match (from,to){
            (Status::ToDo,Status::InProgress)=>true,
            (Status::InProgress,Status::Done)=>true,
            (Status::ToDo,Status::Done)=>false,
            _=>true
        }
    }
    fn filter_tasks<'a,F>(&'a self,mut predicate:F)->Vec<&'a Task>
    where F:FnMut(&Task)->bool
    {
        self.tasks
            .values()
            .filter(|t|predicate(t))
            .collect()
    }

    fn task_with_status(&self, status:Status)->Vec<&Task>{
        self.filter_tasks(|t| t.status==status)
    }

    fn count_tasks<F>(&self, mut predicate:F)->usize
    where 
        F:FnMut(&Task)->bool
        {
            self.tasks.values().filter(|t|predicate(t)).count()
        }
}



fn main() {
    let mut store = TaskStore::new();

    for id in 1..=5{
        let title = format!("Task number {}",id);
        if let Err(e) = store.add_task(TaskId(id), title){
            println!("Error adding task: {}",e)
        };
    }

    if let Err(e) = store.add_task(TaskId(1), "Duplicate task".to_string()){
        println!("Expected error: {}",e)
    };

    let updates = vec![
        (TaskId(1),Status::InProgress),
        (TaskId(2), Status::Done),
        (TaskId(3), Status::Done)
    ];

    for (id,status) in updates {
        match store.set_status(id, status){
            Ok(())=>println!("Updated {} to {}",id,status),
            Err(e)=>println!("Falied to update {}:{}",id,e)
        }
    }

    let in_progress_count = store.count_tasks(|t|t.status==Status::InProgress);
    println!("\nInProgress count: {}",in_progress_count);

    let done_tasks = store.task_with_status(Status::Done);
    println!("\nDone tasks:");
    for task in done_tasks {
        println!(" {}",task);
    }

    match store.get_task(TaskId(2)){
        Ok(task)=>println!("\nFound task 2: {}",task),
        Err(e)=>println!("Error fetching task 2: {}",e)
    }

}
