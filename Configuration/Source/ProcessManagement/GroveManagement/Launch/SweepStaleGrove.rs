//! # LibraryMountain::ProcessManagement::GroveManagement::Launch::SweepStaleGrove: sweep stale Grove processes

use std::path::Path;

use crate::Hosted::Platform::Process::Sweep_Listener;

/// Sweeps stale Grove processes holding the gRPC port.
///
/// Only a listener whose image, command line and creation time verify as an
/// older Grove of this binary is terminated; any other listener is reported
/// and left running.
pub fn Fn(Port: u16, BinaryPath: &Path, ScriptPath: &Path) {

    Sweep_Listener::Fn(
        Port,

        BinaryPath,

        ScriptPath,

        |Listener| {
            // Verify this is a Grove process by checking command line
            Listener.Command_Line.contains("Grove")

                && Listener.Command_Line.contains("Host")
        },
    );
}
