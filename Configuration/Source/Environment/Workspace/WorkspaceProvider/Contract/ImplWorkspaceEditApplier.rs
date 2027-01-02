//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Contract::ImplWorkspaceEditApplier: applies a workspace edit

#[async_trait]
impl Workspace::EditApplier::WorkspaceEditApplier for MountainEnvironment {
	/// Applies a workspace edit. Two-tier behaviour:
	///
	///   1. Emit `sky://editor/applyEdits` per URI so the workbench's
	///      `BulkEditService` applies edits to documents currently open in the
	///      editor (the canonical path - keeps undo / dirty state intact).
	///   2. For URIs that aren't currently tracked by the document mirror, fall
	///      through to a direct on-disk apply: read the file, sort edits by
	///      descending offset, splice each edit's `newText` into place, write
	///      atomically. Lets refactoring extensions touch files the user hasn't
	///      opened.
	///
	/// Each `TextEdit` is a JSON shape matching VS Code's
	/// `TextEditDTO`: `{ range: { start: {line, character}, end:
	/// {line, character} }, newText: string }`. Line/character are
	/// zero-based.
	///
	/// # Errors
	///
	/// Currently never returns `Err`; per-URI disk failures are reported
	/// through `Ok(false)`.
	async fn ApplyWorkSpaceEdit(
		&self,

		Edit: RuntimeDTO,
	) -> Result<bool, Error_Common::ErrorCommon> {
		dev_log!(
			"workspaces",
			"[WorkSpaceEditApplier] Applying workspace edit"
		);

		let Struct { Edits } = Edit;

		let DocumentMirror = &self.ApplicationState.Feature.Documents;

		let mut AnyFailure = false;

		for (DocumentURIValue, TextEdits) in Edits {
			let URIString = M!(DocumentURIValue
				|> Str
				|> Map(String::from)
				|> Or_Else(|| M!(DocumentURIValue
					|> Key("value")
					|> Texted
					|> Map(String::from)))
				|> Default);

			if URIString.is_empty() {
				dev_log!(
					"workspaces",
					"warn: [WorkSpaceEditApplier] empty URI in edit; skipping"
				);

				continue;
			}

			// Tier 1: workbench-open document → emit Sky event.
			let _ = crate::IPC::SkyEmit::LogSkyEmit(
				&self.ApplicationHandle,
				"sky://editor/applyEdits",
				serde_json::json!({
					"edits": TextEdits,
					"uri": URIString,
				}),
			);

			// Runtime effect ledger: one WorkspaceEdit effect per URI the
			// applier dispatches, correlated by that URI. The renderer's
			// EditApplied record and this WorkspaceEdit record are distinct
			// kinds, so the dual-tier apply is not counted as one kind twice.
			Common::Effect::Ledger::Record(
				Common::Effect::Ledger::Kind::WorkspaceEdit,
				&URIString,
				&URIString,
			);

			// Tier 2: if the document mirror doesn't know this URI,
			// also splice the edits to disk so refactors that touch
			// closed files actually mutate them. The renderer's
			// edit-apply path is a no-op on URIs it doesn't host -
			// the dual emit is safe (event lands in renderer for the
			// same-document case; on-disk writes happen for closed
			// files only).

			if !DocumentMirror.Get(&URIString).is_some() {
				match ApplyEditsToDisk(&URIString, &TextEdits).await {
					Err(Error) => {
						AnyFailure = true;

						dev_log!(
							"workspaces",
							"warn: [WorkSpaceEditApplier] on-disk apply \
							 failed for {}: {}",
							URIString,
							Error
						);
					},

					Ok(_) => {},
				}
			}
		}

		use tauri::Emitter;

		Ok(!AnyFailure)
	}
}

use std::{path::PathBuf, sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	}, time::{Duration, Instant}};


use Common::{
	Configuration::{DTO::Overrides, Provider::ConfigurationProvider as _},
	DTO::RuntimeDTO,
	Error::Common as Error_Common,
	LanguageFeature::{DTO::ProviderType, Registry::ContractRegistryTrait as _},
	Storage::Provider::StorageProviderTrait as _,
	Workspace,
	Workspace::{EditApplier::WorkspaceEditApplier as _, Provider::WorkspaceProviderTrait as _},
};

use async_trait::async_trait;

use globset::GlobBuilder;

use ignore::WalkBuilder;

use serde_json::{Value, json};

use tokio::sync::Notify;

use url::Url;

use super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use super::super::Operations::ApplyEditsToDisk::Fn as ApplyEditsToDisk;
