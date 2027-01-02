//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Path::RawContentUrl: resolve one raw-content URL for an immutable commit path

/// Resolves one raw-content URL for an immutable commit path.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn(RawBase: &str, Path: &str) -> Option<String> {
	if !Path.starts_with('/')
		|| Path.starts_with("//")
		|| PathUnsafe::Fn(Path)
		|| Path.contains('?')
	{
		return None;
	}

	let Segments: Vec<&str> = Path[1..].split('/').collect();

	if Segments.len() < 4 {
		return None;
	}

	let Commit = Segments[2];

	if !(Commit.len() == 40 || Commit.len() == 64) {
		return None;
	}

	if !Commit
		.chars()
		.all(|Each| Each.is_ascii_digit() || matches!(Each, 'a'..='f'))
	{
		return None;
	}

	Some(format!("{RawBase}{Path}"))
}

use super::PathUnsafe;
