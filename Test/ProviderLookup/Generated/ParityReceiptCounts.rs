//! # LibraryMountain::Test::ProviderLookup::Generated::ParityReceiptCounts: ParityReceiptCounts

use std::{
	fs,
	path::{Path, PathBuf},
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Common::LanguageFeature::Contract::DTO::ProviderType;
use serde_json::{Value, json};
use LibraryMountain::{
	Environment::Language::LanguageFeatureProvider::ProviderLookup,
	Generated,
};
use crate::{OverrideMatrix, OverrideSurfaces};
use crate::Support::Digest::Fn as Digest;
use crate::Support::Expected_Provider::Fn as Expected_Provider;
use crate::Support::JSON::Fn as JSON;
use crate::Support::MountainConfig::Fn as MountainConfig;
use crate::Support::ReceiptValue::Fn as ReceiptValue;
use crate::Support::WaterTarget::Fn as WaterTarget;

/// Asserts the Water parity receipt partition stays consistent.
///
/// The declared set is pinned (404); `observed`/`unexercised` move as probe
/// coverage grows, so the test checks the partition arithmetic
/// (`observed + unexercised == declared`), list/count consistency and that
/// every count is present. The `mismatch` gate itself belongs to Water
/// (`Water Route` / `Selfcheck` / `Parity`); Mountain does not pin it.
#[test]
fn Fn() {
	for Relative in ["Parity.json", "receipts/Parity.json"] {
		let Value = JSON(Relative);

		let Counts = Value.get("counts").expect("parity counts");

		let Declared = Counts.get("declared").and_then(Value::as_u64);

		let Unexercised = Counts.get("unexercised").and_then(Value::as_u64);

		assert_eq!(Declared, Some(404), "{Relative} declared");

		assert_eq!(
			Counts
				.get("observed")
				.and_then(Value::as_u64)
				.and_then(|Item| Unexercised.map(|Other| Item + Other)),
			Declared,
			"{Relative} observed + unexercised == declared"
		);

		assert!(
			Counts.get("mismatch").and_then(Value::as_u64).is_some(),
			"{Relative} mismatch count"
		);
	}

	let Parity = JSON("Parity.json");

	let Unexercised_Count = Parity
		.pointer("/counts/unexercised")
		.and_then(Value::as_u64)
		.expect("unexercised count");

	assert_eq!(
		Parity.get("unexercised").and_then(Value::as_array).map(Vec::len),
		Some(Unexercised_Count as usize),
		"unexercised list"
	);

	let Mismatch_Count = Parity
		.pointer("/counts/mismatch")
		.and_then(Value::as_u64)
		.expect("mismatch count");

	assert_eq!(
		Parity.get("mismatch").and_then(Value::as_array).map(Vec::len),
		Some(Mismatch_Count as usize),
		"mismatch list"
	);
}
