//! # LibraryMountain::IPC::ReactorDomainCommands::Command::Wire: command to wire string
//!
//! ## Contract
//!
//! - `wire()` is the canonical `Common::IPC::Channel::Enum::AsStr()` wire
//!   string of the decoded non-file command; it is generated, not
//!   hand-maintained.
//!
//! ## Limits
//!
//! - The inherent `impl` lives in the generated module
//!   `crate::Generated_CommandWire` (`Element/Mountain/Configuration/Generated/
//!   IPC/CommandWire.rs`, written by `Maintain CommandWire`): the
//!   `DomainCommand::As_Str` table and the exhaustive `match self` arms are
//!   projections of the `ReactorDomainCommands` descriptor rows and this enum's
//!   documented variant wires. Do not add a hand-written `impl super::Enum`
//!   here; that would duplicate the method.
