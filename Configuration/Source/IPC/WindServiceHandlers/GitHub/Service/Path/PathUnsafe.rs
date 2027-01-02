//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Path::PathUnsafe: whether a request path carries a forbidden character

/// Whether a request path carries a forbidden character.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn(Path: &str) -> bool {
	Path.chars().any(|Each| matches!(Each, '\\' | '\r' | '\n' | '#'))
}
