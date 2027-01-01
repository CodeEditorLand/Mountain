//! # LibraryMountain::IPC::CommandRuntime::Proactor::Event: events emitted by the command proactor

/// Events emitted when the command proactor completes a command.
pub enum Enum {
	/// One command outcome was delivered to its caller.
	Completed { wire: &'static str, ok: bool },
}
