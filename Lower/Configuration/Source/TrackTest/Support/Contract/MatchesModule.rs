//! # TrackTest::Support::Contract::MatchesModule: a registration predicate leaf.

/// A registration predicate leaf accepting `register_*_provider`.
pub(crate) const Const: &str = "pub fn Fn(MethodName:&str) -> bool {\n	\
	 MethodName.starts_with(\"register_\") && \
	 MethodName.ends_with(\"_provider\")\n}\n";
