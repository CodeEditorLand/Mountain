//! # LibraryMountain::ProcessManagement::GroveManagement::Launch::ForwardGroveLogs: forward Grove logs

use crate::Hosted::Platform::Process::Supervisor::Supervisor_Log_Record;

/// Log forwarder for Grove stdout/stderr classification.
pub struct LaunchForwardGroveLogs {

    // Pattern matching for Grove log classification
}

impl LaunchForwardGroveLogs {

    pub fn New() -> Self {
        Self {}
    }

    /// Classifies and forwards a correlated supervisor log record for Grove.
    pub fn Fn(&mut self, Record: &Supervisor_Log_Record) {
        // Grove logs are forwarded as-is with the grove tag
        crate::dev_log!("grove", "[Grove] {}", Record.Line);
    }
}
