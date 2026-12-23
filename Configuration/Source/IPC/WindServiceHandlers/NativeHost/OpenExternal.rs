//! # LibraryMountain::IPC::WindServiceHandlers::NativeHost::OpenExternal: opens a URI via opener or OS
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: accepts a URI string or
//!   `{uri|url}` object. For a non-`file` URI with a scheme it lists the
//!   scheme's external-URI openers from the unified
//!   `Feature.MainThread.Services.UriOpeners` registry (plus the legacy
//!   `Feature.ExternalURIOpeners` row, deduplicated by opener id), calls
//!   `ExtHostUriOpeners$canOpenUri(id, uri)` for every candidate, and opens
//!   through the best valid opener: a `Preferred` (3) or `Default` (2) priority
//!   wins (`Option` 1 and `None` 0 are never chosen automatically), then
//!   `ExtHostUriOpeners$openUri(id, { resolvedUri, sourceUri, viewColumn })` is
//!   sent as a request or the opener's `targetUri` (http/https/command) is
//!   handed to the platform opener. With no valid opener it falls back to the
//!   platform opener (`open` / `cmd /c start` / Linux `xdg-open`, `gnome-open`,
//!   `kde-open`, `x-www-browser`) and returns `true`.
//! - `MUST` answer `false` for a missing, empty or non-string argument, an
//!   empty scheme, a URI without `:` or the `file` scheme (mechanism: early
//!   `Ok(Value::Bool(false))` returns guarded by `match`); these checks run
//!   before any opener is consulted.
//! - Refuses a platform opener failure when `Err` carries the command or stderr
//!   text, and refuses a failed `$openUri` request with the opener id and
//!   transport error (mechanism: `Result` and `M?`).
//! - Records the open attempt in `Feature.MainThread.Services.UriOpenAttempts`
//!   (`CandidateListed -> CanOpenEvaluated -> Opened` / `OpenFailed`) keyed by
//!   URI. The full state machine is `Registered` (opener entry written with
//!   `state: "Registered"`) -> `CandidateListed` -> `CanOpenEvaluated` ->
//!   `Opened`; a failed `$canOpenUri` call excludes that candidate (logged) and
//!   does not fail the whole open.
//! - `MUST` tolerate a failed Cocoon notification for older senders only; the
//!   open path itself uses requests so failures reach the caller.
//!
//! ## Limits
//!
//! - `AllowedSchemes` only classifies known schemes for the log; an unknown
//!   non-`file` scheme is still forwarded to the OS opener when no opener
//!   handles it.
//! - On Linux, a handler that spawns but exits non-zero does not record an
//!   error; only spawn failures fail the guard.
//! - There is no quick-pick prompt for several equal-priority `Default`
//!   openers: the first candidate in registration order wins (ties broken by
//!   opener id). A `$canOpenUri` timeout/error is logged and that opener is
//!   skipped; if no opener remains valid the OS default handles the URI.
//! - `UriOpenAttempts` keeps only the latest attempt per URI (in-memory).
//! - A `targetUri` returned by `$canOpenUri` is opened directly by the platform
//!   opener; it is not routed back through other openers.
//! - The `nativeHost:openExternal` / `url:open` channels carry no
//!   source-document URI, so both `$canOpenUri` and `$openUri.sourceUri`
//!   receive the URI being opened.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

/// Timeout for the `$canOpenUri` / `$openUri` reverse requests.
const UriOpenerTimeoutMs:u64 = 5_000;

/// One external-URI-opener candidate for a scheme.
#[derive(Clone, Debug)]
struct OpenerCandidate {
	/// Opener id supplied by the extension.
	OpenerID:String,

	/// Extension identifier that registered the opener.
	ExtensionID:String,

	/// Registration timestamp (milliseconds since the Unix epoch), used to
	/// preserve registration order.
	RegisteredAt:u64,
}

/// One `$canOpenUri` evaluation result.
#[derive(Clone, Debug)]
struct OpenerEvaluation {
	/// Opener id this evaluation belongs to.
	OpenerID:String,

	/// Extension identifier that registered the opener.
	ExtensionID:String,

	/// `ExternalUriOpenerPriority` (`None=0`, `Option=1`, `Default=2`,
	/// `Preferred=3`).
	Priority:i64,

	/// Optional target URI the opener wants opened instead of itself.
	TargetUri:Option<String>,

	/// Transport or shape error, when the call failed.
	Error:Option<String>,
}

/// Current wall-clock time in milliseconds since the Unix epoch.
fn NowMillis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

/// Lowercases the scheme part of `URI` (text before the first `:`).
fn SchemeOf(URI:&str) -> String {
	URI.splitn(2, ':').next().unwrap_or("").trim().to_lowercase()
}

/// Reads an extension identifier (`"id"` or `{ "value": "id" }`) as text.
fn ExtensionIDOf(Value_:&Value) -> String {
	match Value_ {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			Object
				.get("value")
				.or_else(|| Object.get("id"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

/// Normalizes a stored `schemes` field (`"http"` or `["http", "https"]`) into
/// lowercase, deduplicated, non-empty scheme names.
fn SchemesOf(Value_:&Value) -> Vec<String> {
	let mut Schemes:Vec<String> = Vec::new();

	let mut Push = |Raw:&str| {
		let Scheme = Raw.trim().to_lowercase();

		if !Scheme.is_empty() && !Schemes.contains(&Scheme) {
			Schemes.push(Scheme);
		}
	};

	match Value_ {
		Value::String(Text) => Push(Text),

		Value::Array(Items) => {
			for Item in Items {
				if let Some(Text) = Item.as_str() {
					Push(Text);
				}
			}
		},

		_ => {},
	}

	Schemes
}

/// Converts a `targetUri` result (string or URI components object) into a URI
/// string.
fn UriStringOf(Value_:&Value) -> Option<String> {
	match Value_ {
		Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

		Value::Object(Object) => {
			for Key in ["href", "external", "value"] {
				if let Some(Text) = Object.get(Key).and_then(Value::as_str) {
					if !Text.is_empty() {
						return Some(Text.to_string());
					}
				}
			}

			let Scheme = Object.get("scheme").and_then(Value::as_str)?;

			let Authority =
				Object.get("authority").and_then(Value::as_str).unwrap_or("");

			let Path = Object.get("path").and_then(Value::as_str).unwrap_or("");

			let Query =
				Object.get("query").and_then(Value::as_str).unwrap_or("");

			let Fragment =
				Object.get("fragment").and_then(Value::as_str).unwrap_or("");

			let mut Text = format!("{}:", Scheme);

			if !Authority.is_empty() {
				Text.push_str("//");

				Text.push_str(Authority);
			}

			if !Path.is_empty() {
				if !Authority.is_empty() && !Path.starts_with('/') {
					Text.push('/');
				}

				Text.push_str(Path);
			}

			if !Query.is_empty() {
				Text.push('?');

				Text.push_str(Query);
			}

			if !Fragment.is_empty() {
				Text.push('#');

				Text.push_str(Fragment);
			}

			Some(Text)
		},

		_ => None,
	}
}

/// Lists the external-URI-opener candidates for `Scheme` from the unified
/// `MainThread.Services.UriOpeners` registry, then adds a legacy
/// `Feature.ExternalURIOpeners` row for the scheme not already listed.
/// Candidates are ordered by registration time, then opener id.
fn OpenerCandidatesOf(
	RunTime:&Arc<ApplicationRunTime>,

	Scheme:&str,
) -> Vec<OpenerCandidate> {
	let Services =
		&RunTime.Environment.ApplicationState.Feature.MainThread.Services;

	let mut Candidates:Vec<OpenerCandidate> = Vec::new();

	for Key in Services.UriOpeners.Keys() {
		if Key.starts_with("uriHandler:") {
			continue;
		}

		let Some(Entry) = Services.UriOpeners.Get(&Key) else {
			continue;
		};

		let Kind = Entry.get("kind").and_then(Value::as_str).unwrap_or("");

		if Kind == "uriHandler" {
			continue;
		}

		if !Kind.is_empty() && Kind != "externalUriOpener" {
			continue;
		}

		let EntrySchemes = match Entry.get("schemes") {
			Some(Schemes) => SchemesOf(Schemes),

			None => continue,
		};

		if !EntrySchemes.iter().any(|Each| Each == Scheme) {
			continue;
		}

		let OpenerID = Entry
			.get("id")
			.and_then(Value::as_str)
			.map(str::to_owned)
			.filter(|ID| !ID.is_empty())
			.unwrap_or_else(|| Key.clone());

		if Candidates.iter().any(|Each| Each.OpenerID == OpenerID) {
			continue;
		}

		let ExtensionID =
			Entry.get("extensionId").map(ExtensionIDOf).unwrap_or_default();

		let RegisteredAt =
			Entry.get("registeredAt").and_then(Value::as_u64).unwrap_or(0);

		Candidates.push(OpenerCandidate {
			OpenerID,

			ExtensionID,

			RegisteredAt,
		});
	}

	let SchemeKey = Scheme.to_string();

	if let Some(Registration) = RunTime
		.Environment
		.ApplicationState
		.Feature
		.ExternalURIOpeners
		.read(&SchemeKey, |_, Registration| Registration.clone())
	{
		let AlreadyListed = Candidates
			.iter()
			.any(|Each| Each.OpenerID == Registration.OpenerID);

		if !AlreadyListed && !Registration.OpenerID.is_empty() {
			Candidates.push(OpenerCandidate {
				OpenerID:Registration.OpenerID,

				ExtensionID:Registration.ExtensionID,

				RegisteredAt:0,
			});
		}
	}

	Candidates.sort_by(|A, B| {
		A.RegisteredAt
			.cmp(&B.RegisteredAt)
			.then_with(|| A.OpenerID.cmp(&B.OpenerID))
	});

	Candidates
}

/// Calls `ExtHostUriOpeners$canOpenUri` for one candidate and normalizes the
/// numeric-or-object reply.
async fn EvaluateOpener(
	Candidate:&OpenerCandidate,

	URI:&str,
) -> OpenerEvaluation {
	let Response = crate::Vine::Client::SendRequest::Fn(
		"cocoon-main",
		"ExtHostUriOpeners$canOpenUri".to_string(),
		json!({ "id": Candidate.OpenerID.clone(), "uri": URI }),
		UriOpenerTimeoutMs,
	)
	.await;

	let mut Evaluation = OpenerEvaluation {
		OpenerID:Candidate.OpenerID.clone(),

		ExtensionID:Candidate.ExtensionID.clone(),

		Priority:0,

		TargetUri:None,

		Error:None,
	};

	match Response {
		Ok(Value::Number(Number)) => {
			Evaluation.Priority = Number
				.as_i64()
				.or_else(|| Number.as_f64().map(|Value_| Value_ as i64))
				.unwrap_or(0);
		},

		Ok(Value::Object(Object)) => {
			Evaluation.Priority = Object
				.get("priority")
				.and_then(Value::as_i64)
				.or_else(|| {
					Object
						.get("priority")
						.and_then(Value::as_f64)
						.map(|Number| Number as i64)
				})
				.unwrap_or(0);

			Evaluation.TargetUri =
				Object.get("targetUri").and_then(UriStringOf);
		},

		Ok(Other) => {
			Evaluation.Error =
				Some(format!("unexpected canOpenUri result: {}", Other));
		},

		Err(Error) => {
			Evaluation.Error = Some(Error.to_string());
		},
	}

	Evaluation
}

/// Picks the best valid opener: `Preferred` (3) wins, a single (or first)
/// `Default` (2) wins next; `Option` (1) and `None` (0) never auto-open.
fn ChooseOpener(Evaluations:&[OpenerEvaluation]) -> Option<OpenerEvaluation> {
	let mut Valid:Vec<&OpenerEvaluation> = Evaluations
		.iter()
		.filter(|Evaluation| {
			Evaluation.Error.is_none() && Evaluation.Priority > 0
		})
		.collect();

	if Valid.is_empty() {
		return None;
	}

	Valid.sort_by(|A, B| B.Priority.cmp(&A.Priority));

	let Best = Valid[0];

	if Best.Priority >= 2 { Some((*Best).clone()) } else { None }
}

/// Records the latest open attempt for `URI` in `Services.UriOpenAttempts`.
fn RecordAttempt(
	RunTime:&Arc<ApplicationRunTime>,

	URI:&str,

	Scheme:&str,

	StateName:&str,

	Candidates:&[OpenerCandidate],

	Evaluations:&[OpenerEvaluation],

	Chosen:Option<&OpenerEvaluation>,

	TargetUri:Option<&str>,

	Error:Option<&str>,
) {
	let Services =
		&RunTime.Environment.ApplicationState.Feature.MainThread.Services;

	let CandidateRows:Vec<Value> = Candidates
		.iter()
		.map(|Candidate| {
			json!({
				"extensionId": Candidate.ExtensionID.clone(),
				"id": Candidate.OpenerID.clone(),
				"registeredAt": Candidate.RegisteredAt,
			})
		})
		.collect();

	let EvaluationRows:Vec<Value> = Evaluations
		.iter()
		.map(|Evaluation| {
			json!({
				"error": Evaluation.Error.clone(),
				"id": Evaluation.OpenerID.clone(),
				"priority": Evaluation.Priority,
				"targetUri": Evaluation.TargetUri.clone(),
			})
		})
		.collect();

	let _ = Services.UriOpenAttempts.Insert(
		URI.to_string(),
		json!({
			"at": NowMillis(),
			"candidates": CandidateRows,
			"chosen": Chosen.map(|Evaluation| Evaluation.OpenerID.clone()),
			"error": Error,
			"evaluated": EvaluationRows,
			"scheme": Scheme,
			"state": StateName,
			"targetUri": TargetUri,
			"uri": URI,
		}),
	);
}

/// Opens `uri` through a registered extension opener or the platform handler.
///
/// # Errors
///
/// Returns `Err` when a chosen extension opener's `$openUri` request fails, a
/// `targetUri` cannot be opened, or the platform opener cannot be spawned or
/// exits unsuccessfully (Linux records only spawn errors).
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	// Accept both a plain URI string and the object shape
	// `{ uri: "..." }` that some VS Code callers emit.
	let url_str = match Arguments.first() {
		Some(Value::String(S)) => S.as_str(),

		Some(Value::Object(Obj)) => {
			M!(Alias_Text(Obj, "uri", "url", ""))
		},

		_ => return Ok(Value::Bool(false)),
	};

	if url_str.is_empty() {
		return Ok(Value::Bool(false));
	}

	dev_log!("lifecycle", "openExternal: {}", url_str);

	let url_scheme = SchemeOf(url_str);

	// Block `file://` (arbitrary filesystem access) and URIs with no scheme
	// before consulting any opener. `AllowedSchemes` only classifies known
	// schemes for the log; an unknown scheme is still forwarded to the OS
	// default handler.
	if url_scheme == "file" || url_scheme.is_empty() || !url_str.contains(':') {
		dev_log!(
			"lifecycle",
			"warn: [OpenExternal] blocked scheme '{}' for uri '{}'",
			url_scheme,
			url_str
		);

		return Ok(Value::Bool(false));
	}

	let Candidates = OpenerCandidatesOf(&RunTime, &url_scheme);

	if !Candidates.is_empty() {
		RecordAttempt(
			&RunTime,
			url_str,
			&url_scheme,
			"CandidateListed",
			&Candidates,
			&[],
			None,
			None,
			None,
		);

		let mut Evaluations:Vec<OpenerEvaluation> =
			Vec::with_capacity(Candidates.len());

		for Candidate in &Candidates {
			let Evaluation = EvaluateOpener(Candidate, url_str).await;

			if let Some(Error) = &Evaluation.Error {
				dev_log!(
					"lifecycle",
					"openExternal: canOpenUri failed for opener '{}': {}",
					Candidate.OpenerID,
					Error
				);
			}

			Evaluations.push(Evaluation);
		}

		let Chosen = ChooseOpener(&Evaluations);

		RecordAttempt(
			&RunTime,
			url_str,
			&url_scheme,
			"CanOpenEvaluated",
			&Candidates,
			&Evaluations,
			Chosen.as_ref(),
			None,
			None,
		);

		if let Some(Chosen) = Chosen {
			dev_log!(
				"lifecycle",
				"openExternal: scheme '{}' chose opener '{}' (ext {}, priority {})",
				url_scheme,
				Chosen.OpenerID,
				Chosen.ExtensionID,
				Chosen.Priority
			);

			if let Some(TargetUri) = Chosen.TargetUri.as_deref() {
				let TargetScheme = SchemeOf(TargetUri);

				if !matches!(
					TargetScheme.as_str(),
					"http" | "https" | "command"
				) {
					let Error = format!(
						"opener '{}' returned unsupported targetUri scheme '{}'",
						Chosen.OpenerID, TargetScheme
					);

					RecordAttempt(
						&RunTime,
						url_str,
						&url_scheme,
						"OpenFailed",
						&Candidates,
						&Evaluations,
						Some(&Chosen),
						Some(TargetUri),
						Some(&Error),
					);

					return Err(format!("openExternal: {}", Error));
				}

				if let Err(Error) =
					crate::IPC::WindServiceHandlers::PlatformOpener::Open_And_Wait(
						TargetUri,
					)

				{
					RecordAttempt(
						&RunTime,

						url_str,

						&url_scheme,

						"OpenFailed",

						&Candidates,

						&Evaluations,

						Some(&Chosen),

						Some(TargetUri),

						Some(&Error),
					);

					return Err(Error);
				}

				RecordAttempt(
					&RunTime,
					url_str,
					&url_scheme,
					"Opened",
					&Candidates,
					&Evaluations,
					Some(&Chosen),
					Some(TargetUri),
					None,
				);

				return Ok(Value::Bool(true));
			}

			let Reply = crate::Vine::Client::SendRequest::Fn(
				"cocoon-main",
				"ExtHostUriOpeners$openUri".to_string(),
				json!({
					"context": {
						"resolvedUri": url_str,
						"sourceUri": url_str,
						"viewColumn": -1,
					},
					"id": Chosen.OpenerID.clone(),
				}),
				UriOpenerTimeoutMs,
			)
			.await;

			match Reply {
				Ok(_) => {
					RecordAttempt(
						&RunTime,
						url_str,
						&url_scheme,
						"Opened",
						&Candidates,
						&Evaluations,
						Some(&Chosen),
						None,
						None,
					);

					return Ok(Value::Bool(true));
				},

				Err(Error) => {
					let Message = format!(
						"opener '{}' failed: {}",
						Chosen.OpenerID, Error
					);

					dev_log!("lifecycle", "openExternal: {}", Message);

					RecordAttempt(
						&RunTime,
						url_str,
						&url_scheme,
						"OpenFailed",
						&Candidates,
						&Evaluations,
						Some(&Chosen),
						None,
						Some(&Message),
					);

					return Err(format!("openExternal: {}", Message));
				},
			}
		}
	}

	if ![
		"http",
		"https",
		"mailto",
		"ftp",
		"vscode",
		"fcd",
		"ssh",
		"git",
		"x-github-client",
		"github-windows",
		"slack",
		"teams",
		"zoommtg",
		"tel",
		"callto",
	]
	.contains(&url_scheme.as_str())
	{
		dev_log!(
			"lifecycle",
			"[OpenExternal] unknown scheme '{}' - forwarding to OS anyway",
			url_scheme
		);
	}

	if let Err(Error) =
		crate::IPC::WindServiceHandlers::PlatformOpener::Open_And_Wait(url_str)
	{
		let Services =
			&RunTime.Environment.ApplicationState.Feature.MainThread.Services;

		let _ = Services.UriOpenAttempts.UpdateEntry(url_str, |Object| {
			Object.insert("at".to_string(), json!(NowMillis()));

			Object.insert("error".to_string(), json!(Error.clone()));

			Object.insert("state".to_string(), json!("OpenFailed"));
		});

		return Err(Error);
	}

	{
		let Services =
			&RunTime.Environment.ApplicationState.Feature.MainThread.Services;

		let _ = Services.UriOpenAttempts.UpdateEntry(url_str, |Object| {
			Object.insert("at".to_string(), json!(NowMillis()));

			Object.insert("chosen".to_string(), Value::Null);

			Object.insert("state".to_string(), json!("Opened"));
		});
	}

	dev_log!("lifecycle", "opened URL: {}", url_str);

	Ok(Value::Bool(true))
}
