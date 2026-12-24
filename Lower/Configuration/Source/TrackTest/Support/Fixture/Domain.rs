//! # TrackTest::Support::Fixture::Domain: the Shim leaves the dispatcher names.

/// The Shim leaves the dispatcher names: the `Matches.rs` and
/// `CreateEffect.rs` sources, and the `Declining.rs` source when the module
/// declares that it may decline.
pub(crate) fn Fn(Declining:bool) -> (String, String, Option<String>) {
	let Matches =
		"pub fn Fn(_method:&str) -> bool { Gate::Enabled::Fn() }\n"
			.to_string();

	let CreateEffect = "pub fn Fn<R:Runtime>(_method:&str, _params:Value) -> \
		 Option<Result<MappedEffect, String>> { None }\n"
		.to_string();

	let Declares = match Declining {
		true => Some("pub const Const:bool = true;\n".to_string()),

		false => None,
	};

	(Matches, CreateEffect, Declares)
}
