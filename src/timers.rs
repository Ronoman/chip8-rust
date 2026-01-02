use std::{
    sync::{Arc, Mutex},
    thread, time,
};

pub struct TimerCore<F>
where
    F: Fn(bool) + Send + 'static,
{
    counter: Arc<Mutex<u8>>,
    _handle: thread::JoinHandle<()>,
    _callback: Arc<F>,
}

impl<F> TimerCore<F>
where
    F: Fn(bool) + Send + Sync + 'static,
{
    pub fn new(callback: F) -> Self {
        let counter = Arc::new(Mutex::new(u8::MAX));
        let _callback = Arc::new(callback);

        let thread_counter = Arc::clone(&counter);
        let thread_callback = Arc::clone(&_callback);

        let _handle = thread::spawn(move || {
            // Whether the timer was active (> 0) on the last loop.
            let mut was_active = false;

            loop {
                {
                    let mut count = thread_counter.lock().unwrap();

                    if *count > 0 {
                        *count -= 1;
                    }

                    let is_active = *count > 0;

                    // Invoke the thread_callback on transition to or from count == 0.
                    if is_active != was_active {
                        thread_callback(is_active);
                        was_active = is_active;
                    }
                }

                // 17 ms ~= 60 Hz
                thread::sleep(time::Duration::from_millis(17));
            }
        });

        Self {
            counter,
            _handle,
            _callback,
        }
    }

    pub fn set(&self, value: u8) {
        *self.counter.lock().unwrap() = value;
    }

    pub fn get(&self) -> u8 {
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
