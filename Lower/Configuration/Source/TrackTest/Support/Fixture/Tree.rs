//! # TrackTest::Support::Fixture::Tree: build one fixture tree.

/// Build one fixture tree.
pub(crate) fn Fn(Name: &str, Step: &str, Declining: bool) -> PathBuf {
	let Root = Scratch(Name);

	let Base =
		Root.join("Configuration/Source/Track/Effect/CreateEffectForRequest");

	Write(
		&Root.join(
			"Configuration/Source/Track/Effect/CreateEffectForRequest.rs",
		),
		&Dispatcher(Step),
	);

	let (MatchesSource, CreateEffectSource, DecliningSource) =
		Domain(Declining);

	Write(&Base.join("Shim").join("Matches.rs"), &MatchesSource);

	Write(&Base.join("Shim").join("CreateEffect.rs"), &CreateEffectSource);

	if let Some(DecliningSource) = DecliningSource {
		Write(&Base.join("Shim").join("Declining.rs"), &DecliningSource);
	}

	Write(&Base.join("LanguageFeatures").join("Matches.rs"), MATCHES_MODULE);

	Write(
		&Root.join(
			"Configuration/Generated/Surface/ILanguageFeaturesService.rs",
		),
		REGISTRATION_MODULE,
	);

	let Store_Path = Root.join("Target/Knowledge.redb");

	std::fs::create_dir_all(Store_Path.parent().expect("fixture store parent"))
		.expect("fixture store directory");

	Store::Upstream::EffectClaim::Write(&Store_Path, &ClaimsRows())
		.expect("fixture effect claim rows");

	Root
}

use std::path::PathBuf;

use super::{
	Dispatcher::Fn as Dispatcher,
	Domain::Fn as Domain,
	Scratch::Fn as Scratch,
	Write::Fn as Write,
};
use crate::TrackTest::Support::Contract::{
	ClaimsModule::Rows as ClaimsRows,
	MatchesModule::Const as MATCHES_MODULE,
	RegistrationModule::Const as REGISTRATION_MODULE,
};
