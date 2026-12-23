//! # LibraryMountain::Environment::LanguageFeatureProvider::FeatureMethods::Resolve: two-phase resolve/release and inline-completion lifecycle dispatch
//!
//! ## Contract
//!
//! - `RecordAndAnnotate(<ProviderKind>, <Handle>, <Reply>) -> Value`: records
//!   the extHost cache id of a provide reply in
//!   `LanguageFeatureProvider::Lifecycle` (`ItemProvided`) and annotates the
//!   reply with `_providerHandle` so Sky can echo the handle on a later
//!   resolve/release call. Object replies get the field at the top level and on
//!   each element of their `items`/`completions`/`actions`/`hints`/`links`/
//!   `symbols`/`lenses`/`edits` arrays; array replies (paste/drop edits) get
//!   the field on each element.
//! - `Annotate(<Handle>, <Reply>) -> Value`: the same annotation without
//!   recording a session, used for resolved replies.
//! - `CompletionItemsRaw(<Environment>, <DocumentURI>, <Position>, <Context>,
//!   <Token>) -> Result<Option<Value>, Error_Common::Enum>`: forwards the raw
//!   `$provideCompletionItems` call with the same `[tagged URI, one-based
//!   position, context, token]` arguments as `ProviderLookup::ProvideRawValue`
//!   and returns the reply recorded/annotated as above.
//! - `Fn(<Environment>, <ProviderKind>, <Method>, <Handle>, <IdArgs>) ->
//!   Result<Option<Value>, Error_Common::Enum>`: validates that `<Handle>` is a
//!   registered provider of `<ProviderKind>`, moves the session `ItemProvided
//!   -> ResolveRequested`, forwards `[handle, IdArgs...]` to the exact extHost
//!   resolve method through `InvokeProviderMethod::Fn`, marks the session
//!   `Resolved` and returns the reply (`None` for `null`). An unknown handle or
//!   kind mismatch logs a warning and returns `Ok(None)`.
//! - `Release(<Environment>, <ProviderKind>, <Method>, <Handle>, <Id>) ->
//!   Value`: validates the registration, moves the session to `Released`, and
//!   sends `[handle, id]` to `$release*` on the `cocoon-main` sidecar as a
//!   notification. It always answers `Value::Null`; delivery errors are logged.
//! - `InlineLifecycle(<Method>, <Arguments>) -> Value`: sends
//!   `$handleInlineCompletion*` / `$freeInlineCompletionsList` to `cocoon-main`
//!   as a notification after validating the inline list for `(handle, pid)`;
//!   `$freeInlineCompletionsList` releases the list. It always answers
//!   `Value::Null`; delivery errors are logged.
//! - `MUST NOT` invent a resolve method name: the caller supplies the exact
//!   extHost method (`$resolveCompletionItem`, `$resolveCodeAction`,
//!   `$resolveInlayHint`, `$resolveDocumentLink`, `$resolveWorkspaceSymbol`,
//!   `$resolvePasteEdit`, `$resolveDropEdit`, `$resolveCodeLens`).
//! - `Fn` and `Release` reconcile the lifecycle against the live
//!   `LanguageProviders` map before validating the handle, so a provider
//!   registered/unregistered through an RPC boundary that bypasses
//!   `Registration::RegisterProvider` cannot leave stale sessions, provider
//!   entries or inline-completion lists behind.
//!
//! ## Limits
//!
//! - Does not validate the resolve reply beyond the null check; the sidecar
//!   JSON value is returned as-is (annotated with `_providerHandle`).
//! - Release and inline-lifecycle notifications are fire-and-forget: a dropped
//!   notification is logged, not retried.
//! - Sessions are tracked only for the provider kinds in `Lifecycle::Kind`;
//!   signature-help releases forward without a recorded session; hierarchy
//!   sessions are recorded from the prepare replies' `_sessionId` (hover has no
//!   renderer dispose hook, so its release route is unused by Sky).

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};
use serde_json::{Value, json};
use url::Url;

use crate::{Environment::LanguageFeatureProvider::Lifecycle, dev_log};

/// The Cocoon sidecar that owns the extension host.
const CocoonSideCar:&str = "cocoon-main";

/// Inserts `_providerHandle` into one object element.
fn AnnotateElement(Element:&mut Value, Handle:u32) {
	if let Some(Object) = Element.as_object_mut() {
		Object.insert("_providerHandle".to_string(), json!(Handle));
	}
}

/// Adds `_providerHandle` to a reply without touching its payload fields.
pub(crate) fn Annotate(Handle:u32, mut Reply:Value) -> Value {
	match &mut Reply {
		Value::Array(Items) => {
			for Item in Items {
				AnnotateElement(Item, Handle);
			}
		},

		Value::Object(Object) => {
			Object.insert("_providerHandle".to_string(), json!(Handle));

			for Key in [
				"items",
				"completions",
				"actions",
				"hints",
				"links",
				"symbols",
				"lenses",
				"edits",
			] {
				if let Some(Value::Array(Items)) = Object.get_mut(Key) {
					for Item in Items {
						AnnotateElement(Item, Handle);
					}
				}
			}
		},

		_ => {},
	}

	Reply
}

/// Records the reply's cache id (`ItemProvided`) and annotates it with the
/// provider handle.
pub(crate) fn RecordAndAnnotate(
	ProviderKind:ProviderType::Enum,

	Handle:Option<u32>,

	Reply:Value,
) -> Value {
	let Some(Handle) = Handle else {
		return Reply;
	};

	if let Some(Kind) = Lifecycle::Kind::FromProvider(ProviderKind) {
		let _ = Lifecycle::RecordItem(Handle, Kind, &Reply);
	}

	Annotate(Handle, Reply)
}

/// Reads the session id from a resolve/release id argument.
fn SessionIdOfArgument(Kind:Lifecycle::Kind, Value:&Value) -> Option<u64> {
	match Kind {
		Lifecycle::Kind::WorkspaceSymbol | Lifecycle::Kind::CodeLens => {
			Value
				.get("cacheId")
				.and_then(Lifecycle::SessionIdOf)
				.or_else(|| Lifecycle::SessionIdOf(Value))
		},

		_ => {
			Lifecycle::SessionIdOf(Value).or_else(|| {
				Value.get("cacheId").and_then(Lifecycle::SessionIdOf)
			})
		},
	}
}

/// Forwards the raw `$provideCompletionItems` call and records the completion
/// session under the provider handle.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn CompletionItemsRaw(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	context_dto:Value,

	token_value:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	let (Handle, Response) = super::Forward::Request_With_Handle(
		Environment,
		ProviderType::Enum::Completion,
		&document_uri,
		vec![
			json!({ "external": document_uri.to_string(), "$mid": 1 }),
			super::Wire::Position(&position_dto),
			context_dto,
			token_value,
		],
	)
	.await?;

	Ok(Response.map(|Reply| {
		RecordAndAnnotate(ProviderType::Enum::Completion, Handle, Reply)
	}))
}

/// Validates the registration and forwards one resolve callback.
///
/// # Errors
///
/// Propagates the sidecar forward failure as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	ProviderKind:ProviderType::Enum,

	Method:&str,

	Handle:u32,

	IdArgs:Vec<Value>,
) -> Result<Option<Value>, Error_Common::Enum> {
	super::super::ProviderLookup::ReconcileLifecycle(Environment);

	let Some(Registration) = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.GetProvider(Handle)
	else {
		dev_log!(
			"language",
			"warn: [Resolve] '{}' requested for unregistered provider handle {}",
			Method,
			Handle
		);

		return Ok(None);
	};

	if Registration.ProviderType != ProviderKind {
		dev_log!(
			"language",
			"warn: [Resolve] '{}' requested with kind {:?} for provider handle {} registered as {:?}",
			Method,
			ProviderKind,
			Handle,
			Registration.ProviderType
		);

		return Ok(None);
	}

	let Kind = Lifecycle::Kind::FromProvider(ProviderKind);

	let SessionId = Kind.and_then(|Kind| {
		IdArgs.first().and_then(|Value_| SessionIdOfArgument(Kind, Value_))
	});

	if let Some(Kind) = Kind {
		Lifecycle::EnsureProvider(Handle, Kind);

		if !Lifecycle::ResolveRequested(Handle, Kind, SessionId) {
			return Ok(None);
		}
	}

	let mut Args = Vec::with_capacity(1 + IdArgs.len());

	Args.push(json!(Handle));

	Args.extend(IdArgs);

	let Response = super::InvokeProviderMethod::Fn(
		Environment,
		&Registration,
		Method,
		Args,
	)
	.await?;

	if let Some(Kind) = Kind {
		Lifecycle::Resolved(Handle, Kind, SessionId);
	}

	Ok(match Response.is_null() {
		true => None,

		false => Some(Annotate(Handle, Response)),
	})
}

/// Validates the registration, releases the session and sends one `$release*`
/// notification to the extension host.
pub(crate) async fn Release(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	ProviderKind:ProviderType::Enum,

	Method:&str,

	Handle:u32,

	Id:Value,
) -> Value {
	super::super::ProviderLookup::ReconcileLifecycle(Environment);

	let Some(Registration) = Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.GetProvider(Handle)
	else {
		dev_log!(
			"language",
			"warn: [Resolve] '{}' requested for unregistered provider handle {}",
			Method,
			Handle
		);

		return Value::Null;
	};

	if Registration.ProviderType != ProviderKind {
		dev_log!(
			"language",
			"warn: [Resolve] '{}' requested with kind {:?} for provider handle {} registered as {:?}",
			Method,
			ProviderKind,
			Handle,
			Registration.ProviderType
		);

		return Value::Null;
	}

	if let Some(Kind) = Lifecycle::Kind::FromProvider(ProviderKind) {
		Lifecycle::EnsureProvider(Handle, Kind);

		let SessionId = SessionIdOfArgument(Kind, &Id);

		Lifecycle::Released(Handle, Kind, SessionId);
	}

	let Args = json!([json!(Handle), Id]);

	SendLifecycleNotification(Method, Args).await;

	Value::Null
}

/// Sends one lifecycle notification with a literal extHost method name so the
/// static reverse audit can map every sender.
async fn SendLifecycleNotification(Method:&str, Args:Value) {
	let Outcome = match Method {
		"$releaseCompletionItems" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$releaseCompletionItems".to_string(),
				Args,
			)
			.await
		},

		"$releaseCodeActions" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$releaseCodeActions".to_string(),
				Args,
			)
			.await
		},

		"$releaseInlayHints" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$releaseInlayHints".to_string(),
				Args,
			)
			.await
		},

		"$releaseDocumentLinks" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$releaseDocumentLinks".to_string(),
				Args,
			)
			.await
		},

		"$releaseWorkspaceSymbols" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$releaseWorkspaceSymbols".to_string(),
				Args,
			)
			.await
		},

		"$releasePasteEdits" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$releasePasteEdits".to_string(),
				Args,
			)
			.await
		},

		"$releaseDocumentOnDropEdits" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$releaseDocumentOnDropEdits".to_string(),
				Args,
			)
			.await
		},

		"$releaseCodeLenses" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$releaseCodeLenses".to_string(),
				Args,
			)
			.await
		},

		"$releaseHover" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$releaseHover".to_string(),
				Args,
			)
			.await
		},

		"$releaseSignatureHelp" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$releaseSignatureHelp".to_string(),
				Args,
			)
			.await
		},

		"$releaseDocumentSemanticTokens" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$releaseDocumentSemanticTokens".to_string(),
				Args,
			)
			.await
		},

		"$releaseCallHierarchy" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$releaseCallHierarchy".to_string(),
				Args,
			)
			.await
		},

		"$releaseTypeHierarchy" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$releaseTypeHierarchy".to_string(),
				Args,
			)
			.await
		},

		"$handleInlineCompletionDidShow" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$handleInlineCompletionDidShow".to_string(),
				Args,
			)
			.await
		},

		"$handleInlineCompletionPartialAccept" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$handleInlineCompletionPartialAccept".to_string(),
				Args,
			)
			.await
		},

		"$handleInlineCompletionEndOfLifetime" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$handleInlineCompletionEndOfLifetime".to_string(),
				Args,
			)
			.await
		},

		"$handleInlineCompletionRejection" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$handleInlineCompletionRejection".to_string(),
				Args,
			)
			.await
		},

		"$freeInlineCompletionsList" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$freeInlineCompletionsList".to_string(),
				Args,
			)
			.await
		},

		"$handleInlineCompletionSetCurrentModelId" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
				"$handleInlineCompletionSetCurrentModelId".to_string(),
				Args,
			)
			.await
		},

		"$handleInlineCompletionSetProviderOption" => {
			crate::Vine::Client::SendNotification::Fn(
				CocoonSideCar.to_string(),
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
	};

	if let Err(Error) = Outcome {
		dev_log!(
			"language",
			"warn: [Resolve] lifecycle notification '{}' failed: {}",
			Method,
			Error
		);
	}
}

/// Sends one inline-completion lifecycle notification to the extension host.
pub(crate) async fn InlineLifecycle(
	Method:&str,

	Arguments:Vec<Value>,
) -> Value {
	let Handle =
		Arguments.first().and_then(Value::as_u64).map(|Value_| Value_ as u32);

	let Pid = Arguments.get(1).and_then(Value::as_u64);

	match (Method, Handle, Pid) {
		("$freeInlineCompletionsList", Some(Handle), Some(Pid)) => {
			Lifecycle::ReleaseInlineList(Handle, Pid);
		},

		(
			"$handleInlineCompletionDidShow"
			| "$handleInlineCompletionPartialAccept"
			| "$handleInlineCompletionEndOfLifetime"
			| "$handleInlineCompletionRejection",
			Some(Handle),
			Some(Pid),
		) => {
			if !Lifecycle::InlineListAlive(Handle, Pid) {
				dev_log!(
					"language",
					"warn: [Resolve] '{}' for unknown inline completion list handle={} pid={}",
					Method,
					Handle,
					Pid
				);
			}
		},

		_ => {},
	}

	SendLifecycleNotification(Method, json!(Arguments)).await;

	Value::Null
}
