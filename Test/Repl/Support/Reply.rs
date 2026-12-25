//! # LibraryMountain::Test::ReplSmoke::Support::Reply: reply classification helpers
//!
//! ## Contract
//!
//! - `Is_Ok(<Reply>) -> bool`: true for exactly `ok` or a reply starting with
//!   `ok ` (not `okay`).
//! - `Field(<Reply>, <Key>) -> Option<&str>`: value of a `key=value` token in
//!   an `ok ...` reply, or `None` when the token is absent.
//!
//! ## Limits
//!
//! - Splits on ASCII whitespace; values cannot contain spaces. Extra fields
//!   added to a reply are ignored by `Field`, so tests stay forward-compatible.

/// Whether a reply is an `ok` success line.
pub fn Is_Ok(Reply: &str) -> bool {
	Reply == "ok" || Reply.starts_with("ok ")
}

/// Reads the value of a `key=value` token from a reply line.
pub fn Field<'a>(Reply: &'a str, Key: &str) -> Option<&'a str> {
	Reply.split_whitespace().skip(1).find_map(|Token| {
		Token
			.strip_prefix(Key)
			.and_then(|Rest| Rest.strip_prefix('='))
	})
}
