//! Generic-request window/dialog handlers for `process_mountain_request`.
//! Handles `UserInterface.ShowOpenDialog`, `UserInterface.ShowSaveDialog`,
//! `UserInterface.ShowInputBox`, `showInformation`, `showWarning`, `showError`,
//! `showTextDocument`, `openDocument`, `createWebviewPanel`, `setWebviewHtml`,
//! `createStatusBarItem`, `setStatusBarText`, `saveAll`, `applyEdit`,
//! `openExternal`.
use CommonLibrary::UserInterface::{Provider, Provider::Trait as _};
use serde_json::{Value, json};
use tauri::Emitter;
use tonic::Response;
use ::Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
use super::FileSystem::{ErrResponse, OkResponse};

pub async fn HandleShowOpenDialog(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	use CommonLibrary::UserInterface::DTO::OpenDialog;

	let Title = Params
		.get(0)
		.and_then(|V| V.get("title"))
		.and_then(|T| T.as_str())
		.map(|S| S.to_string());

	let Options = OpenDialog::Struct {
		Base:CommonLibrary::UserInterface::DTO::Dialog::Struct {
			Title,
			..Default::default()
		},
		..OpenDialog::Struct::default()
	};

	match Environment.ShowOpenDialog(Some(Options)).await {
		Ok(Some(Paths)) => {
			let Uris:Vec<String> = Paths
				.iter()
				.map(|P| format!("file://{}", P.display()))
				.collect();

			OkResponse(RequestID, &json!(Uris))
		},

		Ok(None) => {
			OkResponse(RequestID, &json!(serde_json::Value::Array(vec![])))
		},

		Err(Error) => ErrResponse(RequestID, -32000, Error.to_string()),
	}
}

pub async fn HandleShowSaveDialog(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	use CommonLibrary::UserInterface::DTO::SaveDialog;

	let Title = Params
		.get(0)
		.and_then(|V| V.get("title"))
		.and_then(|T| T.as_str())
		.map(|S| S.to_string());

	let Options = SaveDialog::Struct {
		Base:CommonLibrary::UserInterface::DTO::Dialog::Struct {
			Title,
			..Default::default()
		},
		..SaveDialog::Struct::default()
	};

	match Environment.ShowSaveDialog(Some(Options)).await {
		Ok(Some(Path)) => {
			OkResponse(RequestID, &json!(format!("file://{}", Path.display())))
		},

		Ok(None) => OkResponse(RequestID, &Value::Null),

		Err(Error) => ErrResponse(RequestID, -32000, Error.to_string()),
	}
}

pub async fn HandleShowInputBox(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	use CommonLibrary::UserInterface::DTO::InputBox;

	let ResolvedOptions = Params.get(0);

	let Options = InputBox::Struct {
		Prompt:ResolvedOptions
			.and_then(|V| V.get("prompt"))
			.and_then(|P| P.as_str())
			.map(|S| S.to_string()),

		PlaceHolder:ResolvedOptions
			.and_then(|V| V.get("placeHolder"))
			.and_then(|P| P.as_str())
			.map(|S| S.to_string()),

		IsPassword:Some(
			ResolvedOptions
				.and_then(|V| V.get("password"))
				.and_then(|B| B.as_bool())
				.unwrap_or(false),
		),

		Value:ResolvedOptions
			.and_then(|V| V.get("value"))
			.and_then(|V| V.as_str())
			.map(|S| S.to_string()),

		Title:None,

		IgnoreFocusOut:None,
	};

	match Environment.ShowInputBox(Some(Options)).await {
		Ok(Some(Text)) => OkResponse(RequestID, &json!(Text)),

		Ok(None) => OkResponse(RequestID, &Value::Null),

		Err(Error) => ErrResponse(RequestID, -32000, Error.to_string()),
	}
}

pub async fn HandleShowMessage(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,

	Severity:CommonLibrary::UserInterface::DTO::Severity,
) -> Response<GenericResponse> {
	let Message = Params
		.get("message")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let Items:Option<Value> = Params
		.get("items")
		.cloned()
		.filter(|V| V.is_array() && !V.as_array().unwrap().is_empty());

	match Environment.ShowMessage(Severity, Message, Items).await {
		Ok(Some(Selected)) => {
			OkResponse(RequestID, &json!({ "selectedItem": Selected }))
		},

		Ok(None) => OkResponse(RequestID, &Value::Null),

		Err(Error) => ErrResponse(RequestID, -32000, Error.to_string()),
	}
}

pub fn HandleShowTextDocument(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let URI = Params
		.get("uri")
		.and_then(|V| V.get("value").or(Some(V)))
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let ViewColumn =
		Params.get("viewColumn").and_then(|V| V.as_i64()).map(|N| N + 2);

	let PreserveFocus =
		Params.get("preserveFocus").and_then(|V| V.as_bool()).unwrap_or(false);

	let _ = Environment.ApplicationHandle.emit(
		"sky://editor/openDocument",

		json!({ "uri": URI, "viewColumn": ViewColumn, "preserveFocus": PreserveFocus }),
	);

	OkResponse(RequestID, &json!({ "success": true }))
}

pub fn HandleOpenDocument(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let URI = Params
		.get("uri")
		.and_then(|V| V.get("value").or(Some(V)))
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let ViewColumn = Params.get("viewColumn").and_then(|V| V.as_i64());

	let _ = Environment.ApplicationHandle.emit(
		"sky://editor/openDocument",
		json!({ "uri": URI, "viewColumn": ViewColumn }),
	);

	OkResponse(RequestID, &json!({ "success": true }))
}

pub fn HandleSaveAll(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let IncludeUntitled = Params
		.get("includeUntitled")
		.and_then(|V| V.as_bool())
		.unwrap_or(false);

	let _ = Environment.ApplicationHandle.emit(
		"sky://editor/saveAll",
		json!({ "includeUntitled": IncludeUntitled }),
	);

	OkResponse(RequestID, &json!({ "success": true }))
}

pub fn HandleApplyEdit(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let URI = Params
		.get("uri")
		.and_then(|V| V.get("value").or(Some(V)))
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let Edits = Params.get("edits").cloned().unwrap_or(json!([]));

	let _ = Environment
		.ApplicationHandle
		.emit("sky://editor/applyEdits", json!({ "uri": URI, "edits": Edits }));

	OkResponse(RequestID, &json!({ "success": true }))
}

pub fn HandleOpenExternal(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let Url = Params
		.as_str()
		.or_else(|| Params.get("url").and_then(|V| V.as_str()))
		.unwrap_or("")
		.to_string();

	let _ = Environment
		.ApplicationHandle
		.emit("sky://native/openExternal", json!({ "url": Url }));

	OkResponse(RequestID, &json!({ "success": true }))
}

pub fn HandleCreateStatusBarItem(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let ID =
		Params.get("id").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let Text =
		Params.get("text").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let Tooltip = Params
		.get("tooltip")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let _ = Environment.ApplicationHandle.emit(
		"sky://statusbar/set-entry",
		json!({ "id": ID, "text": Text, "tooltip": Tooltip }),
	);

	OkResponse(RequestID, &json!({ "itemId": ID }))
}

pub fn HandleSetStatusBarText(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let ItemID =
		Params.get("itemId").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let Text =
		Params.get("text").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let _ = Environment
		.ApplicationHandle
		.emit("sky://statusbar/update", json!({ "id": ItemID, "text": Text }));

	OkResponse(RequestID, &json!({ "success": true }))
}

pub fn HandleCreateWebviewPanel(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let ViewType = Params
		.get("viewType")
		.and_then(|V| V.as_str())
		.unwrap_or("")
		.to_string();

	let Title =
		Params.get("title").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let Handle = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|D| D.as_millis() as u64)
		.unwrap_or(0);

	let _ = Environment.ApplicationHandle.emit(
		"sky://webview/create",

		json!({
			"handle": Handle,
			"viewType": ViewType,
			"title": Title,
			"viewColumn": Params.get("viewColumn"),
			"preserveFocus": Params.get("preserveFocus").and_then(|V| V.as_bool()).unwrap_or(false),
		}),
	);

	OkResponse(RequestID, &json!({ "handle": Handle }))
}

pub fn HandleSetWebviewHTML(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let Handle = Params.get("handle").and_then(|V| V.as_u64()).unwrap_or(0);

	let HTMLString =
		Params.get("html").and_then(|V| V.as_str()).unwrap_or("").to_string();

	let _ = Environment.ApplicationHandle.emit(
		"sky://webview/set-html",
		json!({ "handle": Handle, "html": HTMLString }),
	);

	OkResponse(RequestID, &json!({ "success": true }))
}
