//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Verify::Cms_SignedData: CMS/PKCS#7 SignedData verification
//!
//! ## Contract
//!
//! - `Fn(<SignatureBytes>, <SignedBytes>) -> Result<Signer,
//!   InstallError::ContractInstallError>`: parses a DER-encoded CMS
//!   `ContentInfo` carrying `SignedData`, requires a detached signature over
//!   `SignedBytes` (or an embedded `eContent` equal to `SignedBytes`), checks
//!   the `messageDigest` signed attribute against the hash of `SignedBytes`,
//!   and verifies the `SignerInfo` RSA PKCS#1 v1.5 signature over the DER
//!   `SignedAttributes` SET (or over `SignedBytes` when no signed attributes
//!   are present) against the X.509 certificates embedded in the `SignedData`.
//!   The certificate whose public key verifies the signature is returned as
//!   `Signer`.
//!
//! ## Limits
//!
//! - Verifies integrity only: no certificate-chain, trust-anchor, revocation,
//!   timestamp or policy validation is performed. A self-signed certificate
//!   embedded by an attacker verifies exactly as well as a real signer's.
//! - One `SignerInfo` only; RSA PKCS#1 v1.5 with SHA-256/384/512 only. Other
//!   digest or signature algorithms and multi-signer structures are refused
//!   with `SignatureUnsupported`.
//! - DER parsing is strict definite-length, single-byte-tag only; indefinite
//!   lengths and high-tag-number forms are rejected as `SignatureInvalid`.
//! - Signed attributes other than `messageDigest` and `contentType` are ignored
//!   after structural validation (for example `signingTime`).

/// The certificate whose key verified the CMS signature.
pub struct Signer {
	/// Subject distinguished name of the signer certificate.
	pub Subject: String,

	/// Issuer distinguished name of the signer certificate.
	pub Issuer: String,

	/// Whether the signer certificate is inside its validity window now.
	pub CertificateValid: bool,

	/// Lowercase hex SHA-256 of the signer certificate's DER bytes.
	pub CertificateSHA256: String,

	/// Whether chain material is available: the signer is self-issued (its own
	/// subject names its issuer) or the SignedData embeds a certificate whose
	/// subject distinguished name equals the signer's issuer distinguished
	/// name. `false` means no issuer certificate accompanies the signer, so a
	/// chain cannot even be attempted.
	pub IssuerCertificateEmbedded: bool,
}

/// One parsed DER tag-length-value.
struct Tlv<'a> {
	Tag: u8,

	Content: &'a [u8],

	Raw: &'a [u8],
}

// OID contents (without the 0x06 tag and length).
const OID_SIGNED_DATA: &[u8] =
	&[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x07, 0x02];

const OID_DATA: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x07, 0x01];

fn Invalid(Reason: String) -> InstallError::ContractInstallError {
	InstallError::ContractInstallError::SignatureInvalid(format!(
		"CMS/PKCS#7: {Reason}"
	))
}

/// Reads one definite-length DER TLV and returns it with the remaining input.
fn Read_Tlv<'a>(Input: &'a [u8]) -> Result<(Tlv<'a>, &'a [u8]), String> {
	let Tag =
		*Input.first().ok_or_else(|| String::from("truncated DER tag"))?;

	if Tag & 0x1F == 0x1F {
		return Err(String::from("high-tag-number DER form is not supported"));
	}

	let First =
		*Input.get(1).ok_or_else(|| String::from("truncated DER length"))?;

	let (Length, Header) = if First & 0x80 == 0 {
		(First as usize, 2usize)
	} else {
		let Count = (First & 0x7F) as usize;

		if Count == 0 || Count > 4 {
			return Err(String::from("indefinite or oversized DER length"));
		}

		if Input.len() < 2 + Count {
			return Err(String::from("truncated DER length"));
		}

		let mut Length = 0usize;

		for Index in 0..Count {
			Length = Length
				.checked_mul(256)
				.and_then(|Each| Each.checked_add(Input[2 + Index] as usize))
				.ok_or_else(|| String::from("DER length overflow"))?;
		}

		if Length < 0x80 {
			return Err(String::from("non-minimal DER length"));
		}

		(Length, 2 + Count)
	};

	let End = Header
		.checked_add(Length)
		.ok_or_else(|| String::from("DER length overflow"))?;

	if End > Input.len() {
		return Err(String::from("DER content exceeds input"));
	}

	Ok((
		Tlv { Tag, Content: &Input[Header..End], Raw: &Input[..End] },
		&Input[End..],
	))
}

/// Verifies a CMS/PKCS#7 `SignedData` signature over `SignedBytes` and returns
/// the embedded certificate that verified it.
///
/// # Errors
///
/// Returns `InstallError::ContractInstallError::SignatureInvalid` for malformed
/// DER/CMS, a wrong content type, an embedded content mismatch, a missing or
/// wrong `messageDigest`/`contentType` signed attribute, a signature that does
/// not verify under any embedded certificate, or a trailing-bytes/overflow
/// shape. Returns `InstallError::ContractInstallError::SignatureUnsupported`
/// for multiple signers or a digest/signature algorithm other than RSA PKCS#1
/// v1.5 with SHA-256/384/512.
pub fn Fn(
	SignatureBytes: &[u8],

	SignedBytes: &[u8],
) -> Result<Signer, InstallError::ContractInstallError> {
	let (ContentInfo, Trailing) = Read_Tlv(SignatureBytes).map_err(Invalid)?;

	if !Trailing.is_empty() {
		return Err(Invalid(String::from("trailing bytes after ContentInfo")));
	}

	if ContentInfo.Tag != 0x30 {
		return Err(Invalid(String::from("ContentInfo is not a SEQUENCE")));
	}

	let (ContentType, Rest) = Read_Tlv(ContentInfo.Content).map_err(Invalid)?;

	if ContentType.Tag != 0x06 || ContentType.Content != OID_SIGNED_DATA {
		return Err(Invalid(String::from(
			"ContentInfo contentType is not id-signedData",
		)));
	}

	let (Explicit, Rest) = Read_Tlv(Rest).map_err(Invalid)?;

	if !Rest.is_empty() || Explicit.Tag != 0xA0 {
		return Err(Invalid(String::from(
			"ContentInfo content is not [0] EXPLICIT SignedData",
		)));
	}

	let (SignedData, Rest) = Read_Tlv(Explicit.Content).map_err(Invalid)?;

	if !Rest.is_empty() || SignedData.Tag != 0x30 {
		return Err(Invalid(String::from("SignedData is not a SEQUENCE")));
	}

	let (Version, Rest) = Read_Tlv(SignedData.Content).map_err(Invalid)?;

	if Version.Tag != 0x02 {
		return Err(Invalid(String::from(
			"SignedData.version is not an INTEGER",
		)));
	}

	let (DigestAlgorithms, Rest) = Read_Tlv(Rest).map_err(Invalid)?;

	if DigestAlgorithms.Tag != 0x31 {
		return Err(Invalid(String::from(
			"SignedData.digestAlgorithms is not a SET",
		)));
	}

	let (Encapsulated, mut Fields) = Read_Tlv(Rest).map_err(Invalid)?;

	if Encapsulated.Tag != 0x30 {
		return Err(Invalid(String::from(
			"SignedData.encapContentInfo is not a SEQUENCE",
		)));
	}

	let (EncapsulatedType, EncapsulatedRest) =
		Read_Tlv(Encapsulated.Content).map_err(Invalid)?;

	if EncapsulatedType.Tag != 0x06 || EncapsulatedType.Content != OID_DATA {
		return Err(Invalid(String::from(
			"encapContentInfo.eContentType is not id-data",
		)));
	}

	if !EncapsulatedRest.is_empty() {
		let (Embedded, Rest) = Read_Tlv(EncapsulatedRest).map_err(Invalid)?;

		if !Rest.is_empty() || Embedded.Tag != 0xA0 {
			return Err(Invalid(String::from(
				"unexpected encapContentInfo field",
			)));
		}

		let (Octets, Rest) = Read_Tlv(Embedded.Content).map_err(Invalid)?;

		if !Rest.is_empty() || Octets.Tag != 0x04 {
			return Err(Invalid(String::from(
				"eContent is not an OCTET STRING",
			)));
		}

		if Octets.Content != SignedBytes {
			return Err(Invalid(String::from(
				"embedded eContent differs from the signed manifest bytes",
			)));
		}
	}

	let mut Certificates: Option<&[u8]> = None;

	let mut SignerInfos: Option<&[u8]> = None;

	while !Fields.is_empty() {
		let (Field, Rest) = Read_Tlv(Fields).map_err(Invalid)?;

		match Field.Tag {
			0xA0 => {
				if Certificates.is_none() {
					Certificates = Some(Field.Content);
				}
			},

			0xA1 => {},

			0x31 => {
				SignerInfos = Some(Field.Content);

				if !Rest.is_empty() {
					return Err(Invalid(String::from(
						"fields follow SignedData.signerInfos",
					)));
				}
			},

			Other => {
				return Err(Invalid(format!(
					"unexpected SignedData field tag 0x{Other:02X}"
				)));
			},
		}

		Fields = Rest;
	}

	let Certificates = Certificates.ok_or_else(|| {
		Invalid(String::from("SignedData carries no certificates"))
	})?;

	let SignerInfos = SignerInfos.ok_or_else(|| {
		Invalid(String::from("SignedData carries no signerInfos"))
	})?;

	let (SignerInfo, OtherSigners) = Read_Tlv(SignerInfos).map_err(Invalid)?;

	if !OtherSigners.is_empty() {
		return Err(InstallError::ContractInstallError::SignatureUnsupported(
			String::from(
				"CMS SignedData with more than one SignerInfo is not verified",
			),
		));
	}

	if SignerInfo.Tag != 0x30 {
		return Err(Invalid(String::from("SignerInfo is not a SEQUENCE")));
	}

	let (SignerVersion, Rest) =
		Read_Tlv(SignerInfo.Content).map_err(Invalid)?;

	if SignerVersion.Tag != 0x02 {
		return Err(Invalid(String::from(
			"SignerInfo.version is not an INTEGER",
		)));
	}

	let (SignerIdentifier, Rest) = Read_Tlv(Rest).map_err(Invalid)?;

	if SignerIdentifier.Tag != 0x30 && SignerIdentifier.Tag != 0x80 {
		return Err(Invalid(String::from(
			"SignerInfo.sid is neither issuerAndSerialNumber nor [0] subjectKeyIdentifier",
		)));
	}

	let (DigestIdentifier, mut Fields) = Read_Tlv(Rest).map_err(Invalid)?;

	if DigestIdentifier.Tag != 0x30 {
		return Err(Invalid(String::from(
			"SignerInfo.digestAlgorithm is not a SEQUENCE",
		)));
	}

	let (DigestOID, DigestRest) =
		Read_Tlv(DigestIdentifier.Content).map_err(Invalid)?;

	if DigestOID.Tag != 0x06 || !DigestRest.is_empty() {
		return Err(Invalid(String::from(
			"SignerInfo.digestAlgorithm has no single OID",
		)));
	}

	let (HashAlgorithm, SignatureAlgorithm, ExpectedSignatureOID) = if DigestOID
		.Content
		== {
			let Eliminated: &[u8] =
				&[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01];

			Eliminated
		} {
		(&ring::digest::SHA256, &ring::signature::RSA_PKCS1_2048_8192_SHA256, {
			let Eliminated: &[u8] =
				&[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x0B];

			Eliminated
		})
	} else if DigestOID.Content == {
		let Eliminated: &[u8] =
			&[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x02];

		Eliminated
	} {
		(&ring::digest::SHA384, &ring::signature::RSA_PKCS1_2048_8192_SHA384, {
			let Eliminated: &[u8] =
				&[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x0C];

			Eliminated
		})
	} else if DigestOID.Content == {
		let Eliminated: &[u8] =
			&[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x03];

		Eliminated
	} {
		(&ring::digest::SHA512, &ring::signature::RSA_PKCS1_2048_8192_SHA512, {
			let Eliminated: &[u8] =
				&[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x0D];

			Eliminated
		})
	} else {
		return Err(InstallError::ContractInstallError::SignatureUnsupported(
			format!(
				"CMS digest algorithm OID 0x{} (only SHA-256/384/512 are verified)",
				Hosted::Hex::Fn(DigestOID.Content)
			),
		));
	};

	let SignedAttrs = if Fields.first().copied() == Some(0xA0) {
		let (Attrs, Rest) = Read_Tlv(Fields).map_err(Invalid)?;

		Fields = Rest;

		Some(Attrs)
	} else {
		None
	};

	let (SignatureIdentifier, Remaining) = Read_Tlv(Fields).map_err(Invalid)?;

	if SignatureIdentifier.Tag != 0x30 {
		return Err(Invalid(String::from(
			"SignerInfo.signatureAlgorithm is not a SEQUENCE",
		)));
	}

	let (SignatureOID, _Parameters) =
		Read_Tlv(SignatureIdentifier.Content).map_err(Invalid)?;

	if SignatureOID.Tag != 0x06 {
		return Err(Invalid(String::from(
			"SignerInfo.signatureAlgorithm has no OID",
		)));
	}

	if SignatureOID.Content != {
		let Eliminated: &[u8] =
			&[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x01];

		Eliminated
	} && SignatureOID.Content != ExpectedSignatureOID
	{
		return Err(InstallError::ContractInstallError::SignatureUnsupported(
			format!(
				"CMS signature algorithm OID 0x{} (only RSA PKCS#1 v1.5 is verified)",
				Hosted::Hex::Fn(SignatureOID.Content)
			),
		));
	}

	let (SignatureValue, Rest) = Read_Tlv(Remaining).map_err(Invalid)?;

	if SignatureValue.Tag != 0x04 {
		return Err(Invalid(String::from(
			"SignerInfo.signature is not an OCTET STRING",
		)));
	}

	// Optional unsignedAttrs [1] may follow; anything else is malformed.
	if !Rest.is_empty() {
		let (Unsigned, Trailing) = Read_Tlv(Rest).map_err(Invalid)?;

		if Unsigned.Tag != 0xA1 || !Trailing.is_empty() {
			return Err(Invalid(String::from(
				"unexpected fields after SignerInfo.signature",
			)));
		}
	}

	let MessageToVerify: Vec<u8>;

	if let Some(Attrs) = &SignedAttrs {
		let mut MessageDigest: Option<&[u8]> = None;

		let mut DeclaredContentType: Option<&[u8]> = None;

		let mut Cursor = Attrs.Content;

		while !Cursor.is_empty() {
			let (Attribute, Rest) = Read_Tlv(Cursor).map_err(Invalid)?;

			Cursor = Rest;

			if Attribute.Tag != 0x30 {
				return Err(Invalid(String::from(
					"signed attribute is not a SEQUENCE",
				)));
			}

			let (AttributeType, Values) =
				Read_Tlv(Attribute.Content).map_err(Invalid)?;

			if AttributeType.Tag != 0x06 {
				return Err(Invalid(String::from(
					"signed attribute type is not an OID",
				)));
			}

			let (AttributeValues, ValuesRest) =
				Read_Tlv(Values).map_err(Invalid)?;

			if !ValuesRest.is_empty() || AttributeValues.Tag != 0x31 {
				return Err(Invalid(String::from(
					"signed attribute values are not a single SET",
				)));
			}

			let (FirstValue, _MoreValues) =
				Read_Tlv(AttributeValues.Content).map_err(Invalid)?;

			if AttributeType.Content == {
				let Eliminated: &[u8] =
					&[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x09, 0x04];

				Eliminated
			} {
				if FirstValue.Tag != 0x04 {
					return Err(Invalid(String::from(
						"messageDigest attribute is not an OCTET STRING",
					)));
				}

				if MessageDigest.is_some() {
					return Err(Invalid(String::from(
						"duplicate messageDigest attribute",
					)));
				}

				MessageDigest = Some(FirstValue.Content);
			} else if AttributeType.Content == {
				let Eliminated: &[u8] =
					&[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x09, 0x03];

				Eliminated
			} {
				if FirstValue.Tag != 0x06 {
					return Err(Invalid(String::from(
						"contentType attribute is not an OID",
					)));
				}

				DeclaredContentType = Some(FirstValue.Content);
			}
		}

		let ExpectedDigest = MessageDigest.ok_or_else(|| {
			Invalid(String::from("signed attributes carry no messageDigest"))
		})?;

		if ring::digest::digest(HashAlgorithm, SignedBytes).as_ref()
			!= ExpectedDigest
		{
			return Err(Invalid(String::from(
				"messageDigest attribute does not match the signed bytes",
			)));
		}

		if let Some(Declared) = DeclaredContentType {
			if Declared != OID_DATA {
				return Err(Invalid(String::from(
					"contentType attribute is not id-data",
				)));
			}
		}

		// RFC 5652: the signature is over the DER SET OF form of the
		// attributes, so the IMPLICIT [0] tag is replaced by 0x31.
		let mut Der = Attrs.Raw.to_vec();

		Der[0] = 0x31;

		MessageToVerify = Der;
	} else {
		MessageToVerify = SignedBytes.to_vec();
	}

	let mut Cursor = Certificates;

	// Every parsable embedded certificate: its subject/issuer names and DER
	// bytes. The signer is the one whose public key verifies the signature;
	// `IssuerCertificateEmbedded` reports whether any other embedded
	// certificate names the signer's issuer as its subject (chain material).
	let mut Parsed: Vec<(
		String,
		String,
		&[u8],
		x509_parser::certificate::X509Certificate<'_>,
	)> = Vec::new();

	while !Cursor.is_empty() {
		let (Choice, Rest) = Read_Tlv(Cursor).map_err(Invalid)?;

		Cursor = Rest;

		if Choice.Tag != 0x30 {
			continue;
		}

		let Ok((CertificateRest, Certificate)) =
			x509_parser::parse_x509_certificate(Choice.Raw)
		else {
			continue;
		};

		if !CertificateRest.is_empty() {
			continue;
		}

		Parsed.push((
			Certificate.subject().to_string(),
			Certificate.issuer().to_string(),
			Choice.Raw,
			Certificate,
		));
	}

	let mut Found: Option<Signer> = None;

	for (Subject, Issuer, Raw, Certificate) in &Parsed {
		let Verified =
			ring::signature::UnparsedPublicKey::new(SignatureAlgorithm, {
				let Eliminated: &[u8] =
					&Certificate.public_key().subject_public_key.data;

				Eliminated
			})
			.verify(&MessageToVerify, SignatureValue.Content)
			.is_ok();

		if Verified {
			// Chain material is available when the signer is self-issued (it is
			// its own root candidate) or another embedded certificate names the
			// signer's issuer as its subject. Either way the root still has to
			// be anchored in trust-root data this build does not model.
			let IssuerCertificateEmbedded = Subject == Issuer
				|| Parsed.iter().any(|(OtherSubject, _, OtherRaw, _)| {
					OtherSubject == Issuer && OtherRaw != Raw
				});

			Found = Some(Signer {
				Subject: Subject.clone(),

				Issuer: Issuer.clone(),

				CertificateValid: Certificate.validity().is_valid(),

				CertificateSHA256: Hosted::Digest::Bytes::Fn(Raw),

				IssuerCertificateEmbedded,
			});

			break;
		}
	}

	Found.ok_or_else(|| {
		Invalid(String::from(
			"signature does not verify under any embedded X.509 certificate",
		))
	})
}

use crate::ExtensionManagement::VSIXInstaller::Contract::InstallError;
