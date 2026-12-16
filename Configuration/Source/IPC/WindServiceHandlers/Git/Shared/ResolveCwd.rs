//! Resolves a raw cwd string to a PathBuf. Falls back to current dir.

use FactoryMacro::T;
use std::path::PathBuf;

pub fn Fn(Raw:&str) -> PathBuf {
	if Raw.is_empty() {
		T!(std::env::current_dir() |> Default)
	} else {
		PathBuf::from(Raw)
	}
}
