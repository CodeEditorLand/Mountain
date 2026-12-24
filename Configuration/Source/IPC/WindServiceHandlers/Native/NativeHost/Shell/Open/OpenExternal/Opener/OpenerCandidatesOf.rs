//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::Opener::OpenerCandidatesOf: opener candidates for a scheme
//!

/// Lists the external-URI-opener candidates for `Scheme` from the unified
/// `MainThread.Services.UriOpeners` registry, then adds a legacy
/// `Feature.ExternalURIOpeners` row for the scheme not already listed.
/// Candidates are ordered by registration time, then opener id.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal) fn Fn(
	RunTime:&Arc<ApplicationRunTime>,

	Scheme:&str,
) -> Vec<OpenerCandidate::Struct> {
	let Services =
		&RunTime.Environment.ApplicationState.Feature.MainThread.Services;

	let mut Candidates:Vec<OpenerCandidate::Struct> = Vec::new();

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
			Some(Schemes) => SchemesOf::Fn(Schemes),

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
			Entry.get("extensionId").map(ExtensionIDOf::Fn).unwrap_or_default();

		let RegisteredAt =
			Entry.get("registeredAt").and_then(Value::as_u64).unwrap_or(0);

		Candidates.push(OpenerCandidate::Struct {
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
			Candidates.push(OpenerCandidate::Struct {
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

use super::super::Contract::{OpenerCandidate};
use super::super::Uri::{ExtensionIDOf, SchemesOf};
use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;
