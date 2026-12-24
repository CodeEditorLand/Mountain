//! # LibraryMountain::ExtensionManagement::Gallery::Api::Query::Query_Internal: Query_Internal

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

use crate::ExtensionManagement::Gallery::Options::Query_Options;
use crate::ExtensionManagement::Gallery::Platform::Target::Is_Safe_Segment;
use crate::ExtensionManagement::Gallery::Platform::Target::Preferred_Platform;
use crate::ExtensionManagement::Gallery::Transport::Client;
use crate::ExtensionManagement::Gallery::Transport::Select_Compatible_Body;
use crate::ExtensionManagement::Gallery::Version::Shape::Detail_Extension;
use crate::ExtensionManagement::Gallery::Version::Shape::Select_Download;

/// Shared identifier query; `Include_All_Versions` controls whether each row
/// lists the registry's full `allVersions` map or only the primary version.
pub(in crate::ExtensionManagement::Gallery) async fn Fn(
	IDs:&[String],

	Version:&str,

	TargetPlatform:&str,

	Include_All_Versions:bool,

	Options:&Query_Options::Struct,
) -> Result<Vec<Value>, String> {
	let mut Out:Vec<Value> = Vec::new();

	let Requested_Version = Version.trim();

	if !Requested_Version.is_empty() && !Is_Safe_Segment::Fn(Requested_Version) {
		return Err(format!("gallery: invalid version `{Requested_Version}`"));
	}

	let Preferred = Preferred_Platform::Fn(TargetPlatform);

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

		if !Is_Safe_Segment::Fn(Publisher) || !Is_Safe_Segment::Fn(Name) {
			continue;
		}

		let Endpoint = match Requested_Version.is_empty() {
			true => {
				format!(
					"{}/{Publisher}/{Name}",
					Common::Probe::Gallery::Service
				)
			},

			false => {
				format!(
					"{}/{Publisher}/{Name}/{Requested_Version}",
					Common::Probe::Gallery::Service
				)
			},
		};

		let mut Response =
			Client::Fn()?.get(Endpoint).send().await.map_err(|Error| {
				format!("gallery: query '{Trimmed}' failed: {Error}")
			})?;

		if !Response.status().is_success() && Preferred != "universal" {
			let PlatformEndpoint = match Requested_Version.is_empty() {
				true => {
					format!(
						"{}/{Publisher}/{Name}/{Preferred}/latest",
						Common::Probe::Gallery::Service
					)
				},

				false => {
					format!(
						"{}/{Publisher}/{Name}/{Preferred}/{Requested_Version}",
						Common::Probe::Gallery::Service
					)
				},
			};

			if let Ok(Retry) = Client::Fn()?.get(&PlatformEndpoint).send().await {
				if Retry.status().is_success() {
					Response = Retry;
				}
			}
		}

		if !Response.status().is_success() {
			continue;
		}

		let Body:Value = match Response.json().await {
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

		let (Download, Platform) = match Select_Download::Fn(&Body, &Preferred) {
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
