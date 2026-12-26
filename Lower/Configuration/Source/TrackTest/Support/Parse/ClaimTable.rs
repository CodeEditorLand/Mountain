//! # TrackTest::Support::Parse::ClaimTable: parse one claim table.

/// Parses one claim table.
pub(crate) fn Fn(Source:&str) -> Claims::Table::Type {

	let File = syn::parse_file(Source).expect("the fixture must parse");

	Claims::Fn::Fn(&File).expect("the claim table must read")
}

use crate::Track::Declaration::Claims;
