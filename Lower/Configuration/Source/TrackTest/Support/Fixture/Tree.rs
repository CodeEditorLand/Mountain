//! # TrackTest::Support::Fixture::Tree: build one fixture tree.

/// Build one fixture tree.
pub(crate) fn Fn(Name:&str, Step:&str, Declining:bool) -> PathBuf {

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
		&Base.join("LanguageFeatures").join("Registration.rs"),

		REGISTRATION_MODULE,
	);

	Write(
		&Root.join("Configuration/Generated/Rest/EffectClaims.rs"),

		CLAIMS_MODULE,
	);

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
	ClaimsModule::Const as CLAIMS_MODULE,
	MatchesModule::Const as MATCHES_MODULE,
	RegistrationModule::Const as REGISTRATION_MODULE,
};
