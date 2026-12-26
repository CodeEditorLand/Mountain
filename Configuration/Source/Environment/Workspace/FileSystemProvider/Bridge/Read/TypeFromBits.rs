//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Read::TypeFromBits: fn

/// Maps VS Code `FileType` bits to the Common elementary `Type::Enum`.
pub fn Fn(Bits:u8) -> Type::Enum {

	if Bits & Type::Bits::SymbolicLink != 0 {
		Type::Enum::SymbolicLink
	} else if Bits & Type::Bits::Directory != 0 {
		Type::Enum::Directory
	} else if Bits & Type::Bits::File != 0 {
		Type::Enum::File
	} else {
		Type::Enum::Unknown
	}
}

use base64::{Engine as _, engine::general_purpose::STANDARD};

use serde_json::{Value, json};

use Common::FileSystem::DTO::{Stat, Type};

use crate::Environment::Workspace::FileSystemProvider::Registry::{
	self,
	Registration,
};
