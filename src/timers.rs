use std::sync::{Arc, Mutex};

// use beep::beep;
use std::{thread, time};

struct TimerCore {
    counter: Arc<Mutex<u8>>,
    handle: thread::JoinHandle<()>,
}

impl TimerCore {
    pub fn new() -> Self {
        let counter = Arc::new(Mutex::new(u8::MAX));

        let thread_counter = Arc::clone(&counter);

        let handle = thread::spawn(move || {
            loop {
                {
                    let mut count = thread_counter.lock().unwrap();

                    if *count > 0 {
                        *count -= 1;
                    }
                }

                // 17 ms ~= 60 Hz
                thread::sleep(time::Duration::from_millis(17));
            }
        });

        Self { counter, handle }
    }

    pub fn count(&self) -> u8 {
        *self.counter.lock().unwrap()
    }
}

// extern crate beep;

// fn main() {
//     beep(440);
//     thread::sleep(time::Duration::from_millis(500));
//     beep(880);
//     thread::sleep(time::Duration::from_millis(500));
//     beep(0);
// }
//  * si::HZ
