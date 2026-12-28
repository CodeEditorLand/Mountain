//! # LibraryMountain::Environment::Language::LocalizationProvider::LocaleLabel: fn

/// Human-readable label for a locale identifier; unknown identifiers label as
/// themselves. The aliases and labels are the generated typed projection
/// `Common::Generated::NLS::Locales::LOCALE_LABELS`, derived by
/// `Maintain Tools NLS` from the upstream `build/lib/i18n.ts` registry and the
/// authored `Common::Localization::LocaleLabels` rows.
pub(crate) fn Fn(ID:&str) -> String {
	match Common::Generated::NLS::Locales::Find_Locale_Label(ID) {
		Some(Label) => Label.to_string(),

		None => ID.to_string(),
	}
}

#[cfg(test)]
mod Tests {
	#[test]
	fn Known_Locales_Label_And_Unknown_Locales_Echo_Themselves() {
		assert_eq!(super::Fn("de"), "Deutsch");

		assert_eq!(super::Fn("PT-BR"), "Português (Brasil)");

		assert_eq!(super::Fn("hi"), "हिन्दी");

		assert_eq!(super::Fn("vi"), "Tiếng Việt");

		assert_eq!(super::Fn("xx-unknown"), "xx-unknown");
	}
}
