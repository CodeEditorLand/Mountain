//! # LibraryMountain::ExtensionManagement::Gallery::API::Query::Query_Internal: Query_Internal

/// Shared identifier query; `Include_All_Versions` controls whether each row
/// lists the registry's full `allVersions` map or only the primary version.
pub(in crate::ExtensionManagement::Gallery) async fn Fn(
	IDs: &[String],

	Version: &str,

	TargetPlatform: &str,

	Include_All_Versions: bool,

	Options: &Query_Options::OptionsQuery_Options,
) -> Result<Vec<Value>, String> {
	let mut Out: Vec<Value> = Vec::new();

	let Requested_Version = Version.trim();

	if !Requested_Version.is_empty()

		&& !Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(
			Requested_Version,
		) {
		return Err(format!("gallery: invalid version `{Requested_Version}`"));
	}

	let Preferred =
		Hosted::ExtensionCompatibility::TargetPlatform::Preferred_Platform::Fn(
			TargetPlatform,
		);

	dev_log!(
		"extensions",
		"gallery: query {} identifier(s) source='{}'",
		IDs.len(),
		Options.Source
	);

	for ID in IDs {
		let Trimmed = ID.trim();

		if Trimmed.is_empty() {
			continue;
		}

		let (Publisher, Name) = match Trimmed.split_once('.') {
			Some(Pair) => Pair,

			None => {
				continue;
			},
		};

		if !Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(Publisher)

			|| !Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(Name)

		{
			continue;
		}

		let Endpoint = match Requested_Version.is_empty() {
			true => {
				format!(
					"{}/{Publisher}/{Name}",
					Common::Probe::Gallery::Service()
				)
			},

			false => {
				format!(
					"{}/{Publisher}/{Name}/{Requested_Version}",
					Common::Probe::Gallery::Service()
				)
			},
		};

		let mut Response = match Send_With_Retry::Fn(&Endpoint).await {
			Ok(Response) => Response,

			Err(Error) => {
				dev_log!(
					"extensions",
					"gallery: query '{}' failed: {}",
					Trimmed,
					Error
				);

				continue;
			},
		};

		if !Response.status().is_success() && Preferred != "universal" {
			let PlatformEndpoint = match Requested_Version.is_empty() {
				true => {
					format!(
						"{}/{Publisher}/{Name}/{Preferred}/latest",
						Common::Probe::Gallery::Service()
					)
				},

				false => {
					format!(
						"{}/{Publisher}/{Name}/{Preferred}/{Requested_Version}",
						Common::Probe::Gallery::Service()
					)
				},
			};

			if let Ok(Retry) = Send_With_Retry::Fn(&PlatformEndpoint).await {
				if Retry.status().is_success() {
					Response = Retry;
				}
			}
		}

		if !Response.status().is_success() {
			dev_log!(
				"extensions",
				"gallery: query '{}' answered {} at {}",
				Trimmed,
				Response.status(),
				Endpoint
			);

			continue;
		}

		let Body: Value = match Response.json().await {
			Ok(Body) => Body,

			Err(_) => {
				continue;
			},
		};

		let Body = match Select_Compatible_Body::Fn(
			Body, Publisher, Name, &Preferred, Options,
		)
		.await
		{
			Some(Body) => Body,

			None => continue,
		};

		let (Download, Platform) = match Select_Download::Fn(&Body, &Preferred)
		{
			Ok(Pair) => Pair,

			Err(_) => {
				continue;
			},
		};

		if let Some(Extension) = Detail_Extension::Fn(
			&Body,
			&Preferred,
			&Download,
			&Platform,
			Include_All_Versions,
			Options,
		) {
			Out.push(Extension);
		}
	}

	Ok(Out)
}

use std::{
	cmp::Ordering,
	path::PathBuf,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};

use crate::{
	ExtensionManagement::Gallery::{
		Options::Query_Options,
		Transport::{Select_Compatible_Body, Send_With_Retry},
		Version::Shape::{Detail_Extension, Select_Download},
	},
	dev_log,
};
