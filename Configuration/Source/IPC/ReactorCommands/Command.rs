//! # LibraryMountain::IPC::ReactorCommands::Command: typed file command
//!
//! ## Contract
//!
//! - `Enum::ReadFile { path }`, `Enum::Stat { path }`, `Enum::ReadDir { path
//!   }`, `Enum::Exists { path }`, `Enum::Realpath { path }` and
//!   `Enum::WriteFile { path, content, external }` are the decoded forms of
//!   `file:readFile`, `file:stat`, `file:readdir`, `file:exists`,
//!   `file:realpath` and `file:writeFile`.
//! - `wire()` returns the matching `Store::Foundation::Vocabulary::IPC`
//!   constant, `descriptor()` returns the static descriptor for that wire and
//!   `path()` borrows the decoded platform-native path.
//!
//! ## Limits
//!
//! - Only `WriteFile` carries more than a path: the content bytes decoded
//!   through `BufferBytes` and the optional `external` URI hint captured from
//!   the resource argument so the handler's notification keeps the caller's
//!   full `file://` spelling.

/// A decoded typed file command.
#[derive(Debug)]
pub enum Enum {
	/// `file:readFile` - read a whole file.
	ReadFile { path:String },

	/// `file:stat` - stat a path without following symlinks.
	Stat { path:String },

	/// `file:readdir` - list a directory as `[name, fileType]` pairs.
	ReadDir { path:String },

	/// `file:exists` - probe whether a path exists.
	Exists { path:String },

	/// `file:realpath` - canonicalize a path into a `file` URI payload.
	Realpath { path:String },

	/// `file:writeFile` - write content bytes and return post-write metadata.
	WriteFile { path:String, content:Vec<u8>, external:Option<String> },
}

pub mod Descriptor;

pub mod Path;

pub mod Wire;
