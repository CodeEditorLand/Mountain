//! # LibraryMountain::IPC::ReactorCoverage::Shape::Split: namespace and method segments
//!
//! ## Contract
//!
//! - `Fn(command)` MUST return `(namespace, method)` where `namespace` is the
//!   text before the first `:` or `.` and `method` is the text after the last
//!   `:` or `.`; a command with neither separator returns `(command, command)`.
//!
//! ## Limits
//!
//! - Pure string slicing; no allocation and no validation of either segment.

/// Split a command into its leading namespace and trailing method segments.
pub fn Fn(command:&str) -> (&str, &str) {

	let namespace =
		match command.find(|character| character == ':' || character == '.') {
			Some(index) => &command[..index],

			None => command,
		};

	let method =
		match command.rfind(|character| character == ':' || character == '.') {
			Some(index) => &command[index + 1..],

			None => command,
		};

	(namespace, method)
}
