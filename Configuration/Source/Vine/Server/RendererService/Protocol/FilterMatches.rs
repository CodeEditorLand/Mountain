//! # LibraryMountain::Vine::Server::RendererService::Protocol::FilterMatches: watch filter match
//!
//! ## Contract
//!
//! - `Fn(Filter, Channel) -> bool`: whether a `watch` channel filter matches
//!   `Channel`: empty or `*` matches every channel, `prefix*` is a prefix
//!   match, anything else is an exact match.
//!
//! ## Limits
//!
//! - Single trailing `*` only; no glob syntax.

/// Whether a `watch` channel filter matches `Channel`.
pub(in super::super) fn Fn(Filter: &str, Channel: &str) -> bool {
	if Filter.is_empty() || Filter == "*" {
		return true;
	}

	if let Some(Prefix) = Filter.strip_suffix('*') {
		return Channel.starts_with(Prefix);
	}

	Filter == Channel
}
