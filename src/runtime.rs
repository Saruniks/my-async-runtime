
use std::sync::{Arc, Mutex};

use crate::{TaskState, future::MyFuture, task::Task, waker::MyWaker};

pub struct AsyncRuntime {
    pub tasks: Vec<Task<TaskState>>,
}

impl AsyncRuntime {
    pub fn new() -> Self {
        AsyncRuntime { tasks: Vec::new() }
    }

    pub fn spawn(&mut self, task: fn(&mut TaskState, Arc<Mutex<MyWaker>>) -> MyFuture, state: TaskState) {
        self.tasks.push(Task {
            task_fn: task,
            state,
            waker: Arc::new(Mutex::new(MyWaker::new())),
        });
    }

    pub fn join_all(&mut self) {
        loop {
            if self.tasks.is_empty() {
                break;
            }
            let mut completed_tasks_indices = Vec::new();
            for (index, task) in self.tasks.iter_mut().enumerate() {
                if task.waker.lock().unwrap().woken {
                    match (task.task_fn)(&mut task.state, task.waker.clone()) {
                        MyFuture::Ready => {
                            completed_tasks_indices.push(index);
                        }
                        MyFuture::Pending => (),
                    }
                    task.waker.lock().unwrap().woken = false;
                }
            }
            for index in completed_tasks_indices.iter().rev() {
                self.tasks.remove(*index);
            }
        }
    }
}
