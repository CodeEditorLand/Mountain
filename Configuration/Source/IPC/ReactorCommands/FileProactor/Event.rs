//! # LibraryMountain::IPC::ReactorCommands::FileProactor::Event: events emitted by the file proactor

/// Events emitted when the file proactor completes a command.
pub enum Enum {

	/// One file command outcome was delivered to its caller.
	Completed { wire:&'static str, ok:bool },
}
