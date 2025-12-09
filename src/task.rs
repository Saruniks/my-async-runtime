use std::sync::{Arc, Mutex};

use crate::{TaskState, future::MyFuture, waker::MyWaker};

pub struct Task<T> {
    pub state: T,
    pub waker: Arc<Mutex<MyWaker>>,
    pub task_fn: fn(&mut TaskState, Arc<Mutex<MyWaker>>) -> MyFuture,
}
