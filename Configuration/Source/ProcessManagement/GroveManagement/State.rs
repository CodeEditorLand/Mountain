//! # LibraryMountain::ProcessManagement::GroveManagement::State: Grove health and PID state

use std::sync::atomic::{AtomicU32, Ordering};

use std::sync::{Mutex, OnceLock};

use crate::IPC::Common::HealthStatus::HealthIssue::HealthStatusHealthIssue as HealthIssue;

/// Grove health monitor state.
pub struct GroveHealth {

    pub issues: Vec<HealthIssue>,
}

impl GroveHealth {

    pub const fn new() -> Self {
        Self { issues: Vec::new() }
    }

    pub fn HealthScore(&self) -> u8 {
        if self.issues.is_empty() {
            100
        } else {
            100u8.saturating_sub(self.issues.len() as u8 * 10)
        }
    }

    pub fn AddIssue(&mut self, issue: HealthIssue) {
        self.issues.push(issue);
    }

    pub fn ClearIssues(&mut self) {
        self.issues.clear();
    }
}

/// Global Grove health monitor.
pub static GroveHealth: OnceLock<Mutex<GroveHealth>> = OnceLock::new();

/// Initializes the Grove health monitor.
pub fn InitGroveHealth() {

    GroveHealth.get_or_init(|| Mutex::new(GroveHealth::new()));
}

/// Gets the Grove health monitor.
pub fn GetGroveHealth() -> &'static Mutex<GroveHealth> {

    GroveHealth.get().expect("GroveHealth not initialized")
}

/// Mirrored Grove PID cell.
pub static GrovePID: AtomicU32 = AtomicU32::new(0);

/// Gets the current Grove PID.
pub fn GetGrovePID() -> Option<u32> {

    let pid = GrovePID.load(Ordering::Relaxed);

    if pid == 0 { None } else { Some(pid) }
}

/// Stores the Grove PID.
pub fn SetGrovePID(pid: u32) {

    GrovePID.store(pid, Ordering::Relaxed);
}

/// Clears the Grove PID.
pub fn ClearGrovePID() {

    GrovePID.store(0, Ordering::Relaxed);
}

/// Last exit code and signal.
pub static LastExit: OnceLock<Mutex<Option<(Option<i32>, Option<String>)>>> = OnceLock::new();

/// Records the last exit.
pub fn Record_Exit(code: Option<i32>, signal: Option<String>) {

    let cell = LastExit.get_or_init(|| Mutex::new(None));

    *cell.lock().unwrap() = Some((code, signal));
}

/// Gets the last exit.
pub fn Last_Exit() -> Option<(Option<i32>, Option<String>)> {

    LastExit.get().and_then(|cell| *cell.lock().unwrap())
}
