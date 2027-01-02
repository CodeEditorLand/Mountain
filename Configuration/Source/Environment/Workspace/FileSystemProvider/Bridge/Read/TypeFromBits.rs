//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Read::TypeFromBits: maps VS Code `FileType` bits to the Common elementary `Type::ContractDTOEnum`

/// Maps VS Code `FileType` bits to the Common elementary
/// `Type::ContractDTOEnum`.
pub fn Fn(Bits: u8) -> Type::ContractDTOEnum {
	if Bits & Type::Bits::SymbolicLink != 0 {
		Type::ContractDTOEnum::SymbolicLink
	} else if Bits & Type::Bits::Directory != 0 {
		Type::ContractDTOEnum::Directory
	} else if Bits & Type::Bits::File != 0 {
		Type::ContractDTOEnum::File
	} else {
		Type::ContractDTOEnum::Unknown
	}
}

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use Common::FileSystem::DTO::{Stat, Type};

use crate::Environment::Workspace::FileSystemProvider::Registry::{
	self,
	Registration,
};
