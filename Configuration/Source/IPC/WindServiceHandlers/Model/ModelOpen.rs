//! # Mountain::IPC::WindServiceHandlers::Model::ModelOpen
//!
//! ## What this is
//!
//! Wire method `model:open`: reads the file from disk, derives the language id
//! from the extension, increments or starts the version, registers a
//! `DocumentStateDTO` in `OpenDocuments`, sets the active document URI and
//! notifies Cocoon `window.didChangeActiveTextEditor`; returns
//! `{uri, content, version, languageId}`.
//!
//! ## What it refuses
//!
//! - Missing URI: `"model:open requires uri"`; read failures: `"model:open read
//!   failed for …"`; invalid URIs are not registered but still return content.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	ApplicationState::DTO::DocumentStateDTO::DocumentStateDTO,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let URI = M!(
		Arguments
			|> First
			|> Texted
			|> Require("model:open requires uri")
	)?
	.to_owned();

	let FilePath = match URI.strip_prefix("file://") {
		Some(stripped) => stripped.to_owned(),

		None => URI.clone(),
	};

	let Content =
		tokio::fs::read_to_string(&FilePath).await.map_err(|Error| {
			format!("model:open read failed for {}: {}", FilePath, Error)
		})?;

	let LanguageID = M!(
		std::path::Path::new(&FilePath)
			|> Extension
			|> Map(|Ext| {
				Connective::Lookup! {
					Match: Ext,
					Rows: {
						"rs" => "rust",
						"ts" | "tsx" => "typescript",
						"js" | "jsx" | "mjs" | "cjs" => "javascript",
						"json" | "jsonc" => "json",
						"toml" => "toml",
						"yaml" | "yml" => "yaml",
						"md" => "markdown",
						"html" | "htm" => "html",
						"css" | "scss" | "less" => "css",
						"sh" | "bash" | "zsh" => "shellscript",
						"py" => "python",
						"go" => "go",
						"c" | "h" => "c",
						"cpp" | "cc" | "cxx" | "hpp" => "cpp",
					},
					Fallback: "plaintext",
				}
			})
			|> Or("plaintext")
	)
	.to_owned();

	let Version = RunTime
		.Environment
		.ApplicationState
		.Feature
		.Documents
		.Get(&URI)
		.map(|D| D.Version + 1)
		.unwrap_or(1);

	match url::Url::parse(&URI) {
		Ok(ParsedURI) => {
			let Lines:Vec<String> =
				Content.lines().map(|L| L.to_owned()).collect();

			let Eol =
				if Content.contains("\r\n") { "\r\n" } else { "\n" }.to_owned();

			let Document = DocumentStateDTO {
				URI:ParsedURI,

				LanguageIdentifier:LanguageID.clone(),

				Version,

				Lines,

				EOL:Eol,

				IsDirty:false,

				Encoding:"utf-8".to_owned(),

				VersionIdentifier:Version,
			};

			RunTime
				.Environment
				.ApplicationState
				.Feature
				.Documents
				.AddOrUpdate(URI.clone(), Document);
		},

		Err(_) => {},
	}

	// Track the active document so `nativeHost:getWindows` and the Cocoon
	// `vscode.window.activeTextEditor` shim stay in sync.
	RunTime
		.Environment
		.ApplicationState
		.Workspace
		.SetActiveDocumentURI(Some(URI.clone()));

	// Fire-and-forget: notify Cocoon so its `window.activeTextEditor` shim
	// updates. The notification is cheap (~gRPC framing + 1 JSON field); if
	// Cocoon isn't connected yet the `SendNotification` error is swallowed.
	let NotifyURI = URI.clone();

	let NotifyLang = LanguageID.clone();

	let NotifyVer = Version;

	tokio::spawn(async move {
		let _ = crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),

			"window.didChangeActiveTextEditor".to_string(),

			serde_json::json!({ "uri": NotifyURI, "languageId": NotifyLang, "version": NotifyVer }),
		)
		.await;
	});

	Ok(json!({
		"uri": URI,
		"content": Content,
		"version": Version,
		"languageId": LanguageID,
	}))
}
