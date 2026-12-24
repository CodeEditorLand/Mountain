//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Test::ValidatesManifestFields: ValidatesManifestFields

use crate::ExtensionManagement::VSIXInstaller::Archive::Extract::Validate_Field;


	/// Ordinary registry values pass; path and reserved shapes do not.
	#[test]
	fn validates_manifest_fields() {
		assert!(Validate_Field::Fn("name", "my-extension").is_ok());

		assert!(Validate_Field::Fn("version", "1.2.3-beta+build").is_ok());

		assert!(Validate_Field::Fn("name", "").is_err());

		assert!(Validate_Field::Fn("name", "..").is_err());

		assert!(Validate_Field::Fn("name", "../evil").is_err());

		assert!(Validate_Field::Fn("name", "a/b").is_err());

		assert!(Validate_Field::Fn("name", "a\\b").is_err());

		assert!(Validate_Field::Fn("name", "a:b").is_err());

		assert!(Validate_Field::Fn("name", "trailing.").is_err());
	}
