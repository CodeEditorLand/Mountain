//! # LibraryMountain::Environment::Language::LocalizationProvider: `Localization::WorkbenchLocalization` over live host state
//!
//! ## Contract
//!
//! - Implements `Common::Localization::WorkbenchLocalization` for
//!   `MountainEnvironment` on top of
//!   `ApplicationState.Feature.MainThread.Services.LocalizationBundles` (bundle
//!   key -> `{ uri, contents, registeredAt }`), the active locale from
//!   `Environment::Values::EnvironmentValues::GetLanguage` and the extension
//!   `l10n` directories resolved through
//!   `ExtensionManagement::ContractExtensionManagement::GetExtension`.
//! - `RegisterLocalizationBundle` stores `{ uri, contents, registeredAt }`
//!   under the bundle URI (or `default` when the bundle has no URI).
//! - `GetBundle` answers from the registry (trying `BundleID/Locale`, then
//!   `BundleID`, then `default`); when nothing is registered it resolves the
//!   extension's `l10n/bundle.l10n.<locale>.json` (then `bundle.l10n.json`),
//!   parses it and returns the object; a missing bundle is `{}` and a malformed
//!   bundle is `SerializationError`.
//! - `Translate` looks `Key` up in the bundle, substitutes `{0}`, `{1}`, ...
//!   with `Args` through `Common::Localization::Resolver::Substitute_Arguments`
//!   (unknown/out-of-range placeholders stay verbatim) and falls back to the
//!   key itself when the bundle has no entry.
//! - `GetURI` returns the registered bundle URI, or the extension's
//!   `l10n/bundle.l10n.json` file URL when present, or `None`.
//! - `GetLocale` returns the active language identifier from `GetLanguage`
//!   (`locale` configuration, then
//!   `VSCODE_NLS_CONFIG`/`VSLANG`/`LC_ALL`/`LANG`, normalized, then `en`);
//!   `GetLocales` returns `en` plus the active locale and every locale-looking
//!   suffix of a registered bundle key.
//! - `OnDidChangeLocale` records its `ListenerHandle` through
//!   `SubscriptionProvider` under `l10n.onDidChangeLocale`.
//! - Refuses an invalid URI with `InvalidArgument` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not discover locale packs installed outside registered bundles and
//!   extension `l10n` directories; `GetLocales` labels come from
//!   `Common::Localization::Resolver::Locale_Label` (the generated locale
//!   registry) and unknown identifiers fall back to the identifier itself.
//! - `Translate` does not validate placeholders or plural forms: arguments are
//!   substituted verbatim in a single pass (`{0}`, `{1}`, ...); out-of-range or
//!   non-numeric placeholders are left verbatim and substituted arguments are
//!   not rescanned, so an argument containing `{1}` is not expanded again.
//!   Missing keys echo the key.
//! - Bundle lookups by extension id use the scanned extension's
//!   `ExtensionLocation`; an unreadable bundle file yields `{}`.
//! - `OnDidChangeLocale` records its listener handle in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only and delivers
//!   nothing; locale-change delivery is out-of-band.

#[async_trait]
impl Localization::WorkbenchLocalization for MountainEnvironment {
	/// Returns the registered bundle, or the extension's `l10n` file when one
	/// exists.
	async fn GetBundle(
		&self,

		BundleID: String,

		Locale: Option<String>,
	) -> Result<Value, Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let mut Candidates = Vec::new();

		if let Some(Locale) = &Locale {
			Candidates.push(format!("{}/{}", BundleID, Locale));
		}

		Candidates.push(BundleID.clone());

		Candidates.push("default".to_string());

		for Key in Candidates {
			let Some(Entry) = State.LocalizationBundles.Get(&Key) else {
				continue;
			};

			if let Some(Contents) = Entry.get("contents") {
				return Ok(Contents.clone());
			}
		}

		let Active = match Locale {
			Some(Locale) => Locale,

			None => {
				self.GetLanguage().await.unwrap_or_else(|_| "en".to_string())
			},
		};

		match ReadExtensionBundle::Fn(self, &BundleID, &Active).await? {
			Some(Bundle) => Ok(Bundle),

			None => Ok(json!({})),
		}
	}

	/// Translates `Key` in the bundle and substitutes `Args`.
	async fn Translate(
		&self,

		BundleID: String,

		Key: String,

		Args: Vec<String>,
	) -> Result<String, Error_Common::ErrorCommon> {
		let Bundle = self.GetBundle(BundleID, None).await?;

		let Some(Template) = Bundle.get(&Key).and_then(Value::as_str) else {
			return Ok(Key);
		};

		Ok(Common::Localization::Resolver::Substitute_Arguments(
			Template, &Args,
		))
	}

	/// Returns the bundle URI, or `None` when the bundle has no file.
	async fn GetURI(
		&self,

		BundleID: String,
	) -> Result<Option<Url>, Error_Common::ErrorCommon> {
		if let Some(Entry) =
			(&self.ApplicationState.Feature.MainThread.Services)
				.LocalizationBundles
				.Get(&BundleID)
		{
			if let Some(URI) = Entry.get("uri").and_then(Value::as_str) {
				if URI.is_empty() {
					return Ok(None);
				}

				return Ok(Url::parse(URI).ok());
			}
		}

		let Extension = match self.GetExtension(BundleID).await {
			Ok(Some(Extension)) => Extension,

			Ok(None) => return Ok(None),

			Err(Error) => return Err(Error),
		};

		let Location = ExtensionLocation::Fn(&Extension);

		if Location.is_empty() {
			return Ok(None);
		}

		let Path =
			Common::Localization::Resolver::Localization_Default_Bundle_Path(
				&crate::VSCode::base::common::uri::URI::file::ToPath::Fn(
					&Location,
				),
			);

		if !Path.is_file() {
			return Ok(None);
		}

		Ok(Url::from_file_path(&Path).ok())
	}

	/// Returns the active locale identifier.
	async fn GetLocale(&self) -> Result<String, Error_Common::ErrorCommon> {
		self.GetLanguage().await
	}

	/// Returns the selectable locales known to the host.
	async fn GetLocales(
		&self,
	) -> Result<
		Vec<Localization::DTO::Locale::DTOLocale>,
		Error_Common::ErrorCommon,
	> {
		let Active =
			self.GetLanguage().await.unwrap_or_else(|_| "en".to_string());

		let mut IDs = vec!["en".to_string()];

		if !Active.is_empty() && !IDs.contains(&Active) {
			IDs.push(Active);
		}

		for Locale in RegisteredLocales::Fn(
			&self.ApplicationState.Feature.MainThread.Services,
		) {
			if !IDs.contains(&Locale) {
				IDs.push(Locale);
			}
		}

		Ok(IDs
			.into_iter()
			.map(|ID| {
				Localization::DTO::Locale::DTOLocale {
					Label: Common::Localization::Resolver::Locale_Label(&ID),

					ID,
				}
			})
			.collect())
	}

	/// Registers a localization bundle under its URI (or `default`).
	async fn RegisterLocalizationBundle(
		&self,

		Bundle: Localization::DTO::Bundle::DTOBundle,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.LocalizationBundles,
			Insert(
				Bundle
					.URI
					.clone()
					.filter(|URI| !URI.is_empty())
					.unwrap_or_else(|| "default".to_string())
					.clone(),
				json!({
					"contents": Bundle.Contents,

					"registeredAt": NowMillis::Fn(),

					"uri": Bundle.URI,
				}),
			)
		);

		Ok(())
	}

	/// Subscribes to locale changes.
	async fn OnDidChangeLocale(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"l10n.onDidChangeLocale",
			ListenerHandle,
		);

		Ok(())
	}
}

/// NowMillis.
pub mod NowMillis;

/// ExtensionLocation.
pub mod ExtensionLocation;

/// ReadExtensionBundle.
pub mod ReadExtensionBundle;

/// RegisteredLocales.
pub mod RegisteredLocales;

use Common::{
	Environment::Values::EnvironmentValues as _,
	Error::Common as Error_Common,
	ExtensionManagement::ContractExtensionManagement as _,
	Localization,
};

use async_trait::async_trait;

use serde_json::{Value, json};

use url::Url;

use super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::FeaturesServiceState as ServiceState;
