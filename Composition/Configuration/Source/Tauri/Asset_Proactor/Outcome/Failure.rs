//! # MountainComposition::Tauri::Asset_Proactor::Outcome::Failure: typed refusal or failure of one plan or materialization request

/// Typed refusal or failure of one plan or materialization request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Closed failure class (also used by the job ledger).
	pub Kind: Record_Kind,

	/// Human-readable detail naming the failing path or stage.
	pub Message: String,

	/// Everything observed before the failure (partial report).
	pub Report: Report,
}

pub mod Refused;

pub mod ImplDisplay;

pub mod ImplError;

use crate::Tauri::Asset_Proactor::Outcome::Report::Struct as Report;
use crate::Tauri::Asset_Proactor::Vocabulary::Record_Kind::Enum as Record_Kind;
