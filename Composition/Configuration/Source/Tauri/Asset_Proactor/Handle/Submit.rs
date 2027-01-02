//! # MountainComposition::Tauri::Asset_Proactor::Handle::Submit: admit a detached job and return its job id immediately

impl super::Struct {
	/// Admit a detached job and return its job id immediately for
	/// `Cancel`/`Snapshot` observation.
	///
	/// # Errors
	///
	/// Returns a typed `Failure` for a capacity/lane/shutdown refusal.
	pub async fn Submit(
		&self,

		Base: impl Into<PathBuf>,

		Mode: Mode,
	) -> Result<u64, Failure> {
		let Base = Base.into();

		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Submit { Base, Mode, Reply })
			.await
			.map_err(|_| {
				Failure::Refused(
					Record_Kind::Rejected,
					String::from("asset proactor is closed"),
				)
			})?;

		Response.await.map_err(|_| {
			Failure::Refused(
				Record_Kind::Stale,
				String::from("asset proactor dropped the request"),
			)
		})?
	}
}

use std::path::PathBuf;

use tokio::sync::oneshot;

use crate::Tauri::Asset_Proactor::Outcome::Failure::Struct as Failure;
use crate::Tauri::Asset_Proactor::Protocol::Command::Enum as Command;
use crate::Tauri::Asset_Proactor::Vocabulary::{
	Mode::Enum as Mode,
	Record_Kind::Enum as Record_Kind,
};
