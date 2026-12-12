use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use crate::command::{run_module, Outcome};
use crate::config::Config;

/// Owns the polling thread. Dropping it asks the thread to stop; the process
/// exits when the window closes, so the thread does not need to be joined.
pub struct Runner {
    stop: Arc<AtomicBool>,
}

impl Runner {
    pub fn spawn(config: Config, sender: Sender<Vec<Outcome>>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);

        thread::spawn(move || {
            let interval = Duration::from_secs_f64(config.updaterate);
            let timeout = Duration::from_secs_f64(config.timeout.unwrap_or(2.0));

            loop {
                let batch = config
                    .modules
                    .iter()
                    .map(|module| run_module(module, timeout))
                    .collect();

                if sender.send(batch).is_err() {
                    break;
                }

                if !sleep_interruptible(&thread_stop, interval) {
                    break;
                }
            }
        });

        Self { stop }
    }
}

impl Drop for Runner {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn sleep_interruptible(stop: &AtomicBool, duration: Duration) -> bool {
    let deadline = Instant::now() + duration;

    loop {
        if stop.load(Ordering::Relaxed) {
            return false;
        }

        let now = Instant::now();
        if now >= deadline {
            return true;
        }

        thread::sleep((deadline - now).min(Duration::from_millis(50)));
    }
}
