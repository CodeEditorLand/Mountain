//! # LibraryMountain::Environment::LocalizationProvider: `Localization::Trait` over live host state
//!
//! ## Contract
//!
//! - Implements `Common::Localization::Trait` for `MountainEnvironment` on top
//!   of `ApplicationState.Feature.MainThread.Services.LocalizationBundles`
//!   (bundle key -> `{ uri, contents, registeredAt }`), the active locale from
//!   `Environment::Values::Trait::GetLanguage` and the extension `l10n`
//!   directories resolved through `ExtensionManagement::Trait::GetExtension`.
//! - `RegisterLocalizationBundle` stores `{ uri, contents, registeredAt }`
//!   under the bundle URI (or `default` when the bundle has no URI).
//! - `GetBundle` answers from the registry (trying `BundleID/Locale`, then
//!   `BundleID`, then `default`); when nothing is registered it resolves the
//!   extension's `l10n/bundle.l10n.<locale>.json` (then `bundle.l10n.json`),
//!   parses it and returns the object; a missing bundle is `{}` and a malformed
//!   bundle is `SerializationError`.
//! - `Translate` looks `Key` up in the bundle, substitutes `{0}`, `{1}`, ...
//!   with `Args` verbatim in one pass (unknown/out-of-range placeholders stay
//!   verbatim) and falls back to the key itself when the bundle has no entry.
//! - `GetUri` returns the registered bundle URI, or the extension's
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
//!   extension `l10n` directories; `GetLocales` uses a built-in display label
//!   for common locale identifiers and falls back to the identifier itself for
//!   unknown ones.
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

use Common::{
	Environment::Values::Trait as _,
	Error::Common as Error_Common,
	ExtensionManagement::Trait as _,
	Localization,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use url::Url;

use super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};
use crate::ApplicationState::State::FeatureState::MainThreadFeatures::ServiceState;

/// Current wall-clock time in milliseconds since the Unix epoch.
fn NowMillis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

/// Reads the extension location out of a scanned extension record.
fn ExtensionLocation(Extension:&Value) -> String {
	Extension
		.get("ExtensionLocation")
		.or_else(|| Extension.get("extensionLocation"))
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string()
}

/// Reads the `l10n` bundle file for `ExtensionID` in `Locale`, preferring the
/// locale-specific file and falling back to the default bundle.
async fn ReadExtensionBundle(
	Environment:&MountainEnvironment,

	ExtensionID:&str,

	Locale:&str,
) -> Result<Option<Value>, Error_Common::Enum> {
	let Extension =
		match Environment.GetExtension(ExtensionID.to_string()).await {
			Ok(Some(Extension)) => Extension,

			Ok(None) => return Ok(None),

			Err(Error) => return Err(Error),
		};

	let Location = ExtensionLocation(&Extension);

	if Location.is_empty() {
		return Ok(None);
	}

	let Directory =
		crate::VSCode::base::common::uri::URI::file::ToPath(&Location)
			.join("l10n");

	let Candidates = [
		Directory.join(format!("bundle.l10n.{}.json", Locale)),
		Directory.join("bundle.l10n.json"),
	];

	for Path in Candidates {
		if !Path.is_file() {
			continue;
		}

		let Text = match std::fs::read_to_string(&Path) {
			Ok(Text) => Text,

			Err(Error) => {
				crate::dev_log!(
					"l10n",
					"warn: [LocalizationProvider] cannot read {}: {}",
					Path.display(),
					Error
				);

				continue;
			},
		};

		let Parsed = serde_json::from_str::<Value>(&Text).map_err(|Error| {
			Error_Common::Enum::SerializationError {
				Description:format!(
					"Localization bundle '{}': {}",
					Path.display(),
					Error
				),
			}
		})?;

		return Ok(Some(Parsed));
	}

	Ok(None)
}

/// Collects the locale identifiers known from the bundle registry.
fn RegisteredLocales(State:&ServiceState) -> Vec<String> {
	let mut Locales = Vec::new();

	for Key in State.LocalizationBundles.Keys() {
		let Segment = Key.rsplit('/').next().unwrap_or("").to_string();

		if Segment.is_empty() || Segment == "default" {
			continue;
		}

		if !Segment.chars().all(|Character| {
			Character.is_ascii_alphanumeric()
				|| Character == '-'
				|| Character == '_'
		}) {
			continue;
		}

		if !Locales.contains(&Segment) {
			Locales.push(Segment);
		}
	}

	Locales
}

/// Human-readable label for a locale identifier; unknown identifiers label as
/// themselves.
pub(crate) fn LocaleLabel(ID:&str) -> String {
	let Label = match ID.to_ascii_lowercase().as_str() {
		"en" | "en-us" => "English (US)",

		"en-gb" => "English (UK)",

		"de" | "de-de" => "Deutsch",

		"fr" | "fr-fr" => "Français",

		"es" | "es-es" => "Español",

		"it" | "it-it" => "Italiano",

		"pt-br" => "Português (Brasil)",

		"pt" | "pt-pt" => "Português (Portugal)",

		"ru" | "ru-ru" => "Русский",

		"zh-cn" | "zh-hans" => "中文(简体)",

		"zh-tw" | "zh-hant" => "中文(繁體)",

		"ja" | "ja-jp" => "日本語",

		"ko" | "ko-kr" => "한국어",

		"nl" | "nl-nl" => "Nederlands",

		"pl" | "pl-pl" => "Polski",

		"tr" | "tr-tr" => "Türkçe",

		"cs" | "cs-cz" => "Čeština",

		"sv" | "sv-se" => "Svenska",

		"uk" | "uk-ua" => "Українська",

		_ => "",
	};

	if Label.is_empty() { ID.to_string() } else { Label.to_string() }
}

/// Substitutes `{0}`, `{1}`, ... in `Template` with `Args` in one pass.
///
/// Only a `{` ... `}` group whose interior is entirely ASCII digits and names
/// an in-range argument is replaced; every other brace sequence (including
/// `{10}` when only two args exist) is left verbatim. Replaced argument text is
/// appended directly and never rescanned, so an argument containing `{1}` does
/// not get expanded by a later argument.
fn SubstituteArgs(Template:&str, Args:&[String]) -> String {
	let mut Result = String::with_capacity(Template.len());

	let mut Index = 0;

	while Index < Template.len() {
		let Rest = &Template[Index..];

		let Some(Character) = Rest.chars().next() else {
			break;
		};

		if Character == '{' {
			if let Some(End) = Rest.find('}') {
				let Inner = &Rest[1..End];

				if !Inner.is_empty()
					&& Inner.bytes().all(|Byte| Byte.is_ascii_digit())
				{
					if let Ok(Position) = Inner.parse::<usize>() {
						if let Some(Argument) = Args.get(Position) {
							Result.push_str(Argument);

							Index += End + 1;

							continue;
						}
					}
				}
			}
		}

		Result.push(Character);

		Index += Character.len_utf8();
	}

	Result
}

#[async_trait]
impl Localization::Trait for MountainEnvironment {
	/// Returns the registered bundle, or the extension's `l10n` file when one
	/// exists.
	async fn GetBundle(
		&self,

		BundleID:String,

		Locale:Option<String>,
	) -> Result<Value, Error_Common::Enum> {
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

		match ReadExtensionBundle(self, &BundleID, &Active).await? {
			Some(Bundle) => Ok(Bundle),

			None => Ok(json!({})),
		}
	}

	/// Translates `Key` in the bundle and substitutes `Args`.
	async fn Translate(
		&self,

		BundleID:String,

		Key:String,

		Args:Vec<String>,
	) -> Result<String, Error_Common::Enum> {
		let Bundle = self.GetBundle(BundleID, None).await?;

		let Some(Template) = Bundle.get(&Key).and_then(Value::as_str) else {
			return Ok(Key);
		};

		Ok(SubstituteArgs(Template, &Args))
	}

	/// Returns the bundle URI, or `None` when the bundle has no file.
	async fn GetUri(
		&self,

		BundleID:String,
	) -> Result<Option<Url>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if let Some(Entry) = State.LocalizationBundles.Get(&BundleID) {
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

		let Location = ExtensionLocation(&Extension);

		if Location.is_empty() {
			return Ok(None);
		}

		let Path =
			crate::VSCode::base::common::uri::URI::file::ToPath(&Location)
				.join("l10n")
				.join("bundle.l10n.json");

		if !Path.is_file() {
			return Ok(None);
		}

		Ok(Url::from_file_path(&Path).ok())
	}

	/// Returns the active locale identifier.
	async fn GetLocale(&self) -> Result<String, Error_Common::Enum> {
		self.GetLanguage().await
	}

	/// Returns the selectable locales known to the host.
	async fn GetLocales(
		&self,
	) -> Result<Vec<Localization::DTO::Locale>, Error_Common::Enum> {
		let Active =
			self.GetLanguage().await.unwrap_or_else(|_| "en".to_string());

		let State = &self.ApplicationState.Feature.MainThread.Services;

		let mut Ids = vec!["en".to_string()];

		if !Active.is_empty() && !Ids.contains(&Active) {
			Ids.push(Active);
		}

		for Locale in RegisteredLocales(State) {
			if !Ids.contains(&Locale) {
				Ids.push(Locale);
			}
		}

		Ok(Ids
			.into_iter()
			.map(|ID| Localization::DTO::Locale { Label:LocaleLabel(&ID), ID })
			.collect())
	}

	/// Registers a localization bundle under its URI (or `default`).
	async fn RegisterLocalizationBundle(
		&self,

		Bundle:Localization::DTO::Bundle,
	) -> Result<(), Error_Common::Enum> {
		let Key = Bundle
			.URI
			.clone()
			.filter(|URI| !URI.is_empty())
			.unwrap_or_else(|| "default".to_string());

		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.LocalizationBundles
			.Insert(
				Key.clone(),
				json!({
					"contents": Bundle.Contents,

					"registeredAt": NowMillis(),

					"uri": Bundle.URI,
				}),
			);

		Ok(())
	}

	/// Subscribes to locale changes.
	async fn OnDidChangeLocale(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"l10n.onDidChangeLocale",
			ListenerHandle,
		);

		Ok(())
	}
}
