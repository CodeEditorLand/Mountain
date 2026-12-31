//! # LibraryMountain::IPC::CommandRuntime::Command::Wire: generated command wire mapping
//!
//! ## Contract
//!
//! - `wire()` is the canonical `Common::IPC::Channel::Enum::AsStr()` wire
//!   string of the decoded command; it is generated, not hand-maintained.
//!
//! ## Limits
//!
//! - The inherent impls live in the generated module
//!   `crate::Generated_CommandWire` (`Element/Mountain/Configuration/Generated/
//!   IPC/CommandWire.rs`, written by `Maintain CommandWire`): the
//!   `FileCommand::As_Str` / `DomainCommand::As_Str` tables and the exhaustive
//!   `match self` arms are projections of the `ReactorCommands` /
//!   `ReactorDomainCommands` descriptor rows and the documented variant wires
//!   of `Command::File::Enum` / `Command::Domain::Enum`. Do not add a
//!   hand-written `impl super::Enum` here; that would duplicate the method.
