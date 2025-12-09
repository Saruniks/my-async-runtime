struct AsyncRuntime {
    tasks: Vec<Task<TaskState>>,
}

enum TaskState {
    CodeBlocks0State(CodeBlocks0State),
    CodeBlocks1State(CodeBlocks1State),
}

struct Task<T> {
    state: T,
    task_fn: fn(&mut TaskState) -> MyPoll,
}

enum MyPoll {
   Pending,
   Ready,
}
    
fn main() {
    let mut runtime = AsyncRuntime::new();

    runtime.schedule(code_block_0, TaskState::CodeBlocks0State(CodeBlocks0State { ticks: 5 }));
    runtime.schedule(code_block_1, TaskState::CodeBlocks1State(CodeBlocks1State { ticks: 3 }));

    runtime.join_all();
    println!("Hello, world!");
}

impl AsyncRuntime {
    fn new() -> Self {
        AsyncRuntime { tasks: Vec::new() }
    }

    fn schedule(&mut self, task: fn(&mut TaskState) -> MyPoll, state: TaskState) {
        self.tasks.push(Task { task_fn: task, state });
    }
    
    fn join_all(&mut self) {
        loop {
            if self.tasks.is_empty() {
                break;
            }
            let mut completed_tasks_indices = Vec::new();
            for (index, task) in self.tasks.iter_mut().enumerate() {
                match (task.task_fn)(&mut task.state) {
                    MyPoll::Ready => {
                        completed_tasks_indices.push(index);
                    },
                    MyPoll::Pending => (),
                }
            }
            for index in completed_tasks_indices.iter().rev() {
                self.tasks.remove(*index);
            }
        }
    }
}

struct CodeBlocks0State {
    ticks: i32,
}

struct CodeBlocks1State {
    ticks: i32,
}

fn code_block_0(code_blocks_state: &mut TaskState) -> MyPoll {
    let state = match code_blocks_state {
        TaskState::CodeBlocks0State(state) => state,
        _ => panic!("Invalid state for code_block_0"),
    };
    state.ticks -= 1;

    if state.ticks > 0 {
        println!("Code Block 0 executing, ticks remaining: {}", state.ticks);
        return MyPoll::Pending;
    } else {
        println!("Code Block 0 completed");
        return MyPoll::Ready;
    }
}

fn code_block_1(code_blocks_state: &mut TaskState) -> MyPoll {
    let state = match code_blocks_state {
        TaskState::CodeBlocks1State(state) => state,
        _ => panic!("Invalid state for code_block_1"),
    };
    state.ticks -= 1;
    if state.ticks > 0 {
        println!("Code Block 1 executing, ticks remaining: {}", state.ticks);
        return MyPoll::Pending;
    } else {
        println!("Code Block 1 completed");
        return MyPoll::Ready;
    }
}
