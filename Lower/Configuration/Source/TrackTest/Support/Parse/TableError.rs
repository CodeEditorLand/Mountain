//! # TrackTest::Support::Parse::TableError: parse one table and return the refusal.

/// Parse one table and return the refusal.
pub(crate) fn Fn(Source: &str) -> String {
	let File = syn::parse_file(Source).expect("the fixture must parse");

	match Table::Fn::Fn(&File) {
		Ok(_) => panic!("the table reader must refuse this fixture"),

		Err(Each) => Each,
	}
}

use crate::Track::Declaration::Table;
