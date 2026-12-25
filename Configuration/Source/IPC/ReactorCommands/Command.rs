//! # LibraryMountain::IPC::ReactorCommands::Command: typed file command
//!
//! ## Contract
//!
//! - `Enum::ReadFile { path }`, `Enum::Stat { path }` and `Enum::ReadDir { path
//!   }` are the decoded forms of `file:readFile`, `file:stat` and
//!   `file:readdir`.
//! - `wire()` returns the matching `Store::Foundation::Vocabulary::IPC`
//!   constant, `descriptor()` returns the static descriptor for that wire and
//!   `path()` borrows the decoded platform-native path.
//!
//! ## Limits
//!
//! - Carries only the decoded path argument; these three commands have no other
//!   request fields.

/// A decoded typed file command.
#[derive(Debug)]
pub enum Enum {
	/// `file:readFile` - read a whole file.
	ReadFile { path:String },

	/// `file:stat` - stat a path without following symlinks.
	Stat { path:String },

	/// `file:readdir` - list a directory as `[name, fileType]` pairs.
	ReadDir { path:String },
}

pub mod Descriptor;

pub mod Path;

pub mod Wire;
