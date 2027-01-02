//! # LibraryMountain::ExtensionManagement::Gallery::Transport::Detail_Tags: detail tags lookup

/// The lowercase tag list of one extension from the registry detail endpoint,
/// or `None` when the safe identifier check fails or the detail cannot be read
/// (a tag filter then drops the entry instead of guessing that it matches).
pub(in crate::ExtensionManagement::Gallery) async fn Fn(
	Namespace: &str,

	Name: &str,
) -> Option<Vec<String>> {
	if !Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(Namespace)

		|| !Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(Name)

	{
		return None;
	}

	let Url =
		format!("{}/{Namespace}/{Name}", Common::Probe::Gallery::Service());

	let Response = Send_With_Retry::Fn(&Url).await.ok()?;

	if !Response.status().is_success() {
		return None;
	}

	let Body: Value = Response.json().await.ok()?;

	let Tags = Body.get("tags")?.as_array()?;

	Some(
		Tags.iter()
			.filter_map(Value::as_str)
			.map(|Tag| Tag.trim().to_lowercase())
			.filter(|Tag| !Tag.is_empty())
			.collect(),
	)
}

use serde_json::Value;

use crate::ExtensionManagement::Gallery::Transport::Send_With_Retry;
