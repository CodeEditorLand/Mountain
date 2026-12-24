//! # LibraryMountain::Test::ProviderLookup::Receipt::MountainParityReceiptIsWrittenAndDeterministic: MountainParityReceiptIsWrittenAndDeterministic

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

/// Writes and pins `../Water/Target/receipts/Mountain.json` with parity counts
/// and input digests; reruns must be byte-identical.
#[test]
fn Fn() {
	let Value = ReceiptValue();

	let Receipt = WaterTarget().join("receipts").join("Mountain.json");

	let Dir = Receipt.parent().expect("receipt directory");

	fs::create_dir_all(Dir)
		.unwrap_or_else(|Error| panic!("create {}: {}", Dir.display(), Error));

	let Text = serde_json::to_string_pretty(&Value).expect("render receipt");

	fs::write(&Receipt, format!("{Text}\n")).unwrap_or_else(|Error| {
		panic!("write {}: {}", Receipt.display(), Error)
	});

	let First = fs::read(&Receipt).expect("read receipt");

	let Again = ReceiptValue();

	let AgainText =
		serde_json::to_string_pretty(&Again).expect("render receipt again");

	fs::write(&Receipt, format!("{AgainText}\n")).expect("write receipt again");

	assert_eq!(
		First,
		fs::read(&Receipt).expect("read receipt again"),
		"receipt bytes are deterministic"
	);

	let Written:Value =
		serde_json::from_slice(&First).expect("parse written receipt");

	assert_eq!(Written, Value, "receipt round-trips");

	assert_eq!(Written["status"].as_str(), Some("verified"));

	assert_eq!(Written["counts"]["schemaFields"].as_u64(), Some(32));

	assert_eq!(Written["counts"]["schemaMethods"].as_u64(), Some(35));

	assert_eq!(Written["counts"]["schemaApi"].as_u64(), Some(156));

	assert_eq!(Written["counts"]["dictionaryUnique"].as_u64(), Some(403));

	assert_eq!(Written["counts"]["mapRows"].as_u64(), Some(403));

	assert_eq!(Written["counts"]["generatedRows"].as_u64(), Some(402));

	assert_eq!(Written["counts"]["generatedNativeRows"].as_u64(), Some(28));

	assert_eq!(
		Written["counts"]["generatedPassthroughRows"].as_u64(),
		Some(374)
	);

	assert_eq!(Written["counts"]["generatedFiles"].as_u64(), Some(411));

	assert_eq!(Written["counts"]["generatedRsFiles"].as_u64(), Some(409));

	assert_eq!(Written["counts"]["featureMapEntries"].as_u64(), Some(32));

	assert_eq!(Written["counts"]["unmappedSchemaFields"].as_u64(), Some(0));

	assert_eq!(Written["counts"]["unmappedSchemaSymbols"].as_u64(), Some(1));

	assert_eq!(Written["counts"]["nativeHandlers"].as_u64(), Some(28));

	assert_eq!(Written["counts"]["shortcuts"].as_u64(), Some(28));

	assert_eq!(Written["counts"]["overrideRows"].as_u64(), Some(195));

	for (Key, Digest) in Written["digests"].as_object().expect("digests object")
	{
		let Text = Digest.as_str().expect("digest string");

		assert_eq!(Text.len(), 64, "digest length for {Key}");

		assert!(
			Text.chars().all(|Char| {
				Char.is_ascii_hexdigit() && !Char.is_ascii_uppercase()
			}),
			"lowercase hex digest for {Key}"
		);
	}
}
