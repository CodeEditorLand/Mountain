//! # LibraryMountain::Environment::LanguageFeatureProvider::FeatureMethods::InvokeProvider: provider invocation over reverse-RPC
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <Registration>, <Arguments>) -> Result<Value,
//!   Error_Common::Enum>`: resolves the exact `ExtHostLanguageFeaturesShape`
//!   method from the generated `Provide_Method` table (falling back to
//!   `$provide{ProviderType}` only when the table has no row and the provider
//!   kind has a single vanilla method) and forwards `Arguments` to the
//!   registration's sidecar through `ForwardCancellable`; a non-empty string
//!   at argument index 3 becomes the renderer request id; the task-local
//!   `ForwardRequestIdentifier` bound by the effect layer from the `$provide*`
//!   wire's cancellation token takes precedence.
//! - `MUST` refuse `CallHierarchy`/`TypeHierarchy` with
//!   `Error_Common::Enum::IPCError` when no generated method exists: those
//!   provider kinds have four direction-specific vanilla methods and no
//!   single `$provideCallHierarchy`/`$provideTypeHierarchy` wire name
//!   (mechanism: `ResolveMethod` `match`).
//! - `ForwardCancellable(<SideCarIdentifier>, <Method>, <Arguments>,
//!   <Cancellations>, <RequestIdentifier>) -> Result<Value,
//!   Error_Common::Enum>`: spawns the cancellable send with a 5 s timeout,
//!   registers the cancel sender under the request id when present and removes
//!   it when the forward finishes; dropping the future flips the watch signal
//!   through `CancelOnDrop`.
//! - Refuses a cancelled request, a Vine error and a task join error with
//!   `Error_Common::Enum::IPCError` (mechanism: `match` on the task outcome).
//!
//! ## Limits
//!
//! - Does not validate the reply; the side-car JSON value is returned as-is.
//! - Dropping the future before completion leaves the request-id entry in
//!   `Cancellations`; `CancelOperation` delivery is not guaranteed before the
//!   peer completes.

use std::sync::Arc;

use Common::Error::Common as Error_Common;
use Common::LanguageFeature::DTO::ProviderType;
use serde_json::{Value, json};
use tokio::sync::watch;
use Vine::{Client::SendRequest::Cancellable, Error::VineError};
use bbtree::BBTreeMap;

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::ForwardRequestIdentifier,
	dev_log,
};

/// Per-forward timeout in milliseconds.
const ForwardTimeoutMilliseconds:u64 = 5000;

/// Exact `ExtHostLanguageFeaturesShape` method for each single-method provider
/// kind, mirroring Water's generated `Provide_Methods` table so the fallback
/// stays vanilla even when the generated table is not compiled in.
fn FallbackMethod(ProviderKind:ProviderType::Enum) -> Option<&'static str> {
	Some(match ProviderKind {
		ProviderType::Enum::Completion => "$provideCompletionItems",
		ProviderType::Enum::Hover => "$provideHover",
		ProviderType::Enum::SignatureHelp => "$provideSignatureHelp",
		ProviderType::Enum::Definition => "$provideDefinition",
		ProviderType::Enum::TypeDefinition => "$provideTypeDefinition",
		ProviderType::Enum::Implementation => "$provideImplementation",
		ProviderType::Enum::References => "$provideReferences",
		ProviderType::Enum::DocumentHighlight => "$provideDocumentHighlights",
		ProviderType::Enum::DocumentSymbol => "$provideDocumentSymbols",
		ProviderType::Enum::WorkspaceSymbol => "$provideWorkspaceSymbols",
		ProviderType::Enum::CodeAction => "$provideCodeActions",
		ProviderType::Enum::CodeLens => "$provideCodeLenses",
		ProviderType::Enum::DocumentFormatting => {
			"$provideDocumentFormattingEdits"
		},
		ProviderType::Enum::DocumentRangeFormatting => {
			"$provideDocumentRangeFormattingEdits"
		},
		ProviderType::Enum::OnTypeFormatting => {
			"$provideOnTypeFormattingEdits"
		},
		ProviderType::Enum::Rename => "$provideRenameEdits",
		ProviderType::Enum::DocumentLink => "$provideDocumentLinks",
		ProviderType::Enum::Color => "$provideDocumentColors",
		ProviderType::Enum::FoldingRange => "$provideFoldingRanges",
		ProviderType::Enum::Declaration => "$provideDeclaration",
		ProviderType::Enum::SelectionRange => "$provideSelectionRanges",
		ProviderType::Enum::InlayHint => "$provideInlayHints",
		ProviderType::Enum::SemanticTokens => {
			"$provideDocumentSemanticTokens"
		},
		ProviderType::Enum::DocumentRangeSemanticTokens => {
			"$provideDocumentRangeSemanticTokens"
		},
		ProviderType::Enum::LinkedEditingRange => {
			"$provideLinkedEditingRanges"
		},
		ProviderType::Enum::EvaluatableExpression => {
			"$provideEvaluatableExpression"
		},
		ProviderType::Enum::InlineValues => "$provideInlineValues",
		ProviderType::Enum::DocumentPasteEdit => "$providePasteEdits",
		ProviderType::Enum::DocumentDropEdit => {
			"$provideDocumentOnDropEdits"
		},
		ProviderType::Enum::InlineCompletion => "$provideInlineCompletions",
		ProviderType::Enum::MultiDocumentHighlight => {
			"$provideMultiDocumentHighlights"
		},
		ProviderType::Enum::NewSymbolNames => "$provideNewSymbolNames",
		ProviderType::Enum::StructuralDiff => "$provideStructuralDiff",
		_ => return None,
	})
}

/// Resolves the single vanilla provider method for a registration kind.
///
/// # Errors
///
/// Returns `IPCError` for a hierarchy provider kind that has no single
/// vanilla method; callers must use `Forward::Request_Method` with the exact
/// direction-specific method instead.
fn ResolveMethod(ProviderKind:ProviderType::Enum) -> Result<String, Error_Common::Enum> {
	#[cfg(feature = "Water_Generated")]
	if let Some(Method) = crate::Generated::Provide_Method(ProviderKind) {
		return Ok(Method.to_string());
	}

	if let Some(Method) = FallbackMethod(ProviderKind) {
		return Ok(Method.to_string());
	}

	Err(Error_Common::Enum::IPCError {
		Description:format!(
			"{:?} provider has no single vanilla ExtHostLanguageFeatures \
			 method",
			ProviderKind
		),
	})
}

/// Invokes the registration's provider with its exact protocol method.
///
/// # Errors
///
/// Propagates the `ForwardCancellable` error as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	registration:&ProviderRegistrationDTO,

	arguments:Vec<Value>,
) -> Result<Value, Error_Common::Enum> {
	let rpc_method = ResolveMethod(registration.ProviderType)?;

	// Prefer the cancellation token forwarded from the `$provide*` wire as a
	// task-local, then fall back to the renderer-supplied request id at
	// argument index 3.
	let RequestIdentifier = ForwardRequestIdentifier
		.try_with(|Identifier| Identifier.clone())
		.ok()
		.flatten()
		.or_else(|| {
			arguments
				.get(3)
				.and_then(|v| v.as_str())
				.filter(|s| !s.is_empty())
				.map(String::from)
		});

	ForwardCancellable(
		registration.SideCarIdentifier.clone(),
		rpc_method,
		json!(arguments),
		Environment
			.ApplicationState
			.Feature
			.LanguageProviderCancellations
			.clone(),
		RequestIdentifier,
	)
	.await
}

/// Flips the watch signal on drop unless disarmed, so a dropped forward
/// future still cancels the in-flight side-car request.
struct CancelOnDrop {
	/// Watch sender whose `true` value cancels the forward.
	Sender:watch::Sender<bool>,

	/// Whether drop should send the cancel signal.
	Armed:bool,
}

impl Drop for CancelOnDrop {
	/// Sends the cancel signal when the guard is still armed.
	fn drop(&mut self) {
		if self.Armed {
			let _ = self.Sender.send(true);
		}
	}
}

/// Sends `Method` to `SideCarIdentifier` on a detached task wired to a
/// cancel-on-drop guard; dropping the returned future delivers
/// `CocoonService.CancelOperation` for the allocated wire request id.
///
/// When `RequestIdentifier` is `Some`, the cancel sender is also stored in
/// `Cancellations` so that `language:cancelRequest` can flip it externally
/// before the future is dropped.
///
/// # Errors
///
/// Returns `Error_Common::Enum::IPCError` when the request is cancelled, Vine
/// returns an error or the spawned task cannot be joined.
pub(crate) async fn ForwardCancellable(
	SideCarIdentifier:String,

	Method:String,

	Arguments:Value,

	Cancellations:Arc<BBTreeMap<String, watch::Sender<bool>>>,

	RequestIdentifier:Option<String>,
) -> Result<Value, Error_Common::Enum> {
	let (CancelSender, CancelReceiver) = watch::channel(false);

	// If the renderer provided a request identifier, register the sender
	// so that `language:cancelRequest` can trigger cancellation externally.
	match RequestIdentifier {
		Some(ref ID) => {
			let _ = Cancellations.insert(ID.clone(), CancelSender.clone());
		},

		None => {},
	}

	let MethodForLog = Method.clone();

	let SideCarForLog = SideCarIdentifier.clone();

	let mut Guard = CancelOnDrop { Armed:true, Sender:CancelSender };

	let Outcome = tokio::spawn(async move {
		Cancellable::Fn(
			&SideCarIdentifier,
			Method,
			Arguments,
			ForwardTimeoutMilliseconds,
			CancelReceiver,
		)
		.await
	})
	.await;

	Guard.Armed = false;

	// Remove the cancellation entry now that the forward has finished.
	match RequestIdentifier {
		Some(ref ID) => {
			Cancellations.remove(ID);
		},

		None => {},
	}

	match Outcome {
		Ok(Ok(Response)) => Ok(Response),

		Ok(Err(VineError::RequestCanceled {
			SideCarIdentifier,
			MethodName,
		})) => {
			Err(Error_Common::Enum::IPCError {
				Description:format!(
					"request canceled: {}::{}",
					SideCarIdentifier, MethodName
				),
			})
		},

		Ok(Err(Error)) => {
			Err(Error_Common::Enum::IPCError { Description:Error.to_string() })
		},

		Err(JoinError) => {
			dev_log!(
				"grpc",
				"warn: [InvokeProvider] forward task for '{}::{}' failed to \
				 join: {}",
				SideCarForLog,
				MethodForLog,
				JoinError
			);

			Err(Error_Common::Enum::IPCError {
				Description:format!("forward task join error: {}", JoinError),
			})
		},
	}
}
