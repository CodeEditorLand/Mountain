//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Write::CreateDirectory: fn

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use Common::FileSystem::DTO::{Stat, Type};
use super::super::super::Registry::{self, Registration};
use super::super::RequireWritable;
use super::super::Send;
use super::super::Stat;
use super::super::StatFromIStat;
use super::super::WriteTimeoutMilliseconds;

/// Creates `Resource`, creating missing ancestors when `Recursive`.
pub async fn Fn(
	Registration:&Registration,

	Resource:Value,

	Recursive:bool,
) -> Result<(), String> {
	RequireWritable::Fn(Registration)?;

	if !Recursive {
		return Send::Fn(
			Registration,
			"fs.mkdir",
			json!({
				"handle": Registration.Handle,
				"resource": Resource,
			}),
			WriteTimeoutMilliseconds::Const,
		)
		.await
		.map(|_| ());
	}

	let Path =
		Resource.get("path").and_then(Value::as_str).unwrap_or("").to_string();

	let Segments:Vec<&str> =
		Path.split('/').filter(|Segment| !Segment.is_empty()).collect();

	if Segments.is_empty() {
		return Send::Fn(
			Registration,
			"fs.mkdir",
			json!({
				"handle": Registration.Handle,
				"resource": Resource,
			}),
			WriteTimeoutMilliseconds::Const,
		)
		.await
		.map(|_| ());
	}

	let LeadingSlash = Path.starts_with('/');

	let mut Prefix = String::new();

	for Segment in Segments {
		if LeadingSlash || !Prefix.is_empty() {
			Prefix.push('/');
		}

		Prefix.push_str(Segment);

		let mut Ancestor = Resource.clone();

		if let Some(Object) = Ancestor.as_object_mut() {
			Object.insert("path".to_string(), Value::String(Prefix.clone()));

			Object.insert("query".to_string(), Value::String(String::new()));

			Object.insert("fragment".to_string(), Value::String(String::new()));
		}

		if let Err(Error) = Send::Fn(
			Registration,
			"fs.mkdir",
			json!({
				"handle": Registration.Handle,
				"resource": Ancestor.clone(),
			}),
			WriteTimeoutMilliseconds::Const,
		)
		.await
		{
			// A provider may refuse an existing directory; treat it as
			// success when stat confirms the entry is a directory.
			let AlreadyDirectory = match Stat::Fn(Registration, Ancestor).await {
				Ok(Reply) => {
					match StatFromIStat::Fn(&Reply) {
						Ok(Info) => {
							Type::Bits::Struct::New(Info.FileType).IsDirectory()
						},

						Err(_) => false,
					}
				},

				Err(_) => false,
			};

			if !AlreadyDirectory {
				return Err(Error);
			}
		}
	}

	Ok(())
}
