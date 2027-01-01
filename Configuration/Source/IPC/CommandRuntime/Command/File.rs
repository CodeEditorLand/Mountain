//! # LibraryMountain::IPC::CommandRuntime::Command::File: typed file command
//!
//! ## Contract
//!
//! - `Enum::ReadFile { path }`, `Enum::Stat { path }`, `Enum::ReadDir { path
//!   }`, `Enum::Exists { path }`, `Enum::Realpath { path }`, `Enum::WriteFile {
//!   path, content, external }`, `Enum::Delete { path, recursive }`,
//!   `Enum::Rename { source, target }`, `Enum::Move { source, target }`,
//!   `Enum::Mkdir { path }`, `Enum::Copy { source, target }` and
//!   `Enum::CloneFile { source, target }` are the decoded forms of
//!   `file:readFile`, `file:stat`, `file:readdir`, `file:exists`,
//!   `file:realpath`, `file:writeFile`, `file:delete`, `file:rename`,
//!   `file:move`, `file:mkdir`, `file:copy` and `file:cloneFile`.
//! - `wire()` returns the matching `Store::Foundation::Vocabulary::IPC`
//!   constant, `descriptor()` returns the static descriptor for that wire and
//!   `path()` borrows the decoded platform-native path.
//!
//! ## Limits
//!
//! - `WriteFile` carries content bytes decoded through `BufferBytes` and the
//!   optional `external` URI hint captured from the resource argument so the
//!   handler's notification keeps the caller's full `file://` spelling;
//!   `Delete` carries the optional `recursive` flag; the two-path commands
//!   carry `source` and `target`.

/// A decoded typed file command.
#[derive(Clone, Debug, PartialEq)]
pub enum Enum {
	/// `file:readFile` - read a whole file.
	ReadFile { path: String },

	/// `file:stat` - stat a path without following symlinks.
	Stat { path: String },

	/// `file:readdir` - list a directory as `[name, fileType]` pairs.
	ReadDir { path: String },

	/// `file:exists` - probe whether a path exists.
	Exists { path: String },

	/// `file:realpath` - canonicalize a path into a `file` URI payload.
	Realpath { path: String },

	/// `file:writeFile` - write content bytes and return post-write metadata.
	WriteFile { path: String, content: Vec<u8>, external: Option<String> },

	/// `file:delete` - delete a file or directory, optionally recursively.
	Delete { path: String, recursive: bool },

	/// `file:rename` - rename a path and return a typed null acknowledgement.
	Rename { source: String, target: String },

	/// `file:move` - alias of `file:rename` used by the original dispatcher.
	Move { source: String, target: String },

	/// `file:mkdir` - create a directory tree.
	Mkdir { path: String },

	/// `file:copy` - copy a file to a target, creating its parent directory.
	Copy { source: String, target: String },

	/// `file:cloneFile` - alias of `file:copy` used by the original dispatcher.
	CloneFile { source: String, target: String },
}

pub mod Descriptor;

pub mod Path;
