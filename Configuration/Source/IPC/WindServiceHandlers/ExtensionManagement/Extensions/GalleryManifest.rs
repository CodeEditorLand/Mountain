//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::GalleryManifest: extension gallery channel family
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: async
//!   dispatcher for the `extensionGallery:*` and `extensionsGallery:*`
//!   families; the prefix is stripped and the subcommand decides:
//!   - `getManifest`: with an extension identifier, downloads the VSIX through
//!     `ExtensionManagement::Gallery::Download_With_Options` and answers the
//!     parsed `extension/package.json` via `VSIXInstaller::ReadFullManifest`;
//!     with a local VSIX path, delegates to
//!     `Extension::ExtensionGetManifest::Fn`; with no identifier or path,
//!     answers the static `extensionsGallery` object from the application
//!     root's `product.json`;
//!   - `getExtensions` / `query`: identifier list (array, strings or identifier
//!     envelopes) through `Gallery::Query_Latest_Options` for multiple ids and
//!     `Gallery::Query_With_Options` for one, forwarding `targetPlatform` and
//!     `Query_Options`;
//!   - `search`: `Gallery::Search_With_Options` with the workbench's positional
//!     `[text, pageSize, offset, ...]` shape or one options object;
//!   - `download`: `Gallery::Download_With_Options`;
//!   - `getTargetPlatform`:
//!     `Hosted::ExtensionCompatibility::TargetPlatform::Current_Target_Platform::Fn()`;
//!   - `getExtensionsControlManifest`: `Gallery::ControlManifest()`;
//!   - `getGalleryManifest`: the static `extensionsGallery` product object;
//!   - `getReadme` / `getChangelog`: fetch `README.md` / `CHANGELOG.md` from
//!     the gallery asset endpoint (the product's `extensionsGallery.
//!     resourceUrlTemplate` when configured, else the Open VSX
//!     `{service}/{publisher}/{name}/{version}/file/{path}` layout) and answer
//!     the text;
//!   - `getAsset` / `getAssetUri`: fetch (or answer the URL of) one asset path
//!     named by `path`/`assetPath`/`file` on the first object (with an optional
//!     object `version`) or by the positional `[identifier, path]` /
//!     `[identifier, version, path]` shape;
//!   - `reportStatistic` / `reportStatistics`: best-effort no-op (`null`),
//!     aligned with the Rest gallery substitute;
//!   - `getStatistics`: explicit error because Open VSX exposes no statistics
//!     endpoint;
//!   - unknown subcommands return `None`.
//! - `MUST` forward `productVersion`/`preRelease`/`compatible` options through
//!   `Gallery::Query_Options::From_Args`.
//!
//! ## Limits
//!
//! - `getManifest` for a gallery identifier downloads the VSIX into
//!   `<FiddeeRoot>/cache/extensions/` before reading the manifest; it does not
//!   fetch the manifest asset directly from the registry.
//! - Readme/changelog/asset fetches read the registry file through the
//!   configured resource template; they do not read the downloaded VSIX and do
//!   not cache. `reportStatistic` is a no-op (no telemetry is sent) and
//!   `getStatistics` refuses with an explicit error; per-asset requests with no
//!   `path` also refuse with an explicit error.
//! - `getManifest`/`getGalleryManifest` refuse with an error naming the missing
//!   configuration when `product.json` has no `extensionsGallery` object.
//! - The static gallery object is read from `product.json`; the process-local
//!   `extensionGalleryManifest` store is not consulted.

pub mod Contract;

pub mod Asset;

pub mod Parse;

pub mod Query;

#[cfg(test)]
mod Test {
	/// The gallery dispatcher answers the target platform and control manifest
	/// under both prefixes, refuses unknown commands, and names the missing
	/// product gallery when `getManifest` has no configuration.
	#[tokio::test]
	async fn gallery_route_answers_platform_and_control_manifest() {
		let Platform = Route("extensionGallery:getTargetPlatform", &[])
			.await
			.expect("known command")
			.expect("target platform");

		assert!(
			Platform.as_str().is_some_and(|Text| !Text.is_empty()),
			"{Platform}"
		);

		let Control =
			Route("extensionsGallery:getExtensionsControlManifest", &[])
				.await
				.expect("known command")
				.expect("control manifest");

		assert!(Control.is_object(), "{Control}");

		assert!(Route("extensionGallery:unknown", &[]).await.is_none());

		let Error = Route("extensionGallery:getManifest", &[])
			.await
			.expect("known command")
			.expect_err("no product gallery");

		assert!(
			Error.contains("product.json has no extensionsGallery object"),
			"{Error}"
		);
	}

	use super::Contract::Route::Fn as Route;
}
