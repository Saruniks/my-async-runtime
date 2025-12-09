use std::sync::{Arc, Mutex};

use crate::{future::MyFuture, runtime::AsyncRuntime, sleep::my_sleep, waker::MyWaker};

mod waker;
mod task;
mod runtime;
mod future;
mod sleep;

pub enum TaskState {
    CodeBlocks0State(CodeBlocks0State),
    CodeBlocks1State(CodeBlocks1State),
}

fn main() {
    let mut runtime = AsyncRuntime::new();

    runtime.spawn(
        code_block_0,
        TaskState::CodeBlocks0State(CodeBlocks0State {
            message: "Hello from Code Block 0".to_string(),
            ticks: 5,
            interval_secs: 2,
        }),
    );
    runtime.spawn(
        code_block_1,
        TaskState::CodeBlocks1State(CodeBlocks1State {
            message: "Hello from Code Block 1".to_string(),
            ticks: 3,
            interval_secs: 4,
        }),
    );

    runtime.join_all();
    println!("Joined Successfully");
}

pub struct CodeBlocks0State {
    message: String,
    interval_secs: u64,
    ticks: i32,
}

pub struct CodeBlocks1State {
    message: String,
    interval_secs: u64,
    ticks: i32,
}

fn code_block_0(code_blocks_state: &mut TaskState, waker: Arc<Mutex<MyWaker>>) -> MyFuture {
    let state = match code_blocks_state {
        TaskState::CodeBlocks0State(state) => state,
        _ => panic!("Invalid state for code_block_0"),
    };
    state.ticks -= 1;

    if state.ticks > 0 {
        println!("{}, ticks remaining: {}", state.message, state.ticks);
        my_sleep(state.interval_secs, waker.clone());
        return MyFuture::Pending;
    } else {
        println!("Code Block 0 completed");
        return MyFuture::Ready;
    }
}

fn code_block_1(code_blocks_state: &mut TaskState, waker: Arc<Mutex<MyWaker>>) -> MyFuture {
    let state = match code_blocks_state {
        TaskState::CodeBlocks1State(state) => state,
        _ => panic!("Invalid state for code_block_1"),
    };
    state.ticks -= 1;

    if state.ticks > 0 {
        println!("{}, ticks remaining: {}", state.message, state.ticks);
        my_sleep(state.interval_secs, waker.clone());
        return MyFuture::Pending;
    } else {
        println!("Code Block 1 completed");
        return MyFuture::Ready;
    }
}
