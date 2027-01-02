//! # LibraryMountain::Environment::Transport::StorageProvider::Contract::ImplStorageProvider: retrieves a value from either global or workspace storage

#[async_trait]
impl Storage::Provider::StorageProviderTrait for MountainEnvironment {
	/// Retrieves a value from either global or workspace storage.
	///
	/// Returns `Ok(None)` for an empty key.
	///
	/// # Errors
	///
	/// Returns `InvalidArgument` when the key exceeds 1024 bytes.
	async fn GetStorageValue(
		&self,

		IsGlobalScope: bool,

		Key: &str,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		dev_log!(
			"storage",
			"[StorageProvider] Getting value from {} scope for key: {}",
			(if IsGlobalScope { "Global" } else { "Workspace" }),
			Key
		);

		// Validate key to prevent injection or invalid storage paths
		if Key.is_empty() {
			return Ok(None);
		}

		if Key.len() > MaximumKeyBytes {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "Key".into(),
				Reason: "Key length exceeds maximum allowed length of 1024 \
				        characters"
					.into(),
			});
		}

		if IsReservedKey(Key) {
			return Ok(None);
		}

		#[cfg(not(feature = "ReactorMementos"))]
		let StorageMap = if IsGlobalScope {
			self.ApplicationState.Configuration.MementoGlobalStorage.clone()
		} else {
			self.ApplicationState.Configuration.MementoWorkSpaceStorage.clone()
		};

		#[cfg(feature = "ReactorMementos")]
		let StorageHandle = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		#[cfg(feature = "ReactorMementos")]
		let StorageMap = StorageHandle.WorkingCopy();

		if MigrateStorageMap(&StorageMap) {
			#[cfg(feature = "ReactorMementos")]
			StorageHandle.ReplaceSnapshot(&StorageMap).await;

			QueueStorageWrite(self, IsGlobalScope, StorageMap.clone());
		}

		let Stored = StorageMap.read(Key, |_, Value| Value.clone());

		match Stored {
			Some(Stored) => {
				match OpenStorageEntry(
					Key,
					&Stored,
					Hosted::Time::Now_Millis::Fn(),
				)
				.await
				{
					OpenOutcome::Value(Value) => Ok(Some(Value)),

					OpenOutcome::Expired => {
						StorageMap.remove(Key);

						#[cfg(feature = "ReactorMementos")]
						StorageHandle.ClearValue(Key).await;

						#[cfg(not(feature = "ReactorMementos"))]
						QueueStorageWrite(
							self,
							IsGlobalScope,
							StorageMap.clone(),
						);

						#[cfg(feature = "ReactorMementos")]
						QueueStorageWrite(
							self,
							IsGlobalScope,
							StorageHandle.Snapshot(),
						);

						EmitStorageChanged(
							self,
							IsGlobalScope,
							Some(Key),
							true,
							None,
						);

						Ok(None)
					},

					OpenOutcome::Omitted => Ok(None),
				}
			},

			None => Ok(None),
		}
	}

	/// Updates or deletes a value in either global or workspace storage.
	///
	/// A `None` value deletes the key. Validates the key length and the
	/// encoded value size, enforces the per-scope quota, seals a sensitive
	/// value, then queues a debounced write and emits `sky://storage/changed`.
	///
	/// # Errors
	///
	/// Returns `InvalidArgument` for an empty or overlong key, a value whose
	/// encoded JSON exceeds 10 MB, or a write that would exceed the 64 MB
	/// per-scope quota.
	async fn UpdateStorageValue(
		&self,

		IsGlobalScope: bool,

		Key: String,

		ValueToSet: Option<Value>,
	) -> Result<(), Error_Common::ErrorCommon> {
		UpdateStorageValueInternal(self, IsGlobalScope, Key, ValueToSet, None)
			.await
	}

	/// Updates or deletes a value with an optional absolute expiry timestamp.
	async fn UpdateStorageValueWithExpiry(
		&self,

		IsGlobalScope: bool,

		Key: String,

		ValueToSet: Option<Value>,

		ExpiresAtUnixMilliseconds: Option<u64>,
	) -> Result<(), Error_Common::ErrorCommon> {
		UpdateStorageValueInternal(
			self,
			IsGlobalScope,
			Key,
			ValueToSet,
			ExpiresAtUnixMilliseconds,
		)
		.await
	}

	/// Retrieves the entire storage map for a given scope.
	async fn GetAllStorage(
		&self,

		IsGlobalScope: bool,
	) -> Result<Value, Error_Common::ErrorCommon> {
		dev_log!(
			"storage-verbose",
			"[StorageProvider] Getting all values from {} scope.",
			(if IsGlobalScope { "Global" } else { "Workspace" })
		);

		#[cfg(not(feature = "ReactorMementos"))]
		let StorageMap = if IsGlobalScope {
			self.ApplicationState.Configuration.MementoGlobalStorage.clone()
		} else {
			self.ApplicationState.Configuration.MementoWorkSpaceStorage.clone()
		};

		#[cfg(feature = "ReactorMementos")]
		let StorageHandle = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		#[cfg(feature = "ReactorMementos")]
		let StorageMap = StorageHandle.WorkingCopy();

		if MigrateStorageMap(&StorageMap) {
			#[cfg(feature = "ReactorMementos")]
			StorageHandle.ReplaceSnapshot(&StorageMap).await;

			QueueStorageWrite(self, IsGlobalScope, StorageMap.clone());
		}

		// Snapshot the entries first, then open any sealed/compressed/expiring
		// envelopes. The scan closure is synchronous, so decryption cannot run
		// inside it.
		let mut Entries: Vec<(String, Value)> = Vec::new();

		// swallow-policy: justified: in-memory map scan cannot fail; the scan
		// result is informational
		let _ = StorageMap.scan::<String, ()>(.., |Key, Value| {
			if !IsReservedKey(Key) {
				Entries.push((Key.clone(), Value.clone()));
			}

			std::ops::ControlFlow::Continue(())
		});

		let mut Object = serde_json::Map::new();

		let NowMs = Hosted::Time::Now_Millis::Fn();

		let mut ExpiredKeys = Vec::new();

		for (Key, Stored) in Entries {
			match OpenStorageEntry(&Key, &Stored, NowMs).await {
				OpenOutcome::Value(Value) => {
					Object.insert(Key, Value);
				},

				OpenOutcome::Expired => {
					ExpiredKeys.push(Key);
				},

				OpenOutcome::Omitted => {},
			}
		}

		if !ExpiredKeys.is_empty() {
			for Key in &ExpiredKeys {
				#[cfg(feature = "ReactorMementos")]
				StorageHandle.ClearValue(Key.as_str()).await;

				StorageMap.remove(Key.as_str());
			}

			#[cfg(not(feature = "ReactorMementos"))]
			QueueStorageWrite(self, IsGlobalScope, StorageMap.clone());

			#[cfg(feature = "ReactorMementos")]
			QueueStorageWrite(self, IsGlobalScope, StorageHandle.Snapshot());

			for Key in &ExpiredKeys {
				EmitStorageChanged(
					self,
					IsGlobalScope,
					Some(Key.as_str()),
					true,
					None,
				);
			}
		}

		Ok(Value::Object(Object))
	}

	/// Overwrites the entire storage map for a given scope and persists it.
	///
	/// # Errors
	///
	/// Returns a serde error when `FullState` is not a JSON object of values,
	/// and `InvalidArgument` when the sealed state would exceed the 64 MB
	/// per-scope quota.
	async fn SetAllStorage(
		&self,

		IsGlobalScope: bool,

		FullState: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		dev_log!(
			"storage-verbose",
			"[StorageProvider] Setting all values for {} scope.",
			(if IsGlobalScope { "Global" } else { "Workspace" })
		);

		let mut DeserializedState: BBTreeMap<String, Value> =
			serde::Deserialize::deserialize(FullState)?;

		// Reserved metadata supplied by the caller is dropped: the provider
		// owns `$land.*`.
		DeserializedState = std::mem::take(&mut DeserializedState)
			.into_iter()
			.filter(|(Key, _)| !IsReservedKey(Key))
			.collect();

		// Validate every key and value before sealing so a refused bulk write
		// leaves the existing state untouched.
		for (Key, Value) in &DeserializedState {
			ValidateStorageKey(Key)?;

			if EncodedSize(Value) > MaximumValueBytes {
				return Err(QuotaError(
					"FullState",
					format!(
						"Value for key '{}' exceeds the maximum allowed size \
						 of 10MB",
						Key
					),
				));
			}
		}

		// Seal sensitive entries and compress large ones before they enter the
		// map. Validate the quotas before mutating anything.
		let ExistingKeys: Vec<String> =
			DeserializedState.keys().cloned().collect();

		for ExistingKey in ExistingKeys {
			if let Some(Value) = DeserializedState.remove(&ExistingKey) {
				let Stored =
					PrepareStoredValue(&ExistingKey, &Value, None).await;

				DeserializedState.insert(ExistingKey, Stored);
			}
		}

		CheckMapQuota(&DeserializedState, "FullState")?;

		#[cfg(not(feature = "ReactorMementos"))]
		let StorageMap = if IsGlobalScope {
			self.ApplicationState.Configuration.MementoGlobalStorage.clone()
		} else {
			self.ApplicationState.Configuration.MementoWorkSpaceStorage.clone()
		};

		#[cfg(feature = "ReactorMementos")]
		let StorageHandle = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		#[cfg(feature = "ReactorMementos")]
		let StorageMap = StorageHandle.WorkingCopy();

		ReplaceStorageMap(&StorageMap, &DeserializedState);

		#[cfg(feature = "ReactorMementos")]
		StorageHandle.ReplaceSnapshot(&StorageMap).await;

		QueueStorageWrite(self, IsGlobalScope, StorageMap);

		EmitStorageChanged(self, IsGlobalScope, None, false, None);

		Ok(())
	}

	/// Enumerates every readable key in one scope.
	async fn GetStorageKeys(
		&self,

		IsGlobalScope: bool,
	) -> Result<Vec<String>, Error_Common::ErrorCommon> {
		let All =
			<Self as Storage::Provider::StorageProviderTrait>::GetAllStorage(
				self,
				IsGlobalScope,
			)
			.await?;

		Ok(All
			.as_object()
			.map(|Object| Object.keys().cloned().collect::<Vec<String>>())
			.unwrap_or_default())
	}

	/// Enumerates every readable key/value pair in one scope.
	async fn GetStorageEntries(
		&self,

		IsGlobalScope: bool,
	) -> Result<
		Vec<Storage::DTO::StorageEntry::DTOStorageEntry>,
		Error_Common::ErrorCommon,
	> {
		let All =
			<Self as Storage::Provider::StorageProviderTrait>::GetAllStorage(
				self,
				IsGlobalScope,
			)
			.await?;

		Ok(All
			.as_object()
			.map(|Object| {
				Object
					.iter()
					.map(|(Key, Value)| {
						Storage::DTO::StorageEntry::DTOStorageEntry {
							Key: Key.clone(),
							Value: Value.clone(),
						}
					})
					.collect::<Vec<Storage::DTO::StorageEntry::DTOStorageEntry>>(
					)
			})
			.unwrap_or_default())
	}

	/// Changes the expiry timestamp of an existing key without rewriting its
	/// value. `None` removes the expiry.
	async fn SetStorageExpiry(
		&self,

		IsGlobalScope: bool,

		Key: String,

		ExpiresAtUnixMilliseconds: Option<u64>,
	) -> Result<(), Error_Common::ErrorCommon> {
		ValidateStorageKey(&Key)?;

		#[cfg(not(feature = "ReactorMementos"))]
		let StorageMap = if IsGlobalScope {
			self.ApplicationState.Configuration.MementoGlobalStorage.clone()
		} else {
			self.ApplicationState.Configuration.MementoWorkSpaceStorage.clone()
		};

		#[cfg(feature = "ReactorMementos")]
		let StorageHandle = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		#[cfg(feature = "ReactorMementos")]
		let StorageMap = StorageHandle.WorkingCopy();

		if MigrateStorageMap(&StorageMap) {
			#[cfg(feature = "ReactorMementos")]
			StorageHandle.ReplaceSnapshot(&StorageMap).await;

			QueueStorageWrite(self, IsGlobalScope, StorageMap.clone());
		}

		let Stored =
			match StorageMap.read(Key.as_str(), |_, Value| Value.clone()) {
				Some(Stored) => Stored,

				None => return Ok(()),
			};

		let mut Inner = Stored.clone();

		if Stored.get(ExpiryEnvelopeField).is_some() {
			match Stored.get(ExpiryValueField) {
				Some(Value) => Inner = Value.clone(),

				None => {
					return Err(Error_Common::ErrorCommon::InvalidArgument {
						ArgumentName: "Key".into(),
						Reason: format!(
							"Stored expiry envelope for '{}' has no value field",
							Key
						),
					});
				},
			}
		}

		let NewStored =
			WrapStoredValueWithExpiry(Inner, ExpiresAtUnixMilliseconds);

		CheckSingleWriteQuota(
			&StorageMap,
			&Key,
			Some(&NewStored),
			"ExpiresAtUnixMilliseconds",
		)?;

		let NewStoredForOpen = NewStored.clone();

		#[cfg(feature = "ReactorMementos")]
		StorageHandle.SetValue(Key.clone(), NewStored.clone()).await;

		// swallow-policy: justified: map insert returns the replaced storage
		// entry; not a failure
		let _ = StorageMap.insert(Key.clone(), NewStored);

		#[cfg(not(feature = "ReactorMementos"))]
		QueueStorageWrite(self, IsGlobalScope, StorageMap.clone());

		#[cfg(feature = "ReactorMementos")]
		QueueStorageWrite(self, IsGlobalScope, StorageHandle.Snapshot());

		match OpenStorageEntry(
			&Key,
			&NewStoredForOpen,
			Hosted::Time::Now_Millis::Fn(),
		)
		.await
		{
			OpenOutcome::Value(Value) => {
				EmitStorageChanged(
					self,
					IsGlobalScope,
					Some(Key.as_str()),
					false,
					Some(&Value),
				);
			},

			OpenOutcome::Expired | OpenOutcome::Omitted => {
				StorageMap.remove(Key.as_str());

				#[cfg(feature = "ReactorMementos")]
				StorageHandle.ClearValue(Key.as_str()).await;

				#[cfg(not(feature = "ReactorMementos"))]
				QueueStorageWrite(self, IsGlobalScope, StorageMap.clone());

				#[cfg(feature = "ReactorMementos")]
				QueueStorageWrite(
					self,
					IsGlobalScope,
					StorageHandle.Snapshot(),
				);

				EmitStorageChanged(
					self,
					IsGlobalScope,
					Some(Key.as_str()),
					true,
					None,
				);
			},
		}

		Ok(())
	}

	/// Returns the absolute expiry timestamp for a key, or `None`.
	async fn GetStorageExpiry(
		&self,

		IsGlobalScope: bool,

		Key: &str,
	) -> Result<Option<u64>, Error_Common::ErrorCommon> {
		if Key.is_empty() || IsReservedKey(Key) {
			return Ok(None);
		}

		if Key.len() > MaximumKeyBytes {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "Key".into(),
				Reason: "Key length exceeds maximum allowed length of 1024 \
				        characters"
					.into(),
			});
		}

		#[cfg(not(feature = "ReactorMementos"))]
		let StorageMap = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		#[cfg(feature = "ReactorMementos")]
		let StorageMap = if IsGlobalScope {
			self.ApplicationState.Configuration.MementoGlobalStorage.Snapshot()
		} else {
			self.ApplicationState
				.Configuration
				.MementoWorkSpaceStorage
				.Snapshot()
		};

		let Stored = StorageMap.read(Key, |_, Value| Value.clone());

		Ok(Stored.and_then(|Stored| {
			Stored.get(ExpiryEnvelopeField).and_then(Value::as_u64)
		}))
	}

	/// Stores raw binary bytes as a base64 JSON string.
	async fn SetStorageBinary(
		&self,

		IsGlobalScope: bool,

		Key: String,

		Bytes: Vec<u8>,
	) -> Result<(), Error_Common::ErrorCommon> {
		ValidateStorageKey(&Key)?;

		if Bytes.len() > MaximumValueBytes {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "Bytes".into(),
				Reason: "Binary value exceeds maximum allowed size of 10MB"
					.into(),
			});
		}

		let Encoded = B64.encode(&Bytes);

		let ValueToSet = Value::String(Encoded.clone());

		#[cfg(not(feature = "ReactorMementos"))]
		let StorageMap = if IsGlobalScope {
			self.ApplicationState.Configuration.MementoGlobalStorage.clone()
		} else {
			self.ApplicationState.Configuration.MementoWorkSpaceStorage.clone()
		};

		#[cfg(feature = "ReactorMementos")]
		let StorageHandle = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		#[cfg(feature = "ReactorMementos")]
		let StorageMap = StorageHandle.WorkingCopy();

		if MigrateStorageMap(&StorageMap) {
			#[cfg(feature = "ReactorMementos")]
			StorageHandle.ReplaceSnapshot(&StorageMap).await;

			QueueStorageWrite(self, IsGlobalScope, StorageMap.clone());
		}

		let Stored = PrepareStoredValue(&Key, &ValueToSet, None).await;

		CheckSingleWriteQuota(&StorageMap, &Key, Some(&Stored), "Bytes")?;

		#[cfg(feature = "ReactorMementos")]
		StorageHandle.SetValue(Key.clone(), Stored.clone()).await;

		// swallow-policy: justified: map insert returns the replaced storage
		// entry; not a failure
		let _ = StorageMap.insert(Key.clone(), Stored);

		#[cfg(not(feature = "ReactorMementos"))]
		QueueStorageWrite(self, IsGlobalScope, StorageMap.clone());

		#[cfg(feature = "ReactorMementos")]
		QueueStorageWrite(self, IsGlobalScope, StorageHandle.Snapshot());

		EmitStorageChanged(
			self,
			IsGlobalScope,
			Some(Key.as_str()),
			false,
			Some(&ValueToSet),
		);

		Ok(())
	}

	/// Reads raw binary bytes stored under a key.
	async fn GetStorageBinary(
		&self,

		IsGlobalScope: bool,

		Key: &str,
	) -> Result<Option<Vec<u8>>, Error_Common::ErrorCommon> {
		if Key.is_empty() || IsReservedKey(Key) {
			return Ok(None);
		}

		if Key.len() > MaximumKeyBytes {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "Key".into(),
				Reason: "Key length exceeds maximum allowed length of 1024 \
				        characters"
					.into(),
			});
		}

		#[cfg(not(feature = "ReactorMementos"))]
		let StorageMap = if IsGlobalScope {
			self.ApplicationState.Configuration.MementoGlobalStorage.clone()
		} else {
			self.ApplicationState.Configuration.MementoWorkSpaceStorage.clone()
		};

		#[cfg(feature = "ReactorMementos")]
		let StorageHandle = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		#[cfg(feature = "ReactorMementos")]
		let StorageMap = StorageHandle.WorkingCopy();

		if MigrateStorageMap(&StorageMap) {
			#[cfg(feature = "ReactorMementos")]
			StorageHandle.ReplaceSnapshot(&StorageMap).await;

			QueueStorageWrite(self, IsGlobalScope, StorageMap.clone());
		}

		let Stored = match StorageMap.read(Key, |_, Value| Value.clone()) {
			Some(Stored) => Stored,

			None => return Ok(None),
		};

		match OpenStorageEntry(Key, &Stored, Hosted::Time::Now_Millis::Fn())
			.await
		{
			OpenOutcome::Value(Value) => Ok(DecodeBinaryValue(&Value)),

			OpenOutcome::Expired => {
				StorageMap.remove(Key);

				#[cfg(feature = "ReactorMementos")]
				StorageHandle.ClearValue(Key).await;

				#[cfg(not(feature = "ReactorMementos"))]
				QueueStorageWrite(self, IsGlobalScope, StorageMap.clone());

				#[cfg(feature = "ReactorMementos")]
				QueueStorageWrite(
					self,
					IsGlobalScope,
					StorageHandle.Snapshot(),
				);

				EmitStorageChanged(self, IsGlobalScope, Some(Key), true, None);

				Ok(None)
			},

			OpenOutcome::Omitted => Ok(None),
		}
	}

	/// Applies a batch of `(key, Option<value>)` operations atomically.
	async fn ApplyStorageTransaction(
		&self,

		IsGlobalScope: bool,

		Operations: Vec<(String, Option<Value>)>,
	) -> Result<(), Error_Common::ErrorCommon> {
		#[cfg(not(feature = "ReactorMementos"))]
		let StorageMap = if IsGlobalScope {
			self.ApplicationState.Configuration.MementoGlobalStorage.clone()
		} else {
			self.ApplicationState.Configuration.MementoWorkSpaceStorage.clone()
		};

		#[cfg(feature = "ReactorMementos")]
		let StorageHandle = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		#[cfg(feature = "ReactorMementos")]
		let StorageMap = StorageHandle.WorkingCopy();

		if MigrateStorageMap(&StorageMap) {
			#[cfg(feature = "ReactorMementos")]
			StorageHandle.ReplaceSnapshot(&StorageMap).await;

			QueueStorageWrite(self, IsGlobalScope, StorageMap.clone());
		}

		// Stage every operation into a plain snapshot first. Any validation or
		// quota failure returns before the live map is touched, so the
		// rollback is simply "never mutate".
		let mut Staged: BBTreeMap<String, Value> = StorageMap
			.range_cloned::<String, _>(..)
			.filter(|(Key, _)| !IsReservedKey(Key))
			.collect();

		let mut Emitted: Vec<(String, bool, Option<Value>)> = Vec::new();

		for (Key, ValueToSet) in Operations {
			ValidateStorageKey(&Key)?;

			match ValueToSet {
				Some(Value) => {
					if EncodedSize(&Value) > MaximumValueBytes {
						return Err(
							Error_Common::ErrorCommon::InvalidArgument {
								ArgumentName: "Operations".into(),
								Reason: format!(
									"Value for key '{}' exceeds the maximum \
								 allowed size of 10MB",
									Key
								),
							},
						);
					}

					let Stored = PrepareStoredValue(&Key, &Value, None).await;

					Staged.insert(Key.clone(), Stored);

					Emitted.push((Key, false, Some(Value)));
				},

				None => {
					Staged.remove(&Key);

					Emitted.push((Key, true, None));
				},
			}
		}

		CheckMapQuota(&Staged, "Operations")?;

		ReplaceStorageMap(&StorageMap, &Staged);

		#[cfg(feature = "ReactorMementos")]
		StorageHandle.ReplaceSnapshot(&StorageMap).await;

		QueueStorageWrite(self, IsGlobalScope, StorageMap);

		for (Key, Deleted, Value) in Emitted {
			EmitStorageChanged(
				self,
				IsGlobalScope,
				Some(Key.as_str()),
				Deleted,
				Value.as_ref(),
			);
		}

		Ok(())
	}

	/// Records the keys one extension wants included in Settings Sync.
	async fn RegisterStorageKeysToSync(
		&self,

		IsGlobalScope: bool,

		ExtensionID: String,

		Keys: Vec<String>,
	) -> Result<(), Error_Common::ErrorCommon> {
		if ExtensionID.is_empty() || ExtensionID.len() > 128 {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "ExtensionID".into(),
				Reason: "ExtensionID must be between 1 and 128 bytes".into(),
			});
		}

		if Keys.len() > MaximumSyncKeys {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "Keys".into(),
				Reason: format!(
					"At most {} keys may be registered for sync",
					MaximumSyncKeys
				),
			});
		}

		let mut Seen = BBTreeSet::new();

		let mut Validated = Vec::new();

		for Key in Keys {
			ValidateStorageKey(&Key)?;

			if Seen.insert(Key.clone()) {
				Validated.push(Key);
			}
		}

		let RegistryKey = SyncRegistryKey(IsGlobalScope, &ExtensionID);

		// swallow-policy: justified: sync-key map insert returns the replaced
		// key list; not a failure
		let _ = SyncKeys().Insert(RegistryKey, Validated);

		Ok(())
	}

	/// Exports the registered sync keys for one scope as
	/// `{ schemaVersion, entries, updatedAt }`.
	async fn GetStorageSyncPayload(
		&self,

		IsGlobalScope: bool,
	) -> Result<Value, Error_Common::ErrorCommon> {
		#[cfg(not(feature = "ReactorMementos"))]
		let StorageMap = if IsGlobalScope {
			self.ApplicationState.Configuration.MementoGlobalStorage.clone()
		} else {
			self.ApplicationState.Configuration.MementoWorkSpaceStorage.clone()
		};

		#[cfg(feature = "ReactorMementos")]
		let StorageHandle = if IsGlobalScope {
			&self.ApplicationState.Configuration.MementoGlobalStorage
		} else {
			&self.ApplicationState.Configuration.MementoWorkSpaceStorage
		};

		#[cfg(feature = "ReactorMementos")]
		let StorageMap = StorageHandle.WorkingCopy();

		if MigrateStorageMap(&StorageMap) {
			#[cfg(feature = "ReactorMementos")]
			StorageHandle.ReplaceSnapshot(&StorageMap).await;

			QueueStorageWrite(self, IsGlobalScope, StorageMap.clone());
		}

		let Keys = RegisteredSyncKeys(IsGlobalScope);

		let mut Entries = serde_json::Map::new();

		let NowMs = Hosted::Time::Now_Millis::Fn();

		let mut ExpiredKeys = Vec::new();

		for Key in Keys {
			let Stored =
				match StorageMap.read(Key.as_str(), |_, Value| Value.clone()) {
					Some(Stored) => Stored,

					None => continue,
				};

			match OpenStorageEntry(&Key, &Stored, NowMs).await {
				OpenOutcome::Value(Value) => {
					Entries.insert(Key, Value);
				},

				OpenOutcome::Expired => ExpiredKeys.push(Key),

				OpenOutcome::Omitted => {},
			}
		}

		if !ExpiredKeys.is_empty() {
			for Key in &ExpiredKeys {
				#[cfg(feature = "ReactorMementos")]
				StorageHandle.ClearValue(Key.as_str()).await;

				StorageMap.remove(Key.as_str());
			}

			#[cfg(not(feature = "ReactorMementos"))]
			QueueStorageWrite(self, IsGlobalScope, StorageMap.clone());

			#[cfg(feature = "ReactorMementos")]
			QueueStorageWrite(self, IsGlobalScope, StorageHandle.Snapshot());

			for Key in &ExpiredKeys {
				EmitStorageChanged(
					self,
					IsGlobalScope,
					Some(Key.as_str()),
					true,
					None,
				);
			}
		}

		Ok(json!({
			"entries": Value::Object(Entries),
			"schemaVersion": CurrentSchemaVersion,
			"updatedAt": NowMs,
		}))
	}

	/// Merges a sync payload (`{ entries, schemaVersion? }` or a bare entries
	/// object) into one scope. Returns the number of keys in the payload.
	async fn ApplyStorageSyncPayload(
		&self,

		IsGlobalScope: bool,

		Payload: Value,
	) -> Result<usize, Error_Common::ErrorCommon> {
		if let Some(Version) =
			Payload.get("schemaVersion").and_then(Value::as_u64)
		{
			if Version > CurrentSchemaVersion {
				return Err(Error_Common::ErrorCommon::InvalidArgument {
					ArgumentName: "Payload".into(),
					Reason: format!(
						"Sync payload schema version {} is newer than the \
						 supported version {}",
						Version, CurrentSchemaVersion
					),
				});
			}
		}

		let Entries = Payload.get("entries").cloned().unwrap_or(Payload);

		let Object = Entries.as_object().ok_or_else(|| {
			Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "Payload".into(),
				Reason: "Sync payload must contain an entries object".into(),
			}
		})?;

		let mut Operations = Vec::new();

		for (Key, Value) in Object {
			Operations.push((Key.clone(), Some(Value.clone())));
		}

		let Count = Operations.len();

		<Self as Storage::Provider::StorageProviderTrait>::ApplyStorageTransaction(
			self,

			IsGlobalScope,

			Operations,
		)
		.await?;

		Ok(Count)
	}

	/// Records a listener for storage changes.
	async fn OnDidChangeStorage(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"storage.onDidChangeStorage",

			ListenerHandle,
		);

		Ok(())
	}
}

use std::{
	io::{Read, Write},
	path::PathBuf,
	sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicBool, AtomicU64, Ordering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};
use async_trait::async_trait;
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use serde_json::{Value, json};
use tauri::Emitter;
use tokio::fs;
use bbtree::unsync::BBTreeMap;

use super::super::{
	super::super::{MountainEnvironment::MountainEnvironment, Utility},
	Compression::{
		EncodedSize::Fn as EncodedSize,
		OpenOutcome::CompressionOpenOutcome as OpenOutcome,
		WrapStoredValueWithExpiry::Fn as WrapStoredValueWithExpiry,
	},
	Constants::{
		Envelope::{
			CurrentSchemaVersion::Const as CurrentSchemaVersion,
			ExpiryEnvelopeField::Const as ExpiryEnvelopeField,
			ExpiryValueField::Const as ExpiryValueField,
		},
		Limits::{
			MaximumKeyBytes::Const as MaximumKeyBytes,
			MaximumSyncKeys::Const as MaximumSyncKeys,
			MaximumValueBytes::Const as MaximumValueBytes,
		},
	},
	Debouncer::QueueStorageWrite::Fn as QueueStorageWrite,
	Events::{
		EmitStorageChanged::Fn as EmitStorageChanged,
		UpdateStorageValueInternal::Fn as UpdateStorageValueInternal,
	},
	Migration::MigrateStorageMap::Fn as MigrateStorageMap,
	Quota::{
		CheckMapQuota::Fn as CheckMapQuota,
		CheckSingleWriteQuota::Fn as CheckSingleWriteQuota,
		QuotaError::Fn as QuotaError,
		ReplaceStorageMap::Fn as ReplaceStorageMap,
	},
	Sealing::{
		DecodeBinaryValue::Fn as DecodeBinaryValue,
		OpenStorageEntry::Fn as OpenStorageEntry,
		PrepareStoredValue::Fn as PrepareStoredValue,
	},
	Sync::{
		RegisteredSyncKeys::Fn as RegisteredSyncKeys,
		SyncKeys::Fn as SyncKeys,
		SyncRegistryKey::Fn as SyncRegistryKey,
	},
	Validation::{
		IsReservedKey::Fn as IsReservedKey,
		ValidateStorageKey::Fn as ValidateStorageKey,
	},
};
use crate::dev_log;
