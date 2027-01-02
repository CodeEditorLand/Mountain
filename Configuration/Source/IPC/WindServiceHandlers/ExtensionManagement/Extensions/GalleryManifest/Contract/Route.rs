//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest::Contract::Route::Fn: dispatches one `extensionGallery:*` / `extensionsGallery:*` command, or `None` when unknown

/// Dispatches one `extensionGallery:*` / `extensionsGallery:*` command, or
/// `None` when unknown.
pub(crate) async fn Fn(
	Command: &str,

	Arguments: &[Value],
) -> Option<Result<Value, String>> {
	match super::Subcommand::Fn(Command) {
		"getManifest" => {
			Some(super::super::Query::Manifest::Fn(Arguments).await)
		},

		"getExtensions" | "query" => {
			Some(super::super::Query::Extensions::Fn(Arguments).await)
		},

		"search" => Some(super::super::Query::Search::Fn(Arguments).await),

		"download" => Some(super::super::Query::Download::Fn(Arguments).await),

		"getTargetPlatform" => {
			Some(Ok(json!(
				Hosted::ExtensionCompatibility::TargetPlatform::Current_Target_Platform::Fn()
			)))
		},

		"getExtensionsControlManifest" => {
			Some(Ok(Gallery::API::Manifest::ControlManifest::Fn()))
		},

		"getGalleryManifest" => {
			Some(super::Product_Gallery::Fn().ok_or_else(|| {
				String::from(
					"extensionGallery:getGalleryManifest: product.json has no \
				 extensionsGallery object",
				)
			}))
		},

		"getReadme" => {
			Some(
				super::super::Asset::Asset_Text::Fn(
					Arguments,

					"getReadme",

					"README.md",
				)
				.await,
			)
		},

		"getChangelog" => {
			Some(
				super::super::Asset::Asset_Text::Fn(
					Arguments,

					"getChangelog",

					"CHANGELOG.md",
				)
				.await,
			)
		},

		"getAsset" => Some(super::super::Asset::Asset_Get::Fn(Arguments).await),

		"getAssetUri" => Some(super::super::Asset::Asset_URI::Fn(Arguments)),

		"reportStatistic" | "reportStatistics" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Gallery:ReportStatistic",
				),
			))
		},

		"getStatistics" => {
			Some(Err(String::from(
				"extensionGallery:getStatistics: statistics are not exposed by \
			 the Open VSX gallery; reportStatistic is a best-effort no-op \
			 (aligned with the Rest gallery substitute)",
			)))
		},

		_ => None,
	}
}

use serde_json::{Value, json};

use crate::ExtensionManagement::Gallery;
