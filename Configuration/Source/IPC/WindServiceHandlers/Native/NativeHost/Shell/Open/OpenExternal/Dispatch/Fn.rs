//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::Dispatch::Fn: open a URI

/// Opens `uri` through a registered extension opener or the platform handler.
///
/// The caller scheme must pass the shared
/// `Common::URI::Scheme::Capability::OpenExternal` policy before any opener is
/// consulted; empty, scheme-less and internal file/channel/webview schemes
/// answer `false`.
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

	let url_scheme = SchemeOf::Fn(url_str);

	// Admit the scheme through the one shared external-open policy before
	// consulting any opener: internal file, channel and webview schemes are
	// refused; external-open, product deep-link and custom extension/fallback
	// schemes proceed.
	if url_scheme.is_empty()

		|| !url_str.contains(':')

		|| !Common::URI::Scheme::Capability::OpenExternal(&url_scheme)

	{
		dev_log!(
			"lifecycle",

			"warn: [OpenExternal] blocked scheme '{}' for uri '{}'",

			url_scheme,

			url_str
		);

		return Ok(Value::Bool(false));
	}

	let Candidates = OpenerCandidatesOf::Fn(&RunTime, &url_scheme);

	if !Candidates.is_empty() {
		RecordAttempt::Fn(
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

		let mut Evaluations:Vec<OpenerEvaluation::ContractOpenerEvaluation> =
			Vec::with_capacity(Candidates.len());

		for Candidate in &Candidates {
			let Evaluation = EvaluateOpener::Fn(Candidate, url_str).await;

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

		let Chosen = ChooseOpener::Fn(&Evaluations);

		RecordAttempt::Fn(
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

			if let Some(TargetURI) = Chosen.TargetURI.as_deref() {
				let TargetScheme = SchemeOf::Fn(TargetURI);

				if !matches!(
					TargetScheme.as_str(),

					"http" | "https" | "command"
				) {
					let Error = format!(
						"opener '{}' returned unsupported targetUri scheme '{}'",

						Chosen.OpenerID, TargetScheme
					);

					RecordAttempt::Fn(
						&RunTime,

						url_str,

						&url_scheme,

						"OpenFailed",

						&Candidates,

						&Evaluations,

						Some(&Chosen),

						Some(TargetURI),

						Some(&Error),
					);

					return Err(format!("openExternal: {}", Error));
				}

				if let Err(Error) =
					crate::IPC::WindServiceHandlers::Shared::PlatformOpener::Open_And_Wait::Fn(
						TargetURI,
					)

				{
					RecordAttempt::Fn(
						&RunTime,

						url_str,

						&url_scheme,

						"OpenFailed",

						&Candidates,

						&Evaluations,

						Some(&Chosen),

						Some(TargetURI),

						Some(&Error),
					);

					return Err(Error);
				}

				RecordAttempt::Fn(
					&RunTime,

					url_str,

					&url_scheme,

					"Opened",

					&Candidates,

					&Evaluations,

					Some(&Chosen),

					Some(TargetURI),

					None,
				);

				return Ok(Value::Bool(true));
			}

			let Reply = Vine::Client::Dispatch::SendRequest::Fn(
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

				URIOpenerTimeoutMs::Const,
			)
			.await;

			match Reply {
				Ok(_) => {
					RecordAttempt::Fn(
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

					RecordAttempt::Fn(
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

	// No extension opener handled the URI: the shared policy already admitted
	// the scheme, so hand it to the platform opener.
	if let Err(Error) =
		crate::IPC::WindServiceHandlers::Shared::PlatformOpener::Open_And_Wait::Fn(url_str)

	{

		let ErrorForUpdate = Error.clone();

		let _ =crate::MainThreadWrite!( (&RunTime.Environment.ApplicationState.Feature.MainThread.Services).URIOpenAttempts, UpdateEntry(url_str, move |Object| {
			Object.insert("at".to_string(), json!(NowMillis::Fn()));

			Object.insert("error".to_string(), json!(ErrorForUpdate.clone()));

			Object.insert("state".to_string(), json!("OpenFailed"));
		}));

		return Err(Error);
	}

	{
		let _ = crate::MainThreadWrite!(
			(&RunTime.Environment.ApplicationState.Feature.MainThread.Services)
				.URIOpenAttempts,

			UpdateEntry(url_str, |Object| {
				Object.insert("at".to_string(), json!(NowMillis::Fn()));

				Object.insert("chosen".to_string(), Value::Null);

				Object.insert("state".to_string(), json!("Opened"));
			})
		);
	}

	dev_log!("lifecycle", "opened URL: {}", url_str);

	Ok(Value::Bool(true))
}

use std::sync::Arc;

use serde_json::{Value, json};

use super::super::{
	Attempt::RecordAttempt,
	Contract::{OpenerEvaluation, URIOpenerTimeoutMs},
	Opener::{ChooseOpener, EvaluateOpener, OpenerCandidatesOf},
	URI::{NowMillis, SchemeOf},
};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
