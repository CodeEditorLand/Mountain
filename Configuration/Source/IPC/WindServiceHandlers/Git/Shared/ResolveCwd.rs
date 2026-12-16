//! Resolves a raw cwd string to a PathBuf. Falls back to current dir.

use std::path::PathBuf;

use FactoryMacro::T;

pub fn Fn(Raw:&str) -> PathBuf {
	if Raw.is_empty() {
		T!(std::env::current_dir() |> Default)
	} else {
		PathBuf::from(Raw)
	}
}
