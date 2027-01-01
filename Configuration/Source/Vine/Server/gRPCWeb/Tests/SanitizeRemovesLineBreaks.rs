//! # Vine::Server::gRPCWeb::Tests::SanitizeRemovesLineBreaks: header-value sanitisation contract
//!
//! ## Contract
//!
//! - `Sanitize::Fn` removes every CR and LF from a header value so a value can
//!   never inject a new header line.
//! - The transformation is length-preserving for line breaks (each CR/LF is
//!   replaced by one space) and the result never contains CR or LF.
//! - Values without line breaks, including the empty value, pass through
//!   unchanged.

#[test]
fn Sanitize_Removes_Line_Breaks() {
	for Input in ["a\r\nb", "\r", "\n", "\r\n\r\n", "ok\nvalue\r"] {
		let Clean = Sanitize::Fn(Input.to_string());

		assert!(!Clean.contains('\r'), "{Input:?} -> {Clean:?}");

		assert!(!Clean.contains('\n'), "{Input:?} -> {Clean:?}");

		assert_eq!(Clean.len(), Input.len(), "{Input:?} -> {Clean:?}");

		assert_eq!(
			Clean.chars().filter(|Each| *Each != ' ').collect::<String>(),
			Input
				.chars()
				.filter(|Each| *Each != '\r' && *Each != '\n')
				.collect::<String>(),
		);
	}

	assert_eq!(Sanitize::Fn(String::new()), "");

	assert_eq!(Sanitize::Fn("plain-value".to_string()), "plain-value");
}

use super::super::Headers::Sanitize;
