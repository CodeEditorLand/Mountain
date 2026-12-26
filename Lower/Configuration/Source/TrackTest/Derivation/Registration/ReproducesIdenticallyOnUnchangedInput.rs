//! # TrackTest::Derivation::Registration::ReproducesIdenticallyOnUnchangedInput: Asserts two emissions produce the same text and input list.

/// Asserts two emissions produce the same text and input list, and the input
/// list includes every declared source.
#[test]
fn Fn() {

	let First = Emit::Fn::Fn(&Root()).expect("the first emission must succeed");

	let Second =
		Emit::Fn::Fn(&Root()).expect("the second emission must succeed");

	assert_eq!(First.Text, Second.Text);

	assert_eq!(First.Input, Second.Input);

	// Every file the derivation reads must be declared, or the build serves a
	// stale model after a change to one of them.
	for Each in [
		"Configuration/Source/Track/Effect/CreateEffectForRequest.rs",

		"Configuration/Generated/Rest/EffectClaims.rs",

		"Configuration/Source/Track/Effect/CreateEffectForRequest/\
		 LanguageFeatures/Registration.rs",
		"Configuration/Source/Track/Effect/CreateEffectForRequest/\
		 LanguageFeatures/Matches.rs",
		"Configuration/Source/Track/Effect/CreateEffectForRequest/Shim/\
		 Matches.rs",
		"Configuration/Source/Track/Effect/CreateEffectForRequest/Shim/\
		 CreateEffect.rs",
		"Configuration/Source/Track/Effect/CreateEffectForRequest/Shim/\
		 Declining.rs",
		"Configuration/Source/RPC/Cocoon/CocoonService/Method/\
		 ImplCocoonService.rs",
		"Configuration/Source/RPC/Cocoon/CocoonService/Handler/Legacy/\
		 FileSystem/Stat.rs",
		"Configuration/Source/Environment/Workspace/FileSystemProvider/\
		 ReadOperations/StatFileImpl.rs",
		"Configuration/Source/IPC/WindServiceHandlers/Native/FileSystem/Native/\
		 File/FileStatNative.rs",
		"Configuration/Source/IPC/WindServiceHandlers/Native/FileSystem/Managed/\
		 Read/FileStat.rs",
	] {
		assert!(
			First.Input.iter().any(|One| One == Each),

			"the derivation reads `{Each}` and must declare it"
		);
	}
}

use crate::{
	Track::Pipeline::Emit,
	TrackTest::Support::Model::Root::Fn as Root,
};
