//! # LibraryMountain::IPC::ReactorCoverage::Water::Match: resolve Water RPC rows
//!
//! ## Contract
//!
//! - `Method(command)` MUST return the generated `Method` row for the exact
//!   surface, a `<Shape>` candidate surface, a `$method` spelling, or a bare
//!   method name with no separator; an ambiguous bare name MUST return `None`.
//! - `DispatchRow(command)` MUST return the generated `Dispatch` row for the
//!   exact surface, a `<Shape>` candidate surface, a `$method` spelling, or a
//!   bare method name with no separator.
//! - `GapRow(command)` MUST return the generated `Gap` row for the exact
//!   surface, the shape in an `ExtHostRPC/<Shape>` surface, a `<Shape>` segment
//!   or a bare shape name.
//!
//! ## Limits
//!
//! - Only compiled with `Water_Generated`; scans the generated tables without
//!   caching.

use crate::Generated::RPC::{DISPATCH, Dispatch, Gap, METHODS, Method};

/// Candidate `ExtHostRPC/<Shape>/...` surfaces for a `<Shape>.<method>` or
/// `<Shape>:<method>` spelling.
fn Candidates(command:&str) -> Vec<String> {

	let mut candidates = Vec::new();

	if command.starts_with("ExtHostRPC/") {
		return candidates;
	}

	for separator in ['.', ':'] {
		let Some((shape_part, method)) = command.rsplit_once(separator) else {
			continue;
		};

		let shape = shape_part
			.rsplit(|character| character == '.' || character == ':')
			.next()
			.unwrap_or(shape_part);

		if !shape.ends_with("Shape") || method.is_empty() {
			continue;
		}

		if method.starts_with('$') {
			candidates.push(format!("ExtHostRPC/{}/{}", shape, method));
		} else {
			candidates.push(format!("ExtHostRPC/{}/${}", shape, method));

			candidates.push(format!("ExtHostRPC/{}/{}", shape, method));
		}
	}

	candidates
}

/// Whether a command is a bare method spelling with no separators.
fn IsBare(command:&str) -> bool {

	!command.contains(':') && !command.contains('.') && !command.contains('/')
}

/// Resolve a generated `Method` row for `command`.
pub fn Method(command:&str) -> Option<&'static Method> {

	if let Some(row) = crate::Generated::RPC::Find_Method(command) {
		return Some(row);
	}

	for candidate in Candidates(command) {
		if let Some(row) = crate::Generated::RPC::Find_Method(&candidate) {
			return Some(row);
		}
	}

	if command.starts_with('$') {
		return METHODS.iter().find(|row| row.Method == command);
	}

	if IsBare(command) {
		let mut found:Option<&'static Method> = None;

		for row in METHODS {
			let matches = row.Method == command
				|| row.Method.strip_prefix('$') == Some(command);

			if !matches {
				continue;
			}

			match found {
				None => found = Some(row),

				Some(first) => {
					if first.Side != row.Side {
						return None;
					}
				},
			}
		}

		return found;
	}

	None
}

/// Resolve a generated `Dispatch` row for `command`.
pub fn DispatchRow(command:&str) -> Option<&'static Dispatch> {

	if let Some(row) = crate::Generated::RPC::Find_Dispatch(command) {
		return Some(row);
	}

	for candidate in Candidates(command) {
		if let Some(row) = crate::Generated::RPC::Find_Dispatch(&candidate) {
			return Some(row);
		}
	}

	if command.starts_with('$') {
		return DISPATCH.iter().find(|row| row.Method == command);
	}

	if IsBare(command) {
		return DISPATCH.iter().find(|row| {
			row.Method == command
				|| row.Method.strip_prefix('$') == Some(command)
		});
	}

	None
}

/// Resolve a generated `Gap` row for `command`.
pub fn GapRow(command:&str) -> Option<&'static Gap> {

	if let Some(gap) = crate::Generated::RPC::Find_Gap(command) {
		return Some(gap);
	}

	if let Some(rest) = command.strip_prefix("ExtHostRPC/") {
		let shape = rest
			.split(|character| character == '/' || character == '.')
			.next()
			.unwrap_or(rest);

		if let Some(gap) = crate::Generated::RPC::Gap_Shape(shape) {
			return Some(gap);
		}
	}

	for separator in ['.', ':', '/'] {
		if let Some((shape_part, _)) = command.split_once(separator) {
			let shape = shape_part
				.rsplit(|character| character == '.' || character == ':')
				.next()
				.unwrap_or(shape_part);

			if shape.ends_with("Shape") {
				if let Some(gap) = crate::Generated::RPC::Gap_Shape(shape) {
					return Some(gap);
				}
			}
		}
	}

	crate::Generated::RPC::Gap_Shape(command)
}
