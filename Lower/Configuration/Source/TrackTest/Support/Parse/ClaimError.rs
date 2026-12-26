//! # TrackTest::Support::Parse::ClaimError: the refusal for one malformed claim table.

/// Returns the refusal for one malformed claim table.
pub(crate) fn Fn(Source:&str) -> String {

	let File = syn::parse_file(Source).expect("the fixture must parse");

	match Claims::Fn::Fn(&File) {
		Ok(_) => panic!("the claim reader must refuse this fixture"),

		Err(Each) => Each,
	}
}

use crate::Track::Declaration::Claims;
