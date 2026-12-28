//! # LibraryMountain::IPC::ReactorDomainCommands::DomainProactor::Event: events emitted by the domain proactor

/// Events emitted when the domain proactor completes a command.
pub enum Enum {

	/// One domain command outcome was delivered to its caller.
	Completed { wire:&'static str, ok:bool },
}
