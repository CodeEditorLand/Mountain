//! # LibraryMountain::Test::Grove::Grove::Grove_Spine_Effect_Domain: Grove_Spine_Effect_Domain

#[test]
fn Fn() {

	assert!(Grove_Effect::Matches::Fn("grove:registerService"));

	assert!(Grove_Effect::Matches::Fn("grove:getAllServices"));

	assert!(!Grove_Effect::Matches::Fn("storage:get"));

	assert!(
		Grove_Effect::CreateEffect::Fn::<tauri::Wry>(
			"grove:registerService",

			json!({ "name": "grove-spine-effect-test" }),
		)
		.is_some_and(|Effect| Effect.is_ok()),

		"grove:registerService must build a Spine effect"
	);

	assert!(
		Grove_Effect::CreateEffect::Fn::<tauri::Wry>("storage:get", json!({}))
			.is_none(),

		"non-grove method must not match the Grove effect domain"
	);

	use LibraryMountain::Track::Effect::CreateEffectForRequest::Grove as Grove_Effect;
}

use crate::Support::Call::Fn as Call;

use LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::Route;

use serde_json::{Value, json};
