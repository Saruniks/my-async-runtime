#[derive(Clone)]
pub struct MyWaker {
    pub woken: bool,
}

impl MyWaker {
    pub fn new() -> Self {
        MyWaker { woken: true }
    }

    pub fn wake(&mut self) {
        self.woken = true;
    }
}
