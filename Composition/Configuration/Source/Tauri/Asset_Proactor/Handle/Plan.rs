//! # MountainComposition::Tauri::Asset_Proactor::Handle::Plan: compute the pure plan for Base without writing anything

impl super::Struct {
	/// Compute the pure plan for `Base` without writing anything.
	///
	/// # Errors
	///
	/// Returns a typed refusal (capacity, shutdown, timeout, cancelled) or
	/// the plan's path refusal.
	pub async fn Plan(
		&self,

		Base: impl Into<PathBuf>,
	) -> Result<Plan, Failure> {
		let Base = Base.into();

		let (Reply, Response) = oneshot::channel();

		self.Inner.Actor.send(Command::Plan { Base, Reply }).await.map_err(
			|_| {
				Failure::Refused(
					Record_Kind::Rejected,
					String::from("asset proactor is closed"),
				)
			},
		)?;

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

use crate::Tauri::Asset_Plan::Plan;
use crate::Tauri::Asset_Proactor::Outcome::Failure::Struct as Failure;
use crate::Tauri::Asset_Proactor::Protocol::Command::Enum as Command;
use crate::Tauri::Asset_Proactor::Vocabulary::Record_Kind::Enum as Record_Kind;
