//! # MountainComposition::Tauri::Asset_Proactor::Session::Start_Reply: the reply shape of one admission request

/// The reply shape of one admission request.
pub(super) enum Enum {
	Wait(oneshot::Sender<Result<Report, Failure>>),

	Detached(oneshot::Sender<Result<u64, Failure>>),
}

pub mod Refuse;

use tokio::sync::oneshot;

use crate::Tauri::Asset_Proactor::Outcome::{
	Failure::Struct as Failure,
	Report::Struct as Report,
};
