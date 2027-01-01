//! # LibraryMountain::ExtensionManagement::Gallery::Transport::Registry_Version_Rows: Registry_Version_Rows

/// Finds the newest registry version row that satisfies `Options` by paging
/// the Open VSX `/-/query` version history. The detail body's `allVersions`
/// map only lists the newest 100 versions, so a pre-release-only recent
/// history (rust-analyzer's 0.4.x line) hides older compatible releases
/// (0.3.x) from the primary selection. Only called when the primary and
/// `allVersions` candidates produced no accepted version and a filter is
/// active.
///
/// Each page asks for one target platform (`Preferred` first, then
/// `universal`); rows carry `version`, `preRelease`, `engines`, `files` and
/// `targetPlatform`, so the acceptance check needs no per-version detail
/// request. Returns the first accepted row as a detail-shaped body, or `None`
/// when no row is accepted or the registry cannot be read.
pub(in crate::ExtensionManagement::Gallery) async fn Fn(
	Publisher: &str,

	Name: &str,

	Preferred: &str,

	Options: &Query_Options::OptionsQuery_Options,
) -> Option<Value> {
	const Page_Size: usize = 100;

	// 40 pages cover 4000 versions, well above any registry extension today.
	const Max_Pages: usize = 40;

	let Platforms: Vec<&str> = match Preferred {
		"universal" | "" => vec!["universal"],

		Other => vec![Other, "universal"],
	};

	for Platform in Platforms {
		let mut Offset = 0usize;

		for _ in 0..Max_Pages {
			let Url = Page_URL(Publisher, Name, Platform, Offset, Page_Size)?;

			let Response = match Send_With_Retry::Fn(&Url).await {
				Ok(Response) => Response,

				Err(Error) => {
					dev_log!(
						"extensions",
						"gallery: version history request failed for \
						 {Publisher}.{Name}: {Error}"
					);

					break;
				},
			};

			if !Response.status().is_success() {
				dev_log!(
					"extensions",
					"gallery: version history for {Publisher}.{Name} \
					 answered {}",
					Response.status()
				);

				break;
			}

			let Body: Value = match Response.json().await {
				Ok(Body) => Body,

				Err(_) => break,
			};

			let Rows = Body
				.get("extensions")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default();

			if Rows.is_empty() {
				break;
			}

			for Row in &Rows {
				// Only the exact platform this page asked for: mixing
				// platforms here would install another OS's native build.
				if Row
					.get("targetPlatform")
					.and_then(Value::as_str)
					.unwrap_or("universal")
					!= Platform
				{
					continue;
				}

				let Some(Version) = Row.get("version").and_then(Value::as_str)
				else {
					continue;
				};

				// A row without a downloadable asset cannot be installed;
				// keep looking for an older version that has one.
				if Row
					.get("files")
					.and_then(|Files| Files.get("download"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.is_empty()
				{
					continue;
				}

				let mut Candidates: Vec<
					Version_Candidate::CandidateVersion_Candidate,
				> = Vec::new();

				Push_Candidate::Fn(&mut Candidates, Version, Row);

				if Candidates
					.iter()
					.any(|Candidate| Candidate_Accepted::Fn(Candidate, Options))
				{
					dev_log!(
						"extensions",
						"gallery: version history picked {Publisher}.{Name} \
						 v{Version} for platform {Platform}"
					);

					return Some(Row.clone());
				}
			}

			let Total =
				Body.get("totalSize").and_then(Value::as_u64).unwrap_or(0)
					as usize;

			Offset += Rows.len();

			if Rows.len() < Page_Size || (Total > 0 && Offset >= Total) {
				break;
			}
		}
	}

	None
}

/// Builds one `/-/query` page URL for an extension's full version history on
/// one target platform.
fn Page_URL(
	Publisher: &str,

	Name: &str,

	Platform: &str,

	Offset: usize,

	Page_Size: usize,
) -> Option<String> {
	let mut Url = url::Url::parse(&format!(
		"{}/-/query",
		Common::Probe::Gallery::Service()
	))
	.ok()?;

	{
		let mut Pairs = Url.query_pairs_mut();

		Pairs
			.append_pair("extensionId", &format!("{Publisher}.{Name}"))
			.append_pair("includeAllVersions", "true")
			.append_pair("targetPlatform", Platform)
			.append_pair("size", &Page_Size.to_string())
			.append_pair("offset", &Offset.to_string());
	}

	Some(Url.to_string())
}

use serde_json::Value;

use crate::{
	ExtensionManagement::Gallery::{
		Options::Query_Options,
		Transport::Send_With_Retry,
		Version::Candidate::{
			Candidate_Accepted,
			Push_Candidate,
			Version_Candidate,
		},
	},
	dev_log,
};
