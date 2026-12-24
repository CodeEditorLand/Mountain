//! # Protocol::Delegation::Service::Test::Classify: one body, classified.

use crate::Protocol::Delegation::Service::Body::Shape::Fn as Shape;

/// One body, classified.
pub(crate) fn Fn(Text:&str) -> String {
	let Block =
		syn::parse_str::<syn::Block>(Text).expect("the fixture must parse");

	Shape(&Block).0
}
