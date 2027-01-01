//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Dialog::ShowMessageBox: shows a modal dialog
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Arguments) -> Result<Value, String>`: takes the
//!   options object from `Arguments` (the Wind proxy prepends the window
//!   context, so Electron calls arrive as `[windowId, options]`), reads
//!   `message`, optional `title`, optional `detail`, optional `type` and the
//!   Electron `buttons`/`cancelId`, shows a blocking `tauri_plugin_dialog`
//!   message dialog on a worker thread, and returns `{response: <button
//!   index>}`. `warning`/`warn` -> warning, `error` -> error, else info; a
//!   `detail` is appended to the message body.
//! - A message dialog MUST never render blank: an empty `message` uses the
//!   `detail` when present, otherwise a fallback sentence, and an empty `title`
//!   falls back to the product name.
//! - Up to three Electron buttons are presented with their labels (mnemonic `&`
//!   markers stripped); a single button uses `OkCustom`, two use
//!   `OkCancelCustom`, three use `YesNoCancelCustom`. The returned `response`
//!   is the zero-based button index, or `cancelId` when the dialog is
//!   dismissed, matching Electron's `showMessageBox` contract. Non-string
//!   entries in `buttons` keep their position and receive the default label for
//!   that slot instead of shifting later indices.
//! - Refuses a worker join failure when `Err` carries `"showMessageBox join
//!   error: ..."` (mechanism: `Result` and `match`).
//!
//! ## Limits
//!
//! - A user dismissal answers `cancelId` when supplied, otherwise the last
//!   button index (or `1` for the no-buttons historical shape); only a thread
//!   join failure is an `Err`.
//! - `tauri_plugin_dialog` renders at most three buttons; extra Electron
//!   buttons are ignored.
//! - Checkbox options are not rendered; `checkboxChecked` is not returned.
//! - Electron's `defaultId`, `noLink` and `normalizeAccessKeys` are not
//!   forwarded; the platform default button is used.
//! - With custom button labels the plugin reports a window-close dismissal as
//!   the cancel/last button's label (desktop `rfd` behaviour), so a `cancelId`
//!   that is not the last button cannot be distinguished from clicking that
//!   last button on two/three-button dialogs.
//! - Duplicate button labels cannot be told apart; the first matching index is
//!   returned for a custom label.

/// The product title used when a caller sends no title.
const FALLBACK_TITLE: &str = "FIDDEE";

/// The body used when a caller sends neither a message nor a detail.
const FALLBACK_MESSAGE: &str = "FIDDEE needs your attention.";

/// Shows a modal message dialog and returns its response code.
///
/// # Errors
///
/// Returns `Err` when the dialog worker thread join fails.
pub async fn Fn(
	ApplicationHandle: AppHandle,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	// The Wind IPC proxy (`ProxyChannel.toService`) prepends the window
	// context, so Electron's `nativeHostService.showMessageBox(options)`
	// arrives as `[windowId, options]`. Direct NativeBus calls pass
	// `[options]`. Take the last object argument so both shapes work.
	let Options = OptionsOf(&Arguments);

	let RawMessage = M!(Options |> Key("message") |> Texted |> Or("") |> Genic);

	let RawDetail =
		M!(Options |> Key("detail") |> Texted |> Map(str::to_string));

	let (Message, Detail) = ResolveBody(&RawMessage, RawDetail.as_deref());

	let Body = ComposeBody(&Message, Detail.as_deref());

	let DialogType = M!(
		Options
			|> Key("type")
			|> Texted
			|> Map(|S| S.to_lowercase())
			|> Default
	);

	let RawTitle = M!(Options |> Key("title") |> Texted |> Or("") |> Genic);

	let Title = ResolveTitle(&RawTitle);

	let Kind = match DialogType.as_str() {
		"warning" | "warn" => MessageDialogKind::Warning,

		"error" => MessageDialogKind::Error,

		_ => MessageDialogKind::Info,
	};

	let Labels = ParseLabels(&Options);

	let CancelID =
		Options.get("cancelId").and_then(|Each| Each.as_i64()).unwrap_or(-1);

	let Buttons = match Labels.len() {
		0 => MessageDialogButtons::Ok,

		1 => MessageDialogButtons::OkCustom(Labels[0].clone()),

		2 => {
			MessageDialogButtons::OkCancelCustom(
				Labels[0].clone(),
				Labels[1].clone(),
			)
		},

		_ => {
			MessageDialogButtons::YesNoCancelCustom(
				Labels[0].clone(),
				Labels[1].clone(),
				Labels[2].clone(),
			)
		},
	};

	let Handle = ApplicationHandle.clone();

	match Hosted::Execution::Spawn::Blocking(
		Hosted::Execution::Lane::ExecutionLane::Background,
		move || -> i64 {
			let Builder = Handle
				.dialog()
				.message(Body.as_str())
				.kind(Kind)
				.title(Title.as_str())
				.buttons(Buttons);

			let Result = Builder.blocking_show_with_result();

			ResponseFor(&Result, &Labels, CancelID)
		},
	)
	.await
	.await
	{
		Ok(Response) => Ok(json!({ "response": Response })),

		Err(Error) => Err(format!("showMessageBox join error: {}", Error)),
	}
}

/// Pick the options object from the IPC argument list. Electron's
/// `nativeHostService.showMessageBox(options)` is proxied as
/// `[windowId, options]`; NativeBus direct calls use `[options]`.
fn OptionsOf(Arguments: &[Value]) -> Value {
	Arguments
		.iter()
		.rev()
		.find(|Each| Each.is_object())
		.cloned()
		.unwrap_or(Value::Null)
}

/// Resolve the dialog body and optional secondary detail. A blank message
/// promotes a non-blank detail to the body (shown once); when both are blank
/// the fallback sentence is used, so the dialog body is never empty.
fn ResolveBody(
	RawMessage: &str,

	RawDetail: Option<&str>,
) -> (String, Option<String>) {
	let Detail = RawDetail
		.map(str::trim)
		.filter(|Each| !Each.is_empty())
		.map(str::to_string);

	match RawMessage.trim().is_empty() {
		true => {
			match Detail {
				Some(DetailText) => (DetailText, None),

				None => (FALLBACK_MESSAGE.to_string(), None),
			}
		},

		false => (RawMessage.to_string(), Detail),
	}
}

/// Join the resolved message and optional secondary detail with a blank line.
fn ComposeBody(Message: &str, Detail: Option<&str>) -> String {
	match Detail {
		Some(DetailText) if !DetailText.is_empty() => {
			format!("{}\n\n{}", Message, DetailText)
		},

		_ => Message.to_string(),
	}
}

/// Resolve the dialog title, falling back to the product name.
fn ResolveTitle(RawTitle: &str) -> String {
	match RawTitle.trim().is_empty() {
		true => FALLBACK_TITLE.to_string(),

		false => RawTitle.to_string(),
	}
}

/// Extract, normalize and default the Electron button labels.
fn ParseLabels(Options: &Value) -> Vec<String> {
	let Raw: Vec<String> = Options
		.get("buttons")
		.and_then(|Each| Each.as_array())
		.map(|Items| {
			Items
				.iter()
				// Keep one label slot per Electron button so a non-string
				// entry receives that slot's default instead of shifting the
				// response indices of later buttons.
				.map(|Each| {
					Each.as_str().map(NormalizeLabel).unwrap_or_default()
				})
				.collect()
		})
		.unwrap_or_default();

	let Count = Raw.len().min(3);

	let Defaults: &[&str] = match Count {
		0 => &[],

		1 => &["OK"],

		2 => &["OK", "Cancel"],

		_ => &["Yes", "No", "Cancel"],
	};

	Raw.into_iter()
		.take(Count)
		.enumerate()
		.map(|(Index, Label)| {
			match Label.is_empty() {
				true => Defaults[Index].to_string(),

				false => Label,
			}
		})
		.collect()
}

/// Strip Electron/VS Code mnemonic markers (`&&Save` -> `Save`,
/// `Do&&n't Save` -> `Don't Save`) and collapse whitespace.
fn NormalizeLabel(Text: &str) -> String {
	Text.chars()
		.filter(|Each| *Each != '&')
		.collect::<String>()
		.split_whitespace()
		.collect::<Vec<_>>()
		.join(" ")
}

/// Map a `tauri_plugin_dialog` result to Electron's zero-based button index.
fn ResponseFor(
	Result: &MessageDialogResult,

	Labels: &[String],

	CancelID: i64,
) -> i64 {
	let Last = Labels.len().saturating_sub(1) as i64;

	let Dismissed = match CancelID >= 0 {
		true => CancelID,

		false => {
			match Labels.is_empty() {
				// Preserve the historical `blocking_show()` answer for callers
				// that did not pass buttons: OK -> 0, dismissed -> 1.
				true => 1,

				false => Last,
			}
		},
	};

	match Result {
		MessageDialogResult::Ok | MessageDialogResult::Yes => 0,

		MessageDialogResult::No => {
			match Labels.len() >= 3 {
				true => 1,

				false => Dismissed,
			}
		},

		MessageDialogResult::Custom(Label) => {
			Labels
				.iter()
				.position(|Each| Each == Label)
				.map(|Index| Index as i64)
				.unwrap_or(Dismissed)
		},

		MessageDialogResult::Cancel => Dismissed,

		_ => Dismissed,
	}
}

use serde_json::{Value, json};
use tauri::AppHandle;
use tauri_plugin_dialog::{
	DialogExt,
	MessageDialogButtons,
	MessageDialogKind,
	MessageDialogResult,
};

#[cfg(test)]
mod Tests {
	use serde_json::json;
	use tauri_plugin_dialog::MessageDialogResult;

	use super::{
		ComposeBody,
		FALLBACK_MESSAGE,
		FALLBACK_TITLE,
		NormalizeLabel,
		OptionsOf,
		ParseLabels,
		ResolveBody,
		ResolveTitle,
		ResponseFor,
	};

	#[test]
	fn Options_Are_Taken_From_The_Object_Argument() {
		assert_eq!(
			OptionsOf(&vec![
				json!(7),
				json!({ "message": "Save changes?", "title": "FIDDEE" }),
			])
			.get("message")
			.and_then(|Each| Each.as_str()),
			Some("Save changes?")
		);

		assert_eq!(
			OptionsOf(&vec![json!({ "message": "Direct" })])
				.get("message")
				.and_then(|Each| Each.as_str()),
			Some("Direct")
		);

		assert!(OptionsOf(&[json!(7)]).is_null());
	}

	#[test]
	fn Mnemonics_And_Empty_Labels_Are_Normalized() {
		assert_eq!(NormalizeLabel("&&Save"), "Save");

		assert_eq!(NormalizeLabel("Do&&n't Save"), "Don't Save");

		assert_eq!(NormalizeLabel("  Cancel  "), "Cancel");

		assert_eq!(
			ParseLabels(
				&json!({ "buttons": ["&&Save", "Do&&n't Save", "Cancel"] })
			),
			vec!["Save", "Don't Save", "Cancel"]
		);

		assert_eq!(
			ParseLabels(&json!({ "buttons": ["", "Cancel", ""] })),
			vec!["OK", "Cancel", "Cancel"]
		);

		assert_eq!(
			ParseLabels(
				&json!({ "buttons": ["Yes", "No", "Cancel", "Extra"] })
			),
			vec!["Yes", "No", "Cancel"]
		);

		// Non-string entries keep their slot (and later indices) instead of
		// being dropped from the label vector.
		assert_eq!(
			ParseLabels(&json!({ "buttons": ["Save", null, "Cancel"] })),
			vec!["Save", "No", "Cancel"]
		);

		assert_eq!(
			ParseLabels(&json!({ "buttons": [7, "Keep", "Cancel"] })),
			vec!["Yes", "Keep", "Cancel"]
		);

		assert!(ParseLabels(&json!({})).is_empty());
	}

	#[test]
	fn Body_Is_Never_Empty_And_Detail_Is_Used_Once() {
		// Neither message nor detail: fallback sentence.
		assert_eq!(ResolveBody("", None), (FALLBACK_MESSAGE.to_string(), None));

		assert_eq!(
			ResolveBody("   ", Some("   ")),
			(FALLBACK_MESSAGE.to_string(), None)
		);

		// Empty message + detail: the detail is promoted to the body exactly
		// once and is not also returned as the secondary detail.
		let (Message, Detail) = ResolveBody("", Some("  Disk is full  "));

		assert_eq!(Message, "Disk is full");

		assert_eq!(Detail, None);

		let Body = ComposeBody(&Message, Detail.as_deref());

		assert_eq!(Body, "Disk is full");

		assert_eq!(Body.matches("Disk is full").count(), 1);

		// Non-empty message + detail: both are kept and joined once.
		let (Message, Detail) =
			ResolveBody("Save failed", Some("Disk is full"));

		assert_eq!(Message, "Save failed");

		assert_eq!(Detail.as_deref(), Some("Disk is full"));

		assert_eq!(
			ComposeBody(&Message, Detail.as_deref()),
			"Save failed\n\nDisk is full"
		);

		// Non-empty message + blank detail: no trailing separator.
		let (Message, Detail) = ResolveBody("Save failed", Some("  "));

		assert_eq!(Message, "Save failed");

		assert_eq!(Detail, None);

		assert_eq!(ComposeBody(&Message, Detail.as_deref()), "Save failed");
	}

	#[test]
	fn Title_Falls_Back_To_The_Product_Name() {
		assert_eq!(ResolveTitle(""), FALLBACK_TITLE);

		assert_eq!(ResolveTitle("   "), FALLBACK_TITLE);

		assert_eq!(ResolveTitle("Save changes?"), "Save changes?");
	}

	#[test]
	fn Dialog_Results_Map_To_Electron_Button_Indices() {
		let Three = vec![
			"Save".to_string(),
			"Don't Save".to_string(),
			"Cancel".to_string(),
		];

		assert_eq!(ResponseFor(&MessageDialogResult::Yes, &Three, 2), 0);

		assert_eq!(ResponseFor(&MessageDialogResult::No, &Three, 2), 1);

		assert_eq!(
			ResponseFor(
				&MessageDialogResult::Custom("Don't Save".into()),
				&Three,
				2
			),
			1
		);

		assert_eq!(ResponseFor(&MessageDialogResult::Cancel, &Three, 2), 2);

		let Two = vec!["OK".to_string(), "Cancel".to_string()];

		assert_eq!(ResponseFor(&MessageDialogResult::Ok, &Two, 1), 0);

		assert_eq!(ResponseFor(&MessageDialogResult::Cancel, &Two, 1), 1);

		// Historical single-OK behaviour for callers with no buttons.
		assert_eq!(ResponseFor(&MessageDialogResult::Ok, &[], -1), 0);

		assert_eq!(ResponseFor(&MessageDialogResult::Cancel, &[], -1), 1);
	}
}
