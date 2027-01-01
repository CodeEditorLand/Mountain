//! # TrackTest::Support::Contract::ClaimsModule: the minimal effect-claim rows a fixture store needs.

/// The minimal effect-claim rows a fixture tree needs to derive.
pub(crate) fn Rows() -> Vec<Store::Upstream::EffectClaim::Type> {
	vec![Store::Upstream::EffectClaim::Type {
		Domain: String::from("Shim"),

		Method: String::from("*"),

		Kind: String::from("Gate"),

		Known: false,
	}]
}
