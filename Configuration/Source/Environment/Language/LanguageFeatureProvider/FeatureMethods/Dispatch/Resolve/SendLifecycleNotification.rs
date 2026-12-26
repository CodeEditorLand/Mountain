//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Resolve::SendLifecycleNotification: fn

/// Sends one lifecycle notification with a literal extHost method name so the
/// static reverse audit can map every sender.
///
/// Every wire here is a bare manifest `Notification` (release callbacks and
/// inline-completion handle notifications), not a request/reply provider
/// invocation: there is no reply to await, no registration lookup, no
/// `<protocol>$` prefix and no derived catalog invocation surface. With
/// `ReactorProviders` and `ReactorBestEffort` compiled, a known method is
/// submitted verbatim through `Protocols::Notify_Best_Effort` and a
/// non-accepted outcome is logged through `Notify_Detail`; an unknown method
/// is still logged and dropped without being submitted. Otherwise the direct
/// `SendNotification` arms in `Direct` stay in place (each keeps its literal
/// wire so the static reverse audit still maps every sender) and a transport
/// failure is logged.
pub(crate) async fn Fn(Method:&str, Args:Value) {
	#[cfg(all(feature = "ReactorProviders", feature = "ReactorBestEffort"))]
	{
		let Some(Wire) = Lifecycle_Wire(Method) else {
			dev_log!(
				"language",
				"warn: [Resolve] unknown lifecycle notification '{}'",
				Method
			);

			return;
		};

		let Submitted =
			crate::Environment::Language::ReactorProviders::Protocols::Notify_Best_Effort(
				Wire, Args,
			);

		if let Some(Detail) =
			crate::Environment::Language::ReactorProviders::Protocols::Notify_Detail(
				&Submitted,
			)

		{
			dev_log!(
				"language",

				"warn: [Resolve] lifecycle notification '{}' not accepted: {}",

				Wire,

				Detail
			);
		}
	}

	#[cfg(not(all(
		feature = "ReactorProviders",
		feature = "ReactorBestEffort"
	)))]
	{
		Direct(Method, Args).await;
	}
}

/// Direct `SendNotification` route for every lifecycle wire, kept verbatim
/// (including its literal wire names) for feature-off builds and builds that
/// compile `ReactorProviders` without `ReactorBestEffort`.
#[cfg(not(all(feature = "ReactorProviders", feature = "ReactorBestEffort")))]
async fn Direct(Method:&str, Args:Value) {
	if let Err(Error) = match Method {
		"$releaseCompletionItems" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$releaseCompletionItems".to_string(),
				Args,
			)
			.await
		},

		"$releaseCodeActions" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$releaseCodeActions".to_string(),
				Args,
			)
			.await
		},

		"$releaseInlayHints" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$releaseInlayHints".to_string(),
				Args,
			)
			.await
		},

		"$releaseDocumentLinks" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$releaseDocumentLinks".to_string(),
				Args,
			)
			.await
		},

		"$releaseWorkspaceSymbols" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$releaseWorkspaceSymbols".to_string(),
				Args,
			)
			.await
		},

		"$releasePasteEdits" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$releasePasteEdits".to_string(),
				Args,
			)
			.await
		},

		"$releaseDocumentOnDropEdits" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$releaseDocumentOnDropEdits".to_string(),
				Args,
			)
			.await
		},

		"$releaseCodeLenses" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$releaseCodeLenses".to_string(),
				Args,
			)
			.await
		},

		"$releaseHover" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$releaseHover".to_string(),
				Args,
			)
			.await
		},

		"$releaseSignatureHelp" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$releaseSignatureHelp".to_string(),
				Args,
			)
			.await
		},

		"$releaseDocumentSemanticTokens" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$releaseDocumentSemanticTokens".to_string(),
				Args,
			)
			.await
		},

		"$releaseCallHierarchy" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$releaseCallHierarchy".to_string(),
				Args,
			)
			.await
		},

		"$releaseTypeHierarchy" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$releaseTypeHierarchy".to_string(),
				Args,
			)
			.await
		},

		"$handleInlineCompletionDidShow" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$handleInlineCompletionDidShow".to_string(),
				Args,
			)
			.await
		},

		"$handleInlineCompletionPartialAccept" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$handleInlineCompletionPartialAccept".to_string(),
				Args,
			)
			.await
		},

		"$handleInlineCompletionEndOfLifetime" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$handleInlineCompletionEndOfLifetime".to_string(),
				Args,
			)
			.await
		},

		"$handleInlineCompletionRejection" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$handleInlineCompletionRejection".to_string(),
				Args,
			)
			.await
		},

		"$freeInlineCompletionsList" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$freeInlineCompletionsList".to_string(),
				Args,
			)
			.await
		},

		"$handleInlineCompletionSetCurrentModelId" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$handleInlineCompletionSetCurrentModelId".to_string(),
				Args,
			)
			.await
		},

		"$handleInlineCompletionSetProviderOption" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),
				"$handleInlineCompletionSetProviderOption".to_string(),
				Args,
			)
			.await
		},

		_ => {
			dev_log!(
				"language",
				"warn: [Resolve] unknown lifecycle notification '{}'",
				Method
			);

			return;
		},
	} {
		dev_log!(
			"language",
			"warn: [Resolve] lifecycle notification '{}' failed: {}",
			Method,
			Error
		);
	}
}

/// Every lifecycle notification wire accepted by `Fn`, in the same order as
/// the direct `SendNotification` arms. Used by the best-effort branch to
/// reject unknown methods exactly like the direct match; the direct arms stay
/// literal for the static reverse audit.
#[cfg(any(
	all(feature = "ReactorProviders", feature = "ReactorBestEffort"),
	test
))]
const LIFECYCLE_WIRES:&[&str] = &[
	"$releaseCompletionItems",
	"$releaseCodeActions",
	"$releaseInlayHints",
	"$releaseDocumentLinks",
	"$releaseWorkspaceSymbols",
	"$releasePasteEdits",
	"$releaseDocumentOnDropEdits",
	"$releaseCodeLenses",
	"$releaseHover",
	"$releaseSignatureHelp",
	"$releaseDocumentSemanticTokens",
	"$releaseCallHierarchy",
	"$releaseTypeHierarchy",
	"$handleInlineCompletionDidShow",
	"$handleInlineCompletionPartialAccept",
	"$handleInlineCompletionEndOfLifetime",
	"$handleInlineCompletionRejection",
	"$freeInlineCompletionsList",
	"$handleInlineCompletionSetCurrentModelId",
	"$handleInlineCompletionSetProviderOption",
];

/// The literal wire for a known lifecycle method, or `None` for an unknown
/// method (which the caller logs and drops, never submits).
#[cfg(any(
	all(feature = "ReactorProviders", feature = "ReactorBestEffort"),
	test
))]
fn Lifecycle_Wire(Method:&str) -> Option<&'static str> {
	LIFECYCLE_WIRES.iter().copied().find(|Wire| *Wire == Method)
}

#[cfg(test)]
mod Test {
	use super::{LIFECYCLE_WIRES, Lifecycle_Wire};

	/// The best-effort lookup accepts exactly the closed set of bare manifest
	/// notification wires and rejects unknown methods instead of submitting
	/// them.
	#[test]
	fn lifecycle_wire_lookup_is_closed_and_bare() {
		assert_eq!(LIFECYCLE_WIRES.len(), 20);

		for Wire in LIFECYCLE_WIRES {
			assert!(Wire.starts_with('$'), "{Wire} must stay a bare wire");

			assert_eq!(
				Wire.matches('$').count(),
				1,
				"{Wire} must not carry a protocol prefix"
			);

			assert_eq!(Lifecycle_Wire(Wire), Some(*Wire));
		}

		assert_eq!(Lifecycle_Wire("$notALifecycleNotification"), None);

		assert_eq!(
			Lifecycle_Wire("ExtHostLanguageFeatures$releaseHover"),
			None
		);
	}
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};
use serde_json::{Value, json};
use url::Url;

use crate::{Environment::LanguageFeatureProvider::Lifecycle, dev_log};
use super::{CocoonSideCar, Fn};
