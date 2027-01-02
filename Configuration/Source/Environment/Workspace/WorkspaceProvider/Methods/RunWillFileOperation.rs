//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Methods::RunWillFileOperation: runs the `workspace.onWill*Files` participants for one real file operation through Cocoon's `$onWillRunFileOperation` request

impl MountainEnvironment {
	/// Runs the `workspace.onWill*Files` participants for one real file
	/// operation through Cocoon's `$onWillRunFileOperation` request, applies
	/// the returned text edits, and returns the participant extension names.
	///
	/// The timeout comes from `files.participants.timeout` (default 5 s) and
	/// the request gets an extra transport grace. Never fails the operation: a
	/// missing extension host, a transport error or a malformed reply is
	/// logged and returns an empty participant list.
	pub(crate) async fn RunWillFileOperation(
		&self,

		Operation: u32,

		Files: Vec<Value>,
	) -> Vec<String> {
		if !Vine::Client::Connection::IsClientConnected::Fn(
			crate::Relay::Target::Const,
		) {
			return Vec::new();
		}

		let Timeout = match self
			.GetConfigurationValue(
				Some("files.participants.timeout".to_string()),
				Overrides::DTOOverrides::default(),
			)
			.await
		{
			Ok(Value::Number(Number)) => {
				Number
					.as_u64()
					.filter(|Milliseconds| *Milliseconds > 0)
					.unwrap_or(DefaultWillFileOperationTimeoutMilliseconds)
			},

			_ => DefaultWillFileOperationTimeoutMilliseconds,
		};

		let Reply = match Vine::Client::Dispatch::SendRequest::Fn(
			&crate::Relay::Target::Const.to_string(),
			"$onWillRunFileOperation".to_string(),
			json!({
				"files": Files,
				"operation": Operation,
				"timeout": Timeout,
			}),
			Timeout.saturating_add(WillFileOperationTransportGraceMilliseconds),
		)
		.await
		{
			Ok(Reply) => Reply,

			Err(Error) => {
				dev_log!(
					"workspaces",
					"warn: [WorkspaceProvider] $onWillRunFileOperation failed \
					 for operation {}: {}",
					Operation,
					Error
				);

				return Vec::new();
			},
		};

		let Participants: Vec<String> = Reply
			.get("extensionNames")
			.and_then(Value::as_array)
			.map(|Names| {
				Names
					.iter()
					.filter_map(Value::as_str)
					.map(str::to_string)
					.collect()
			})
			.unwrap_or_default();

		if !Participants.is_empty() {
			dev_log!(
				"workspaces",
				"[WorkspaceProvider] file operation {} participants: {}",
				Operation,
				Participants.join(", ")
			);
		}

		if let Some(Edit) = WillWorkspaceEditOf(&Reply) {
			if !Edit.Edits.is_empty() {
				match self.ApplyWorkSpaceEdit(Edit).await {
					Ok(true) => {},

					Ok(false) => {
						dev_log!(
							"workspaces",
							"warn: [WorkspaceProvider] participant edit for \
							 operation {} was only partially applied",
							Operation
						);
					},

					Err(Error) => {
						dev_log!(
							"workspaces",
							"warn: [WorkspaceProvider] participant edit for \
							 operation {} failed: {}",
							Operation,
							Error
						);
					},
				}
			}
		}

		Participants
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

use super::super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use super::super::super::Operations::DefaultWillFileOperationTimeoutMilliseconds::Const as DefaultWillFileOperationTimeoutMilliseconds;

use super::super::super::Operations::WillFileOperationTransportGraceMilliseconds::Const as WillFileOperationTransportGraceMilliseconds;

use super::super::super::Operations::WillWorkspaceEditOf::Fn as WillWorkspaceEditOf;
