//! # LibraryMountain::Environment::DocumentProvider::Metadata: document metadata updates
//!
//! ## Contract
//!
//! - `SetDocumentReadonly(<Environment>, <URI>, <IsReadonly>) ->
//!   Result<bool, Error_Common::Enum>`: updates `IsReadonly` on the open
//!   document at `URI` and sends `$acceptReadonlyStateChanged(uri, isReadonly)`
//!   when the flag changed; returns whether it changed.
//! - `SetDocumentEncoding(<Environment>, <URI>, <Encoding>) ->
//!   Result<bool, Error_Common::Enum>`: updates `Encoding` on the open
//!   document and sends `$acceptEncodingChanged(uri, encoding)` when the
//!   encoding changed; returns whether it changed.
//! - `RevertDocument(<Environment>, <URI>) -> Result<bool,
//!   Error_Common::Enum>`: reloads a `file://` document from disk, replaces
//!   its lines and EOL, increments `Version`/`VersionIdentifier`, clears
//!   `IsDirty`, sends a full-content `$acceptModelChanged` and
//!   `$acceptDirtyStateChanged(uri, false)` when the document was dirty, and
//!   returns `true`.
//! - Refuses an unknown URI, an empty encoding, a non-file revert target and
//!   disk read failures with `Error_Common::Enum` (mechanism: `Result` and
//!   `let Some(...) else`).
//!
//! ## Limits
//!
//! - Readonly, encoding and revert are exposed through the Wind model channel
//!   (`model:setReadonly`, `model:setEncoding`, `model:revert`) and the
//!   provider-level methods; there is no command-palette command for them.
//! - Revert decodes disk bytes as UTF-8 only; non-UTF-8 content is refused.

use Common::Error::Common as Error_Common;
use url::Url;

use crate::{
	ApplicationState::Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL,
	dev_log,
};

/// Updates the read-only flag of an open document and notifies Cocoon.
///
/// # Errors
///
/// Returns `InvalidArgument` when the document at `URI` is not open.
pub(crate) async fn SetDocumentReadonly(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,

	is_readonly:bool,
) -> Result<bool, Error_Common::Enum> {
	let mut Outcome = None;

	Environment.ApplicationState.Feature.Documents.OpenDocuments.update(
		uri.as_str(),
		|_, Document| {
			let Changed = Document.IsReadonly != is_readonly;

			Document.IsReadonly = is_readonly;

			Outcome = Some(Changed);
		},
	);

	let Some(Changed) = Outcome else {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"URI".into(),

			Reason:format!("Document '{}' is not open", uri),
		});
	};

	if Changed {
		super::Notifications::NotifyReadonlyStateChanged(
			Environment,
			uri,
			is_readonly,
		)
		.await;
	}

	Ok(Changed)
}

/// Updates the encoding of an open document and notifies Cocoon.
///
/// # Errors
///
/// Returns `InvalidArgument` when the document at `URI` is not open or
/// `Encoding` is empty.
pub(crate) async fn SetDocumentEncoding(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,

	encoding:&str,
) -> Result<bool, Error_Common::Enum> {
	if encoding.trim().is_empty() {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Encoding".into(),

			Reason:"Document encoding cannot be empty".into(),
		});
	}

	let mut Outcome = None;

	Environment.ApplicationState.Feature.Documents.OpenDocuments.update(
		uri.as_str(),
		|_, Document| {
			let Changed = Document.Encoding != encoding;

			Document.Encoding = encoding.to_string();

			Outcome = Some(Changed);
		},
	);

	let Some(Changed) = Outcome else {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"URI".into(),

			Reason:format!("Document '{}' is not open", uri),
		});
	};

	if Changed {
		super::Notifications::NotifyEncodingChanged(Environment, uri, encoding)
			.await;
	}

	Ok(Changed)
}

/// Reloads an open `file://` document from disk, clears its dirty flag and
/// notifies Cocoon of the replaced content and dirty state.
///
/// # Errors
///
/// Returns `InvalidArgument` for a non-file URI, an unknown document or a URI
/// that cannot be converted to a path, and `FileSystemIO` when the file
/// cannot be read or is not valid UTF-8.
pub(crate) async fn RevertDocument(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,
) -> Result<bool, Error_Common::Enum> {
	dev_log!("model", "[DocumentProvider] Reverting document: {}", uri);

	if uri.scheme() != "file" {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"URI".into(),

			Reason:format!("Cannot revert non-file URI '{}'", uri),
		});
	}

	if !Environment
		.ApplicationState
		.Feature
		.Documents
		.Contains(uri.as_str())
	{
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"URI".into(),

			Reason:format!("Document '{}' is not open", uri),
		});
	}

	let Path = uri.to_file_path().map_err(|_| {
		Error_Common::Enum::InvalidArgument {
			ArgumentName:"URI".into(),

			Reason:format!("Cannot convert file URI '{}' to a path", uri),
		}
	})?;

	let Content = tokio::fs::read_to_string(&Path).await.map_err(|Error| {
		Error_Common::Enum::FileSystemIO {
			Description:Error.to_string(),

			Path:Path.clone(),
		}
	})?;

	let (Lines, EOL) = AnalyzeTextLinesAndEOL(&Content);

	let mut Outcome = None;

	let mut WasDirty = false;

	Environment.ApplicationState.Feature.Documents.OpenDocuments.update(
		uri.as_str(),
		|_, Document| {
			Document.Lines = Lines.clone();

			Document.EOL = EOL.clone();

			Document.Version += 1;

			Document.VersionIdentifier += 1;

			WasDirty = Document.IsDirty;

			Document.IsDirty = false;

			Outcome = Some((Document.Version, Document.GetText()));
		},
	);

	let Some((Version, Text)) = Outcome else {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"URI".into(),

			Reason:format!("Document '{}' is not open", uri),
		});
	};

	super::Notifications::NotifyModelContentReplaced(
		Environment, uri, Version, &Text, false,
	)
	.await;

	if WasDirty {
		super::Notifications::NotifyDirtyStateChanged(Environment, uri, false)
			.await;
	}

	Ok(true)
}
