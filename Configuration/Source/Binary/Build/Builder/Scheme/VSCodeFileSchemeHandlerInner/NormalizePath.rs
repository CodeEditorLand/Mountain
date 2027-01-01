//! # LibraryMountain::Binary::Build::Builder::Scheme::VSCodeFileSchemeHandlerInner::NormalizePath: path normalization
//!
//! ## Contract
//!
//! - `Fn(<FilePath>) -> String`: truncates at `?`/`#`, strips
//!   `Static/Application/out/` or `Static/Application//out/`, and remaps
//!   `Static/node_modules/` to `Static/Application/node_modules/`.
//!
//! ## Limits
//!
//! - Prefix rewrites are mutually exclusive; no filesystem access.

/// Single-pass normalization of the post-authority resource path.
///
/// 1. Truncate at the first `?` or `#` so filesystem and asset-resolver lookups
///    operate on a clean path component. Roo's runtime sourcemap-probe (`vZt`
///    in its bundle) fetches `<src>?source-map=true`, which would otherwise hit
///    the asset resolver as a literal `index.js?source-map=true` filename and
///    either 404 or fall through to the SPA-fallback `index.html`. With the
///    strip, `index.js?source-map=true` becomes `index.js`.
/// 2. Strip the `Static/Application/out/` or `Static/Application//out/` prefix
///    when present - our assets live at `Static/Application/vs/`, not under
///    `Static/Application/out/`.
/// 3. Remap `Static/node_modules/` to `Static/Application/node_modules/`. VS
///    Code's `nodeModulesPath = 'vs/../../node_modules'` resolves `../../` from
///    `Static/Application/vs/` up to `Static/`; the browser canonicalizes this
///    to `Static/node_modules/`, but our files live at
///    `Static/Application/node_modules/`.
///
/// The prefixes are mutually exclusive, so one nested `match` applies the
/// rewrite.
pub(super) fn Fn(FilePath: &str) -> String {
	let WithoutQuery = match FilePath.find(['?', '#']) {
		Some(Index) => &FilePath[..Index],

		None => FilePath,
	};

	match WithoutQuery.strip_prefix("Static/Application//out/") {
		Some(Rest) => {
			format!("Static/Application/{}", Rest)
		},

		_ => {
			match WithoutQuery.strip_prefix("Static/Application/out/") {
				Some(Rest) => {
					format!("Static/Application/{}", Rest)
				},

				_ => {
					match WithoutQuery.strip_prefix("Static/node_modules/") {
						Some(Rest) => {
							format!("Static/Application/node_modules/{}", Rest)
						},

						_ => WithoutQuery.to_string(),
					}
				},
			}
		},
	}
}
