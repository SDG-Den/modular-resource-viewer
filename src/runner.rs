use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use crate::command::{run_click_action, run_module, Outcome};
use crate::config::Config;

enum Request {
    RunModule(usize),
    Exec(String),
}

/// Owns the polling thread. Dropping it closes the request channel, which
/// tells the thread to stop. The process exits when the window closes, so the
/// thread does not need to be joined.
pub struct Runner {
    requests: Sender<Request>,
}

impl Runner {
    pub fn spawn(config: Config, sender: Sender<Vec<(usize, Outcome)>>) -> Self {
        let (request_sender, request_receiver) = mpsc::channel();

        thread::spawn(move || {
            let interval = Duration::from_secs_f64(config.updaterate);
            let timeout = Duration::from_secs_f64(config.timeout.unwrap_or(2.0));

            loop {
                let batch = run_all(&config, timeout);
                if sender.send(batch).is_err() {
                    break;
                }

                // Wait for the next cycle, but let a module's RUN button run
                // that single command immediately.
                let deadline = Instant::now() + interval;
                loop {
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero() {
                        break;
                    }

                    match request_receiver.recv_timeout(remaining) {
                        Ok(Request::RunModule(index)) => {
                            let Some(module) = config.modules.get(index) else {
                                continue;
                            };
                            let outcome = run_module(module, timeout);
                            if sender.send(vec![(index, outcome)]).is_err() {
                                return;
                            }
                        }
                        Ok(Request::Exec(command)) => run_click_action(&command),
                        Err(RecvTimeoutError::Timeout) => break,
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
            }
        });

        Self {
            requests: request_sender,
        }
    }

    /// Run one module's command now, without waiting for the next cycle.
    pub fn request_run(&self, index: usize) {
        let _ = self.requests.send(Request::RunModule(index));
    }

    /// Run an arbitrary click action. Its output is discarded.
    pub fn request_exec(&self, command: String) {
        let _ = self.requests.send(Request::Exec(command));
    }
}

fn run_all(config: &Config, timeout: Duration) -> Vec<(usize, Outcome)> {
    config
        .modules
        .iter()
        .enumerate()
        .map(|(index, module)| (index, run_module(module, timeout)))
        .collect()
}
