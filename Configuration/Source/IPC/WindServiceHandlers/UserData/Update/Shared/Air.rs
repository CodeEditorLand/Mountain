//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Air: Air updates daemon client
//!
//! ## Contract
//!
//! - `Client(&Arc<ApplicationRunTime>) -> Option<AirServiceClient<Channel>>`:
//!   returns a cloned Air gRPC client when the runtime environment has one
//!   attached and its `HealthCheck` RPC reports healthy; `None` otherwise.
//! - `Check(&mut AirServiceClient, &str) -> Result<Check_Answer, String>`:
//!   calls the Air `CheckForUpdates` RPC for the `stable` channel and returns
//!   the offered version, download URL, checksum, Ed25519 signature and error
//!   field under a 15-second timeout.
//! - `Download(&mut AirServiceClient, &str, &Path, &str) -> Result<String,
//!   String>`: calls the Air `DownloadUpdate` RPC with the package URL, cache
//!   destination and manifest SHA-256 checksum under a 600-second timeout; a
//!   non-success answer is refused with the daemon's error.
//! - `Apply(&mut AirServiceClient, &str, &Path) -> Result<(), String>`: calls
//!   the Air `ApplyUpdate` RPC for the version and package path under a
//!   120-second timeout; a non-success answer is refused with the daemon's
//!   error.
//! - `MUST` be compiled only with the `AirIntegration` feature; without it the
//!   module is empty and the update handlers use the native GitHub feed.
//! - Refuses an RPC failure, timeout or non-success answer with `Err(String)`
//!   naming the step (mechanism: `tokio::time::timeout` + `map_err`).
//!
//! ## Limits
//!
//! - Does not verify the downloaded package: the caller writes the detached
//!   `.sig` sidecar and verifies through `Verify_Installer` before reporting a
//!   download; the Air daemon re-verifies at apply time.
//! - Uses the `stable` channel; the update channel selection stays Air's
//!   configuration owner.
//! - `Check_Answer` carries the daemon's fields verbatim; it does not
//!   synthesize timestamps or release notes the RPC does not carry.

/// One parsed Air update-check answer.
#[cfg(feature = "AirIntegration")]
pub(crate) struct Check_Answer {
	/// Whether the daemon offers an update.
	pub(crate) Available: bool,

	/// Offered version.
	pub(crate) Version: String,

	/// Package download URL.
	pub(crate) DownloadURL: String,

	/// Primary SHA-256 checksum (empty when the manifest declares none).
	pub(crate) Checksum: String,

	/// Base64 Ed25519 signature (empty when the manifest declares none).
	pub(crate) Signature: String,

	/// Daemon-reported error (empty on success).
	pub(crate) Error: String,
}

/// Returns a healthy Air client cloned from the runtime environment.
#[cfg(feature = "AirIntegration")]
pub(crate) async fn Client(
	RunTime: &Arc<ApplicationRunTime>,
) -> Option<AirServiceClient<tonic::transport::Channel>> {
	let Client = RunTime.Environment.AirClient.clone()?;

	match RunTime.Environment.IsAirAvailable().await {
		true => Some(Client),

		false => None,
	}
}

/// Calls the Air `CheckForUpdates` RPC for the running version.
#[cfg(feature = "AirIntegration")]
pub(crate) async fn Check(
	Client: &mut AirServiceClient<tonic::transport::Channel>,

	Current_Version: &str,
) -> Result<Check_Answer, String> {
	let Request = AirUpdateCheckRequest {
		channel: String::from("stable"),

		current_version: Current_Version.to_string(),

		request_id: Hosted::Identity::UUID::Mint(),
	};

	let Response = tokio::time::timeout(
		Duration::from_secs(15),
		Client.check_for_updates(Request),
	)
	.await
	.map_err(|_| String::from("update: Air check timed out"))?
	.map_err(|Status| format!("update: Air check failed: {Status}"))?
	.into_inner();

	Ok(Check_Answer {
		Available: Response.update_available,

		Checksum: Response.checksum,

		DownloadURL: Response.download_url,

		Error: Response.error,

		Signature: Response.signature,

		Version: Response.version,
	})
}

/// Calls the Air `DownloadUpdate` RPC for one package.
#[cfg(feature = "AirIntegration")]
pub(crate) async fn Download(
	Client: &mut AirServiceClient<tonic::transport::Channel>,

	URL: &str,

	Destination: &Path,

	Checksum: &str,
) -> Result<String, String> {
	let Request = AirDownloadRequest {
		checksum: Checksum.to_string(),

		destination_path: Destination.to_string_lossy().into_owned(),

		headers: HashMap::new(),

		request_id: Hosted::Identity::UUID::Mint(),

		url: URL.to_string(),
	};

	let Response = tokio::time::timeout(
		Duration::from_secs(600),
		Client.download_update(Request),
	)
	.await
	.map_err(|_| String::from("update: Air download timed out"))?
	.map_err(|Status| format!("update: Air download failed: {Status}"))?
	.into_inner();

	if !Response.success {
		return Err(match Response.error.is_empty() {
			true => String::from("update: Air download failed"),

			false => Response.error,
		});
	}

	match Response.file_path.is_empty() {
		true => Ok(Destination.to_string_lossy().into_owned()),

		false => Ok(Response.file_path),
	}
}

/// Calls the Air `ApplyUpdate` RPC for one staged package.
#[cfg(feature = "AirIntegration")]
pub(crate) async fn Apply(
	Client: &mut AirServiceClient<tonic::transport::Channel>,

	Version: &str,

	Update_Path: &Path,
) -> Result<(), String> {
	let Request = AirApplyUpdateRequest {
		request_id: Hosted::Identity::UUID::Mint(),

		update_path: Update_Path.to_string_lossy().into_owned(),

		version: Version.to_string(),
	};

	let Response = tokio::time::timeout(
		Duration::from_secs(120),
		Client.apply_update(Request),
	)
	.await
	.map_err(|_| String::from("update: Air apply timed out"))?
	.map_err(|Status| format!("update: Air apply failed: {Status}"))?
	.into_inner();

	if !Response.success {
		return Err(match Response.error.is_empty() {
			true => String::from("update: Air apply failed"),

			false => Response.error,
		});
	}

	Ok(())
}

#[cfg(feature = "AirIntegration")]
use std::{collections::HashMap, path::Path, sync::Arc, time::Duration};

#[cfg(feature = "AirIntegration")]
use Air::Vine::Generated::air::{
	ApplyUpdateRequest as AirApplyUpdateRequest,
	DownloadRequest as AirDownloadRequest,
	UpdateCheckRequest as AirUpdateCheckRequest,
	air_service_client::AirServiceClient,
};

#[cfg(feature = "AirIntegration")]
use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
