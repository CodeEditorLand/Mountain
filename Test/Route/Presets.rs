//! # LibraryMountain::Test::Route::Presets: category router

#[path = "Presets/Defaults_To_Sidecar.rs"]
pub mod Defaults_To_Sidecar;

#[path = "Presets/Every_Existing_Profile_Maps_To_A_Valid_Preset.rs"]
pub mod Every_Existing_Profile_Maps_To_A_Valid_Preset;

#[path = "Presets/Every_Overlay_Is_Preserved.rs"]
pub mod Every_Overlay_Is_Preserved;

#[path = "Presets/From_Pairs_Applies_Field_Overrides.rs"]
pub mod From_Pairs_Applies_Field_Overrides;

#[path = "Presets/Invalid_Combinations_Name_The_Field.rs"]
pub mod Invalid_Combinations_Name_The_Field;

#[path = "Presets/Presets_All_Validate.rs"]
pub mod Presets_All_Validate;

#[path = "Presets/Server_Args_And_URL.rs"]
pub mod Server_Args_And_URL;

#[path = "Presets/Unknown_Env_Values_Name_The_Field.rs"]
pub mod Unknown_Env_Values_Name_The_Field;
