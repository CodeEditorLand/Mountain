//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Parameters::Buffer::Bytes: byte-vector reader

/// Returns the bytes at object field `Key` or positional index `Index`.
pub fn Fn(Params: &Value, Key: &str, Index: usize) -> Vec<u8> {
	super::Byte_Value::Fn(super::super::Field::At::Fn(Params, Key, Index))
}

use serde_json::Value;
