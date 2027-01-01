//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Document::ProvideDocumentOnDropEdits: provides document drop edits
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Position>, <DataTransfer>) ->
//!   Result<Option<Value>, Error_Common::Enum>`: finds the matching
//!   `DocumentDropEdit` provider and invokes the exact
//!   `ExtHostLanguageFeaturesShape` method `$provideDocumentOnDropEdits`
//!   through `Forward::Request_Method_With_Handle` with `[handle, requestId,
//!   tagged URI, position, dataTransfer]`. `requestId` is minted by
//!   `FeatureMethods::NextRequestIdentifier` so the extHost can echo it in
//!   `$resolveDocumentOnDropFileData`.
//! - `MUST` record each edit's `_cacheId[0]` in the resolve lifecycle and
//!   annotate each edit with `_providerHandle` so `$resolveDropEdit`/
//!   `$releaseDocumentOnDropEdits` can be routed by provider handle (mechanism:
//!   `Resolve::RecordAndAnnotate`).
//! - `MUST` record the data-transfer `fileData` bytes under the minted request
//!   id before forwarding and release them when the forward settles or is
//!   dropped so `$resolveDocumentOnDropFileData` answers with the real bytes
//!   while the extension's provider runs (mechanism:
//!   `DataTransfer::Record`/`Hold`).
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the data transfer or the drop-edit reply; the sidecar
//!   JSON value is returned as-is.
//! - Does not distinguish an absent provider from a `null` reply.
//! - File data is only available when the renderer embedded it in
//!   `fileData.data`; an item without bytes fails the resolver explicitly.

/// Provides document drop edits for the given position and data transfer
/// through the matching `DocumentDropEdit` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::DTOPosition,

	data_transfer_dto:Value,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	let RequestIdentifier =
		super::super::super::super::NextRequestIdentifier::Fn();

	crate::Environment::LanguageFeatureProvider::DataTransfer::Data::Record::Fn(
		RequestIdentifier,

		&data_transfer_dto,
	);

	let _Transfer =
		crate::Environment::LanguageFeatureProvider::DataTransfer::Guard::Hold::Fn(
			RequestIdentifier,
		);

	let (Handle, Response) =
		super::super::super::super::Forward::Request_Method_With_Handle::Fn(
			Environment,

			ProviderType::DTOProviderType::DocumentDropEdit,

			&document_uri,

			"$provideDocumentOnDropEdits",

			vec![
				json!(RequestIdentifier),

				json!({ "external": document_uri.to_string(), "$mid": 1 }),

				super::super::super::super::Wire::Position::Fn(&position_dto),

				data_transfer_dto,
			],
		)
		.await?;

	Ok(Response.map(|Reply| {
		super::super::super::super::Resolve::RecordAndAnnotate::Fn(
			ProviderType::DTOProviderType::DocumentDropEdit,

			Handle,

			Reply,
		)
	}))
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};

use serde_json::{Value, json};

use url::Url;
