use std::sync::{Arc, Mutex};

use crate::waker::MyWaker;

pub fn my_sleep(secs: u64, waker: Arc<Mutex<MyWaker>>) {
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(secs));
        waker.lock().unwrap().wake();
    });
}
