# Записи 1425001–1426000

[По модулям](README.md) · [Предыдущий том](symbols-1425.md) · [Следующий том](symbols-1427.md)

<a id="sym-1425001"></a>

## UE::IoStore::FCas::FMaybeLock::FMaybeLock

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1034 · function

```
UE::IoStore::FCas::FMaybeLock::FMaybeLock(const FCas * Cas,const UE::FDeferLock * SkipLock)
```

AST · строки 1034–1036

```
1035 Инициализирует — : Lock(SkipLock ? TDynamicUniqueLock(*Cas, *SkipLock) : TDynamicUniqueLock(*Cas))
1036 Пустое тело функции.
```

<a id="sym-1425002"></a>

## UE::IoStore::FCas::FCas

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1039 · prototype

```
UE::IoStore::FCas::FCas(EOnDemandInstallCasType InType)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425048)

<a id="sym-1425003"></a>

## UE::IoStore::FCas::Lock

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1041 · function

```
void UE::IoStore::FCas::Lock() const
```

Передаёт управление Mutex.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1041–1041

```
1041 Вызывает Mutex.Lock()
```

<a id="sym-1425004"></a>

## UE::IoStore::FCas::Unlock

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1042 · function

```
void UE::IoStore::FCas::Unlock() const
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1042–1042

```
1042 Вызывает Mutex.Unlock()
```

<a id="sym-1425005"></a>

## UE::IoStore::FCas::Configure

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1044 · prototype

```
FResult UE::IoStore::FCas::Configure(const FOnDemandInstallCasConfig & Config)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425049)

<a id="sym-1425006"></a>

## UE::IoStore::FCas::Initialize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1045 · prototype

```
FResult UE::IoStore::FCas::Initialize(FStringView Directory,bool bDeleteExisting=false)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425050)

<a id="sym-1425007"></a>

## UE::IoStore::FCas::FindChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1046 · prototype

```
FCasLocation UE::IoStore::FCas::FindChunk(const FCasAddr & ChunkAddr,const UE::FDeferLock * SkipLock=nullptr) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425051)

<a id="sym-1425008"></a>

## UE::IoStore::FCas::CreateBlock

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1047 · prototype

```
FCasBlockId UE::IoStore::FCas::CreateBlock()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425052)

<a id="sym-1425009"></a>

## UE::IoStore::FCas::ContainsBlock

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1048 · prototype

```
bool UE::IoStore::FCas::ContainsBlock(FCasBlockId BlockId) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425053)

<a id="sym-1425010"></a>

## UE::IoStore::FCas::DeleteBlock

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1049 · prototype

```
FResult UE::IoStore::FCas::DeleteBlock(FCasBlockId BlockId,TFunctionRef<void (const FCasAddr &)> OutAddrs)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425054)

<a id="sym-1425011"></a>

## UE::IoStore::FCas::GetBlockFilename

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1050 · prototype

```
FString UE::IoStore::FCas::GetBlockFilename(FCasBlockId BlockId) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425055)

<a id="sym-1425012"></a>

## UE::IoStore::FCas::OpenRead

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1051 · prototype

```
TResult<FSharedFileHandle> UE::IoStore::FCas::OpenRead(FCasBlockId BlockId,bool bAllowReadFromMMapCas=false)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425056)

<a id="sym-1425013"></a>

## UE::IoStore::FCas::OpenAsyncRead

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1052 · prototype

```
TResult<FSharedAsyncFileHandle> UE::IoStore::FCas::OpenAsyncRead(FCasBlockId BlockId)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425058)

<a id="sym-1425014"></a>

## UE::IoStore::FCas::OpenMapped

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1053 · prototype

```
TResult<FSharedMappedFileHandle> UE::IoStore::FCas::OpenMapped(FCasBlockId BlockId,int64 MaxSize,TOptional<FSharedEventRef> * OutBlockDeletedEvent=nullptr,const UE::FDeferLock * SkipLock=nullptr)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425060)

<a id="sym-1425015"></a>

## UE::IoStore::FCas::OnFileHandleDeleted

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1054 · prototype

```
void UE::IoStore::FCas::OnFileHandleDeleted(FCasBlockId BlockId)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425062)

<a id="sym-1425016"></a>

## UE::IoStore::FCas::SetPendingDefrag

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1055 · prototype

```
bool UE::IoStore::FCas::SetPendingDefrag(FCasBlockId BlockId,const UE::FDeferLock * SkipLock=nullptr)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425063)

<a id="sym-1425017"></a>

## UE::IoStore::FCas::ResetAllPendingDefrag

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1056 · prototype

```
void UE::IoStore::FCas::ResetAllPendingDefrag(const UE::FDeferLock * SkipLock=nullptr)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425064)

<a id="sym-1425018"></a>

## UE::IoStore::FCas::OpenWrite

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1057 · prototype

```
TResult<FUniqueFileHandle> UE::IoStore::FCas::OpenWrite(FCasBlockId BlockId,bool bAppend) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425065)

<a id="sym-1425019"></a>

## UE::IoStore::FCas::TrackAccessIf

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1058 · prototype

```
bool UE::IoStore::FCas::TrackAccessIf(ECasTrackAccessType Type,FCasBlockId BlockId,int64 UtcTicks,bool bDirty,const UE::FDeferLock * SkipLock=nullptr)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425066)

<a id="sym-1425020"></a>

## UE::IoStore::FCas::TrackAccessIf

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1059 · function

```
bool UE::IoStore::FCas::TrackAccessIf(ECasTrackAccessType Type,FCasBlockId BlockId,bool bDirty,const UE::FDeferLock * SkipLock=nullptr)
```

AST · строки 1059–1062

```
1061 Возвращает TrackAccessIf(Type, BlockId, FDateTime::UtcNow().GetTicks(), bDirty, SkipLock)
```

<a id="sym-1425021"></a>

## UE::IoStore::FCas::UnlockedTrackAccessIf

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1063 · prototype

```
bool UE::IoStore::FCas::UnlockedTrackAccessIf(ECasTrackAccessType Type,uint32 BlockIdHash,FCasBlockId BlockId,int64 UtcTicks,bool bDirty)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425067)

<a id="sym-1425022"></a>

## UE::IoStore::FCas::TrackModificationIf

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1064 · prototype

```
bool UE::IoStore::FCas::TrackModificationIf(ECasTrackModificationType Type,FCasBlockId BlockId,int64 UtcTicks)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425068)

<a id="sym-1425023"></a>

## UE::IoStore::FCas::TrackModificationIf

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1065 · function

```
bool UE::IoStore::FCas::TrackModificationIf(ECasTrackModificationType Type,FCasBlockId BlockId)
```

AST · строки 1065–1068

```
1067 Возвращает TrackModificationIf(Type, BlockId, FDateTime::UtcNow().GetTicks())
```

<a id="sym-1425024"></a>

## UE::IoStore::FCas::UnlockedTrackModificationIf

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1069 · prototype

```
bool UE::IoStore::FCas::UnlockedTrackModificationIf(ECasTrackModificationType Type,uint32 BlockIdHash,FCasBlockId BlockId,int64 UtcTicks)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425069)

<a id="sym-1425025"></a>

## UE::IoStore::FCas::UpdateBlock

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1070 · prototype

```
void UE::IoStore::FCas::UpdateBlock(FCasBlockId BlockId,uint32 BytesWritten,TConstArrayView<FCasAddr> ChunkAddrs,TConstArrayView<int64> ChunkOffsets,TFunctionRef<void (const FCasAddr &,const FCasLocation &)> OutAddrs)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425070)

<a id="sym-1425026"></a>

## UE::IoStore::FCas::GetBlockInfo

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1076 · prototype

```
uint64 UE::IoStore::FCas::GetBlockInfo(FCasBlockInfoMap & OutBlockInfo) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425071)

<a id="sym-1425027"></a>

## UE::IoStore::FCas::GetTotalBlockSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1077 · prototype

```
uint64 UE::IoStore::FCas::GetTotalBlockSize() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425072)

<a id="sym-1425028"></a>

## UE::IoStore::FCas::FindAllBlockFiles

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1078 · prototype

```
FBlockFileSizes UE::IoStore::FCas::FindAllBlockFiles() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425073)

<a id="sym-1425029"></a>

## UE::IoStore::FCas::Compact

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1079 · prototype

```
void UE::IoStore::FCas::Compact()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425076)

<a id="sym-1425030"></a>

## UE::IoStore::FCas::Verify

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1080 · prototype

```
FResult UE::IoStore::FCas::Verify(TArray<FCasAddr> & OutRemovedChunksAddrs,TMap<FCasBlockId,uint64> & OutOverBudgetBlocks)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425077)

<a id="sym-1425031"></a>

## UE::IoStore::FCas::LoadSnapshot

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1081 · prototype

```
void UE::IoStore::FCas::LoadSnapshot(FCasSnapshot::FCasState && Snapshot)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425083)

<a id="sym-1425032"></a>

## UE::IoStore::FCas::ApplyJournalEntry

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1082 · prototype

```
FResult UE::IoStore::FCas::ApplyJournalEntry(const FCasJournal::FEntry & JournalEntry)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425084)

<a id="sym-1425033"></a>

## UE::IoStore::FCas::GetAndClearDirtyLastAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1085 · prototype

```
FLastAccess UE::IoStore::FCas::GetAndClearDirtyLastAccess()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425079)

Комментарий исходника

```
Returns the timestamps that are "dirty" and need to be flushed to disk and clears dirty flag
```

<a id="sym-1425034"></a>

## UE::IoStore::FCas::GetTimestampForMissingLastAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1088 · prototype

```
int64 UE::IoStore::FCas::GetTimestampForMissingLastAccess()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425080)

Комментарий исходника

```
Returns the place holder timestamp to use if a timestamp is not found in the LastAccess table
```

<a id="sym-1425035"></a>

## UE::IoStore::FCas::GetMinimumTimestamp

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1091 · prototype

```
int64 UE::IoStore::FCas::GetMinimumTimestamp()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425081)

Комментарий исходника

```
Return the minimum value for a valid timestamp
```

<a id="sym-1425036"></a>

## UE::IoStore::FCas::GetMinBlockSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1093 · function

```
uint32 UE::IoStore::FCas::GetMinBlockSize()
```

AST · строки 1093–1096

```
1095 Возвращает MinBlockSize
```

<a id="sym-1425037"></a>

## UE::IoStore::FCas::GetMaxBlockSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1097 · function

```
uint32 UE::IoStore::FCas::GetMaxBlockSize()
```

AST · строки 1097–1100

```
1099 Возвращает MaxBlockSize
```

<a id="sym-1425038"></a>

## UE::IoStore::FCas::GetRootDirectory

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1102 · function

```
const FString & UE::IoStore::FCas::GetRootDirectory() const
```

Границы Ctags · строки 1102–1102

```
1102 Возвращает RootDirectory
```

<a id="sym-1425039"></a>

## UE::IoStore::FCas::GetType

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1104 · function

```
EOnDemandInstallCasType UE::IoStore::FCas::GetType() const
```

AST · строки 1104–1104

```
1104 Возвращает CasType
```

<a id="sym-1425040"></a>

## UE::IoStore::FCasSnapshot::FHeader::IsValid

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1123 · function

```
bool UE::IoStore::FCasSnapshot::FHeader::IsValid() const
```

Границы Ctags · строки 1123–1152

```
1125 Если (FMemory::Memcmp(&Magic, &FHeader::MagicSequence, sizeof(FHeader::MagicSequence)) != 0)
1127   Возвращает false
1130 Если (static_cast<uint32>(Version) > static_cast<uint32>(EVersion::Latest))
1132   Возвращает false
1136 Если (static_cast<uint32>(Version) < static_cast<uint32>(EVersion::FixLostSnapshots))
1138   Возвращает false
1142 Объявляет — const EVersion BadVersions[] = { UE_ONDEMANDINSTALLCACHE_BAD_SNAPSHOT_VERSIONS };
1143 Перебор — for (EVersion BadVersion : BadVersions)
1145   Если (Version == BadVersion)
1147     Возвращает false
1151 Возвращает true
```

<a id="sym-1425041"></a>

## UE::IoStore::FCasSnapshot::FFooter::IsValid

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1154 · function

```
bool UE::IoStore::FCasSnapshot::FFooter::IsValid() const
```

Границы Ctags · строки 1154–1157

```
1156 Возвращает FMemory::Memcmp(Magic, FFooter::MagicSequence, sizeof(FFooter::MagicSequence)) == 0
```

<a id="sym-1425042"></a>

## UE::IoStore::FCasSnapshot::FromJournal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1159 · function

```
TResult<FCasSnapshot> UE::IoStore::FCasSnapshot::FromJournal(const FString & JournalFile,FCasSnapshot && BaseSnapshot)
```

AST · строки 1159–1293

```
1161 Объявляет — TOptional<FCas::FLookup> CasLookupByType[EOnDemandInstallCasType::Count];
1162 Объявляет — TOptional<TMap<FCasBlockId, FBlock>> BlockMapByType[EOnDemandInstallCasType::Count];
1163 Объявляет — TOptional<FCasBlockId> CurrentBlockIdByType[EOnDemandInstallCasType::Count];
1165 Перебор — for (FCasState& BaseState : BaseSnapshot.CasState)
1167   Объявляет — FCas::FLookup& CasLookup = CasLookupByType[BaseState.CasType].Emplace();
1168   Объявляет — TMap<FCasBlockId, FBlock>& BlockMap = BlockMapByType[BaseState.CasType].Emplace();
1169   Объявляет — FCasBlockId& CurrentBlockId = CurrentBlockIdByType[BaseState.CasType].Emplace();
1171   Вызывает CasLookup.Reserve(BaseState.ChunkLocations.Num())
1172   Перебор — for (TPair<FCasAddr, FCasLocation>& Kv : BaseState.ChunkLocations)
1174     Вызывает CasLookup.Add(MoveTemp(Kv))
1177   Вызывает BlockMap.Reserve(BaseState.Blocks.Num())
1178   Перебор — for (const FCasSnapshot::FBlock& Block : BaseState.Blocks)
1180     Вызывает BlockMap.Add(Block.BlockId, Block)
1183   Записывает в CurrentBlockId значение BaseState.CurrentBlockId
1186 Объявляет — FResult ReplayResult = FCasJournal::Replay( JournalFile, [&CasLookupByType, &BlockMapByType, &CurrentBlockIdByType](const FCasJournal::FEntry& JournalEntry) -> FResult { EOnDemandInstallCasType CasType = JournalEntry.CasType(); FCas::FLookup& CasLookup = CasLookupByType[CasType].IsSet() ? CasLookupByType[CasType].GetValue() : CasLookupByType[CasType].Emplace(); TMap<FCasBlockId, FBlock>& BlockMap = BlockMapByType[CasType].IsSet() ? BlockMapByType[CasType].GetValue() : BlockMapByType[CasType].Emplace(); FCasBlockId& CurrentBlockId = CurrentBlockIdByType[CasType].IsSet() ? CurrentBlockIdByType[CasType].GetValue() : CurrentBlockIdByType[CasType].Emplace(); switch(JournalEntry.Type()) { case FCasJournal::FEntry::EType::ChunkLocation: { const FCasJournal::FEntry::FChunkLocation& ChunkLocation = JournalEntry.ChunkLocation; if (ChunkLocation.CasLocation.IsValid()) { FCasLocation& Loc = CasLookup.FindOrAdd(ChunkLocation.CasAddr); Loc = ChunkLocation.CasLocation; } else { CasLookup.Remove(ChunkLocation.CasAddr); } break; } case FCasJournal::FEntry::EType::BlockCreated: { const FCasJournal::FEntry::FBlockOperation& Op = JournalEntry.BlockOperation; CurrentBlockId = Op.BlockId; BlockMap.Emplace(Op.BlockId, FBlock{ .BlockId = Op.BlockId }); break; } case FCasJournal::FEntry::EType::BlockDeleted: { const FCasJournal::FEntry::FBlockOperation& Op = JournalEntry.BlockOperation; BlockMap.Remove(Op.BlockId); if (CurrentBlockId == Op.BlockId) { CurrentBlockId = FCasBlockId::Invalid; } break; } case FCasJournal::FEntry::EType::BlockAccess: { const FCasJournal::FEntry::FBlockOperation& Op = JournalEntry.BlockOperation; if (FBlock* Block = BlockMap.Find(Op.BlockId)) { Block->LastAccess = Op.UtcTicks; } else { using namespace UE::IoStore::OnDemand; return MakeJournalError(ECasErrorCode::ReplayJournalFailed, EIoErrorCode::FileCorrupt, TEXT("Journal BlockAccess Op references an invalid block")); } break; } case FCasJournal::FEntry::EType::BlockModification: { const FCasJournal::FEntry::FBlockOperation& Op = JournalEntry.BlockOperation; if (FBlock* Block = BlockMap.Find(Op.BlockId)) { Block->ModTime = Op.UtcTicks; } else { using namespace UE::IoStore::OnDemand; return MakeJournalError(ECasErrorCode::ReplayJournalFailed, EIoErrorCode::FileCorrupt, TEXT("Journal BlockModification Op references an invalid block")); } break; } }; return MakeValue(); });
1267 Если (ReplayResult.HasError())
1269   Возвращает MakeError(ReplayResult.StealError())
1272 Объявляет — FCasSnapshot Snapshot;
1274 Перебор — for (EOnDemandInstallCasType CasType : TEnumRange<EOnDemandInstallCasType>())
1276   Если (BlockMapByType[CasType].IsSet())
1278     Вызывает BlockMapByType[CasType].GetValue().GenerateValueArray(Snapshot.FindOrAddCasState(CasType).Blocks)
1281   Если (CasLookupByType[CasType].IsSet())
1283     Записывает в Snapshot.FindOrAddCasState(CasType).ChunkLocations значение CasLookupByType[CasType].GetValue().Array()
1286   Если (CurrentBlockIdByType[CasType].IsSet())
1288     Записывает в Snapshot.FindOrAddCasState(CasType).CurrentBlockId значение CurrentBlockIdByType[CasType].GetValue()
1292 Возвращает MakeValue(Snapshot)
```

<a id="sym-1425043"></a>

## UE::IoStore::FCasSnapshot::FromJournal::__anon0ae5afea0402

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1189 · function

```
FResult UE::IoStore::FCasSnapshot::FromJournal::__anon0ae5afea0402(const FCasJournal::FEntry& JournalEntry)
```

Лямбда AST · строки 1189–1265

```
1188 Захват лямбды — [&CasLookupByType, &BlockMapByType, &CurrentBlockIdByType]
1190 Объявляет — EOnDemandInstallCasType CasType = JournalEntry.CasType();
1191 Объявляет — FCas::FLookup& CasLookup = CasLookupByType[CasType].IsSet() ? CasLookupByType[CasType].GetValue() : CasLookupByType[CasType].Emplace();
1194 Объявляет — TMap<FCasBlockId, FBlock>& BlockMap = BlockMapByType[CasType].IsSet() ? BlockMapByType[CasType].GetValue() : BlockMapByType[CasType].Emplace();
1197 Объявляет — FCasBlockId& CurrentBlockId = CurrentBlockIdByType[CasType].IsSet() ? CurrentBlockIdByType[CasType].GetValue() : CurrentBlockIdByType[CasType].Emplace();
1201 Выбор ветви — switch(JournalEntry.Type())
1203   Ветка FCasJournal::FEntry::EType::ChunkLocation
1205     Объявляет — const FCasJournal::FEntry::FChunkLocation& ChunkLocation = JournalEntry.ChunkLocation;
1206     Если (ChunkLocation.CasLocation.IsValid())
1208       Объявляет — FCasLocation& Loc = CasLookup.FindOrAdd(ChunkLocation.CasAddr);
1209       Записывает в Loc значение ChunkLocation.CasLocation
1211     Иначе
1213       Вызывает CasLookup.Remove(ChunkLocation.CasAddr)
1215     Выходит из ближайшего цикла или switch — break;
1217   Ветка FCasJournal::FEntry::EType::BlockCreated
1219     Объявляет — const FCasJournal::FEntry::FBlockOperation& Op = JournalEntry.BlockOperation;
1220     Записывает в CurrentBlockId значение Op.BlockId
1221     Вызывает BlockMap.Emplace(Op.BlockId, FBlock{ .BlockId = Op.BlockId })
1222     Выходит из ближайшего цикла или switch — break;
1224   Ветка FCasJournal::FEntry::EType::BlockDeleted
1226     Объявляет — const FCasJournal::FEntry::FBlockOperation& Op = JournalEntry.BlockOperation;
1227     Вызывает BlockMap.Remove(Op.BlockId)
1228     Если (CurrentBlockId == Op.BlockId)
1230       Записывает в CurrentBlockId значение FCasBlockId::Invalid
1232     Выходит из ближайшего цикла или switch — break;
1234   Ветка FCasJournal::FEntry::EType::BlockAccess
1236     Объявляет — const FCasJournal::FEntry::FBlockOperation& Op = JournalEntry.BlockOperation;
1237     Если (FBlock* Block = BlockMap.Find(Op.BlockId))
1239       Записывает в Block->LastAccess значение Op.UtcTicks
1241     Иначе
1243       Объявляет — using namespace UE::IoStore::OnDemand;
1244       Возвращает MakeJournalError(ECasErrorCode::ReplayJournalFailed, EIoErrorCode::FileCorrupt, TEXT("Journal BlockAccess Op references an invalid block"))
1246     Выходит из ближайшего цикла или switch — break;
1248   Ветка FCasJournal::FEntry::EType::BlockModification
1250     Объявляет — const FCasJournal::FEntry::FBlockOperation& Op = JournalEntry.BlockOperation;
1251     Если (FBlock* Block = BlockMap.Find(Op.BlockId))
1253       Записывает в Block->ModTime значение Op.UtcTicks
1255     Иначе
1257       Объявляет — using namespace UE::IoStore::OnDemand;
1258       Возвращает MakeJournalError(ECasErrorCode::ReplayJournalFailed, EIoErrorCode::FileCorrupt, TEXT("Journal BlockModification Op references an invalid block"))
1260     Выходит из ближайшего цикла или switch — break;
1262 Операция — ;
1264 Возвращает MakeValue()
```

<a id="sym-1425044"></a>

## UE::IoStore::FCasSnapshot::Save

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1295 · function

```
TResult<int64> UE::IoStore::FCasSnapshot::Save(const FCasSnapshot & Snapshot,const FString & SnapshotFile)
```

AST · строки 1295–1350

```
1297 Объявляет — using namespace UE::IoStore::OnDemand;
1299 Объявляет — IFileManager& Ifm = IFileManager::Get();
1301 Объявляет — TUniquePtr<FArchive> Ar(Ifm.CreateFileWriter(*SnapshotFile));
1302 Если (Ar.IsValid() == false)
1304   Возвращает MakeSnapshotError<int64>(ECasErrorCode::SaveSnapshotFailed, EIoErrorCode::FileOpenFailed, FString::Printf(TEXT("Failed to open file '%s' for writing"), *SnapshotFile))
1307 Объявляет — FHeader Header;
1308 Вызывает FMemory::Memcpy(&Header.Magic, &FHeader::MagicSequence, sizeof(FHeader::MagicSequence))
1309 Записывает в Header.Version значение EVersion::Latest
1311 Вызывает Ar->SetCustomVersion(CustomVersionGuid, static_cast<int32>(Header.Version), "CasSnapshotVersion")
1313 Вызывает Ar->Serialize(reinterpret_cast<uint8*>(&Header), FHeader::Size())
1314 Если (Ar->IsError())
1316   Объявляет — const uint32 LastError = FPlatformMisc::GetLastError();
1317   Вызывает Ar.Reset()
1318   Возвращает MakeSnapshotError<int64>(ECasErrorCode::SaveSnapshotFailed, EIoErrorCode::WriteError, FString::Printf(TEXT("Failed to write snapshot header to '%s'"), *SnapshotFile), LastError)
1321 Объявляет — FCasSnapshot& NonConst = *const_cast<FCasSnapshot*>(&Snapshot);
1322 Операция — *Ar << NonConst.CasState
1324 Если (Ar->IsError())
1326   Объявляет — const uint32 LastError = FPlatformMisc::GetLastError();
1327   Вызывает Ar.Reset()
1328   Возвращает MakeSnapshotError<int64>(ECasErrorCode::SaveSnapshotFailed, EIoErrorCode::WriteError, FString::Printf(TEXT("Failed to write snapshot to '%s'"), *SnapshotFile), LastError)
1331 Объявляет — FFooter Footer;
1332 Вызывает FMemory::Memcpy(&Footer.Magic, &FFooter::MagicSequence, sizeof(FFooter::MagicSequence))
1333 Вызывает Ar->Serialize(reinterpret_cast<uint8*>(&Footer), FFooter::Size())
1334 Если (Ar->IsError())
1336   Объявляет — const uint32 LastError = FPlatformMisc::GetLastError();
1337   Вызывает Ar.Reset()
1338   Возвращает MakeSnapshotError<int64>(ECasErrorCode::SaveSnapshotFailed, EIoErrorCode::WriteError, FString::Printf(TEXT("Failed to write snapshot footer to '%s'"), *SnapshotFile), LastError)
1341 Объявляет — const int64 FileSize = Ar->TotalSize();
1342 Если (Ar->Close() == false)
1344   Объявляет — const uint32 LastError = FPlatformMisc::GetLastError();
1345   Вызывает Ar.Reset()
1346   Возвращает MakeSnapshotError<int64>(ECasErrorCode::SaveSnapshotFailed, EIoErrorCode::WriteError, FString::Printf(TEXT("Failed to close snapshot footer to '%s'"), *SnapshotFile), LastError)
1349 Возвращает MakeValue(FileSize)
```

<a id="sym-1425045"></a>

## UE::IoStore::FCasSnapshot::Load

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1352 · function

```
TResult<FCasSnapshot> UE::IoStore::FCasSnapshot::Load(const FString & SnapshotFile,int64 * OutFileSize)
```

AST · строки 1352–1402

```
1354 Объявляет — using namespace UE::IoStore::OnDemand;
1356 Объявляет — IFileManager& Ifm = IFileManager::Get();
1358 Если (Ifm.FileExists(*SnapshotFile) == false)
1360   Возвращает MakeSnapshotError<FCasSnapshot>(ECasErrorCode::LoadSnapshotFailed, EIoErrorCode::NotFound, FString::Printf(TEXT("Failed to find snapshot '%s'"), *SnapshotFile))
1363 Объявляет — TUniquePtr<FArchive> Ar(Ifm.CreateFileReader(*SnapshotFile));
1364 Если (Ar.IsValid() == false)
1366   Возвращает MakeSnapshotError<FCasSnapshot>(ECasErrorCode::LoadSnapshotFailed, EIoErrorCode::FileOpenFailed, FString::Printf(TEXT("Failed open snapshot '%s'"), *SnapshotFile))
1369 Объявляет — FHeader Header;
1370 Вызывает Ar->Serialize(reinterpret_cast<uint8*>(&Header), FHeader::Size())
1371 Если (Ar->IsError() || Header.IsValid() == false)
1373   Возвращает MakeSnapshotError<FCasSnapshot>(ECasErrorCode::LoadSnapshotFailed, EIoErrorCode::ReadError, FString::Printf(TEXT("Failed to validate snapshot header in '%s'"), *SnapshotFile))
1376 Вызывает Ar->SetCustomVersion(CustomVersionGuid, static_cast<int32>(Header.Version), "CasSnapshotVersion")
1378 Объявляет — FCasSnapshot Snapshot;
1380 Если (Ar->CustomVer(FCasSnapshot::CustomVersionGuid) < static_cast<int32>(EVersion::AddCasType))
1382   Операция — *Ar << Snapshot.FindOrAddCasState(EOnDemandInstallCasType::General)
1384 Иначе
1386   Операция — *Ar << Snapshot.CasState
1389 Объявляет — FFooter Footer;
1390 Вызывает Ar->Serialize(reinterpret_cast<uint8*>(&Footer), FFooter::Size())
1391 Если (Ar->IsError() || Footer.IsValid() == false)
1393   Возвращает MakeSnapshotError<FCasSnapshot>(ECasErrorCode::LoadSnapshotFailed, EIoErrorCode::ReadError, FString::Printf(TEXT("Failed to validate snapshot footer in '%s'"), *SnapshotFile))
1396 Если (OutFileSize != nullptr)
1398   Записывает в *OutFileSize значение Ar->Tell()
1401 Возвращает MakeValue(MoveTemp(Snapshot))
```

<a id="sym-1425046"></a>

## UE::IoStore::FCasSnapshot::AppendAndResetJournal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1404 · function

```
TResult<int64> UE::IoStore::FCasSnapshot::AppendAndResetJournal(const FString & SnapshotFile,const FString & JournalFile)
```

AST · строки 1404–1487

```
1406 Объявляет — using namespace UE::IoStore::OnDemand;
1408 Объявляет — IFileManager& Ifm = IFileManager::Get();
1410 Если (Ifm.FileExists(*JournalFile) == false)
1412   Возвращает MakeSnapshotError<int64>( ECasErrorCode::CreateSnapshotFailed, EIoErrorCode::NotFound, FString::Printf(TEXT("Cannot create snapshot, failed to find journal file '%s'"), *JournalFile))
1419 Объявляет — TResult<FCasSnapshot> SnapshotResult = FCasSnapshot::Load(SnapshotFile);
1420 Если (SnapshotResult.HasError())
1422   Объявляет — const FCasSnapshotError* Payload = SnapshotResult.GetError().GetErrorContext<CasSnapshotError>();
1423   Если (Payload == nullptr || Payload->IoErrorCode != EIoErrorCode::NotFound)
1425     Возвращает MakeError(SnapshotResult.StealError())
1429 Если (SnapshotResult.HasValue() == false)
1431   Записывает в SnapshotResult значение MakeValue(FCasSnapshot())
1435 Объявляет — FCasSnapshot BaseSnapshot = SnapshotResult.StealValue();
1436 Записывает в SnapshotResult значение FCasSnapshot::FromJournal(JournalFile, MoveTemp(BaseSnapshot))
1437 Если (SnapshotResult.HasError())
1439   Возвращает MakeError(SnapshotResult.StealError())
1442 Объявляет — const FString TmpSnapFile = FCasSnapshot::MakeTempFileName(SnapshotFile);
1443 Объявляет — const FString TmpJournalFile = FCasSnapshot::MakeTempFileName(JournalFile);
1446 Объявляет — int64 SnapshotSize = -1;
1447 Объявляет — FCasSnapshot Snapshot = SnapshotResult.StealValue();
1448 Объявляет — TResult<int64> SnapshotSaveResult = FCasSnapshot::Save(Snapshot, TmpSnapFile);
1449 Если (SnapshotSaveResult.HasValue())
1451   Записывает в SnapshotSize значение SnapshotSaveResult.GetValue()
1453 Иначе
1455   Возвращает SnapshotSaveResult
1459 Если (FResult Result = FCasJournal::Create(TmpJournalFile); Result.HasError())
1461   Возвращает MakeError(Result.StealError())
1464 Если (Ifm.Move(*SnapshotFile, *TmpSnapFile) == false)
1466   Объявляет — const uint32 LastError = FPlatformMisc::GetLastError();
1468   Возвращает MakeSnapshotError<int64>( ECasErrorCode::CreateSnapshotFailed, EIoErrorCode::FileMoveFailed, FString::Printf(TEXT("Failed to move tmp snapshot file '%s' -> '%s'"), *TmpSnapFile, *SnapshotFile), LastError)
1475 Если (Ifm.Move(*JournalFile, *TmpJournalFile) == false)
1477   Объявляет — const uint32 LastError = FPlatformMisc::GetLastError();
1479   Возвращает MakeSnapshotError<int64>( ECasErrorCode::CreateSnapshotFailed, EIoErrorCode::FileMoveFailed, FString::Printf(TEXT("Failed to move tmp journal file '%s' -> '%s'"), *TmpJournalFile, *JournalFile), LastError)
1486 Возвращает MakeValue(SnapshotSize)
```

<a id="sym-1425047"></a>

## UE::IoStore::FCasSnapshot::TempFilesExist

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1489 · function

```
bool UE::IoStore::FCasSnapshot::TempFilesExist(const FString & SnapshotFile,const FString & JournalFile)
```

AST · строки 1489–1507

```
1491 Объявляет — IFileManager& Ifm = IFileManager::Get();
1493 Объявляет — const FString TmpSnapFile = MakeTempFileName(SnapshotFile);
1494 Объявляет — const FString TmpJournalFile = MakeTempFileName(JournalFile);
1496 Если (Ifm.FileExists(*TmpSnapFile))
1498   Возвращает true
1501 Если (Ifm.FileExists(*TmpJournalFile))
1503   Возвращает true
1506 Возвращает false
```

<a id="sym-1425048"></a>

## UE::IoStore::FCas::FCas

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1510 · function

```
UE::IoStore::FCas::FCas(EOnDemandInstallCasType InType)
```

AST · строки 1510–1512

```
1511 Инициализирует — : CasType(InType)
1512 Пустое тело функции.
```

<a id="sym-1425049"></a>

## UE::IoStore::FCas::Configure

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1514 · function

```
FResult UE::IoStore::FCas::Configure(const FOnDemandInstallCasConfig & Config)
```

AST · строки 1514–1543

```
1516 Объявляет — using namespace UE::IoStore::OnDemand;
1518 Объявляет — const uint32 MaxSupportedBlockSize = (256 << 20);
1520 Если (Config.MinBlockSize > MaxSupportedBlockSize)
1522   Возвращает MakeCasError<void>( CasType, ECasErrorCode::InitializeFailed, EIoErrorCode::InvalidParameter, FString::Printf(TEXT("MinBlockSize must be less than %i"), MaxSupportedBlockSize))
1526 Если (Config.MaxBlockSize > MaxSupportedBlockSize)
1528   Возвращает MakeCasError<void>( CasType, ECasErrorCode::InitializeFailed, EIoErrorCode::InvalidParameter, FString::Printf(TEXT("MaxBlockSize must be less than %i"), MaxSupportedBlockSize))
1532 Если (Config.MinBlockSize > Config.MaxBlockSize)
1534   Возвращает MakeCasError<void>( CasType, ECasErrorCode::InitializeFailed, EIoErrorCode::InvalidParameter, FString::Printf(TEXT("MinBlockSize cannot be greater than MaxBlockSize")))
1538 Записывает в LastAccessGranularityTicks значение FTimespan::FromSeconds(Config.LastAccessGranularitySeconds).GetTicks()
1539 Записывает в MinBlockSize значение static_cast<uint32>(Config.MinBlockSize)
1540 Записывает в MaxBlockSize значение static_cast<uint32>(Config.MaxBlockSize)
1542 Возвращает MakeValue()
```

<a id="sym-1425050"></a>

## UE::IoStore::FCas::Initialize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1546 · function

```
FResult UE::IoStore::FCas::Initialize(FStringView Directory,bool bDeleteExisting)
```

AST · строки 1546–1580

```
1548 Объявляет — using namespace UE::IoStore::OnDemand;
1550 Записывает в RootDirectory значение Directory
1552 Вызывает Lookup.Empty()
1553 Вызывает BlockIds.Empty()
1555 Объявляет — IFileManager& Ifm = IFileManager::Get();
1557 Если (bDeleteExisting)
1559   Объявляет — bool bRequireExists = false;
1560   Объявляет — const bool bTree = true;
1562   Если (Ifm.DeleteDirectory(*RootDirectory, bRequireExists, bTree) == false)
1564     Возвращает MakeCasError<void>( CasType, ECasErrorCode::InitializeFailed, EIoErrorCode::DeleteError, FString::Printf(TEXT("Failed to delete CAS blocks directory '%s'"), *RootDirectory))
1569 Если (Ifm.DirectoryExists(*RootDirectory) == false)
1571   Объявляет — const bool bTree = true;
1572   Если (Ifm.MakeDirectory(*RootDirectory, bTree) == false)
1574     Возвращает MakeCasError<void>( CasType, ECasErrorCode::InitializeFailed, EIoErrorCode::WriteError, FString::Printf(TEXT("Failed to create CAS blocks directory '%s'"), *RootDirectory))
1579 Возвращает MakeValue()
```

<a id="sym-1425051"></a>

## UE::IoStore::FCas::FindChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1582 · function

```
FCasLocation UE::IoStore::FCas::FindChunk(const FCasAddr & ChunkAddr,const UE::FDeferLock * SkipLock) const
```

AST · строки 1582–1594

```
1584 Объявляет — const uint32 TypeHash = GetTypeHash(ChunkAddr);
1586 Объявляет — FMaybeLock Lock(this, SkipLock);
1587 Если (const FCasLocation* Loc = Lookup.FindByHash(TypeHash, ChunkAddr))
1589   Возвращает *Loc
1593 Возвращает FCasLocation{}
```

<a id="sym-1425052"></a>

## UE::IoStore::FCas::CreateBlock

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1596 · function

```
FCasBlockId UE::IoStore::FCas::CreateBlock()
```

AST · строки 1596–1623

```
1598 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
1599 Объявляет — FCasBlockId Out = FCasBlockId::Invalid;
1601 Объявляет — UE::TUniqueLock Lock(Mutex);
1603 Цикл — for (uint32 Id = 1; Id < MAX_uint32 && !Out.IsValid(); Id++)
1605   Объявляет — const FCasBlockId BlockId(Id);
1606   Если (BlockIds.Contains(BlockId))
1608     Переходит к следующей итерации — continue;
1611   Объявляет — const FString Filename = GetBlockFilename(BlockId);
1612   Если (Ipf.FileExists(*Filename))
1614     Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Unused CAS block id %u already exists on disk", BlockId.Id)
1615     Переходит к следующей итерации — continue;
1618   Вызывает BlockIds.Add(BlockId)
1619   Записывает в Out значение BlockId
1622 Возвращает Out
```

<a id="sym-1425053"></a>

## UE::IoStore::FCas::ContainsBlock

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1625 · function

```
bool UE::IoStore::FCas::ContainsBlock(FCasBlockId BlockId) const
```

AST · строки 1625–1630

```
1627 Объявляет — UE::TUniqueLock Lock(Mutex);
1629 Возвращает BlockIds.Contains(BlockId)
```

<a id="sym-1425054"></a>

## UE::IoStore::FCas::DeleteBlock

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1632 · function

```
FResult UE::IoStore::FCas::DeleteBlock(FCasBlockId BlockId,TFunctionRef<void (const FCasAddr &)> OutAddrs)
```

AST · строки 1632–1709

```
1634 Объявляет — using namespace UE::IoStore::OnDemand;
1636 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
1637 Объявляет — const FString Filename = GetBlockFilename(BlockId);
1639 Объявляет — UE::TDynamicUniqueLock Lock(Mutex, UE::FDeferLock());
1642 Объявляет — uint32 StartTimeCycles = FPlatformTime::Cycles();
1643 Объявляет — const uint32 WaitTimeMs = 1000;
1645 Объявляет — FCasBlockState* BlockState = nullptr;
1647 Цикл — for (;;)
1649   Вызывает Lock.Lock()
1651   Записывает в BlockState значение BlockIds.Find(BlockId)
1653   Если (CasType == EOnDemandInstallCasType::MMap)
1655     Если (BlockState && BlockState->HandleCount > 0)
1657       Возвращает MakeCasError<void>( CasType, ECasErrorCode::DeleteBlockFailed, EIoErrorCode::FileHandleOpen, FString::Printf(TEXT("Cannot delete CAS block %u while it has open mapped handles"), BlockId.Id))
1663     Выходит из ближайшего цикла или switch — break;
1666   Объявляет — const int32 RequestCount = BlockState ? BlockState->HandleCount : 0;
1667   Если (RequestCount)
1669     Вызывает Lock.Unlock()
1671     Если (FPlatformTime::ToMilliseconds(FPlatformTime::Cycles() - StartTimeCycles) > DeleteBlockMaxWaitTimeMs)
1673       Возвращает MakeCasError<void>( CasType, ECasErrorCode::DeleteBlockFailed, EIoErrorCode::Timeout, FString::Printf(TEXT("Timed out waiting for pending read(s) when deleting CAS block %u"), BlockId.Id))
1677     Вызывает BlockReadsDoneEvent->Wait(WaitTimeMs)
1679   Иначе
1682     Выходит из ближайшего цикла или switch — break;
1686 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Deleting CAS block '%ls'", *Filename)
1687 Если (Ipf.DeleteFile(*Filename) == false)
1689   Возвращает MakeCasError<void>( CasType, ECasErrorCode::DeleteBlockFailed, EIoErrorCode::DeleteError, FString::Printf(TEXT("Failed to delete CAS block %u"), BlockId.Id))
1693 Если (BlockState && BlockState->PendingDefragEvent)
1695   Вызывает BlockState->PendingDefragEvent.GetValue()->Trigger()
1698 Вызывает BlockIds.Remove(BlockId)
1699 Цикл — for (auto It = Lookup.CreateIterator(); It; ++It)
1701   Если (It->Value.BlockId == BlockId)
1703     Вызывает OutAddrs(It->Key)
1704     Вызывает It.RemoveCurrent()
1708 Возвращает MakeValue()
```

<a id="sym-1425055"></a>

## UE::IoStore::FCas::GetBlockFilename

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1711 · function

```
FString UE::IoStore::FCas::GetBlockFilename(FCasBlockId BlockId) const
```

AST · строки 1711–1722

```
1713 Вызывает check(BlockId.IsValid())
1714 Объявляет — const uint32 Id = NETWORK_ORDER32(BlockId.Id);
1715 Объявляет — FString Hex;
1716 Вызывает BytesToHexLower(reinterpret_cast<const uint8*>(&Id), sizeof(int32), Hex)
1717 Объявляет — TStringBuilder<256> Path;
1718 Вызывает FPathViews::Append(Path, RootDirectory, Hex)
1719 Операция — Path << TEXT(".ucas")
1721 Возвращает FString(Path.ToView())
```

<a id="sym-1425056"></a>

## UE::IoStore::FCas::OpenRead

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1724 · function

```
TResult<FSharedFileHandle> UE::IoStore::FCas::OpenRead(FCasBlockId BlockId,bool bAllowReadFromMMapCas)
```

AST · строки 1724–1768

```
1726 Объявляет — using namespace UE::IoStore::OnDemand;
1728 Объявляет — const FString Filename = GetBlockFilename(BlockId);
1729 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
1731 Если (!bAllowReadFromMMapCas && CasType == EOnDemandInstallCasType::MMap)
1733   Возвращает MakeCasError<FSharedFileHandle>( CasType, ECasErrorCode::ReadBlockFailed, EIoErrorCode::InvalidCode, FString::Printf(TEXT("MMap CAS Cannot open CAS block '%s' for read"), *Filename))
1738 Объявляет — UE::TUniqueLock Lock(Mutex);
1740 Объявляет — FCasBlockState* BlockState = BlockIds.Find(BlockId);
1741 Если (BlockState == nullptr)
1743   Возвращает MakeCasError<FSharedFileHandle>( CasType, ECasErrorCode::ReadBlockFailed, EIoErrorCode::NotFound, FString::Printf(TEXT("Could not find block state for '%s'"), *Filename))
1747 Объявляет — FFileOpenResult Result = Ipf.OpenRead(*Filename, IPlatformFile::EOpenReadFlags::AllowWrite);
1748 Если (Result.HasValue())
1750   Операция — BlockState->HandleCount++
1752   Объявляет — FSharedFileHandle NewHandle( Result.GetValue().Release(), [this, BlockId](IFileHandle* RawHandle) { delete RawHandle; OnFileHandleDeleted(BlockId); } );
1761   Возвращает MakeValue(MoveTemp(NewHandle))
1764 Возвращает MakeCasError<FSharedFileHandle>( CasType, ECasErrorCode::ReadBlockFailed, EIoErrorCode::FileOpenFailed, FString::Printf(TEXT("Failed to open CAS block '%s'"), *Filename), Result.StealError())
```

<a id="sym-1425057"></a>

## UE::IoStore::FCas::OpenRead::__anon0ae5afea0502

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1755 · function

```
UE::IoStore::FCas::OpenRead::__anon0ae5afea0502(IFileHandle* RawHandle)
```

Лямбда AST · строки 1755–1758

```
1754 Захват лямбды — [this, BlockId]
1756 Операция — delete RawHandle
1757 Вызывает OnFileHandleDeleted(BlockId)
```

<a id="sym-1425058"></a>

## UE::IoStore::FCas::OpenAsyncRead

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1770 · function

```
TResult<FSharedAsyncFileHandle> UE::IoStore::FCas::OpenAsyncRead(FCasBlockId BlockId)
```

AST · строки 1770–1824

```
1772 Объявляет — using namespace UE::IoStore::OnDemand;
1774 Если (CasType == EOnDemandInstallCasType::MMap)
1776   Возвращает MakeCasError<FSharedAsyncFileHandle>( CasType, ECasErrorCode::ReadBlockFailed, EIoErrorCode::InvalidCode, FString::Printf(TEXT("MMap CAS Cannot open CAS block '%s' for async read"), *GetBlockFilename(BlockId)))
1781 Объявляет — UE::TUniqueLock Lock(Mutex);
1783 Объявляет — FCasBlockState* BlockState = BlockIds.Find(BlockId);
1784 Если (BlockState == nullptr)
1786   Возвращает MakeCasError<FSharedAsyncFileHandle>( CasType, ECasErrorCode::ReadBlockFailed, EIoErrorCode::NotFound, FString::Printf(TEXT("Could not find block state for '%s'"), *GetBlockFilename(BlockId)))
1790 Если (FWeakAsyncFileHandle* MaybeHandle = BlockState->WeakHandle.TryGet<FWeakAsyncFileHandle>())
1792   Если (FSharedAsyncFileHandle Handle = MaybeHandle->Pin(); Handle.IsValid())
1794     Возвращает MakeValue(MoveTemp(Handle))
1798 Объявляет — const FString Filename = GetBlockFilename(BlockId);
1800 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
1801 Объявляет — FFileOpenAsyncResult HandleResult(Ipf.OpenAsyncRead(*Filename, IPlatformFile::EOpenReadFlags::AllowWrite));
1803 Если (HandleResult.HasValue())
1805   Операция — BlockState->HandleCount++
1807   Объявляет — FSharedAsyncFileHandle NewHandle( HandleResult.GetValue().Release(), [this, BlockId](IAsyncReadFileHandle* RawHandle) { delete RawHandle; OnFileHandleDeleted(BlockId); } );
1815   Вызывает BlockState->WeakHandle.Set<FWeakAsyncFileHandle>(NewHandle)
1817   Возвращает MakeValue(MoveTemp(NewHandle))
1820 Возвращает MakeCasError<FSharedAsyncFileHandle>( CasType, ECasErrorCode::ReadBlockFailed, EIoErrorCode::FileOpenFailed, FString::Printf(TEXT("Failed to open async CAS block '%s'"), *Filename), HandleResult.StealError())
```

<a id="sym-1425059"></a>

## UE::IoStore::FCas::OpenAsyncRead::__anon0ae5afea0602

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1810 · function

```
UE::IoStore::FCas::OpenAsyncRead::__anon0ae5afea0602(IAsyncReadFileHandle* RawHandle)
```

Лямбда AST · строки 1810–1813

```
1809 Захват лямбды — [this, BlockId]
1811 Операция — delete RawHandle
1812 Вызывает OnFileHandleDeleted(BlockId)
```

<a id="sym-1425060"></a>

## UE::IoStore::FCas::OpenMapped

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1826 · function

```
TResult<FSharedMappedFileHandle> UE::IoStore::FCas::OpenMapped(FCasBlockId BlockId,int64 MaxSize,TOptional<FSharedEventRef> * OutBlockDeletedEvent,const UE::FDeferLock * SkipLock)
```

AST · строки 1826–1912

```
1828 Объявляет — using namespace UE::IoStore::OnDemand;
1830 Если (CasType != EOnDemandInstallCasType::MMap)
1832   Возвращает MakeCasError<FSharedMappedFileHandle>( CasType, ECasErrorCode::OpenMappedFailed, EIoErrorCode::InvalidCode, FString::Printf(TEXT("%s CAS Cannot open CAS block '%s' for mapped read"), LexToString(CasType), *GetBlockFilename(BlockId)))
1837 Объявляет — FMaybeLock Lock(this, SkipLock);
1839 Объявляет — FCasBlockState* BlockState = BlockIds.Find(BlockId);
1840 Если (BlockState == nullptr)
1842   Возвращает MakeCasError<FSharedMappedFileHandle>( CasType, ECasErrorCode::OpenMappedFailed, EIoErrorCode::NotFound, FString::Printf(TEXT("Could not find block state for '%s'"), *GetBlockFilename(BlockId)))
1847 Если (BlockState->PendingDefragEvent)
1849   Если (OutBlockDeletedEvent)
1851     Записывает в *OutBlockDeletedEvent значение BlockState->PendingDefragEvent
1854   Возвращает MakeCasError<FSharedMappedFileHandle>( CasType, ECasErrorCode::OpenMappedFailed, EIoErrorCode::PendingDelete, FString::Printf(TEXT("Cannot delete CAS block %u while it is being defragged"), BlockId.Id))
1859 Если (FWeakMappedFileHandle* MaybeHandle = BlockState->WeakHandle.TryGet<FWeakMappedFileHandle>())
1861   Если (FSharedMappedFileHandle Handle = MaybeHandle->Pin(); Handle.IsValid())
1872     Если (Handle->GetFileSize() >= MaxSize)
1874       Возвращает MakeValue(MoveTemp(Handle))
1879 Объявляет — const FString Filename = GetBlockFilename(BlockId);
1881 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
1882 Объявляет — FOpenMappedResult HandleResult(Ipf.OpenMappedEx2(*Filename, IPlatformFile::EOpenMappedFlags::OpenExisting | IPlatformFile::EOpenMappedFlags::AllowWrite));
1885 Если (HandleResult.HasValue())
1887   Операция — BlockState->HandleCount++
1891   Объявляет — FSharedMappedFileHandle NewHandle( HandleResult.GetValue().Release(), [this, BlockId](IMappedFileHandle* RawHandle) { delete RawHandle; OnFileHandleDeleted(BlockId); //UE_LOGF(LogIoStoreOnDemand, Warning, "IAD Mapped Handle Deleted: %x, %d", RawHandle, BlockId.Id); } );
1901   Вызывает check(NewHandle->GetFileSize() >= MaxSize)
1903   Вызывает BlockState->WeakHandle.Set<FWeakMappedFileHandle>(NewHandle)
1905   Возвращает MakeValue(MoveTemp(NewHandle))
1908 Возвращает MakeCasError<FSharedMappedFileHandle>( CasType, ECasErrorCode::OpenMappedFailed, EIoErrorCode::FileOpenFailed, FString::Printf(TEXT("Failed to open mapped CAS block '%s'"), *Filename), HandleResult.StealError())
```

<a id="sym-1425061"></a>

## UE::IoStore::FCas::OpenMapped::__anon0ae5afea0702

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1894 · function

```
UE::IoStore::FCas::OpenMapped::__anon0ae5afea0702(IMappedFileHandle* RawHandle)
```

Лямбда AST · строки 1894–1898

```
1893 Захват лямбды — [this, BlockId]
1895 Операция — delete RawHandle
1896 Вызывает OnFileHandleDeleted(BlockId)
```

<a id="sym-1425062"></a>

## UE::IoStore::FCas::OnFileHandleDeleted

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1914 · function

```
void UE::IoStore::FCas::OnFileHandleDeleted(FCasBlockId BlockId)
```

AST · строки 1914–1923

```
1916 Объявляет — UE::TUniqueLock Lock(Mutex);
1917 Объявляет — const int32 Count = --BlockIds.FindChecked(BlockId).HandleCount;
1918 Вызывает check(Count >= 0)
1919 Если (Count == 0)
1921   Вызывает BlockReadsDoneEvent->Trigger()
```

<a id="sym-1425063"></a>

## UE::IoStore::FCas::SetPendingDefrag

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1925 · function

```
bool UE::IoStore::FCas::SetPendingDefrag(FCasBlockId BlockId,const UE::FDeferLock * SkipLock)
```

AST · строки 1925–1947

```
1927 Если (CasType != EOnDemandInstallCasType::MMap)
1929   Возвращает true
1932 Объявляет — FMaybeLock Lock(this, SkipLock);
1934 Объявляет — FCasBlockState* BlockState = BlockIds.Find(BlockId);
1935 Если (!ensureMsgf(BlockState, TEXT("Expected block to exist during defrag!")))
1937   Возвращает false
1940 Если (BlockState->HandleCount > 0)
1942   Возвращает false
1945 Вызывает BlockState->PendingDefragEvent.Emplace(EEventMode::ManualReset)
1946 Возвращает true
```

<a id="sym-1425064"></a>

## UE::IoStore::FCas::ResetAllPendingDefrag

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1949 · function

```
void UE::IoStore::FCas::ResetAllPendingDefrag(const UE::FDeferLock * SkipLock)
```

AST · строки 1949–1968

```
1951 Если (CasType != EOnDemandInstallCasType::MMap)
1953   Завершает вызов без значения
1956 Объявляет — FMaybeLock Lock(this, SkipLock);
1958 Перебор — for (TPair<FCasBlockId, FCasBlockState>& Kv : BlockIds)
1960   Объявляет — FCasBlockState& BlockState = Kv.Value;
1961   Если (BlockState.PendingDefragEvent)
1964     Вызывает BlockState.PendingDefragEvent.GetValue()->Trigger()
1965     Вызывает BlockState.PendingDefragEvent.Reset()
```

<a id="sym-1425065"></a>

## UE::IoStore::FCas::OpenWrite

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1970 · function

```
TResult<FUniqueFileHandle> UE::IoStore::FCas::OpenWrite(FCasBlockId BlockId,const bool bAppend) const
```

AST · строки 1970–1993

```
1972 Объявляет — using namespace UE::IoStore::OnDemand;
1974 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
1975 Объявляет — const FString Filename = GetBlockFilename(BlockId);
1977 Объявляет — IPhysicalPlatformFile::EOpenWriteFlags OpenWriteFlags = IPhysicalPlatformFile::EOpenWriteFlags::AllowRead;
1978 Если (bAppend)
1980   Обновляет OpenWriteFlags операцией |= с IPhysicalPlatformFile::EOpenWriteFlags::Append
1983 Объявляет — FFileOpenResult OpenWriteResult(Ipf.OpenWrite(*Filename, OpenWriteFlags));
1984 Если (OpenWriteResult.HasValue())
1986   Возвращает MakeValue(OpenWriteResult.StealValue())
1989 Возвращает MakeCasError<FUniqueFileHandle>( CasType, ECasErrorCode::WriteBlockFailed, EIoErrorCode::FileOpenFailed, FString::Printf(TEXT("Failed to open CAS block '%s' for writing"), *Filename), OpenWriteResult.StealError())
```

<a id="sym-1425066"></a>

## UE::IoStore::FCas::TrackAccessIf

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 1995 · function

```
bool UE::IoStore::FCas::TrackAccessIf(const ECasTrackAccessType Type,const FCasBlockId BlockId,const int64 UtcTicks,const bool bDirty,const UE::FDeferLock * SkipLock)
```

AST · строки 1995–2002

```
1997 Объявляет — const uint32 BlockIdHash = GetTypeHash(BlockId);
1999 Объявляет — FMaybeLock Lock(this, SkipLock);
2001 Возвращает UnlockedTrackAccessIf(Type, BlockIdHash, BlockId, UtcTicks, bDirty)
```

<a id="sym-1425067"></a>

## UE::IoStore::FCas::UnlockedTrackAccessIf

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2004 · function

```
bool UE::IoStore::FCas::UnlockedTrackAccessIf(const ECasTrackAccessType Type,const uint32 BlockIdHash,const FCasBlockId BlockId,int64 UtcTicks,bool bDirty)
```

AST · строки 2004–2055

```
2006 Вызывает check(BlockId.IsValid())
2008 Объявляет — FCasBlockState* BlockState = BlockIds.FindByHash(BlockIdHash, BlockId);
2009 Если (ensure(BlockState) == false)
2011   Возвращает false
2014 Объявляет — int64& FoundTicks = BlockState->LastAccessUtcTicks;
2016 Если (FoundTicks == 0)
2018   Если (bDirty)
2020     Обновляет UtcTicks операцией |= с DirtyTimestampMask
2023   Записывает в FoundTicks значение UtcTicks
2025   Возвращает true
2028 Объявляет — const int64 PrevTicks = (FoundTicks & ~DirtyTimestampMask);
2029 Записывает в bDirty значение bDirty || (FoundTicks & DirtyTimestampMask)
2031 Объявляет — bool bUpdate = true;
2032 Выбор ветви — switch (Type)
2034   Ветка ECasTrackAccessType::Newer
2035     Записывает в bUpdate значение PrevTicks < UtcTicks
2036     Выходит из ближайшего цикла или switch — break;
2038   Ветка ECasTrackAccessType::Granular
2039     Записывает в bUpdate значение PrevTicks < UtcTicks && (UtcTicks - PrevTicks > LastAccessGranularityTicks)
2040     Выходит из ближайшего цикла или switch — break;
2043 Если (bUpdate)
2045   Если (bDirty)
2047     Обновляет UtcTicks операцией |= с DirtyTimestampMask
2050   Записывает в FoundTicks значение UtcTicks
2051   Возвращает true
2054 Возвращает false
```

<a id="sym-1425068"></a>

## UE::IoStore::FCas::TrackModificationIf

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2057 · function

```
bool UE::IoStore::FCas::TrackModificationIf(ECasTrackModificationType Type,FCasBlockId BlockId,int64 UtcTicks)
```

AST · строки 2057–2064

```
2059 Объявляет — const uint32 BlockIdHash = GetTypeHash(BlockId);
2061 Объявляет — UE::TUniqueLock Lock(Mutex);
2063 Возвращает UnlockedTrackModificationIf(Type, BlockIdHash, BlockId, UtcTicks)
```

<a id="sym-1425069"></a>

## UE::IoStore::FCas::UnlockedTrackModificationIf

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2066 · function

```
bool UE::IoStore::FCas::UnlockedTrackModificationIf(ECasTrackModificationType Type,uint32 BlockIdHash,FCasBlockId BlockId,int64 UtcTicks)
```

AST · строки 2066–2094

```
2068 Вызывает check(BlockId.IsValid())
2070 Объявляет — FCasBlockState* BlockState = BlockIds.FindByHash(BlockIdHash, BlockId);
2071 Если (ensure(BlockState) == false)
2073   Возвращает false
2076 Объявляет — int64& FoundTicks = BlockState->LastModificationUtcTicks;
2077 Объявляет — const int64 PrevTicks = FoundTicks;
2079 Объявляет — bool bUpdate = true;
2080 Выбор ветви — switch (Type)
2082   Ветка ECasTrackModificationType::Newer
2083     Записывает в bUpdate значение PrevTicks < UtcTicks
2084     Выходит из ближайшего цикла или switch — break;
2087 Если (bUpdate)
2089   Записывает в FoundTicks значение UtcTicks
2090   Возвращает true
2093 Возвращает false
```

<a id="sym-1425070"></a>

## UE::IoStore::FCas::UpdateBlock

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2096 · function

```
void UE::IoStore::FCas::UpdateBlock(FCasBlockId BlockId,uint32 BytesWritten,TConstArrayView<FCasAddr> ChunkAddrs,TConstArrayView<int64> ChunkOffsets,TFunctionRef<void (const FCasAddr &,const FCasLocation &)> OutAddrs)
```

AST · строки 2096–2121

```
2103 Вызывает check(ChunkAddrs.Num() == ChunkOffsets.Num())
2104 Вызывает check(BlockId.IsValid())
2106 Объявляет — TUniqueLock Lock(Mutex);
2108 Обновляет BlockIds.FindChecked(BlockId).Size операцией += с BytesWritten
2110 Цикл — for (int32 Idx = 0, Count = ChunkOffsets.Num(); Idx < Count; ++Idx)
2112   Объявляет — const FCasAddr& ChunkAddr = ChunkAddrs[Idx];
2113   Объявляет — const uint32 ChunkOffset = IntCastChecked<uint32>(ChunkOffsets[Idx]);
2115   Объявляет — FCasLocation& Loc = Lookup.FindOrAdd(ChunkAddr);
2116   Записывает в Loc.BlockId значение BlockId
2117   Записывает в Loc.BlockOffset значение ChunkOffset
2119   Вызывает OutAddrs(ChunkAddr, Loc)
```

<a id="sym-1425071"></a>

## UE::IoStore::FCas::GetBlockInfo

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2123 · function

```
uint64 UE::IoStore::FCas::GetBlockInfo(FCasBlockInfoMap & OutBlockInfo) const
```

AST · строки 2123–2152

```
2125 Объявляет — const int64 TimestampForMissingLastAccess = FCas::GetTimestampForMissingLastAccess();
2127 Объявляет — uint64 TotalSize = 0;
2130 Объявляет — TUniqueLock Lock(Mutex);
2132 Вызывает OutBlockInfo.Empty(BlockIds.Num())
2133 Перебор — for (const TPair<FCasBlockId, FCasBlockState>& Kv : BlockIds)
2135   Объявляет — const FCasBlockId BlockId = Kv.Key;
2136   Объявляет — const uint32 FileSize = Kv.Value.Size;
2137   Объявляет — const int64 LastAccessUtcTicks = Kv.Value.LastAccessUtcTicks;
2138   Объявляет — const int64 LastModification = Kv.Value.LastModificationUtcTicks;
2140   Вызывает OutBlockInfo.Add(BlockId, FCasBlockInfo { .FileSize = uint64(FileSize), .LastAccess = LastAccessUtcTicks ? (LastAccessUtcTicks & ~FCas::DirtyTimestampMask) : TimestampForMissingLastAccess, .LastModification = LastModification })
2147   Обновляет TotalSize операцией += с uint64(FileSize)
2151 Возвращает TotalSize
```

<a id="sym-1425072"></a>

## UE::IoStore::FCas::GetTotalBlockSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2154 · function

```
uint64 UE::IoStore::FCas::GetTotalBlockSize() const
```

AST · строки 2154–2167

```
2156 Объявляет — uint64 TotalSize = 0;
2158 Объявляет — TUniqueLock Lock(Mutex);
2160 Перебор — for (const TPair<FCasBlockId, FCasBlockState>& Kv : BlockIds)
2162   Объявляет — const uint32 FileSize = Kv.Value.Size;
2163   Обновляет TotalSize операцией += с uint64(FileSize)
2166 Возвращает TotalSize
```

<a id="sym-1425073"></a>

## UE::IoStore::FCas::FindAllBlockFiles

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2169 · function

```
FCas::FBlockFileSizes UE::IoStore::FCas::FindAllBlockFiles() const
```

AST с фрагментами · строки 2169–2223

```
2171 Операция — struct FDirectoryVisitor final : public IPlatformFile::FDirectoryStatVisitor { FDirectoryVisitor(FBlockFileSizes& InBlockFileSizes) : BlockFileSizes(InBlockFileSizes) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, const FFileStatData& StatData) override { if (StatData.bIsDirectory) { return true; } const FStringView Filename(FilenameOrDirectory); if (FPathViews::GetExtension(Filename) == TEXTVIEW("ucas") == false) { return true; } const FStringView IndexHex = FPathViews::GetBaseFilename(Filename); const FCasBlockId BlockId(FParse::HexNumber(WriteToString<128>(IndexHex).ToString())); if (BlockId.IsValid() == false || StatData.FileSize < 0) { UE_LOG(LogIoStoreOnDemand, Warning, TEXT("Found invalid CAS block '%s', FileSize=%" INT64_FMT), FilenameOrDirectory, StatData.FileSize); return true; } if (BlockFileSizes.Contains(BlockId)) { UE_LOGF(LogIoStoreOnDemand, Warning, "Found duplicate CAS block '%ls'", FilenameOrDirectory); return true; } BlockFileSizes.Add(BlockId, uint64(StatData.FileSize)); return true; } FBlockFileSizes& BlockFileSizes; }
2216 Объявляет — FBlockFileSizes OutBlockFileSizes;
2218 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
2219 Объявляет — FDirectoryVisitor Visitor(OutBlockFileSizes);
2220 Вызывает Ipf.IterateDirectoryStat(*RootDirectory, Visitor)
2222 Возвращает OutBlockFileSizes
```

<a id="sym-1425074"></a>

## UE::IoStore::FCas::FindAllBlockFiles::FDirectoryVisitor::FDirectoryVisitor

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2174 · function

```
UE::IoStore::FCas::FindAllBlockFiles::FDirectoryVisitor::FDirectoryVisitor(FBlockFileSizes & InBlockFileSizes)
```

AST · строки 2174–2177

```
2175 Инициализирует — : BlockFileSizes(InBlockFileSizes)
2176 Пустое тело функции.
```

<a id="sym-1425075"></a>

## UE::IoStore::FCas::FindAllBlockFiles::FDirectoryVisitor::Visit

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2179 · function

```
bool UE::IoStore::FCas::FindAllBlockFiles::FDirectoryVisitor::Visit(const TCHAR * FilenameOrDirectory,const FFileStatData & StatData)
```

AST с фрагментами · строки 2179–2211

```
2181 Если (StatData.bIsDirectory)
2183   Возвращает true
2186 Объявляет — const FStringView Filename(FilenameOrDirectory);
2187 Если (FPathViews::GetExtension(Filename) == TEXTVIEW("ucas") == false)
2189   Возвращает true
2192 Объявляет — const FStringView IndexHex = FPathViews::GetBaseFilename(Filename);
2193 Объявляет — const FCasBlockId BlockId(FParse::HexNumber(WriteToString<128>(IndexHex).ToString()));
2195 Если (BlockId.IsValid() == false || StatData.FileSize < 0)
2197   Вызывает UE_LOG(LogIoStoreOnDemand, Warning, TEXT("Found invalid CAS block '%s', FileSize=%" INT64_FMT), FilenameOrDirectory, StatData.FileSize)
2199   Возвращает true
2202 Если (BlockFileSizes.Contains(BlockId))
2204   Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Found duplicate CAS block '%ls'", FilenameOrDirectory)
2205   Возвращает true
2208 Вызывает BlockFileSizes.Add(BlockId, uint64(StatData.FileSize))
2210 Возвращает true
```

<a id="sym-1425076"></a>

## UE::IoStore::FCas::Compact

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2225 · function

```
void UE::IoStore::FCas::Compact()
```

AST · строки 2225–2230

```
2227 Объявляет — UE::TUniqueLock Lock(Mutex);
2228 Вызывает Lookup.Compact()
2229 Вызывает BlockIds.Compact()
```

<a id="sym-1425077"></a>

## UE::IoStore::FCas::Verify

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2232 · function

```
FResult UE::IoStore::FCas::Verify(TArray<FCasAddr> & OutRemovedChunksAddrs,TMap<FCasBlockId,uint64> & OutOverBudgetBlocks)
```

AST с фрагментами · строки 2232–2391

```
2234 Объявляет — using namespace UE::IoStore::OnDemand;
2236 Объявляет — const FBlockFileSizes BlockFiles = FindAllBlockFiles();
2237 Объявляет — uint64 TotalVerifiedBytes = 0;
2238 Объявляет — FResult Result = MakeValue();
2240 Объявляет — const int64 Now = FDateTime::UtcNow().GetTicks();
2242 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
2244 Объявляет — auto VerifyTimestamp = [this, &Ipf, Now]( int64& InOutUtcTicks, const FCasBlockId BlockId, const TCHAR* TimestampName) { const int64 TimestampValueIfMissing = FCas::GetTimestampForMissingLastAccess(); const int64 MinimumTimestamp = FCas::GetMinimumTimestamp(); const FString Filename = FCas::GetBlockFilename(BlockId); bool bTimestampOk = false; if (InOutUtcTicks == 0) { UE_LOGF(LogIoStoreOnDemand, Warning, "Found missing %ls time for CAS block '%ls'", TimestampName, *Filename); } else if (InOutUtcTicks < 0) { UE_LOGF(LogIoStoreOnDemand, Warning, "Found negative %ls time for CAS block '%ls'", TimestampName, *Filename); } else if (InOutUtcTicks < MinimumTimestamp) { UE_LOGF(LogIoStoreOnDemand, Warning, "Found invalid %ls time for CAS block '%ls'", TimestampName, *Filename); } else if (InOutUtcTicks > Now) { UE_LOGF(LogIoStoreOnDemand, Warning, "Found future %ls time for CAS block '%ls'", TimestampName, *Filename); InOutUtcTicks = Now; bTimestampOk = true; } else { bTimestampOk = true; } if (bTimestampOk) { return; } #if UE_ONDEMANDINSTALLCACHE_USE_MODTIME FDateTime ModTime = Ipf.GetTimeStamp(*Filename); if (ensure(ModTime > FDateTime::MinValue())) { if (ModTime < MinimumTimestamp) { UE_LOGF(LogIoStoreOnDemand, Warning, "Unusable %ls time and found invalid file mod time for CAS block '%ls'", TimestampName, *Filename); InOutUtcTicks = TimestampValueIfMissing; } else if (ModTime > Now) { UE_LOGF(LogIoStoreOnDemand, Warning, "Unusable %ls time and found future file mod time so using now time for CAS block '%ls'", TimestampName, *Filename); InOutUtcTicks = Now; } else { UE_LOGF(LogIoStoreOnDemand, Warning, "Unusable %ls time so using file mod time %ls for CAS block '%ls'", TimestampName, *ModTime.ToString(), *Filename); InOutUtcTicks = ModTime.GetTicks(); } } else #endif // UE_ONDEMANDINSTALLCACHE_USE_MODTIME { // Failed to get mod time UE_LOGF(LogIoStoreOnDemand, Warning, "Unusable %ls time for CAS block '%ls'", TimestampName, *Filename); InOutUtcTicks = TimestampValueIfMissing; } };
2310 Объявляет — UE::TUniqueLock Lock(Mutex);
2312 Цикл — for (auto BlockIt = BlockIds.CreateIterator(); BlockIt; ++BlockIt)
2314   Объявляет — const FCasBlockId BlockId = BlockIt->Key;
2315   Объявляет — FCasBlockState& BlockState = BlockIt->Value;
2317   Объявляет — FString ErrorMessage;
2319   Если (const uint64* FileSize = BlockFiles.Find(BlockId))
2321     Вызывает VerifyTimestamp(BlockState.LastAccessUtcTicks, BlockId, TEXT("last access"))
2322     Вызывает VerifyTimestamp(BlockState.LastModificationUtcTicks, BlockId, TEXT("modification"))
2324     Если (*FileSize > GetMaxBlockSize())
2326       Вызывает OutOverBudgetBlocks.Add(BlockId, *FileSize)
2329     Если (*FileSize <= std::numeric_limits<uint32>::max())
2331       Записывает в BlockState.Size значение uint32(*FileSize)
2332       Обновляет TotalVerifiedBytes операцией += с *FileSize
2333       Переходит к следующей итерации — continue;
2336     Объявляет — const FString Filename = GetBlockFilename(BlockId);
2337     Записывает в ErrorMessage значение FString::Printf(TEXT("Invalid file size %" UINT64_FMT " for CAS block '%s'"), *FileSize, *Filename)
2338     Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "%ls", *ErrorMessage)
2340   Иначе
2342     Объявляет — const FString Filename = GetBlockFilename(BlockId);
2343     Записывает в ErrorMessage значение FString::Printf(TEXT("Missing CAS block '%s'"), *Filename)
2344     Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "%ls", *ErrorMessage)
2347   Вызывает BlockIt.RemoveCurrent()
2348   Записывает в Result значение MakeCasError<void>(CasType, ECasErrorCode::VerifyFailed, EIoErrorCode::NotFound, MoveTemp(ErrorMessage))
2351 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Verified %d CAS blocks of total %.2lf MiB", BlockIds.Num(), ToMiB(TotalVerifiedBytes))
2354 Перебор — for (const TPair<FCasBlockId, uint64>& Kv : BlockFiles)
2356   Объявляет — const FCasBlockId BlockId = Kv.Key;
2357   Если (BlockIds.Contains(BlockId))
2359     Переходит к следующей итерации — continue;
2362   Объявляет — const FString Filename = GetBlockFilename(BlockId);
2363   Если (Ipf.DeleteFile(*Filename))
2365     Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Deleted orphaned CAS block '%ls'", *Filename)
2369 Объявляет — TSet<FString> MissingReferencedBlocks;
2370 Цикл — for (auto It = Lookup.CreateIterator(); It; ++It)
2372   Если (!BlockIds.Contains(It->Value.BlockId))
2374     Объявляет — FString Filename = GetBlockFilename(It->Value.BlockId);
2375     Объявляет — FString ErrorMessage = FString::Printf(TEXT("Missing CAS block '%s'"), *Filename);
2376     Вызывает MissingReferencedBlocks.Add(MoveTemp(Filename))
2378     Вызывает OutRemovedChunksAddrs.Add(It->Key)
2379     Вызывает It.RemoveCurrent()
2381     Записывает в Result значение MakeCasError<void>(CasType, ECasErrorCode::VerifyFailed, EIoErrorCode::NotFound, MoveTemp(ErrorMessage))
2385 Перебор — for (const FString& Filename : MissingReferencedBlocks)
2387   Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Lookup references missing CAS block '%ls'", *Filename)
2390 Возвращает Result
```

<a id="sym-1425078"></a>

## UE::IoStore::FCas::Verify::__anon0ae5afea0802

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2246 · function

```
UE::IoStore::FCas::Verify::__anon0ae5afea0802( int64& InOutUtcTicks, const FCasBlockId BlockId, const TCHAR* TimestampName)
```

Лямбда AST с фрагментами · строки 2246–2308

```
2244 Захват лямбды — [this, &Ipf, Now]
2247 Объявляет — const int64 TimestampValueIfMissing = FCas::GetTimestampForMissingLastAccess();
2248 Объявляет — const int64 MinimumTimestamp = FCas::GetMinimumTimestamp();
2250 Объявляет — const FString Filename = FCas::GetBlockFilename(BlockId);
2252 Объявляет — bool bTimestampOk = false;
2253 Если (InOutUtcTicks == 0)
2255   Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Found missing %ls time for CAS block '%ls'", TimestampName, *Filename)
2257 Иначе
2257   Если (InOutUtcTicks < 0)
2259     Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Found negative %ls time for CAS block '%ls'", TimestampName, *Filename)
2261   Иначе
2261     Если (InOutUtcTicks < MinimumTimestamp)
2263       Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Found invalid %ls time for CAS block '%ls'", TimestampName, *Filename)
2265     Иначе
2265       Если (InOutUtcTicks > Now)
2267         Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Found future %ls time for CAS block '%ls'", TimestampName, *Filename)
2268         Записывает в InOutUtcTicks значение Now
2269         Записывает в bTimestampOk значение true
2271       Иначе
2273         Записывает в bTimestampOk значение true
2276 Если (bTimestampOk)
2278   Завершает вызов без значения
2281 Ветка препроцессора — #if UE_ONDEMANDINSTALLCACHE_USE_MODTIME
2282   Объявляет — FDateTime ModTime = Ipf.GetTimeStamp(*Filename);
2283   Если (ensure(ModTime > FDateTime::MinValue()))
2285     Если (ModTime < MinimumTimestamp)
2287       Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Unusable %ls time and found invalid file mod time for CAS block '%ls'", TimestampName, *Filename)
2288       Записывает в InOutUtcTicks значение TimestampValueIfMissing
2290     Иначе
2290       Если (ModTime > Now)
2292         Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Unusable %ls time and found future file mod time so using now time for CAS block '%ls'", TimestampName, *Filename)
2293         Записывает в InOutUtcTicks значение Now
2295       Иначе
2297         Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Unusable %ls time so using file mod time %ls for CAS block '%ls'", TimestampName, *ModTime.ToString(), *Filename)
2298         Записывает в InOutUtcTicks значение ModTime.GetTicks()
2301   Фрагмент с неоднозначным синтаксисом — else
2305 Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Unusable %ls time for CAS block '%ls'", TimestampName, *Filename)
2306 Записывает в InOutUtcTicks значение TimestampValueIfMissing
```

<a id="sym-1425079"></a>

## UE::IoStore::FCas::GetAndClearDirtyLastAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2393 · function

```
FCas::FLastAccess UE::IoStore::FCas::GetAndClearDirtyLastAccess()
```

AST · строки 2393–2410

```
2395 Объявляет — FCas::FLastAccess DirtyLastAccess;
2397 Объявляет — TUniqueLock Lock(Mutex);
2398 Перебор — for (TPair<FCasBlockId, FCasBlockState>& Kv : BlockIds)
2400   Объявляет — int64& Timestamp = Kv.Value.LastAccessUtcTicks;
2401   Если (Timestamp & FCas::DirtyTimestampMask)
2403     Вызывает DirtyLastAccess.Add(Kv.Key, Timestamp)
2404     Обновляет Timestamp операцией &= с ~FCas::DirtyTimestampMask
2409 Возвращает DirtyLastAccess
```

<a id="sym-1425080"></a>

## UE::IoStore::FCas::GetTimestampForMissingLastAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2412 · function

```
int64 UE::IoStore::FCas::GetTimestampForMissingLastAccess()
```

AST · строки 2412–2418

```
2414 Объявляет — const FDateTime Now = FDateTime::UtcNow();
2415 Объявляет — const FTimespan FourWeeks = FTimespan::FromDays(4*7);
2416 Объявляет — const FDateTime FourWeeksAgo = Now - FourWeeks;
2417 Возвращает FourWeeksAgo.GetTicks()
```

<a id="sym-1425081"></a>

## UE::IoStore::FCas::GetMinimumTimestamp

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2420 · function

```
int64 UE::IoStore::FCas::GetMinimumTimestamp()
```

AST · строки 2420–2425

```
2423 Объявляет — FDateTime MinTime = FDateTime(2024, 4, 24);
2424 Возвращает MinTime.GetTicks()
```

<a id="sym-1425082"></a>

## UE::IoStore::JournalLastAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2428 · function

```
void UE::IoStore::JournalLastAccess(FCasJournal::FTransaction & Transaction,const FCas::FLastAccess & LastAccess)
```

AST · строки 2428–2438

```
2430 Перебор — for (const TPair<FCasBlockId, int64>& Kv : LastAccess)
2432   Объявляет — int64 Timestamp = Kv.Value;
2433   Если (Timestamp & FCas::DirtyTimestampMask)
2435     Вызывает Transaction.BlockAccess(Kv.Key, Timestamp & ~FCas::DirtyTimestampMask)
```

<a id="sym-1425083"></a>

## UE::IoStore::FCas::LoadSnapshot

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2441 · function

```
void UE::IoStore::FCas::LoadSnapshot(FCasSnapshot::FCasState && Snapshot)
```

AST · строки 2441–2458

```
2443 Объявляет — TUniqueLock Lock(Mutex);
2445 Вызывает Lookup.Reserve(Snapshot.ChunkLocations.Num())
2446 Перебор — for (TPair<FCasAddr, FCasLocation>& Kv : Snapshot.ChunkLocations)
2448   Вызывает Lookup.Add(MoveTemp(Kv))
2451 Вызывает BlockIds.Reserve(Snapshot.Blocks.Num())
2452 Перебор — for (const FCasSnapshot::FBlock& Block : Snapshot.Blocks)
2454   Объявляет — FCasBlockState& BlockState = BlockIds.Add(Block.BlockId);
2455   Записывает в BlockState.LastAccessUtcTicks значение Block.LastAccess
2456   Записывает в BlockState.LastModificationUtcTicks значение Block.ModTime
```

<a id="sym-1425084"></a>

## UE::IoStore::FCas::ApplyJournalEntry

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2461 · function

```
FResult UE::IoStore::FCas::ApplyJournalEntry(const FCasJournal::FEntry & JournalEntry)
```

AST · строки 2461–2515

```
2463 Выбор ветви — switch (JournalEntry.Type())
2465   Ветка FCasJournal::FEntry::EType::ChunkLocation
2467     Объявляет — const FCasJournal::FEntry::FChunkLocation& ChunkLocation = JournalEntry.ChunkLocation;
2468     Если (ChunkLocation.CasLocation.IsValid())
2470       Объявляет — FCasLocation& Loc = Lookup.FindOrAdd(ChunkLocation.CasAddr);
2471       Записывает в Loc значение ChunkLocation.CasLocation
2473     Иначе
2475       Вызывает Lookup.Remove(ChunkLocation.CasAddr)
2477     Выходит из ближайшего цикла или switch — break;
2479   Ветка FCasJournal::FEntry::EType::BlockCreated
2481     Объявляет — const FCasJournal::FEntry::FBlockOperation& Op = JournalEntry.BlockOperation;
2482     Вызывает BlockIds.Add(Op.BlockId)
2483     Выходит из ближайшего цикла или switch — break;
2485   Ветка FCasJournal::FEntry::EType::BlockDeleted
2487     Объявляет — const FCasJournal::FEntry::FBlockOperation& Op = JournalEntry.BlockOperation;
2488     Вызывает BlockIds.Remove(Op.BlockId)
2489     Выходит из ближайшего цикла или switch — break;
2491   Ветка FCasJournal::FEntry::EType::BlockAccess
2493     Объявляет — const FCasJournal::FEntry::FBlockOperation& Op = JournalEntry.BlockOperation;
2494     Объявляет — constexpr const bool bDirty = false;
2496     Если (ensure(TrackAccessIf(ECasTrackAccessType::Always, Op.BlockId, Op.UtcTicks, bDirty)) == false)
2498       Объявляет — using namespace UE::IoStore::OnDemand;
2499       Возвращает MakeJournalError(ECasErrorCode::ReplayJournalFailed, EIoErrorCode::FileCorrupt, TEXT("Journal BlockAccess Op references an invalid block"))
2501     Выходит из ближайшего цикла или switch — break;
2503   Ветка FCasJournal::FEntry::EType::BlockModification
2505     Объявляет — const FCasJournal::FEntry::FBlockOperation& Op = JournalEntry.BlockOperation;
2506     Если (ensure(TrackModificationIf(ECasTrackModificationType::Always, Op.BlockId, Op.UtcTicks)) == false)
2508       Объявляет — using namespace UE::IoStore::OnDemand;
2509       Возвращает MakeJournalError(ECasErrorCode::ReplayJournalFailed, EIoErrorCode::FileCorrupt, TEXT("Journal BlockModification Op references an invalid block"))
2512 Операция — ;
2514 Возвращает MakeValue()
```

<a id="sym-1425085"></a>

## UE::IoStore::FInstallCacheHandle::~FInstallCacheHandle

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2518 · prototype

```
UE::IoStore::FInstallCacheHandle::~FInstallCacheHandle()
```

Явное объявление · строки 2518–2518

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1425086"></a>

## UE::IoStore::FOnDemandInstallCache::FChunkRequest::FChunkRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2536 · function

```
UE::IoStore::FOnDemandInstallCache::FChunkRequest::FChunkRequest(FIoRequestImpl * Request,FOnDemandChunkInfo && Info,FIoOffsetAndLength Range,uint64 RequestedRawSize)
```

AST · строки 2536–2551

```
2541 Инициализирует — : DispatcherRequest(Request) , ChunkInfo(MoveTemp(Info)) , EncodedChunk(Range.GetLength()) , RawSize(RequestedRawSize) , ChunkRange(Range)
2547 Вызывает check(DispatcherRequest != nullptr)
2548 Вызывает check(ChunkInfo.IsValid())
2549 Вызывает check(Request->NextRequest == nullptr)
2550 Вызывает check(Request->BackendData == nullptr)
```

<a id="sym-1425087"></a>

## UE::IoStore::FOnDemandInstallCache::FChunkRequest::~FChunkRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2553 · function

```
UE::IoStore::FOnDemandInstallCache::FChunkRequest::~FChunkRequest()
```

AST · строки 2553–2560

```
2555 Если (bMadeCompleteEvent)
2557   Объявляет — using namespace UE::Tasks;
2558   Вызывает CompleteReadRequestTrigger.~FTaskEvent()
```

<a id="sym-1425088"></a>

## UE::IoStore::FOnDemandInstallCache::FChunkRequest::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2562 · function

```
FChunkRequest * UE::IoStore::FOnDemandInstallCache::FChunkRequest::Get(FIoRequestImpl & Request)
```

AST · строки 2562–2565

```
2564 Возвращает static_cast<FChunkRequest*>(Request.BackendData)
```

<a id="sym-1425089"></a>

## UE::IoStore::FOnDemandInstallCache::FChunkRequest::GetRef

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2567 · function

```
FChunkRequest & UE::IoStore::FOnDemandInstallCache::FChunkRequest::GetRef(FIoRequestImpl & Request)
```

Границы Ctags · строки 2567–2571

```
2569 Вызывает check(Request.BackendData)
2570 Возвращает *static_cast<FChunkRequest*>(Request.BackendData)
```

<a id="sym-1425090"></a>

## UE::IoStore::FOnDemandInstallCache::FChunkRequest::Attach

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2573 · function

```
FChunkRequest & UE::IoStore::FOnDemandInstallCache::FChunkRequest::Attach(FIoRequestImpl & Request,FChunkRequest * ChunkRequest)
```

Границы Ctags · строки 2573–2579

```
2575 Вызывает check(Request.BackendData == nullptr)
2576 Вызывает check(ChunkRequest != nullptr)
2577 Записывает в Request.BackendData значение ChunkRequest
2578 Возвращает *ChunkRequest
```

<a id="sym-1425091"></a>

## UE::IoStore::FOnDemandInstallCache::FChunkRequest::Detach

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2581 · function

```
TUniquePtr<FChunkRequest> UE::IoStore::FOnDemandInstallCache::FChunkRequest::Detach(FIoRequestImpl & Request)
```

AST · строки 2581–2586

```
2583 Объявляет — void* ChunkRequest = nullptr;
2584 Вызывает Swap(ChunkRequest, Request.BackendData)
2585 Возвращает TUniquePtr<FChunkRequest>(static_cast<FChunkRequest*>(ChunkRequest))
```

<a id="sym-1425092"></a>

## UE::IoStore::FOnDemandInstallCache::FChunkRequest::GetCompleteReadRequestTrigger

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2588 · function

```
UE::Tasks::FTaskEvent & UE::IoStore::FOnDemandInstallCache::FChunkRequest::GetCompleteReadRequestTrigger()
```

Границы Ctags · строки 2588–2597

```
2590 Если (!bMadeCompleteEvent)
2592   Записывает в bMadeCompleteEvent значение true
2593   Операция — new(&CompleteReadRequestTrigger) UE::Tasks::FTaskEvent{ UE_SOURCE_LOCATION }
2596 Возвращает CompleteReadRequestTrigger
```

<a id="sym-1425093"></a>

## UE::IoStore::FOnDemandInstallCache::FPendingChunks::IsEmpty

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2620 · function

```
bool UE::IoStore::FOnDemandInstallCache::FPendingChunks::IsEmpty() const
```

AST · строки 2620–2624

```
2622 Вызывает check(Chunks.Num() == ChunkAddrs.Num())
2623 Возвращает TotalSize == 0 && Chunks.IsEmpty() && ChunkAddrs.IsEmpty()
```

<a id="sym-1425094"></a>

## UE::IoStore::FOnDemandInstallCache::FPendingChunks::Append

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2626 · function

```
void UE::IoStore::FOnDemandInstallCache::FPendingChunks::Append(FIoBuffer && Chunk,const FCasAddr & ChunkAddr)
```

AST · строки 2626–2632

```
2628 Вызывает check(Chunks.Num() == ChunkAddrs.Num())
2629 Обновляет TotalSize операцией += с Chunk.GetSize()
2630 Вызывает ChunkAddrs.Add(ChunkAddr)
2631 Вызывает Chunks.Add(MoveTemp(Chunk))
```

<a id="sym-1425095"></a>

## UE::IoStore::FOnDemandInstallCache::FPendingChunks::Reset

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2634 · function

```
void UE::IoStore::FOnDemandInstallCache::FPendingChunks::Reset()
```

AST · строки 2634–2639

```
2636 Вызывает Chunks.Reset()
2637 Вызывает ChunkAddrs.Reset()
2638 Записывает в TotalSize значение 0
```

<a id="sym-1425096"></a>

## UE::IoStore::FOnDemandInstallCache::FPendingChunks::FindChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2641 · function

```
const FIoBuffer * UE::IoStore::FOnDemandInstallCache::FPendingChunks::FindChunk(const FCasAddr & ChunkAddr) const
```

AST · строки 2641–2645

```
2643 Объявляет — const int32 PendingIdx = ChunkAddrs.IndexOfByKey(ChunkAddr);
2644 Возвращает (PendingIdx == INDEX_NONE) ? nullptr : &Chunks[PendingIdx]
```

<a id="sym-1425097"></a>

## UE::IoStore::FOnDemandInstallCache::FPendingChunks::ContainsChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2647 · function

```
bool UE::IoStore::FOnDemandInstallCache::FPendingChunks::ContainsChunk(const FCasAddr & ChunkAddr) const
```

Возвращает результат ChunkAddrs.Contains с аргументами ChunkAddr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2647–2650

```
2649 Возвращает ChunkAddrs.Contains(ChunkAddr)
```

<a id="sym-1425098"></a>

## UE::IoStore::FOnDemandInstallCache::FCacheState::FCacheState

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2660 · function

```
UE::IoStore::FOnDemandInstallCache::FCacheState::FCacheState(EOnDemandInstallCasType InType)
```

AST · строки 2660–2660

```
2660 Инициализирует — : Cas(InType)
2660 Пустое тело функции.
```

<a id="sym-1425099"></a>

## UE::IoStore::FOnDemandInstallCache::FOnDemandInstallCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2674 · prototype

```
UE::IoStore::FOnDemandInstallCache::FOnDemandInstallCache(const FOnDemandInstallCacheConfig & Config,FString RootDirectory,FOnDemandIoStore & IoStore,FDiskCacheGovernor & Governor)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425149)

<a id="sym-1425100"></a>

## UE::IoStore::FOnDemandInstallCache::~FOnDemandInstallCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2675 · prototype

```
UE::IoStore::FOnDemandInstallCache::~FOnDemandInstallCache()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425151)

<a id="sym-1425101"></a>

## UE::IoStore::FOnDemandInstallCache::Initialize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2678 · prototype

```
void UE::IoStore::FOnDemandInstallCache::Initialize(FSharedBackendContextRef Context)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425152)

Комментарий исходника

```
IIoDispatcherBackend
```

<a id="sym-1425102"></a>

## UE::IoStore::FOnDemandInstallCache::Shutdown

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2679 · prototype

```
void UE::IoStore::FOnDemandInstallCache::Shutdown()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425153)

<a id="sym-1425103"></a>

## UE::IoStore::FOnDemandInstallCache::ResolveIoRequests

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2680 · prototype

```
void UE::IoStore::FOnDemandInstallCache::ResolveIoRequests(FIoRequestList Requests,FIoRequestList & OutUnresolved)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425154)

<a id="sym-1425104"></a>

## UE::IoStore::FOnDemandInstallCache::GetCompletedIoRequests

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2681 · prototype

```
FIoRequestImpl * UE::IoStore::FOnDemandInstallCache::GetCompletedIoRequests()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425155)

<a id="sym-1425105"></a>

## UE::IoStore::FOnDemandInstallCache::CancelIoRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2682 · prototype

```
void UE::IoStore::FOnDemandInstallCache::CancelIoRequest(FIoRequestImpl * Request)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425156)

<a id="sym-1425106"></a>

## UE::IoStore::FOnDemandInstallCache::UpdatePriorityForIoRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2683 · prototype

```
void UE::IoStore::FOnDemandInstallCache::UpdatePriorityForIoRequest(FIoRequestImpl * Request)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425157)

<a id="sym-1425107"></a>

## UE::IoStore::FOnDemandInstallCache::DoesChunkExist

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2684 · prototype

```
bool UE::IoStore::FOnDemandInstallCache::DoesChunkExist(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425158)

<a id="sym-1425108"></a>

## UE::IoStore::FOnDemandInstallCache::GetSizeForChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2685 · prototype

```
TIoStatusOr<uint64> UE::IoStore::FOnDemandInstallCache::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425159)

<a id="sym-1425109"></a>

## UE::IoStore::FOnDemandInstallCache::OpenMapped

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2686 · prototype

```
TIoStatusOr<FIoMappedRegion> UE::IoStore::FOnDemandInstallCache::OpenMapped(const FIoChunkId & ChunkId,const FIoReadOptions & Options)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425160)

<a id="sym-1425110"></a>

## UE::IoStore::FOnDemandInstallCache::GetName

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2687 · prototype

```
const TCHAR * UE::IoStore::FOnDemandInstallCache::GetName() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425161)

<a id="sym-1425111"></a>

## UE::IoStore::FOnDemandInstallCache::BeginInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2690 · prototype

```
TUniquePtr<FInstallCacheHandle> UE::IoStore::FOnDemandInstallCache::BeginInstall()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425170)

Комментарий исходника

```
IOnDemandInstallCache
```

<a id="sym-1425112"></a>

## UE::IoStore::FOnDemandInstallCache::PinCachedChunks

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2691 · prototype

```
void UE::IoStore::FOnDemandInstallCache::PinCachedChunks(FInstallCacheHandle & Handle,const FOnDemandInternalContentHandle & ContentHandle,const FOnDemandChunkInfoList & Chunks,TFunctionRef<void (int32,bool)> OnChunkFound)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425171)

<a id="sym-1425113"></a>

## UE::IoStore::FOnDemandInstallCache::PinChunks

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2692 · prototype

```
void UE::IoStore::FOnDemandInstallCache::PinChunks(FInstallCacheHandle & Handle,const FOnDemandInternalContentHandle & ContentHandle,const FOnDemandChunkInfoList & Chunks,TFunctionRef<void (int32)> OnChunkFound)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425172)

<a id="sym-1425114"></a>

## UE::IoStore::FOnDemandInstallCache::PutChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2693 · prototype

```
FResult UE::IoStore::FOnDemandInstallCache::PutChunk(EIoChunkType ChunkType,FIoBuffer && Chunk,const FCasAddr & ChunkHash)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425173)

<a id="sym-1425115"></a>

## UE::IoStore::FOnDemandInstallCache::PostPutChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2694 · prototype

```
void UE::IoStore::FOnDemandInstallCache::PostPutChunk(FInstallCacheHandle & Handle,EIoChunkType ChunkType)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425174)

<a id="sym-1425116"></a>

## UE::IoStore::FOnDemandInstallCache::BeginPurge

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2695 · prototype

```
FInstallCachePurgeHandle UE::IoStore::FOnDemandInstallCache::BeginPurge(EIoChunkType ChunkType)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425176)

<a id="sym-1425117"></a>

## UE::IoStore::FOnDemandInstallCache::AddToPurge

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2696 · prototype

```
void UE::IoStore::FOnDemandInstallCache::AddToPurge(FInstallCachePurgeHandle & Handle,EIoChunkType ChunkType,uint64 Size)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425177)

<a id="sym-1425118"></a>

## UE::IoStore::FOnDemandInstallCache::Purge

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2697 · prototype

```
FResult UE::IoStore::FOnDemandInstallCache::Purge(const FInstallCachePurgeHandle & Handle)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425178)

<a id="sym-1425119"></a>

## UE::IoStore::FOnDemandInstallCache::PurgeAllUnreferenced

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2698 · prototype

```
FResult UE::IoStore::FOnDemandInstallCache::PurgeAllUnreferenced(EOnDemandInstallCasType CasType,bool bDefrag,const uint64 * BytesToPurge=nullptr)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425180)

<a id="sym-1425120"></a>

## UE::IoStore::FOnDemandInstallCache::DefragAll

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2699 · prototype

```
FResult UE::IoStore::FOnDemandInstallCache::DefragAll(EOnDemandInstallCasType CasType,const uint64 * BytesToFree=nullptr)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425182)

<a id="sym-1425121"></a>

## UE::IoStore::FOnDemandInstallCache::EagerDefrag

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2700 · prototype

```
FResult UE::IoStore::FOnDemandInstallCache::EagerDefrag(FInstallCacheHandle & Handle)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425184)

<a id="sym-1425122"></a>

## UE::IoStore::FOnDemandInstallCache::IsEagerDefragRequired

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2701 · prototype

```
bool UE::IoStore::FOnDemandInstallCache::IsEagerDefragRequired(FInstallCacheHandle & Handle)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425185)

<a id="sym-1425123"></a>

## UE::IoStore::FOnDemandInstallCache::ConditionallyFlushInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2702 · prototype

```
FResult UE::IoStore::FOnDemandInstallCache::ConditionallyFlushInstall(FInstallCacheHandle & Handle)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425190)

<a id="sym-1425124"></a>

## UE::IoStore::FOnDemandInstallCache::Verify

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2703 · prototype

```
FResult UE::IoStore::FOnDemandInstallCache::Verify()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425191)

<a id="sym-1425125"></a>

## UE::IoStore::FOnDemandInstallCache::FlushLastAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2704 · prototype

```
FResult UE::IoStore::FOnDemandInstallCache::FlushLastAccess(const TStaticArray<bool,EOnDemandInstallCasType::Count> & bFlushCasLastAccess)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425207)

<a id="sym-1425126"></a>

## UE::IoStore::FOnDemandInstallCache::UpdateLastAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2705 · prototype

```
void UE::IoStore::FOnDemandInstallCache::UpdateLastAccess(TConstArrayView<FCasAddr> ChunkAddrs,TStaticArray<bool,EOnDemandInstallCasType::Count> & bInOutLastAccessDirty)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425208)

<a id="sym-1425127"></a>

## UE::IoStore::FOnDemandInstallCache::GetCacheUsage

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2708 · prototype

```
FOnDemandInstallCacheUsage UE::IoStore::FOnDemandInstallCache::GetCacheUsage()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425209)

<a id="sym-1425128"></a>

## UE::IoStore::FOnDemandInstallCache::RegisterConsoleCommands

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2711 · prototype

```
void UE::IoStore::FOnDemandInstallCache::RegisterConsoleCommands()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425194)

<a id="sym-1425129"></a>

## UE::IoStore::FOnDemandInstallCache::Reset

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2712 · prototype

```
FResult UE::IoStore::FOnDemandInstallCache::Reset()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425196)

<a id="sym-1425130"></a>

## UE::IoStore::FOnDemandInstallCache::InitialVerify

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2713 · prototype

```
FResult UE::IoStore::FOnDemandInstallCache::InitialVerify()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425197)

<a id="sym-1425131"></a>

## UE::IoStore::FOnDemandInstallCache::AddReferencesToBlocks

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2714 · prototype

```
void UE::IoStore::FOnDemandInstallCache::AddReferencesToBlocks(const FCacheState & CacheState,const TArray<FSharedOnDemandContainer> & Containers,const TArray<TBitArray<>> & ChunkEntryIndices,FCasBlockInfoMap & BlockInfoMap,uint64 & OutTotalReferencedBytes) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425198)

<a id="sym-1425132"></a>

## UE::IoStore::FOnDemandInstallCache::PurgeInternal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2720 · prototype

```
FResult UE::IoStore::FOnDemandInstallCache::PurgeInternal(FCacheState & CacheState,FCasBlockInfoMap & BlockInfo,uint64 TotalBytesToPurge,uint64 & OutTotalPurgedBytes)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425200)

<a id="sym-1425133"></a>

## UE::IoStore::FOnDemandInstallCache::Defrag

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2725 · prototype

```
FResult UE::IoStore::FOnDemandInstallCache::Defrag(FCacheState & CacheState,const TArray<FSharedOnDemandContainer> & Containers,const TArray<TBitArray<>> & ChunkEntryIndices,FCasBlockInfoMap & BlockInfo,const uint64 * TotalBytesToFree=nullptr,uint64 * OutTotalFreedBytes=nullptr)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425203)

<a id="sym-1425134"></a>

## UE::IoStore::FOnDemandInstallCache::Resolve

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2732 · prototype

```
bool UE::IoStore::FOnDemandInstallCache::Resolve(FIoRequestImpl * Request)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425162)

<a id="sym-1425135"></a>

## UE::IoStore::FOnDemandInstallCache::ResolveFromCas

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2733 · prototype

```
bool UE::IoStore::FOnDemandInstallCache::ResolveFromCas(FCacheState & CacheState,FIoRequestImpl * Request)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425163)

<a id="sym-1425136"></a>

## UE::IoStore::FOnDemandInstallCache::CompleteRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2734 · prototype

```
void UE::IoStore::FOnDemandInstallCache::CompleteRequest(FIoRequestImpl * Request,EIoErrorCode Status)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425215)

<a id="sym-1425137"></a>

## UE::IoStore::FOnDemandInstallCache::Flush

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2735 · prototype

```
FResult UE::IoStore::FOnDemandInstallCache::Flush(EOnDemandInstallCasType CasType)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425210)

<a id="sym-1425138"></a>

## UE::IoStore::FOnDemandInstallCache::FlushPendingChunks

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2736 · prototype

```
FResult UE::IoStore::FOnDemandInstallCache::FlushPendingChunks(FCacheState & CacheState,FPendingChunks & Chunks,int64 UtcAccessTicks=0,int64 UtcModificationTicks=0)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425211)

<a id="sym-1425139"></a>

## UE::IoStore::FOnDemandInstallCache::FlushPendingChunksImpl

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2737 · prototype

```
FResult UE::IoStore::FOnDemandInstallCache::FlushPendingChunksImpl(FCacheState & CacheState,const FPendingChunks & Chunks,int64 UtcAccessTicks=0,int64 UtcModificationTicks=0)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425213)

<a id="sym-1425140"></a>

## UE::IoStore::FOnDemandInstallCache::GetJournalFilename

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2738 · function

```
FString UE::IoStore::FOnDemandInstallCache::GetJournalFilename() const
```

AST · строки 2738–2738

```
2738 Возвращает CacheDirectory / TEXT("cas.jrn")
```

<a id="sym-1425141"></a>

## UE::IoStore::FOnDemandInstallCache::GetSnapshotFilename

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2739 · function

```
FString UE::IoStore::FOnDemandInstallCache::GetSnapshotFilename() const
```

AST · строки 2739–2739

```
2739 Возвращает CacheDirectory / TEXT("cas.snp")
```

<a id="sym-1425142"></a>

## UE::IoStore::FOnDemandInstallCache::GetCacheState

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2740 · prototype

```
FCacheState * UE::IoStore::FOnDemandInstallCache::GetCacheState(EOnDemandInstallCasType CacheType)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425216)

<a id="sym-1425143"></a>

## UE::IoStore::FOnDemandInstallCache::GetCacheState

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2741 · prototype

```
const FCacheState * UE::IoStore::FOnDemandInstallCache::GetCacheState(EOnDemandInstallCasType CacheType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1425144"></a>

## UE::IoStore::FOnDemandInstallCache::GetCasType

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2742 · prototype

```
EOnDemandInstallCasType UE::IoStore::FOnDemandInstallCache::GetCasType(EIoChunkType ChunkType) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425169)

<a id="sym-1425145"></a>

## UE::IoStore::FOnDemandInstallCache::PurgeInternal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2743 · prototype

```
FResult UE::IoStore::FOnDemandInstallCache::PurgeInternal(EOnDemandInstallCasType CasType,uint64 BytesToInstall)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425179)

<a id="sym-1425146"></a>

## UE::IoStore::FOnDemandInstallCache::EagerDefragInternal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2744 · prototype

```
FResult UE::IoStore::FOnDemandInstallCache::EagerDefragInternal(EOnDemandInstallCasType CasType,TConstArrayView<FEagerDefragChunkList> ChunkHahses)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425186)

<a id="sym-1425147"></a>

## UE::IoStore::FOnDemandInstallCache::PutChunkInternal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2745 · prototype

```
FResult UE::IoStore::FOnDemandInstallCache::PutChunkInternal(EOnDemandInstallCasType CasType,FIoBuffer && Chunk,const FCasAddr & ChunkAddr)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425175)

<a id="sym-1425148"></a>

## UE::IoStore::FOnDemandInstallCache::MakeInstallCacheErrorState

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2746 · prototype

```
UE::IoStore::OnDemand::FInstallCacheErrorState UE::IoStore::FOnDemandInstallCache::MakeInstallCacheErrorState(FCacheState & CacheState,uint64 TotalCachedBytes=0,uint64 RequestedBytes=0,uint32 LineNo=__builtin_LINE ())
```

[Разбор связанной реализации](symbols-1426.md#sym-1425218)

<a id="sym-1425149"></a>

## UE::IoStore::FOnDemandInstallCache::FOnDemandInstallCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2764 · function

```
UE::IoStore::FOnDemandInstallCache::FOnDemandInstallCache(const FOnDemandInstallCacheConfig & Config,FString RootDirectory,FOnDemandIoStore & InIoStore,FDiskCacheGovernor & InGovernor)
```

AST · строки 2764–3017

```
2765 Инициализирует — : IoStore(InIoStore) , Governor(InGovernor) , CacheDirectory(MoveTemp(RootDirectory)) , MaxJournalSize(Config.JournalMaxSize)
2770 Объявляет — using namespace UE::IoStore::OnDemand;
2772 Объявляет — const TStaticArray<int32, EOnDemandInstallCasType::Count>& CVarEagerDefragBlockCountByType = CVars::EagerDefragBlockCount();
2774 Объявляет — FResult InitResult = MakeValue();
2776 Вызывает CacheStates.Empty(Config.CasConfig.Num())
2777 Перебор — for (const FOnDemandInstallCasConfig& CasConfig : Config.CasConfig)
2779   Если (ensureAlways(CasConfig.Type != EOnDemandInstallCasType::None) == false)
2781     Переходит к следующей итерации — continue;
2784   Объявляет — FCacheState& CacheState = CacheStates.Emplace_GetRef(CasConfig.Type);
2786   Записывает в CacheState.MaxCacheSize значение CasConfig.DiskQuota
2788   Записывает в InitResult значение CacheState.Cas.Configure(CasConfig)
2789   Если (InitResult.HasError())
2791     Вызывает UE_LOGFMT(LogIoStoreOnDemand, Fatal, "Failed to configure install cache CAS {CasType}, error: {Error}", LexToString(CasConfig.Type), InitResult.GetError())
2792     Завершает вызов без значения
2795   Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Initializing install cache CAS %ls, MaxCacheSize=%.2lf MiB, MaxJournalSize=%.2lf KiB, MaxBlockSize=%.2lf MiB, MinBlockSize=%.2lf MiB", LexToString(CasConfig.Type), ToMiB(CacheState.MaxCacheSize), ToKiB(MaxJournalSize), ToMiB(CacheState.Cas.GetMaxBlockSize()), ToMiB(CacheState.Cas.GetMinBlockSize()))
2798   Объявляет — const uint64 MinDiskQuota = 2 * CacheState.Cas.GetMaxBlockSize();
2799   Если (CacheState.MaxCacheSize < MinDiskQuota)
2801     Вызывает UE_LOGF(LogIoStoreOnDemand, Fatal, "Failed to initialize install cache CAS %ls - disk quota must be at least %.2lf MiB", LexToString(CasConfig.Type), ToMiB(MinDiskQuota))
2802     Завершает вызов без значения
2806   Обновляет CacheState.MaxCacheSize операцией -= с CacheState.Cas.GetMaxBlockSize()
2807   Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Effective MaxCacheSize for CAS %ls without defragmentation space is MaxCacheSize=%.2lf MiB", LexToString(CasConfig.Type), ToMiB(CacheState.MaxCacheSize))
2809   Объявляет — TStringBuilder<256> CasDirectory;
2810   Вызывает FPathViews::Append(CasDirectory, CacheDirectory, CasConfig.CasSubdirectory)
2812   Записывает в CacheState.EagerDefragBlockCount значение CasConfig.EagerDefragBlockCount
2813   Объявляет — const int32 CVarEagerDefragBlockCount = CVarEagerDefragBlockCountByType[CasConfig.Type];
2815   Объявляет — const uint64 MaxBlockCount = CacheState.MaxCacheSize / CasConfig.MaxBlockSize;
2816   Если (CVarEagerDefragBlockCount >= 0)
2818     Если (MaxBlockCount <= CVarEagerDefragBlockCount)
2820       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "CAS %ls - CVar iostore.EagerDefragBlockCount must be less than the maximum number of blocks the cache can accomodate. Ignoring CVar value.", LexToString(CasConfig.Type))
2822     Иначе
2824       Записывает в CacheState.EagerDefragBlockCount значение CVarEagerDefragBlockCount
2828   Если (MaxBlockCount <= CacheState.EagerDefragBlockCount)
2830     Вызывает UE_LOGF(LogIoStoreOnDemand, Fatal, "Failed to initialize install cache CAS %ls - EagerDefragBlockCount must be less than the maximum number of blocks the cache can accomodate", LexToString(CasConfig.Type))
2831     Завершает вызов без значения
2834   Записывает в InitResult значение CacheState.Cas.Initialize(CasDirectory)
2835   Если (InitResult.HasError())
2837     Вызывает UE_LOGFMT(LogIoStoreOnDemand, Fatal, "Failed to initialize install cache CAS {CasType}, error: {Error}", LexToString(CasConfig.Type), InitResult.GetError())
2838     Завершает вызов без значения
2842 Если (CacheStates.IsEmpty())
2844   Вызывает UE_LOGF(LogIoStoreOnDemand, Fatal, UTF8TEXT("Failed to configure install cache CAS! No valid configurations!"))
2847 Объявляет — const FString SnapshotFilename = GetSnapshotFilename();
2848 Объявляет — const FString JournalFilename = GetJournalFilename();
2851 Если (InitResult.HasValue())
2853   Если (FCasSnapshot::TempFilesExist(SnapshotFilename, JournalFilename))
2855     Записывает в InitResult значение MakeSnapshotError<void>( ECasErrorCode::InitializeFailed, EIoErrorCode::FileCorrupt, FString::Printf(TEXT("Last snapshot update is incomplete, snapshot is in an inconsistent state")))
2862 Если (InitResult.HasValue())
2864   Объявляет — IFileManager& Ifm = IFileManager::Get();
2865   Если (Ifm.FileSize(*JournalFilename) > int64(MaxJournalSize))
2867     Объявляет — TResult<int64> SnapshotResult = FCasSnapshot::AppendAndResetJournal(SnapshotFilename, JournalFilename);
2868     Если (SnapshotResult.HasValue())
2870       Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Saved CAS snapshot '%ls' %.2lf KiB", *SnapshotFilename, ToKiB(SnapshotResult.GetValue()))
2872     Иначе
2874       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to update CAS snapshot from journal '%ls', error '%ls'", *JournalFilename, *SnapshotResult.GetError().GetErrorMessage(true).ToString())
2877       Записывает в InitResult значение MakeError(SnapshotResult.StealError())
2883 Если (InitResult.HasValue())
2885   Объявляет — int64 SnapshotSize = -1;
2886   Объявляет — TResult<FCasSnapshot> SnapshotResult = FCasSnapshot::Load(SnapshotFilename, &SnapshotSize);
2887   Если (SnapshotResult.HasValue())
2889     Объявляет — FCasSnapshot Snapshot = SnapshotResult.StealValue();
2891     Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Loaded CAS snapshot '%ls' %.2lf KiB", *SnapshotFilename, ToKiB(SnapshotSize))
2893     Перебор — for (FCacheState& CacheState : CacheStates)
2895       Объявляет — FCasSnapshot::FCasState* SnapshotCasState = Algo::FindBy(Snapshot.CasState, CacheState.Cas.GetType(), &FCasSnapshot::FCasState::CasType);
2896       Если (SnapshotCasState)
2898         Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Loaded %ls CAS state from snapshot with %d blocks and %d chunk locations", LexToString(CacheState.Cas.GetType()), SnapshotCasState->Blocks.Num(), SnapshotCasState->ChunkLocations.Num())
2901         Записывает в CacheState.CurrentBlock значение SnapshotCasState->CurrentBlockId
2902         Вызывает CacheState.Cas.LoadSnapshot(MoveTemp(*SnapshotCasState))
2906   Иначе
2906     Если (const FCasSnapshotError* Payload = SnapshotResult.GetError().GetErrorContext<CasSnapshotError>())
2909       Если (Payload->IoErrorCode != EIoErrorCode::NotFound)
2911         Записывает в InitResult значение MakeError(SnapshotResult.StealError())
2916 Если (InitResult.HasValue())
2919   Записывает в InitResult значение FCasJournal::Replay(JournalFilename, [this](const FCasJournal::FEntry& JournalEntry) { FResult Result = MakeValue(); FCacheState* CacheState = Algo::FindBy(CacheStates, JournalEntry.CasType(), Projection(&FCacheState::Cas, &FCas::GetType)); if (CacheState == nullptr) { // This cache state is not currently configured and there's no way to partially cleanup the cache right now.
				// For now, just issue an error and wipe the cache.
				// TODO: IadMultiCAS: Need a way to reset a cache type if we remove it.
				//		TODO: Scan root dir for cache subdirs that are unknown and delete them.
				//		TODO: When making a snapshot, strip any cache types that aren't currently configured. return MakeJournalError(ECasErrorCode::ReplayJournalFailed, EIoErrorCode::InvalidParameter, FString::Printf(TEXT("Journal Entry references an invalid cache type %s"), LexToString(JournalEntry.CasType()))); } Result = CacheState->Cas.ApplyJournalEntry(JournalEntry); if (Result.HasError()) { return Result; } switch(JournalEntry.Type()) { case FCasJournal::FEntry::EType::BlockCreated: { const FCasJournal::FEntry::FBlockOperation& Op = JournalEntry.BlockOperation; CacheState->CurrentBlock = Op.BlockId; break; } case FCasJournal::FEntry::EType::BlockDeleted: { const FCasJournal::FEntry::FBlockOperation& Op = JournalEntry.BlockOperation; FCasBlockId MaybeCurrentBlock = Op.BlockId; CacheState->CurrentBlock.compare_exchange_strong(MaybeCurrentBlock, FCasBlockId::Invalid); break; } }; return Result; })
2962 Если (InitResult.HasError())
2964   Если (const FCasJournalError* Payload = InitResult.GetError().GetErrorContext<CasJournalError>())
2966     Если (Payload->CasErrorCode == ECasErrorCode::ReplayJournalFailed && Payload->IoErrorCode == EIoErrorCode::NotFound)
2969       Если (InitResult = FCasJournal::Create(JournalFilename); InitResult.HasValue())
2971         Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Created CAS journal '%ls'", *JournalFilename)
2973         Перебор — for (FCacheState& CacheState : CacheStates)
2976           Объявляет — FString CasRootDir = CacheState.Cas.GetRootDirectory();
2977           Объявляет — const bool bDeleteExisting = true;
2978           Записывает в InitResult значение CacheState.Cas.Initialize(CasRootDir, bDeleteExisting)
2979           Если (InitResult.HasError())
2981             Выходит из ближайшего цикла или switch — break;
2990 Если (InitResult.HasValue())
2992   Записывает в InitResult значение InitialVerify()
2996 Если (InitResult.HasError())
2998   Вызывает UE_LOGFMT(LogIoStoreOnDemand, Error, "Resetting install cache, reason: {Error}", *InitResult.GetError().GetErrorMessage(true).ToString())
3000   Вызывает FOnDemandInstallCacheStats::OnStartupError(InitResult)
3001   Записывает в InitResult значение Reset()
3004 Если (InitResult.HasValue())
3006   Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Install cache Ok!")
3007   Вызывает RegisterConsoleCommands()
3008   Перебор — for (FCacheState& CacheState : CacheStates)
3010     Вызывает CacheState.Cas.Compact()
3013 Иначе
3015   Вызывает UE_LOGFMT(LogIoStoreOnDemand, Fatal, "Failed to initialize install cache, reason: {Error}", *InitResult.GetError().GetErrorMessage(true).ToString())
```

<a id="sym-1425150"></a>

## UE::IoStore::FOnDemandInstallCache::FOnDemandInstallCache::__anon0ae5afea0a02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 2920 · function

```
UE::IoStore::FOnDemandInstallCache::FOnDemandInstallCache::__anon0ae5afea0a02(const FCasJournal::FEntry& JournalEntry)
```

Лямбда AST · строки 2920–2958

```
2919 Захват лямбды — [this]
2921 Объявляет — FResult Result = MakeValue();
2922 Объявляет — FCacheState* CacheState = Algo::FindBy(CacheStates, JournalEntry.CasType(), Projection(&FCacheState::Cas, &FCas::GetType));
2923 Если (CacheState == nullptr)
2930   Возвращает MakeJournalError(ECasErrorCode::ReplayJournalFailed, EIoErrorCode::InvalidParameter, FString::Printf(TEXT("Journal Entry references an invalid cache type %s"), LexToString(JournalEntry.CasType())))
2934 Записывает в Result значение CacheState->Cas.ApplyJournalEntry(JournalEntry)
2935 Если (Result.HasError())
2937   Возвращает Result
2940 Выбор ветви — switch(JournalEntry.Type())
2942   Ветка FCasJournal::FEntry::EType::BlockCreated
2944     Объявляет — const FCasJournal::FEntry::FBlockOperation& Op = JournalEntry.BlockOperation;
2945     Записывает в CacheState->CurrentBlock значение Op.BlockId
2946     Выходит из ближайшего цикла или switch — break;
2948   Ветка FCasJournal::FEntry::EType::BlockDeleted
2950     Объявляет — const FCasJournal::FEntry::FBlockOperation& Op = JournalEntry.BlockOperation;
2951     Объявляет — FCasBlockId MaybeCurrentBlock = Op.BlockId;
2952     Вызывает CacheState->CurrentBlock.compare_exchange_strong(MaybeCurrentBlock, FCasBlockId::Invalid)
2953     Выходит из ближайшего цикла или switch — break;
2955 Операция — ;
2957 Возвращает Result
```

<a id="sym-1425151"></a>

## UE::IoStore::FOnDemandInstallCache::~FOnDemandInstallCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3019 · function

```
UE::IoStore::FOnDemandInstallCache::~FOnDemandInstallCache()
```

AST · строки 3019–3021

```
3020 Пустое тело функции.
```

<a id="sym-1425152"></a>

## UE::IoStore::FOnDemandInstallCache::Initialize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3023 · function

```
void UE::IoStore::FOnDemandInstallCache::Initialize(FSharedBackendContextRef Context)
```

Выполняет присваивание BackendContext из Context. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3023–3026

```
3025 Записывает в BackendContext значение Context
```

<a id="sym-1425153"></a>

## UE::IoStore::FOnDemandInstallCache::Shutdown

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3028 · function

```
void UE::IoStore::FOnDemandInstallCache::Shutdown()
```

AST · строки 3028–3060

```
3030 Перебор — for (FCacheState& CacheState : CacheStates)
3032   Если (FResult Result = FlushPendingChunksImpl(CacheState, CacheState.PendingChunks); Result.HasError())
3034     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to flush pending chunks on shutdown for %ls, reason '%ls'", LexToString(CacheState.Cas.GetType()), *Result.GetError().GetErrorMessage(true).ToString())
3039 Объявляет — const FString JournalFile = GetJournalFilename();
3040 Перебор — for (FCacheState& CacheState : CacheStates)
3042   Объявляет — FCasJournal::FTransaction Transaction = FCasJournal::Begin(CacheState.Cas.GetType(), JournalFile);
3044   Объявляет — FCas::FLastAccess LastAccess = CacheState.Cas.GetAndClearDirtyLastAccess();
3045   Вызывает JournalLastAccess(Transaction, LastAccess)
3047   Если (FResult Result = FCasJournal::Commit(MoveTemp(Transaction)); Result.HasError())
3049     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to update CAS journal '%ls' with block timestamp(s), error '%ls'", *JournalFile, *LexToString(Result.GetError()))
3054 Ветка препроцессора — #if UE_IAD_DEBUG_CONSOLE_CMDS
3055   Перебор — for (IConsoleCommand* Cmd : ConsoleCommands)
3057     Вызывает IConsoleManager::Get().UnregisterConsoleObject(Cmd)
```

<a id="sym-1425154"></a>

## UE::IoStore::FOnDemandInstallCache::ResolveIoRequests

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3062 · function

```
void UE::IoStore::FOnDemandInstallCache::ResolveIoRequests(FIoRequestList Requests,FIoRequestList & OutUnresolved)
```

AST · строки 3062–3071

```
3064 Цикл с условием — while (FIoRequestImpl* Request = Requests.PopHead())
3066   Если (Resolve(Request) == false)
3068     Вызывает OutUnresolved.AddTail(Request)
```

<a id="sym-1425155"></a>

## UE::IoStore::FOnDemandInstallCache::GetCompletedIoRequests

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3073 · function

```
FIoRequestImpl * UE::IoStore::FOnDemandInstallCache::GetCompletedIoRequests()
```

AST · строки 3073–3088

```
3075 Объявляет — FIoRequestList LocalCompleted;
3077 Объявляет — UE::TUniqueLock Lock(Mutex);
3078 Записывает в LocalCompleted значение MoveTemp(CompletedRequests)
3079 Записывает в CompletedRequests значение FIoRequestList()
3082 Перебор — for (FIoRequestImpl& Completed : LocalCompleted)
3084   Объявляет — TUniquePtr<FChunkRequest> Detached = FChunkRequest::Detach(Completed);
3087 Возвращает LocalCompleted.GetHead()
```

<a id="sym-1425156"></a>

## UE::IoStore::FOnDemandInstallCache::CancelIoRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3090 · function

```
void UE::IoStore::FOnDemandInstallCache::CancelIoRequest(FIoRequestImpl * Request)
```

AST · строки 3090–3100

```
3092 Вызывает check(Request != nullptr)
3093 Если (FChunkRequest* ChunkRequest = FChunkRequest::Get(*Request))
3095   Если (ChunkRequest->FileReadRequest.IsValid())
3097     Вызывает ChunkRequest->FileReadRequest->Cancel()
```

<a id="sym-1425157"></a>

## UE::IoStore::FOnDemandInstallCache::UpdatePriorityForIoRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3102 · function

```
void UE::IoStore::FOnDemandInstallCache::UpdatePriorityForIoRequest(FIoRequestImpl * Request)
```

AST · строки 3102–3104

```
3103 Пустое тело функции.
```

<a id="sym-1425158"></a>

## UE::IoStore::FOnDemandInstallCache::DoesChunkExist

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3106 · function

```
bool UE::IoStore::FOnDemandInstallCache::DoesChunkExist(const FIoChunkId & ChunkId) const
```

AST · строки 3106–3133

```
3108 Объявляет — EIoErrorCode ErrorCode = EIoErrorCode::UnknownChunkID;
3109 Если (FOnDemandChunkInfo ChunkInfo = IoStore.GetInstalledChunkInfo(ChunkId, ErrorCode))
3111   Перебор — for (const FCacheState& CacheState : CacheStates)
3113     Объявляет — const bool bAllowReadFromPendingChunks = CacheState.Cas.GetType() != EOnDemandInstallCasType::MMap;
3114     Если (bAllowReadFromPendingChunks)
3116       Объявляет — TSharedLock SharedLock(CacheState.PendingChunks.SharedMutex);
3118       Если (CacheState.PendingChunks.ContainsChunk(ChunkInfo.Hash()))
3120         Возвращает true
3124     Объявляет — const FCasLocation CasLoc = CacheState.Cas.FindChunk(ChunkInfo.Hash());
3125     Если (CasLoc.IsValid())
3127       Возвращает true
3132 Возвращает false
```

<a id="sym-1425159"></a>

## UE::IoStore::FOnDemandInstallCache::GetSizeForChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3135 · function

```
TIoStatusOr<uint64> UE::IoStore::FOnDemandInstallCache::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

AST · строки 3135–3144

```
3137 Объявляет — EIoErrorCode ErrorCode = EIoErrorCode::UnknownChunkID;
3138 Если (FOnDemandChunkInfo ChunkInfo = IoStore.GetInstalledChunkInfo(ChunkId, ErrorCode))
3140   Возвращает ChunkInfo.RawSize()
3143 Возвращает FIoStatus(ErrorCode)
```

<a id="sym-1425160"></a>

## UE::IoStore::FOnDemandInstallCache::OpenMapped

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3146 · function

```
TIoStatusOr<FIoMappedRegion> UE::IoStore::FOnDemandInstallCache::OpenMapped(const FIoChunkId & ChunkId,const FIoReadOptions & Options)
```

AST · строки 3146–3319

```
3148 Если (!FPlatformProperties::SupportsMemoryMappedFiles())
3150   Возвращает FIoStatus(EIoErrorCode::Unknown, TEXT("Platform does not support memory mapped files"))
3153 Ветка препроцессора — #if UE_ONDEMANDINSTALLCACHE_EXCLUSIVE_WRITE
3154   Возвращает FIoStatus(EIoErrorCode::Unknown, TEXT("OpenMapped is not supported with EXCLUSIVE_WRITE"))
3155   Ветка препроцессора — #else
3157     Если (Options.GetTargetVa() != nullptr)
3159       Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid read options"))
3162     Объявляет — EIoErrorCode ErrorCode = EIoErrorCode::UnknownChunkID;
3163     Объявляет — FOnDemandChunkInfo ChunkInfo = IoStore.GetInstalledChunkInfo(ChunkId, ErrorCode);
3164     Если (ChunkInfo.IsValid() == false)
3166       Если (ErrorCode == EIoErrorCode::NotInstalled)
3168         Ветка препроцессора — #if !UE_BUILD_SHIPPING
3169           Если (IOnDemandDevelopmentExtension* Ext = IoStore.TryGetDevelopmentExtension())
3171             Объявляет — TUtf8StringBuilder<128> Filename;
3172             Объявляет — TStringBuilder<128> Sb;
3173             Объявляет — FStringView PackageName = TryConvertChunkIdToPackageName(ChunkId, Filename, Sb);
3175             Если (Ext->GetUnreferencedIoChunkStatus( ChunkId, Filename.ToView(), PackageName, IsDevModeEnabled()) != EIoErrorCode::NotInstalled)
3181               Возвращает FIoStatus(EIoErrorCode::NotFound)
3185         Вызывает FOnDemandInstallCacheStats::OnReadCompleted(EOnDemandInstallCasType::None, EIoErrorCode::NotInstalled, 0)
3186         Возвращает FIoStatus(EIoErrorCode::NotInstalled)
3188       Возвращает FIoStatus(EIoErrorCode::NotFound)
3191     Объявляет — const uint64 RequestSize = FMath::Min<uint64>( Options.GetSize(), ChunkInfo.RawSize() - Options.GetOffset());
3195     Объявляет — TIoStatusOr<FIoOffsetAndLength> MaybeChunkRange = FIoChunkEncoding::GetChunkRange( ChunkInfo.RawSize(), ChunkInfo.BlockSize(), ChunkInfo.Blocks(), Options.GetOffset(), RequestSize);
3202     Если (MaybeChunkRange.IsOk() == false)
3204       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to get chunk range for OpenMapped")
3205       Вызывает FOnDemandInstallCacheStats::OnReadCompleted(EOnDemandInstallCasType::None, MaybeChunkRange.Status().GetErrorCode(), 0)
3206       Возвращает MaybeChunkRange.Status()
3209     Объявляет — const FIoOffsetAndLength ChunkRange = MaybeChunkRange.ConsumeValueOrDie();
3214     Объявляет — TDynamicUniqueLock<FCas> CasUniqueLock;
3216     Объявляет — FCasLocation CasLoc;
3217     Объявляет — FCacheState *pCacheState = nullptr;
3218     Перебор — for (FCacheState& CacheState : CacheStates)
3220       Объявляет — TDynamicUniqueLock LocalLock(CacheState.Cas);
3221       Записывает в CasLoc значение CacheState.Cas.FindChunk(ChunkInfo.Hash(), &UE::DeferLock)
3222       Если (CasLoc.IsValid())
3224         Записывает в pCacheState значение &CacheState
3225         Записывает в CasUniqueLock значение MoveTemp(LocalLock)
3226         Выходит из ближайшего цикла или switch — break;
3230     Объявляет — TResult<FSharedMappedFileHandle> FileOpenResult = MakeError(UE::IoStore::OnDemand::CasError());
3232     Цикл — for(;;)
3234       Если (CasLoc.IsValid() == false)
3238         Вызывает FOnDemandInstallCacheStats::OnReadCompleted(EOnDemandInstallCasType::None, EIoErrorCode::NotInstalled, 0)
3239         Возвращает FIoStatus(EIoErrorCode::NotInstalled, TEXT("IoChunk should be installed but was not found!"))
3244       Вызывает check(pCacheState)
3245       Объявляет — FCacheState& CacheState = *pCacheState;
3247       Объявляет — constexpr const bool bDirty = true;
3248       Если (CacheState.Cas.TrackAccessIf(ECasTrackAccessType::Granular, CasLoc.BlockId, bDirty, &UE::DeferLock))
3250         Вызывает IoStore.FlushLastAccess({}, nullptr)
3253       Объявляет — const int64 MaxSize = CasLoc.BlockOffset + ChunkRange.GetOffset() + ChunkRange.GetLength();
3255       Объявляет — TOptional<FSharedEventRef> BlockDeletedEvent;
3256       Записывает в FileOpenResult значение CacheState.Cas.OpenMapped(CasLoc.BlockId, MaxSize, &BlockDeletedEvent, &UE::DeferLock)
3257       Если (FileOpenResult.HasError())
3259         Объявляет — using namespace UE::IoStore::OnDemand;
3261         Если (BlockDeletedEvent)
3263           Вызывает CasUniqueLock.Unlock()
3266           Вызывает BlockDeletedEvent.GetValue()->Wait()
3269           Вызывает CasUniqueLock.Lock()
3270           Записывает в CasLoc значение CacheState.Cas.FindChunk(ChunkInfo.Hash(), &UE::DeferLock)
3271           Переходит к следующей итерации — continue;
3274         Объявляет — const FString Filename = CacheState.Cas.GetBlockFilename(CasLoc.BlockId);
3275         Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to open CAS block '%ls' in CAS %ls for mapped reading, reason '%ls'", *Filename, LexToString(CacheState.Cas.GetType()), *FileOpenResult.GetError().GetErrorMessage(true).ToString())
3278         Если (const FCasError* Payload = FileOpenResult.GetError().GetErrorContext<CasError>())
3280           Объявляет — FIoStatus Status(Payload->IoErrorCode, Payload->SystemErrorCode, *LexToString(FileOpenResult.GetError()));
3281           Вызывает FOnDemandInstallCacheStats::OnReadCompleted(CacheState.Cas.GetType(), Status.GetErrorCode(), 0)
3282           Возвращает Status
3285         Объявляет — FIoStatus Status(EIoErrorCode::FileOpenFailed, *LexToString(FileOpenResult.GetError()));
3286         Вызывает FOnDemandInstallCacheStats::OnReadCompleted(CacheState.Cas.GetType(), Status.GetErrorCode(), 0)
3287         Возвращает Status
3290       Выходит из ближайшего цикла или switch — break;
3296     Вызывает CasUniqueLock.Unlock()
3298     Объявляет — const FCacheState& CacheState = *pCacheState;
3300     Объявляет — FSharedMappedFileHandle MappedHandle = FileOpenResult.StealValue();
3301     Объявляет — IMappedFileRegion* MappedRegion = MappedHandle->MapRegion(CasLoc.BlockOffset + ChunkRange.GetOffset(), ChunkRange.GetLength());
3302     Если (MappedRegion == nullptr)
3304       Объявляет — const FString Filename = CacheState.Cas.GetBlockFilename(CasLoc.BlockId);
3305       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to map region for chunk in %ls", *Filename)
3306       Объявляет — FIoStatus Status(EIoErrorCode::ReadError, TEXT("Failed to map region"));
3307       Вызывает FOnDemandInstallCacheStats::OnReadCompleted(CacheState.Cas.GetType(), Status.GetErrorCode(), 0)
3308       Возвращает Status
3311     Вызывает FOnDemandInstallCacheStats::OnReadCompleted(CacheState.Cas.GetType(), EIoErrorCode::Ok, ChunkRange.GetLength())
3313     Возвращает FIoMappedRegion { .MappedFileHandle = new FSharedMappedFileHandleProxy(CacheState.Cas.GetType(), MappedHandle.ToSharedRef()), .MappedFileRegion = MappedRegion }
```

<a id="sym-1425161"></a>

## UE::IoStore::FOnDemandInstallCache::GetName

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3321 · function

```
const TCHAR * UE::IoStore::FOnDemandInstallCache::GetName() const
```

Возвращает результат TEXT с аргументами "OnDemandInstallCache". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3321–3324

```
3323 Возвращает TEXT("OnDemandInstallCache")
```

<a id="sym-1425162"></a>

## UE::IoStore::FOnDemandInstallCache::Resolve

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3326 · function

```
bool UE::IoStore::FOnDemandInstallCache::Resolve(FIoRequestImpl * Request)
```

AST · строки 3326–3409

```
3328 Объявляет — EIoErrorCode ErrorCode = EIoErrorCode::UnknownChunkID;
3329 Объявляет — FOnDemandChunkInfo ChunkInfo = IoStore.GetInstalledChunkInfo(Request->ChunkId, ErrorCode);
3330 Если (ChunkInfo.IsValid() == false)
3332   Если (ErrorCode == EIoErrorCode::NotInstalled)
3334     Ветка препроцессора — #if !UE_BUILD_SHIPPING
3335       Если (IOnDemandDevelopmentExtension* Ext = IoStore.TryGetDevelopmentExtension())
3337         Объявляет — TUtf8StringBuilder<128> Filename;
3338         Объявляет — TStringBuilder<128> Sb;
3339         Объявляет — FStringView PackageName = TryConvertChunkIdToPackageName(Request->ChunkId, Filename, Sb);
3341         Если (Ext->GetUnreferencedIoChunkStatus( Request->ChunkId, Filename.ToView(), PackageName, IsDevModeEnabled()) != EIoErrorCode::NotInstalled)
3347           Возвращает false
3351     Вызывает CompleteRequest(Request, EIoErrorCode::NotInstalled)
3352     Возвращает true
3354   Возвращает false
3357 Объявляет — const uint64 RequestSize = FMath::Min<uint64>( Request->Options.GetSize(), ChunkInfo.RawSize() - Request->Options.GetOffset());
3361 Объявляет — TIoStatusOr<FIoOffsetAndLength> ChunkRange = FIoChunkEncoding::GetChunkRange( ChunkInfo.RawSize(), ChunkInfo.BlockSize(), ChunkInfo.Blocks(), Request->Options.GetOffset(), RequestSize);
3368 Если (ChunkRange.IsOk() == false)
3370   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to get chunk range")
3371   Вызывает CompleteRequest(Request, ChunkRange.Status().GetErrorCode())
3372   Возвращает true
3379 Вызывает FChunkRequest::Attach(*Request, new FChunkRequest( Request, MoveTemp(ChunkInfo), ChunkRange.ConsumeValueOrDie(), RequestSize))
3385 Объявляет — bool bFoundInCas = false;
3386 Перебор — for (FCacheState& CacheState : CacheStates)
3388   Если (ResolveFromCas(CacheState, Request))
3390     Записывает в bFoundInCas значение true
3391     Выходит из ближайшего цикла или switch — break;
3395 Если (!bFoundInCas)
3400   Объявляет — FChunkRequest& ChunkRequest = FChunkRequest::GetRef(*Request);
3401   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Pinned chunk was not found in the cache, Id: %ls, Hash: %ls", *LexToString(ChunkRequest.ChunkInfo.Id()), *LexToString(ChunkRequest.ChunkInfo.Hash()))
3403   Вызывает ensure(false)
3405   Вызывает CompleteRequest(Request, EIoErrorCode::NotInstalled)
3408 Возвращает true
```

<a id="sym-1425163"></a>

## UE::IoStore::FOnDemandInstallCache::ResolveFromCas

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3411 · function

```
bool UE::IoStore::FOnDemandInstallCache::ResolveFromCas(FCacheState & CacheState,FIoRequestImpl * Request)
```

AST с фрагментами · строки 3411–3578

```
3413 Объявляет — FChunkRequest& ChunkRequest = FChunkRequest::GetRef(*Request);
3415 Объявляет — const bool bAllowResolve = CacheState.Cas.GetType() != EOnDemandInstallCasType::MMap;
3421 Объявляет — TDynamicSharedLock SharedLock(CacheState.PendingChunks.SharedMutex);
3423 Объявляет — const FIoBuffer* PendingChunk = CacheState.PendingChunks.FindChunk(ChunkRequest.ChunkInfo.Hash());
3424 Если (PendingChunk != nullptr)
3426   Записывает в ChunkRequest.CasType значение CacheState.Cas.GetType()
3428   Если (bAllowResolve == false)
3431     Вызывает CompleteRequest(Request, EIoErrorCode::FileOpenFailed)
3432     Возвращает true
3435   Объявляет — FMemoryView BytesToRead = PendingChunk->GetView().Mid(ChunkRequest.ChunkRange.GetOffset(), ChunkRequest.EncodedChunk.GetSize());
3436   Вызывает check(BytesToRead.GetSize() == ChunkRequest.EncodedChunk.GetSize())
3437   Вызывает FMemory::Memcpy(ChunkRequest.EncodedChunk.GetData(), BytesToRead.GetData(), ChunkRequest.EncodedChunk.GetSize())
3439   Вызывает SharedLock.Unlock()
3441   Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, Request] { CompleteRequest(Request, EIoErrorCode::Ok); })
3446   Возвращает true
3450 Объявляет — const FCasLocation CasLoc = CacheState.Cas.FindChunk(ChunkRequest.ChunkInfo.Hash());
3451 Если (CasLoc.IsValid() == false)
3453   Возвращает false
3456 Записывает в ChunkRequest.CasType значение CacheState.Cas.GetType()
3458 Если (bAllowResolve == false)
3461   Вызывает CompleteRequest(Request, EIoErrorCode::FileOpenFailed)
3462   Возвращает true
3465 Вызывает TRACE_IOSTORE_BACKEND_REQUEST_STARTED(Request, this)
3466 Объявляет — constexpr const bool bDirty = true;
3467 Если (CacheState.Cas.TrackAccessIf(ECasTrackAccessType::Granular, CasLoc.BlockId, bDirty))
3469   Вызывает IoStore.FlushLastAccess({}, nullptr)
3472 Ветка препроцессора — #if UE_ONDEMANDINSTALLCACHE_EXCLUSIVE_WRITE
3473   Объявляет — const bool bIsLocationInCurrentBlock = CasLoc.BlockId == CacheState.CurrentBlock;
3474   Если (bIsLocationInCurrentBlock)
3478     Вызывает CacheState.ExclusivePipe.Launch(UE_SOURCE_LOCATION, [this, &CacheState, Request, CasLoc] { FChunkRequest& ChunkRequest = FChunkRequest::GetRef(*Request); EIoErrorCode Status = EIoErrorCode::FileOpenFailed; const FString Filename = CacheState.Cas.GetBlockFilename(CasLoc.BlockId); TResult<FSharedFileHandle> FileOpenResult = CacheState.Cas.OpenRead(CasLoc.BlockId); if (FileOpenResult.HasValue()) { Status = EIoErrorCode::ReadError; TSharedPtr<IFileHandle> FileHandle = FileOpenResult.StealValue(); const int64 CasBlockOffset = CasLoc.BlockOffset + ChunkRequest.ChunkRange.GetOffset(); if (Request->IsCancelled()) { UE_LOG(LogIoStoreOnDemand, Verbose, TEXT("Cancelled request - skipped seek to offset %" INT64_FMT " in CAS block '%s' in CAS %s"), CasBlockOffset, *Filename, LexToString(CacheState.Cas.GetType())); } else if (FileHandle->Seek(CasBlockOffset)) { const bool bOk = FileHandle->Read(ChunkRequest.EncodedChunk.GetData(), ChunkRequest.EncodedChunk.GetSize()); if (bOk) { Status = EIoErrorCode::Ok; } else { UE_LOG(LogIoStoreOnDemand, Error, TEXT("Failed to read %" UINT64_FMT " bytes at offset %" INT64_FMT " in CAS block '%s' in CAS %s"), ChunkRequest.EncodedChunk.GetSize(), CasBlockOffset, *Filename, LexToString(CacheState.Cas.GetType())); } } else { UE_LOG(LogIoStoreOnDemand, Error, TEXT("Failed to seek to offset %" INT64_FMT " in CAS block '%s' in CAS %s"), CasBlockOffset, *Filename, LexToString(CacheState.Cas.GetType())); } } else { UE_LOGFMT(LogIoStoreOnDemand, Error, "Failed to open CAS block '{Filename}' in CAS {CasType} for reading ({Error})", *Filename, LexToString(CacheState.Cas.GetType()), FileOpenResult.GetError().GetErrorMessage(true).ToString()); } UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, Request, Status] { CompleteRequest(Request, Status); }); }, UE::Tasks::ETaskPriority::BackgroundHigh)
3528     Возвращает true
3533 Объявляет — TResult<FSharedAsyncFileHandle> FileOpenResult = CacheState.Cas.OpenAsyncRead(CasLoc.BlockId);
3534 Если (FileOpenResult.HasError())
3536   Объявляет — const FString Filename = CacheState.Cas.GetBlockFilename(CasLoc.BlockId);
3537   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to open CAS block '%ls' in CAS %ls for async reading, reason '%ls'", *Filename, LexToString(CacheState.Cas.GetType()), *FileOpenResult.GetError().GetErrorMessage(true).ToString())
3539   Вызывает CompleteRequest(Request, EIoErrorCode::FileOpenFailed)
3540   Возвращает true
3543 Записывает в ChunkRequest.SharedFileHandle значение FileOpenResult.StealValue()
3546 Объявляет — UE::Tasks::FTaskEvent& CompleteReadTrigger = ChunkRequest.GetCompleteReadRequestTrigger();
3547 Объявляет — FAsyncFileCallBack Callback = [this, Request, &CompleteReadTrigger](bool bWasCancelled, IAsyncReadRequest* ReadRequest) { UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, Request, bWasCancelled] { const EIoErrorCode Status = bWasCancelled ? EIoErrorCode::ReadError : EIoErrorCode::Ok; CompleteRequest(Request, Status); }, CompleteReadTrigger); };
3557 Объявляет — TUniquePtr<IAsyncReadRequest> ReadRequest(ChunkRequest.SharedFileHandle->ReadRequest( CasLoc.BlockOffset + ChunkRequest.ChunkRange.GetOffset(), ChunkRequest.ChunkRange.GetLength(), EAsyncIOPriorityAndFlags::AIOP_BelowNormal, &Callback, ChunkRequest.EncodedChunk.GetData()));
3564 Если (ReadRequest.IsValid())
3566   Записывает в ChunkRequest.FileReadRequest значение MoveTemp(ReadRequest)
3567   Вызывает CompleteReadTrigger.Trigger()
3569 Иначе
3571   Вызывает CompleteReadTrigger.Trigger()
3573   Вызывает TRACE_IOSTORE_BACKEND_REQUEST_FAILED(Request)
3574   Вызывает CompleteRequest(Request, EIoErrorCode::ReadError)
3577 Возвращает true
```

<a id="sym-1425164"></a>

## UE::IoStore::FOnDemandInstallCache::ResolveFromCas::__anon0ae5afea0b02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3442 · function

```
UE::IoStore::FOnDemandInstallCache::ResolveFromCas::__anon0ae5afea0b02
```

Лямбда AST · строки 3442–3444

```
3441 Захват лямбды — [this, Request]
3443 Вызывает CompleteRequest(Request, EIoErrorCode::Ok)
```

<a id="sym-1425165"></a>

## UE::IoStore::FOnDemandInstallCache::ResolveFromCas::__anon0ae5afea0c02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3479 · function

```
UE::IoStore::FOnDemandInstallCache::ResolveFromCas::__anon0ae5afea0c02
```

Лямбда AST с фрагментами · строки 3479–3526

```
3478 Захват лямбды — [this, &CacheState, Request, CasLoc]
3480 Объявляет — FChunkRequest& ChunkRequest = FChunkRequest::GetRef(*Request);
3481 Объявляет — EIoErrorCode Status = EIoErrorCode::FileOpenFailed;
3483 Объявляет — const FString Filename = CacheState.Cas.GetBlockFilename(CasLoc.BlockId);
3485 Объявляет — TResult<FSharedFileHandle> FileOpenResult = CacheState.Cas.OpenRead(CasLoc.BlockId);
3486 Если (FileOpenResult.HasValue())
3488   Записывает в Status значение EIoErrorCode::ReadError
3490   Объявляет — TSharedPtr<IFileHandle> FileHandle = FileOpenResult.StealValue();
3491   Объявляет — const int64 CasBlockOffset = CasLoc.BlockOffset + ChunkRequest.ChunkRange.GetOffset();
3492   Если (Request->IsCancelled())
3494     Вызывает UE_LOG(LogIoStoreOnDemand, Verbose, TEXT("Cancelled request - skipped seek to offset %" INT64_FMT " in CAS block '%s' in CAS %s"), CasBlockOffset, *Filename, LexToString(CacheState.Cas.GetType()))
3497   Иначе
3497     Если (FileHandle->Seek(CasBlockOffset))
3499       Объявляет — const bool bOk = FileHandle->Read(ChunkRequest.EncodedChunk.GetData(), ChunkRequest.EncodedChunk.GetSize());
3500       Если (bOk)
3502         Записывает в Status значение EIoErrorCode::Ok
3504       Иначе
3506         Вызывает UE_LOG(LogIoStoreOnDemand, Error, TEXT("Failed to read %" UINT64_FMT " bytes at offset %" INT64_FMT " in CAS block '%s' in CAS %s"), ChunkRequest.EncodedChunk.GetSize(), CasBlockOffset, *Filename, LexToString(CacheState.Cas.GetType()))
3510     Иначе
3512       Вызывает UE_LOG(LogIoStoreOnDemand, Error, TEXT("Failed to seek to offset %" INT64_FMT " in CAS block '%s' in CAS %s"), CasBlockOffset, *Filename, LexToString(CacheState.Cas.GetType()))
3516 Иначе
3518   Вызывает UE_LOGFMT(LogIoStoreOnDemand, Error, "Failed to open CAS block '{Filename}' in CAS {CasType} for reading ({Error})", *Filename, LexToString(CacheState.Cas.GetType()), FileOpenResult.GetError().GetErrorMessage(true).ToString())
3522 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, Request, Status] { CompleteRequest(Request, Status); })
```

<a id="sym-1425166"></a>

## UE::IoStore::FOnDemandInstallCache::ResolveFromCas::__anon0ae5afea0c02::__anon0ae5afea0d02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3523 · function

```
UE::IoStore::FOnDemandInstallCache::ResolveFromCas::__anon0ae5afea0c02::__anon0ae5afea0d02
```

Лямбда AST · строки 3523–3525

```
3522 Захват лямбды — [this, Request, Status]
3524 Вызывает CompleteRequest(Request, Status)
```

<a id="sym-1425167"></a>

## UE::IoStore::FOnDemandInstallCache::ResolveFromCas::__anon0ae5afea0e02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3548 · function

```
UE::IoStore::FOnDemandInstallCache::ResolveFromCas::__anon0ae5afea0e02(bool bWasCancelled, IAsyncReadRequest* ReadRequest)
```

Лямбда AST · строки 3548–3555

```
3547 Захват лямбды — [this, Request, &CompleteReadTrigger]
3549 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, Request, bWasCancelled] { const EIoErrorCode Status = bWasCancelled ? EIoErrorCode::ReadError : EIoErrorCode::Ok; CompleteRequest(Request, Status); }, CompleteReadTrigger)
```

<a id="sym-1425168"></a>

## UE::IoStore::FOnDemandInstallCache::ResolveFromCas::__anon0ae5afea0e02::__anon0ae5afea0f02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3550 · function

```
UE::IoStore::FOnDemandInstallCache::ResolveFromCas::__anon0ae5afea0e02::__anon0ae5afea0f02
```

Лямбда AST · строки 3550–3553

```
3549 Захват лямбды — [this, Request, bWasCancelled]
3551 Объявляет — const EIoErrorCode Status = bWasCancelled ? EIoErrorCode::ReadError : EIoErrorCode::Ok;
3552 Вызывает CompleteRequest(Request, Status)
```

<a id="sym-1425169"></a>

## UE::IoStore::FOnDemandInstallCache::GetCasType

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3580 · function

```
EOnDemandInstallCasType UE::IoStore::FOnDemandInstallCache::GetCasType(EIoChunkType ChunkType) const
```

AST · строки 3580–3591

```
3582 Если (ChunkType == EIoChunkType::MemoryMappedBulkData || (CVars::MemoryMappedShadersEnabled() && (ChunkType == EIoChunkType::ShaderCode || ChunkType == EIoChunkType::ShaderCodeLibrary)))
3585   Если (GetCacheState(EOnDemandInstallCasType::MMap) != nullptr)
3587     Возвращает EOnDemandInstallCasType::MMap
3590 Возвращает EOnDemandInstallCasType::General
```

<a id="sym-1425170"></a>

## UE::IoStore::FOnDemandInstallCache::BeginInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3593 · function

```
TUniquePtr<FInstallCacheHandle> UE::IoStore::FOnDemandInstallCache::BeginInstall()
```

AST · строки 3593–3596

```
3595 Возвращает MakeUnique<FInstallCacheHandleImpl>()
```

<a id="sym-1425171"></a>

## UE::IoStore::FOnDemandInstallCache::PinCachedChunks

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3598 · function

```
void UE::IoStore::FOnDemandInstallCache::PinCachedChunks(FInstallCacheHandle & InHandle,const FOnDemandInternalContentHandle & ContentHandle,const FOnDemandChunkInfoList & Chunks,TFunctionRef<void (int32,bool)> OnChunkFound)
```

AST · строки 3598–3669

```
3600 Объявляет — FInstallCacheHandleImpl* Handle = static_cast<FInstallCacheHandleImpl*>(&InHandle);
3602 Перебор — for (EOnDemandInstallCasType CasType : TEnumRange<EOnDemandInstallCasType>())
3604   Вызывает Handle->EagerDefragCandidateChunks[CasType].Reset()
3607 Объявляет — TArray<int32, TInlineAllocator<64>> CachedEntryIndices;
3609 Объявляет — TStaticArray<int32, EOnDemandInstallCasType::Count> DefragContainerChunksIndex(EInPlace::InPlace, INDEX_NONE);
3611 Перебор — for (int32 EntryIndex : Chunks.Indices)
3613   Объявляет — const FOnDemandChunkHash& Hash = Chunks.Hash(EntryIndex);
3615   Объявляет — const FCacheState* FoundCacheState = nullptr;
3616   Перебор — for (const FCacheState& CacheState : CacheStates)
3621     Объявляет — TSharedLock SharedLock(CacheState.PendingChunks.SharedMutex);
3622     Если (CacheState.PendingChunks.ContainsChunk(Hash))
3624       Записывает в FoundCacheState значение &CacheState
3625       Выходит из ближайшего цикла или switch — break;
3628     Объявляет — const FCasLocation Loc = CacheState.Cas.FindChunk(Hash);
3629     Если (Loc.IsValid())
3631       Записывает в FoundCacheState значение &CacheState
3633       Если (CacheState.EagerDefragBlockCount > 0)
3635         Объявляет — const EOnDemandInstallCasType CasType = CacheState.Cas.GetType();
3636         Объявляет — int32& DefragContainerIndex = DefragContainerChunksIndex[CasType];
3637         Если (DefragContainerIndex == INDEX_NONE)
3639           Записывает в DefragContainerIndex значение Handle->EagerDefragCandidateChunks[CasType].Emplace(Chunks.SharedContainer)
3641         Вызывает Handle->EagerDefragCandidateChunks[CasType][DefragContainerIndex].Indices.Add(EntryIndex)
3644       Выходит из ближайшего цикла или switch — break;
3648   Если (FoundCacheState)
3650     Объявляет — const EOnDemandInstallCasType CasType = FoundCacheState->Cas.GetType();
3651     Записывает в Handle->bUsed[CasType] значение true
3652     Вызывает CachedEntryIndices.Add(EntryIndex)
3655   Объявляет — const bool bCached = !!FoundCacheState;
3656   Вызывает OnChunkFound(EntryIndex, bCached)
3659 Если (CachedEntryIndices.IsEmpty() == false)
3661   Объявляет — TUniqueLock Lock(Chunks.SharedContainer->ReferencesMutex);
3663   Объявляет — FOnDemandChunkEntryReferences& References = Chunks.SharedContainer->FindOrAddChunkEntryReferences(ContentHandle);
3664   Перебор — for (int32 EntryIndex : CachedEntryIndices)
3666     Записывает в References.Indices[EntryIndex] значение true
```

<a id="sym-1425172"></a>

## UE::IoStore::FOnDemandInstallCache::PinChunks

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3671 · function

```
void UE::IoStore::FOnDemandInstallCache::PinChunks(FInstallCacheHandle & Handle,const FOnDemandInternalContentHandle & ContentHandle,const FOnDemandChunkInfoList & Chunks,TFunctionRef<void (int32)> OnChunkFound)
```

AST · строки 3671–3686

```
3673 Объявляет — const FSharedOnDemandContainer& Container = Chunks.SharedContainer;
3675 Перебор — for (int32 EntryIndex : Chunks.Indices)
3677   Вызывает OnChunkFound(EntryIndex)
3680 Объявляет — TUniqueLock Lock(Container->ReferencesMutex);
3681 Объявляет — FOnDemandChunkEntryReferences& References = Container->FindOrAddChunkEntryReferences(ContentHandle);
3682 Перебор — for (int32 EntryIndex : Chunks.Indices)
3684   Записывает в References.Indices[EntryIndex] значение true
```

<a id="sym-1425173"></a>

## UE::IoStore::FOnDemandInstallCache::PutChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3688 · function

```
FResult UE::IoStore::FOnDemandInstallCache::PutChunk(EIoChunkType ChunkType,FIoBuffer && Chunk,const FCasAddr & ChunkAddr)
```

AST · строки 3688–3692

```
3690 Объявляет — const EOnDemandInstallCasType CasType = GetCasType(ChunkType);
3691 Возвращает PutChunkInternal(CasType, MoveTemp(Chunk), ChunkAddr)
```

<a id="sym-1425174"></a>

## UE::IoStore::FOnDemandInstallCache::PostPutChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3694 · function

```
void UE::IoStore::FOnDemandInstallCache::PostPutChunk(FInstallCacheHandle & InHandle,EIoChunkType ChunkType)
```

AST · строки 3694–3699

```
3696 Объявляет — FInstallCacheHandleImpl* Handle = static_cast<FInstallCacheHandleImpl*>(&InHandle);
3697 Объявляет — const EOnDemandInstallCasType CasType = GetCasType(ChunkType);
3698 Записывает в Handle->bUsed[CasType] значение true
```

<a id="sym-1425175"></a>

## UE::IoStore::FOnDemandInstallCache::PutChunkInternal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3701 · function

```
FResult UE::IoStore::FOnDemandInstallCache::PutChunkInternal(EOnDemandInstallCasType CasType,FIoBuffer && Chunk,const FCasAddr & ChunkAddr)
```

AST · строки 3701–3735

```
3703 Объявляет — FCacheState* CacheState = GetCacheState(CasType);
3704 Если (CacheState == nullptr)
3706   Объявляет — using namespace UE::IoStore::OnDemand;
3707   Возвращает MakeCasError<void>( CasType, ECasErrorCode::WriteBlockFailed, EIoErrorCode::InvalidParameter, FString::Printf(TEXT("CAS %s is not configured"), LexToString(CasType)))
3711 Если (CacheState->PendingChunks.TotalSize > FPendingChunks::MaxPendingBytes)
3713   Объявляет — const uint64 TotalBlockSize = CacheState->Cas.GetTotalBlockSize();
3714   Если (TotalBlockSize + CacheState->PendingChunks.TotalSize > CacheState->MaxCacheSize)
3717     Возвращает MakeError(OnDemand::InstallerCacheFullError(CasType))
3720   Если (FResult Result = FlushPendingChunks(*CacheState, CacheState->PendingChunks); Result.HasError())
3722     Возвращает Result
3724   Вызывает check(CacheState->PendingChunks.IsEmpty())
3727 Вызывает FOnDemandInstallCacheStats::OnPutChunk(CasType, Chunk.GetSize())
3730 Объявляет — TUniqueLock Lock(CacheState->PendingChunks.SharedMutex);
3731 Вызывает CacheState->PendingChunks.Append(MoveTemp(Chunk), ChunkAddr)
3734 Возвращает MakeValue()
```

<a id="sym-1425176"></a>

## UE::IoStore::FOnDemandInstallCache::BeginPurge

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3737 · function

```
FInstallCachePurgeHandle UE::IoStore::FOnDemandInstallCache::BeginPurge(EIoChunkType ChunkType)
```

AST · строки 3737–3743

```
3739 Объявляет — const EOnDemandInstallCasType CasType = GetCasType(ChunkType);
3740 Объявляет — FInstallCachePurgeHandle Handle;
3741 Записывает в Handle.CasType значение CasType
3742 Возвращает Handle
```

<a id="sym-1425177"></a>

## UE::IoStore::FOnDemandInstallCache::AddToPurge

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3745 · function

```
void UE::IoStore::FOnDemandInstallCache::AddToPurge(FInstallCachePurgeHandle & Handle,EIoChunkType ChunkType,uint64 Size)
```

AST · строки 3745–3752

```
3747 Объявляет — const EOnDemandInstallCasType CasType = GetCasType(ChunkType);
3748 Если (CasType == Handle.CasType)
3750   Обновляет Handle.BytesToPurge операцией += с Size
```

<a id="sym-1425178"></a>

## UE::IoStore::FOnDemandInstallCache::Purge

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3754 · function

```
FResult UE::IoStore::FOnDemandInstallCache::Purge(const FInstallCachePurgeHandle & Handle)
```

Возвращает результат PurgeInternal с аргументами Handle.CasType, Handle.BytesToPurge. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3754–3757

```
3756 Возвращает PurgeInternal(Handle.CasType, Handle.BytesToPurge)
```

<a id="sym-1425179"></a>

## UE::IoStore::FOnDemandInstallCache::PurgeInternal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3759 · function

```
FResult UE::IoStore::FOnDemandInstallCache::PurgeInternal(EOnDemandInstallCasType CasType,uint64 BytesToInstall)
```

AST · строки 3759–3863

```
3761 Объявляет — using namespace UE::IoStore::OnDemand;
3763 Объявляет — FCacheState* CacheState = GetCacheState(CasType);
3764 Если (CacheState == nullptr)
3766   Возвращает MakeCasError<void>( CasType, ECasErrorCode::DeleteBlockFailed, EIoErrorCode::InvalidParameter, FString::Printf(TEXT("CAS %s is not configured"), LexToString(CasType)))
3770 Объявляет — TUniqueLock Lock(CacheState->PurgeDefragMutex);
3772 Объявляет — FCasBlockInfoMap BlockInfo;
3773 Объявляет — const uint64 TotalCachedBytes = CacheState->Cas.GetBlockInfo(BlockInfo);
3775 Объявляет — TArray<FSharedOnDemandContainer> Containers;
3776 Объявляет — TArray<TBitArray<>> ChunkEntryIndices;
3778 Вызывает IoStore.GetReferencedContent(Containers, ChunkEntryIndices)
3779 Вызывает check(Containers.Num() == ChunkEntryIndices.Num())
3781 Объявляет — uint64 ReferencedBytes = 0;
3782 Объявляет — uint64 FragmentedBytes = 0;
3783 Объявляет — uint64 TotalReferencedBlockBytes = 0;
3785 Вызывает AddReferencesToBlocks(*CacheState, Containers, ChunkEntryIndices, BlockInfo, ReferencedBytes)
3786 Перебор — for (const TPair<FCasBlockId, FCasBlockInfo>& Kv : BlockInfo)
3788   Объявляет — const FCasBlockInfo& Info = Kv.Value;
3790   Если (Info.FileSize > CacheState->Cas.GetMaxBlockSize())
3792     Вызывает UE_LOGFMT(LogIoStoreOnDemand, Error, "CAS {CasType} Block {BlockId} has total size {BlockSize} which is greater than max block size {MaxBlockSize}", LexToString(CacheState->Cas.GetType()), Kv.Key.Id, Info.FileSize, CacheState->Cas.GetMaxBlockSize())
3794     Вызывает ensure(false)
3797   Если (Info.RefSize < Info.FileSize)
3799     Обновляет FragmentedBytes операцией += с (Info.FileSize - Info.RefSize)
3801   Иначе
3801     Если (Info.RefSize > Info.FileSize)
3803       Вызывает UE_LOGFMT(LogIoStoreOnDemand, Error, "CAS {CasType} Block {BlockId} has RefSize {RefSize} which is greater than total size {BlockSize}", LexToString(CacheState->Cas.GetType()), Kv.Key.Id, Info.RefSize, Info.FileSize)
3805       Вызывает ensure(false)
3808   Если (Info.RefSize > 0)
3810     Обновляет TotalReferencedBlockBytes операцией += с Info.FileSize
3814 Вызывает FOnDemandInstallCacheStats::OnCacheUsage( CacheState->Cas.GetType(), CacheState->MaxCacheSize, TotalCachedBytes, TotalReferencedBlockBytes, ReferencedBytes, FragmentedBytes)
3817 Объявляет — const uint64 TotalUncachedBytes = BytesToInstall + CacheState->PendingChunks.TotalSize;
3818 Объявляет — const uint64 TotalRequiredBytes = TotalCachedBytes + TotalUncachedBytes;
3819 Если (TotalRequiredBytes <= CacheState->MaxCacheSize)
3821   Вызывает UE_LOGF(LogIoStoreOnDemand, Verbose, "Skipping cache purge for %ls, MaxCacheSize=%.2lf MiB, CacheSize=%.2lf MiB, ReferencedBlockSize=%.2lf MiB, ReferencedSize=%.2lf MiB, FragmentedBytes=%.2lf MiB, UncachedSize=%.2lf MiB", LexToString(CacheState->Cas.GetType()), ToMiB(CacheState->MaxCacheSize), ToMiB(TotalCachedBytes), ToMiB(TotalReferencedBlockBytes), ToMiB(ReferencedBytes), ToMiB(FragmentedBytes), ToMiB(TotalUncachedBytes))
3823   Возвращает MakeValue()
3826 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Purging install cache %ls, MaxCacheSize=%.2lf MiB, CacheSize=%.2lf MiB, ReferencedBlockSize=%.2lf MiB, ReferencedSize=%.2lf MiB, FragmentedBytes=%.2lf MiB, UncachedSize=%.2lf MiB", LexToString(CacheState->Cas.GetType()), ToMiB(CacheState->MaxCacheSize), ToMiB(TotalCachedBytes), ToMiB(TotalReferencedBlockBytes), ToMiB(ReferencedBytes), ToMiB(FragmentedBytes), ToMiB(TotalUncachedBytes))
3829 Объявляет — const uint64 TotalBytesToPurge = TotalRequiredBytes - CacheState->MaxCacheSize;
3830 Объявляет — uint64 TotalPurgedBytes = 0;
3831 Объявляет — FResult Result = PurgeInternal(*CacheState, BlockInfo, TotalBytesToPurge, TotalPurgedBytes);
3833 Если (TotalPurgedBytes > 0)
3835   Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Purged %.2lf MiB (%.2lf%%) from install cache %ls", ToMiB(TotalPurgedBytes), 100.0 * (double(TotalPurgedBytes) / double(TotalCachedBytes)), LexToString(CacheState->Cas.GetType()))
3839 Объявляет — const uint64 NewCachedBytes = TotalCachedBytes - TotalPurgedBytes;
3840 Вызывает UE_CLOGF(NewCachedBytes > CacheState->MaxCacheSize, LogIoStoreOnDemand, Warning, "Max install cache size exceeded by %.2lf MiB (%.2lf%%) for cache %ls", ToMiB(NewCachedBytes - CacheState->MaxCacheSize), 100.0 * (double(NewCachedBytes - CacheState->MaxCacheSize) / double(CacheState->MaxCacheSize)), LexToString(CacheState->Cas.GetType()))
3844 Объявляет — uint64 DefragPurgedBytes = 0;
3845 Если (Result.HasError() == false && TotalPurgedBytes < TotalBytesToPurge)
3847   Если (UE::IoStore::CVars::GIoStoreOnDemandEnableDefrag)
3850     Объявляет — const uint64 DefragBytesToPurge = TotalBytesToPurge - TotalPurgedBytes;
3851     Записывает в Result значение Defrag(*CacheState, Containers, ChunkEntryIndices, BlockInfo, &DefragBytesToPurge, &DefragPurgedBytes)
3853   Иначе
3855     Объявляет — FInstallCacheErrorState State = MakeInstallCacheErrorState(*CacheState, TotalCachedBytes, BytesToInstall);
3856     Записывает в State.IoError значение FIoStatus(EIoErrorCode::InvalidCode, TEXT("Failed to purge required size from install cache"))
3857     Записывает в Result значение MakeError(InstallCachePurgeError(MoveTemp(State)))
3861 Вызывает FOnDemandInstallCacheStats::OnPurge(CacheState->Cas.GetType(), Result, CacheState->MaxCacheSize, NewCachedBytes, TotalBytesToPurge, TotalPurgedBytes + DefragPurgedBytes)
3862 Возвращает Result
```

<a id="sym-1425180"></a>

## UE::IoStore::FOnDemandInstallCache::PurgeAllUnreferenced

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3865 · function

```
FResult UE::IoStore::FOnDemandInstallCache::PurgeAllUnreferenced(EOnDemandInstallCasType CasType,bool bDefrag,const uint64 * BytesToPurge)
```

AST · строки 3865–3934

```
3867 Объявляет — using namespace UE::IoStore::OnDemand;
3869 Объявляет — FCacheState* CacheState = GetCacheState(CasType);
3870 Если (CacheState == nullptr)
3872   Возвращает MakeCasError<void>( CasType, ECasErrorCode::DeleteBlockFailed, EIoErrorCode::InvalidParameter, FString::Printf(TEXT("CAS %s is not configured"), LexToString(CasType)))
3876 Объявляет — TUniqueLock Lock(CacheState->PurgeDefragMutex);
3878 Объявляет — FCasBlockInfoMap BlockInfo;
3879 Объявляет — const uint64 TotalCachedBytes = CacheState->Cas.GetBlockInfo(BlockInfo);
3881 Объявляет — TArray<FSharedOnDemandContainer> Containers;
3882 Объявляет — TArray<TBitArray<>> ChunkEntryIndices;
3884 Вызывает IoStore.GetReferencedContent(Containers, ChunkEntryIndices)
3885 Вызывает check(Containers.Num() == ChunkEntryIndices.Num())
3887 Объявляет — uint64 ReferencedBytes = 0;
3888 Вызывает AddReferencesToBlocks(*CacheState, Containers, ChunkEntryIndices, BlockInfo, ReferencedBytes)
3890 Объявляет — const uint64 TotalReferencedBytes = Algo::TransformAccumulate(BlockInfo, [](const TPair<FCasBlockId, FCasBlockInfo>& Kv) { return (Kv.Value.RefSize > 0) ? Kv.Value.FileSize : uint64(0); }, uint64(0));
3894 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Purging install cache %ls, MaxCacheSize=%.2lf MiB, CacheSize=%.2lf MiB, ReferencedBytes=%.2lf MiB", LexToString(CacheState->Cas.GetType()), ToMiB(CacheState->MaxCacheSize), ToMiB(TotalCachedBytes), ToMiB(TotalReferencedBytes))
3898 Объявляет — const uint64 TotalBytesToPurge = BytesToPurge ? *BytesToPurge : CacheState->MaxCacheSize;
3899 Объявляет — uint64 TotalPurgedBytes = 0;
3900 Объявляет — FResult Result = PurgeInternal(*CacheState, BlockInfo, TotalBytesToPurge, TotalPurgedBytes);
3902 Если (TotalPurgedBytes > 0)
3904   Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Purged %.2lf MiB (%.2lf%%) from install cache %ls", ToMiB(TotalPurgedBytes), 100.0 * (double(TotalPurgedBytes) / double(TotalCachedBytes)), LexToString(CacheState->Cas.GetType()))
3908 Объявляет — const uint64 NewCachedBytes = TotalCachedBytes - TotalPurgedBytes;
3909 Вызывает UE_CLOGF(NewCachedBytes > CacheState->MaxCacheSize, LogIoStoreOnDemand, Warning, "Max install cache size exceeded by %.2lf MiB (%.2lf%%) for cache %ls", ToMiB(NewCachedBytes - CacheState->MaxCacheSize), 100.0 * (double(NewCachedBytes - CacheState->MaxCacheSize) / double(CacheState->MaxCacheSize)), LexToString(CacheState->Cas.GetType()))
3913 Если (BytesToPurge)
3915   Если (bDefrag)
3918     Объявляет — const uint64 DefragBytesToPurge = TotalBytesToPurge - TotalPurgedBytes;
3919     Записывает в Result значение Defrag(*CacheState, Containers, ChunkEntryIndices, BlockInfo, &DefragBytesToPurge)
3921   Иначе
3923     Объявляет — FInstallCacheErrorState State = MakeInstallCacheErrorState(*CacheState, TotalCachedBytes, TotalBytesToPurge);
3924     Записывает в Result значение MakeError(InstallCachePurgeError(MoveTemp(State)))
3927 Иначе
3927   Если (bDefrag)
3929     Записывает в Result значение Defrag(*CacheState, Containers, ChunkEntryIndices, BlockInfo)
3932 Вызывает FOnDemandInstallCacheStats::OnPurge(CacheState->Cas.GetType(), Result, CacheState->MaxCacheSize, NewCachedBytes, TotalBytesToPurge, TotalPurgedBytes)
3933 Возвращает Result
```

<a id="sym-1425181"></a>

## UE::IoStore::FOnDemandInstallCache::PurgeAllUnreferenced::__anon0ae5afea1002

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3891 · function

```
UE::IoStore::FOnDemandInstallCache::PurgeAllUnreferenced::__anon0ae5afea1002(const TPair<FCasBlockId, FCasBlockInfo>& Kv)
```

Лямбда AST · строки 3891–3891

```
3891 Захват лямбды — []
3891 Возвращает (Kv.Value.RefSize > 0) ? Kv.Value.FileSize : uint64(0)
```

<a id="sym-1425182"></a>

## UE::IoStore::FOnDemandInstallCache::DefragAll

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3936 · function

```
FResult UE::IoStore::FOnDemandInstallCache::DefragAll(EOnDemandInstallCasType CasType,const uint64 * BytesToFree)
```

AST · строки 3936–3969

```
3938 Объявляет — using namespace UE::IoStore::OnDemand;
3940 Объявляет — FCacheState* CacheState = GetCacheState(CasType);
3941 Если (CacheState == nullptr)
3943   Возвращает MakeCasError<void>( CasType, ECasErrorCode::DeleteBlockFailed, EIoErrorCode::InvalidParameter, FString::Printf(TEXT("CAS %s is not configured"), LexToString(CasType)))
3947 Объявляет — TUniqueLock Lock(CacheState->PurgeDefragMutex);
3949 Объявляет — FCasBlockInfoMap BlockInfo;
3950 Объявляет — const uint64 TotalCachedBytes = CacheState->Cas.GetBlockInfo(BlockInfo);
3952 Объявляет — TArray<FSharedOnDemandContainer> Containers;
3953 Объявляет — TArray<TBitArray<>> ChunkEntryIndices;
3955 Вызывает IoStore.GetReferencedContent(Containers, ChunkEntryIndices)
3956 Вызывает check(Containers.Num() == ChunkEntryIndices.Num())
3958 Объявляет — uint64 ReferencedBytes = 0;
3959 Вызывает AddReferencesToBlocks(*CacheState, Containers, ChunkEntryIndices, BlockInfo, ReferencedBytes)
3961 Объявляет — const uint64 TotalReferencedBlockBytes = Algo::TransformAccumulate(BlockInfo, [](const TPair<FCasBlockId, FCasBlockInfo>& Kv) { return (Kv.Value.RefSize > 0) ? Kv.Value.FileSize : uint64(0); }, uint64(0));
3965 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Defragmenting install cache %ls, MaxCacheSize=%.2lf MiB, CacheSize=%.2lf MiB, ReferencedBlockSize=%.2lf MiB, ReferencedSize=%.2lf MiB", LexToString(CacheState->Cas.GetType()), ToMiB(CacheState->MaxCacheSize), ToMiB(TotalCachedBytes), ToMiB(TotalReferencedBlockBytes), ToMiB(ReferencedBytes))
3968 Возвращает Defrag(*CacheState, Containers, ChunkEntryIndices, BlockInfo, BytesToFree)
```

<a id="sym-1425183"></a>

## UE::IoStore::FOnDemandInstallCache::DefragAll::__anon0ae5afea1102

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3962 · function

```
UE::IoStore::FOnDemandInstallCache::DefragAll::__anon0ae5afea1102(const TPair<FCasBlockId, FCasBlockInfo>& Kv)
```

Лямбда AST · строки 3962–3962

```
3962 Захват лямбды — []
3962 Возвращает (Kv.Value.RefSize > 0) ? Kv.Value.FileSize : uint64(0)
```

<a id="sym-1425184"></a>

## UE::IoStore::FOnDemandInstallCache::EagerDefrag

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 3971 · function

```
FResult UE::IoStore::FOnDemandInstallCache::EagerDefrag(FInstallCacheHandle & InHandle)
```

AST · строки 3971–3999

```
3973 Объявляет — FInstallCacheHandleImpl* Handle = static_cast<FInstallCacheHandleImpl*>(&InHandle);
3975 Объявляет — FResult Result = MakeValue();
3976 Перебор — for (EOnDemandInstallCasType CasType : TEnumRange<EOnDemandInstallCasType>())
3978   Объявляет — const TArray<FEagerDefragChunkList>& EagerDefragCandidateChunks = Handle->EagerDefragCandidateChunks[CasType];
3979   Если (EagerDefragCandidateChunks.IsEmpty())
3981     Переходит к следующей итерации — continue;
3984   Если (FResult TypeResult = EagerDefragInternal(CasType, EagerDefragCandidateChunks); TypeResult.HasError())
3986     Если (!Result.HasError())
3988       Записывает в Result значение MoveTemp(TypeResult)
3990     Иначе
3990       Если (TypeResult.HasError())
3998 Возвращает Result
```

<a id="sym-1425185"></a>

## UE::IoStore::FOnDemandInstallCache::IsEagerDefragRequired

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4001 · function

```
bool UE::IoStore::FOnDemandInstallCache::IsEagerDefragRequired(FInstallCacheHandle & InHandle)
```

AST · строки 4001–4014

```
4003 Объявляет — FInstallCacheHandleImpl* Handle = static_cast<FInstallCacheHandleImpl*>(&InHandle);
4005 Перебор — for (EOnDemandInstallCasType CasType : TEnumRange<EOnDemandInstallCasType>())
4007   Если (!Handle->EagerDefragCandidateChunks[CasType].IsEmpty())
4009     Возвращает true
4013 Возвращает false
```

<a id="sym-1425186"></a>

## UE::IoStore::FOnDemandInstallCache::EagerDefragInternal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4016 · function

```
FResult UE::IoStore::FOnDemandInstallCache::EagerDefragInternal(EOnDemandInstallCasType CasType,TConstArrayView<FEagerDefragChunkList> ChunkHahses)
```

AST с фрагментами · строки 4016–4251

```
4020 Объявляет — using namespace UE::IoStore::OnDemand;
4022 Если (ChunkHahses.IsEmpty())
4024   Возвращает MakeValue()
4027 Объявляет — FCacheState* CacheState = GetCacheState(CasType);
4028 Если (CacheState == nullptr)
4030   Возвращает MakeCasError<void>( CasType, ECasErrorCode::DeleteBlockFailed, EIoErrorCode::InvalidParameter, FString::Printf(TEXT("CAS %s is not configured"), LexToString(CasType)))
4034 Объявляет — const uint32 EagerDefragBlockCount = CacheState->EagerDefragBlockCount;
4035 Если (EagerDefragBlockCount == 0)
4037   Возвращает MakeValue()
4040 Объявляет — FCasBlockInfoMap BlockInfoMap;
4041 Вызывает CacheState->Cas.GetBlockInfo(BlockInfoMap)
4043 Если (static_cast<uint32>(BlockInfoMap.Num()) <= EagerDefragBlockCount)
4045   Возвращает MakeValue()
4051 Вызывает BlockInfoMap.Remove(CacheState->CurrentBlock)
4053 Вызывает BlockInfoMap.ValueSort([](const FCasBlockInfo& LHS, const FCasBlockInfo& RHS) { return LHS.LastModification < RHS.LastModification; })
4058 Объявляет — auto IsInOldBlock = [&BlockInfoMap, EagerDefragBlockCount](const FCasLocation& Loc) { uint32 i = 0; for (auto It = BlockInfoMap.CreateConstIterator(); It && i < EagerDefragBlockCount; ++It) { if (It.Key() == Loc.BlockId) { return true; } ++i; } return false; };
4076 Операция — struct FDefragChunk { FOnDemandChunkHash Hash; FIoChunkId ChunkId; FCasLocation CasLoc; uint32 DiskSize = 0; }
4084 Объявляет — TArray<FDefragChunk, TInlineAllocator<64>> DefragChunks;
4086 Объявляет — TUniqueLock Lock(CacheState->Cas);
4088 Перебор — for (const FEagerDefragChunkList& ChunkInfoList : ChunkHahses)
4090   Перебор — for (const int32 i : ChunkInfoList.Indices)
4092     Объявляет — const FOnDemandChunkHash& Hash = ChunkInfoList.Hash(i);
4093     Объявляет — FCasLocation CasLoc = CacheState->Cas.FindChunk(Hash, &UE::DeferLock);
4094     Если (ensure(CasLoc.IsValid()) && IsInOldBlock(CasLoc))
4098       Вызывает DefragChunks.Add(FDefragChunk { .Hash = Hash, .ChunkId = ChunkInfoList.Id(i), .CasLoc = CasLoc, .DiskSize = ChunkInfoList.DiskSize(i) })
4110 Если (DefragChunks.IsEmpty())
4112   Возвращает MakeValue()
4115 Вызывает DefragChunks.Sort([](const FDefragChunk& A, const FDefragChunk& B) { return (A.CasLoc.BlockId.Id < B.CasLoc.BlockId.Id) || (A.CasLoc.BlockId == B.CasLoc.BlockId && A.CasLoc.BlockOffset < B.CasLoc.BlockOffset); })
4122 Объявляет — FCasBlockId LastDefragBlock;
4123 Объявляет — FSharedFileHandle FileHandle;
4125 Цикл — for (TArrayView<FDefragChunk> DefragChunksView(DefragChunks); DefragChunksView.Num() > 0; DefragChunksView.RightChopInline(1))
4127   Объявляет — const FDefragChunk& Chunk = DefragChunksView[0];
4129   Если (Chunk.CasLoc.BlockId != LastDefragBlock)
4131     Объявляет — constexpr bool bAllowReadFromMMapCas = true;
4132     Объявляет — TResult<FSharedFileHandle> FileOpenResult = CacheState->Cas.OpenRead(Chunk.CasLoc.BlockId, bAllowReadFromMMapCas);
4133     Если (FileOpenResult.HasError())
4135       Вызывает UE_LOGFMT(LogIoStoreOnDemand, Error, "Eager Defrag failed to open CAS block for reading: {Error}", FileOpenResult.GetError().GetErrorMessage(true).ToString())
4137       Объявляет — FResult Result = MakeCasError<void>( CacheState->Cas.GetType(), ECasErrorCode::ReadBlockFailed, EIoErrorCode::FileOpenFailed, FString::Printf(TEXT("Failed to open cache block %u"), Chunk.CasLoc.BlockId.Id));
4141       Возвращает Result
4144     Записывает в LastDefragBlock значение Chunk.CasLoc.BlockId
4145     Записывает в FileHandle значение FileOpenResult.StealValue()
4148   Объявляет — FIoBuffer Buffer(Chunk.DiskSize);
4149   Объявляет — FResult ReadResult = MakeValue();
4151   Цикл — for (int32 Attempt = 0, MaxAttempts = 3; Attempt < MaxAttempts; ++Attempt)
4153     Если (FileHandle->Seek(Chunk.CasLoc.BlockOffset) == false)
4155       Записывает в ReadResult значение MakeCasError<void>( CacheState->Cas.GetType(), ECasErrorCode::ReadBlockFailed, EIoErrorCode::FileSeekFailed, FString::Printf(TEXT("Failed to seek to offset %u in cache block %u"), Chunk.CasLoc.BlockOffset, Chunk.CasLoc.BlockId.Id))
4159       Переходит к следующей итерации — continue;
4161     Если (FileHandle->Read(Buffer.GetData(), Buffer.GetSize()) == false)
4163       Записывает в ReadResult значение MakeCasError<void>( CacheState->Cas.GetType(), ECasErrorCode::ReadBlockFailed, EIoErrorCode::ReadError, FString::Printf(TEXT("Failed to read %" UINT64_FMT " bytes at offset %u in cache block %u"), Buffer.GetSize(), Chunk.CasLoc.BlockOffset, Chunk.CasLoc.BlockId.Id))
4167       Переходит к следующей итерации — continue;
4170     Записывает в ReadResult значение MakeValue()
4171     Выходит из ближайшего цикла или switch — break;
4174   Если (ReadResult.HasError())
4176     Вызывает UE_LOGFMT(LogIoStoreOnDemand, Error, "Eager Defrag failed to read CAS block: {Error}", ReadResult.GetError().GetErrorMessage(true).ToString())
4177     Возвращает ReadResult
4180   Объявляет — const FOnDemandChunkHash ChunkHash = FOnDemandChunkHash::HashBuffer(Buffer.GetView());
4181   Если (ChunkHash != Chunk.Hash)
4183     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Found chunk with invalid hash during eager defrag, ChunkId='%ls', ExpectedHash='%ls', ActualHash='%ls', BlockId=%u, BlockOffset=%u", *LexToString(Chunk.ChunkId), *LexToString(Chunk.Hash), *LexToString(ChunkHash), Chunk.CasLoc.BlockId.Id, Chunk.CasLoc.BlockOffset)
4187     Объявляет — FCasJournal::FTransaction Transaction = FCasJournal::Begin(CacheState->Cas.GetType(), GetJournalFilename());
4188     Вызывает Transaction.CriticalError(FCasJournal::EErrorCode::DefragHashMismatch)
4189     Если (FResult CommitResult = FCasJournal::Commit(MoveTemp(Transaction)); CommitResult.HasError())
4191       Вызывает UE_LOGFMT(LogIoStoreOnDemand, Error, "Failed to commit critical errors to CAS journal ({Error})", CommitResult.GetError())
4194     Объявляет — FResult Result = MakeError(InstallCacheDefragHashMismatchError( FInstallCacheDefragHashMismatchError { .ChunkId = Chunk.ChunkId, // May not be unique, just return the first found for debugging purposes .ExpectedHash = LexToString(Chunk.Hash), .ActualHash = LexToString(ChunkHash), .CasType = CacheState->Cas.GetType() }));
4202     Возвращает Result
4207   Объявляет — FResult Result = MakeValue();
4208   Объявляет — FResult PutResult = PutChunkInternal(CasType, MoveTemp(Buffer), Chunk.Hash);
4209   Если (PutResult.HasError() && PutResult.GetError() != OnDemand::InstallerCacheFullError)
4211     Записывает в Result значение MakeError(PutResult.StealError())
4213   Иначе
4213     Если (PutResult.HasError() && PutResult.GetError() == OnDemand::InstallerCacheFullError)
4215       Объявляет — uint64 PendingSize = 0;
4216       Перебор — for (const FDefragChunk& PendingChunk : DefragChunksView)
4218         Обновляет PendingSize операцией += с PendingChunk.DiskSize
4222       Записывает в Result значение PurgeInternal(CasType, PendingSize)
4223       Если (Result.HasValue())
4225         Записывает в PutResult значение PutChunkInternal(CasType, MoveTemp(Buffer), Chunk.Hash)
4226         Если (PutResult.HasError())
4228           Если (PutResult.GetError() == InstallerCacheFullError)
4230             Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Insuffucient cache space after purge, this should never happen. CasType: %ls", LexToString(CasType))
4231             Вызывает ensure(false)
4234           Записывает в Result значение MoveTemp(PutResult)
4239   Если (Result.HasError())
4242     Возвращает Result
4244   Иначе
4250 Возвращает MakeValue()
```

<a id="sym-1425187"></a>

## UE::IoStore::FOnDemandInstallCache::EagerDefragInternal::__anon0ae5afea1202

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4054 · function

```
UE::IoStore::FOnDemandInstallCache::EagerDefragInternal::__anon0ae5afea1202(const FCasBlockInfo& LHS, const FCasBlockInfo& RHS)
```

Лямбда AST · строки 4054–4056

```
4053 Захват лямбды — []
4055 Возвращает LHS.LastModification < RHS.LastModification
```

<a id="sym-1425188"></a>

## UE::IoStore::FOnDemandInstallCache::EagerDefragInternal::__anon0ae5afea1302

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4059 · function

```
UE::IoStore::FOnDemandInstallCache::EagerDefragInternal::__anon0ae5afea1302(const FCasLocation& Loc)
```

Лямбда AST · строки 4059–4071

```
4058 Захват лямбды — [&BlockInfoMap, EagerDefragBlockCount]
4060 Объявляет — uint32 i = 0;
4061 Цикл — for (auto It = BlockInfoMap.CreateConstIterator(); It && i < EagerDefragBlockCount; ++It)
4063   Если (It.Key() == Loc.BlockId)
4065     Возвращает true
4067   Операция — ++i
4070 Возвращает false
```

<a id="sym-1425189"></a>

## UE::IoStore::FOnDemandInstallCache::EagerDefragInternal::__anon0ae5afea1402

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4116 · function

```
UE::IoStore::FOnDemandInstallCache::EagerDefragInternal::__anon0ae5afea1402(const FDefragChunk& A, const FDefragChunk& B)
```

Лямбда AST · строки 4116–4120

```
4115 Захват лямбды — []
4117 Возвращает (A.CasLoc.BlockId.Id < B.CasLoc.BlockId.Id) || (A.CasLoc.BlockId == B.CasLoc.BlockId && A.CasLoc.BlockOffset < B.CasLoc.BlockOffset)
```

<a id="sym-1425190"></a>

## UE::IoStore::FOnDemandInstallCache::ConditionallyFlushInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4253 · function

```
FResult UE::IoStore::FOnDemandInstallCache::ConditionallyFlushInstall(FInstallCacheHandle & InHandle)
```

AST · строки 4253–4267

```
4255 Объявляет — FInstallCacheHandleImpl* Handle = static_cast<FInstallCacheHandleImpl*>(&InHandle);
4257 Объявляет — FResult Result = MakeValue();
4260 Если (Handle->bUsed[EOnDemandInstallCasType::MMap])
4263   Записывает в Result значение Flush(EOnDemandInstallCasType::MMap)
4266 Возвращает Result
```

<a id="sym-1425191"></a>

## UE::IoStore::FOnDemandInstallCache::Verify

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4269 · function

```
FResult UE::IoStore::FOnDemandInstallCache::Verify()
```

AST с фрагментами · строки 4269–4467

```
4271 Операция — struct FChunkLookup { TMap<FCasAddr, int32> AddrToIndex; }
4276 Операция — struct FCasAddrLocation { FCasAddr Addr; FCasLocation Location; bool operator<(const FCasAddrLocation& Other) const { if (Location.BlockId == Other.Location.BlockId) { return Location.BlockOffset < Other.Location.BlockOffset; } return Location.BlockId.Id < Other.Location.BlockId.Id; } }
4291 Объявляет — uint32 CorruptChunkCount = 0;
4292 Объявляет — uint32 MissingChunkCount = 0;
4293 Объявляет — uint32 ReadErrorCount = 0;
4294 Объявляет — uint64 TotalVerifiedBytes = 0;
4295 Объявляет — uint32 TotalChunkCount = 0;
4297 Объявляет — TArray<FSharedOnDemandContainer> Containers = IoStore.GetContainers(EOnDemandContainerFlags::InstallOnDemand);
4298 Объявляет — TArray<FChunkLookup> ChunkLookups;
4300 Вызывает ChunkLookups.Reserve(Containers.Num())
4301 Цикл — for (int32 Idx = 0; Idx < Containers.Num(); ++Idx)
4303   Объявляет — FSharedOnDemandContainer& Container = Containers[Idx];
4304   Объявляет — FChunkLookup& Lookup = ChunkLookups.AddDefaulted_GetRef();
4306   Вызывает Lookup.AddrToIndex.Reserve(Container->ChunkEntries.Num())
4307   Перебор — for (int32 EntryIndex = 0; const FOnDemandChunkEntry& Entry : Container->ChunkEntries)
4309     Объявляет — const FCasAddr& Addr = Entry.Hash;
4310     Вызывает Lookup.AddrToIndex.Add(Addr, EntryIndex++)
4314 Объявляет — auto FindChunkEntry = [&ChunkLookups](const FCasAddr& Addr, int32& OutContainerIndex) -> int32 { OutContainerIndex = INDEX_NONE; for (int32 Idx = 0; Idx < ChunkLookups.Num(); ++Idx) { FChunkLookup& Lookup = ChunkLookups[Idx]; if (const int32* EntryIndex = Lookup.AddrToIndex.Find(Addr)) { OutContainerIndex = Idx; return *EntryIndex; } } return INDEX_NONE; };
4330 Перебор — for (FCacheState& CacheState : CacheStates)
4332   Объявляет — TArray<FCasAddrLocation> ChunkLocations;
4335   Объявляет — TUniqueLock Lock(CacheState.Cas);
4336   Вызывает ChunkLocations.Reserve(CacheState.Cas.Lookup.Num())
4337   Перебор — for (const TPair<FCasAddr, FCasLocation>& Kv : CacheState.Cas.Lookup)
4339     Вызывает ChunkLocations.Add(FCasAddrLocation { .Addr = Kv.Key, .Location = Kv.Value })
4346   Вызывает ChunkLocations.Sort()
4348   Объявляет — const int32 ChunkCount = ChunkLocations.Num();
4349   Обновляет TotalChunkCount операцией += с ChunkCount
4351   Если (ChunkCount == 0)
4353     Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Verify skipped CAS %ls, install cache is empty", LexToString(CacheState.Cas.GetType()))
4354     Переходит к следующей итерации — continue;
4357   Объявляет — FIoBuffer Chunk(1 << 20);
4359   Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Verifying %d installed chunks in CAS %ls...", ChunkCount, LexToString(CacheState.Cas.GetType()))
4360   Перебор — for (int32 ChunkIndex = 0; const FCasAddrLocation& ChunkLocation : ChunkLocations)
4362     Объявляет — constexpr bool bAllowReadFromMMapCas = true;
4363     Объявляет — TResult<FSharedFileHandle> OpenResult = CacheState.Cas.OpenRead(ChunkLocation.Location.BlockId, bAllowReadFromMMapCas);
4364     Если (OpenResult.HasError())
4366       Вызывает UE_LOGFMT(LogIoStoreOnDemand, Error, "Failed to open block {BlockId} for reading ({Error})", ChunkLocation.Location.BlockId.Id, OpenResult.GetError())
4368       Операция — ReadErrorCount++
4369       Операция — ChunkIndex++
4370       Переходит к следующей итерации — continue;
4373     Объявляет — int32 ContainerIndex = INDEX_NONE;
4374     Объявляет — int32 EntryIndex = FindChunkEntry(ChunkLocation.Addr, ContainerIndex);
4376     Если (EntryIndex == INDEX_NONE)
4378       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to find chunk entry for CAS address '%ls'", *LexToString(ChunkLocation.Addr))
4380       Операция — MissingChunkCount++
4381       Операция — ChunkIndex++
4382       Переходит к следующей итерации — continue;
4385     Объявляет — const FSharedOnDemandContainer& Container = Containers[ContainerIndex];
4386     Объявляет — const FIoChunkId& ChunkId = Container->ChunkIds[EntryIndex];
4387     Объявляет — const FOnDemandChunkEntry& ChunkEntry = Container->ChunkEntries[EntryIndex];
4388     Объявляет — FSharedFileHandle FileHandle = OpenResult.GetValue();
4389     Объявляет — const int64 ChunkSize = ChunkEntry.GetDiskSize();
4390     Обновляет TotalVerifiedBytes операцией += с ChunkSize
4392     Если (int64(Chunk.GetSize()) < ChunkSize)
4394       Записывает в Chunk значение FIoBuffer(ChunkSize)
4397     Если (FileHandle->Seek(int64(ChunkLocation.Location.BlockOffset)) == false)
4399       Вызывает UE_LOG(LogIoStoreOnDemand, Error, TEXT("Chunk %d/%d SEEK FAILED, Container='%s', ChunkId='%s', ChunkSize=%" INT64_FMT ", Hash='%s', Block=%u, BlockOffset=%u"), ChunkIndex + 1, ChunkCount, *Container->Name(), *LexToString(ChunkId), ChunkSize, *LexToString(ChunkEntry.Hash), ChunkLocation.Location.BlockId.Id, ChunkLocation.Location.BlockOffset)
4403       Операция — ReadErrorCount++
4404       Операция — ChunkIndex++
4405       Переходит к следующей итерации — continue;
4408     Если (FileHandle->Read(reinterpret_cast<uint8*>(Chunk.GetData()), ChunkSize) == false)
4410       Вызывает UE_LOG(LogIoStoreOnDemand, Error, TEXT("Chunk %d/%d READ FAILED, Container='%s', ChunkId='%s', ChunkSize=%" INT64_FMT ", Hash='%s', Block=%u, BlockOffset=%u"), ChunkIndex + 1, ChunkCount, *Container->Name(), *LexToString(ChunkId), ChunkSize, *LexToString(ChunkEntry.Hash), ChunkLocation.Location.BlockId.Id, ChunkLocation.Location.BlockOffset)
4414       Операция — ReadErrorCount++
4415       Операция — ChunkIndex++
4416       Переходит к следующей итерации — continue;
4419     Объявляет — const FOnDemandChunkHash ChunkHash = FOnDemandChunkHash::HashBuffer(Chunk.GetView().Left(ChunkSize));
4421     Если (ChunkHash == ChunkEntry.Hash)
4423       Вызывает UE_LOG(LogIoStoreOnDemand, VeryVerbose, TEXT("Chunk %d/%d OK, Container='%s', ChunkId='%s', ChunkSize=%" INT64_FMT ", Hash='%s', Block=%u, BlockOffset=%u"), ChunkIndex + 1, ChunkCount, *Container->Name(), *LexToString(ChunkId), ChunkSize, *LexToString(ChunkEntry.Hash), ChunkLocation.Location.BlockId.Id, ChunkLocation.Location.BlockOffset)
4427     Иначе
4429       Вызывает UE_LOG(LogIoStoreOnDemand, Error, TEXT("Chunk %d/%d CORRUPT, Container='%s', ChunkId='%s', ChunkSize=%" INT64_FMT ", Hash='%s', ActualHash='%s', Block=%u, BlockOffset=%u"), ChunkIndex + 1, ChunkCount, *Container->Name(), *LexToString(ChunkId), ChunkSize, *LexToString(ChunkEntry.Hash), *LexToString(ChunkHash), ChunkLocation.Location.BlockId.Id, ChunkLocation.Location.BlockOffset)
4433       Операция — CorruptChunkCount++
4436     Операция — ChunkIndex++
4440 Если (CorruptChunkCount > 0 || MissingChunkCount > 0 || ReadErrorCount > 0)
4442   Объявляет — const FString Reason = FString::Printf(TEXT("Verify install cache failed, Corrupt=%u, Missing=%u, ReadErrors=%u"), CorruptChunkCount, MissingChunkCount, ReadErrorCount);
4445   Если (CorruptChunkCount > 0 || ReadErrorCount > 0)
4447     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "%ls", *Reason)
4449   Иначе
4451     Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "%ls", *Reason)
4454   Возвращает MakeError(UE::IoStore::OnDemand::InstallCacheVerificationError( UE::IoStore::OnDemand::FInstallCacheVerificationError { .CorruptChunkCount = CorruptChunkCount, .MissingChunkCount = MissingChunkCount, .ReadErrorCount = ReadErrorCount }))
4463 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Successfully verified %d chunk(s) of total %.2lf MiB", TotalChunkCount, ToMiB(TotalVerifiedBytes))
4466 Возвращает MakeValue()
```

<a id="sym-1425192"></a>

## UE::IoStore::FOnDemandInstallCache::Verify::FCasAddrLocation::operator <

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4281 · function

```
bool UE::IoStore::FOnDemandInstallCache::Verify::FCasAddrLocation::operator <(const FCasAddrLocation & Other) const
```

AST · строки 4281–4288

```
4283 Если (Location.BlockId == Other.Location.BlockId)
4285   Возвращает Location.BlockOffset < Other.Location.BlockOffset
4287 Возвращает Location.BlockId.Id < Other.Location.BlockId.Id
```

<a id="sym-1425193"></a>

## UE::IoStore::FOnDemandInstallCache::Verify::__anon0ae5afea1502

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4315 · function

```
int32 UE::IoStore::FOnDemandInstallCache::Verify::__anon0ae5afea1502(const FCasAddr& Addr, int32& OutContainerIndex)
```

Лямбда AST · строки 4315–4328

```
4314 Захват лямбды — [&ChunkLookups]
4316 Записывает в OutContainerIndex значение INDEX_NONE
4317 Цикл — for (int32 Idx = 0; Idx < ChunkLookups.Num(); ++Idx)
4319   Объявляет — FChunkLookup& Lookup = ChunkLookups[Idx];
4320   Если (const int32* EntryIndex = Lookup.AddrToIndex.Find(Addr))
4322     Записывает в OutContainerIndex значение Idx
4323     Возвращает *EntryIndex
4327 Возвращает INDEX_NONE
```

<a id="sym-1425194"></a>

## UE::IoStore::FOnDemandInstallCache::RegisterConsoleCommands

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4469 · function

```
void UE::IoStore::FOnDemandInstallCache::RegisterConsoleCommands()
```

AST · строки 4469–4491

```
4471 Ветка препроцессора — #if UE_IAD_DEBUG_CONSOLE_CMDS
4472   Вызывает ConsoleCommands.Emplace( IConsoleManager::Get().RegisterConsoleCommand( TEXT("iostore.SimulateCriticalInstallCacheError"), TEXT(""), FConsoleCommandDelegate::CreateLambda([this]() { UE_LOGF(LogIoStoreOnDemand, Log, "Simulating critical install cache error"); FCasJournal::FTransaction Transaction = FCasJournal::Begin(EOnDemandInstallCasType::General, GetJournalFilename()); Transaction.CriticalError(FCasJournal::EErrorCode::Simulated); if (FResult Result = FCasJournal::Commit(MoveTemp(Transaction)); Result.HasError()) { UE_LOGF(LogIoStoreOnDemand, Warning, "Failed to append critical error to journal, error '%ls'", *LexToString(Result.GetError())); } }), ECVF_Default) )
```

<a id="sym-1425195"></a>

## UE::IoStore::FOnDemandInstallCache::RegisterConsoleCommands::__anon0ae5afea1602

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4477 · function

```
UE::IoStore::FOnDemandInstallCache::RegisterConsoleCommands::__anon0ae5afea1602()
```

Лямбда AST · строки 4477–4487

```
4476 Захват лямбды — [this]
4478 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Simulating critical install cache error")
4480 Объявляет — FCasJournal::FTransaction Transaction = FCasJournal::Begin(EOnDemandInstallCasType::General, GetJournalFilename());
4481 Вызывает Transaction.CriticalError(FCasJournal::EErrorCode::Simulated)
4482 Если (FResult Result = FCasJournal::Commit(MoveTemp(Transaction)); Result.HasError())
4484   Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Failed to append critical error to journal, error '%ls'", *LexToString(Result.GetError()))
```

<a id="sym-1425196"></a>

## UE::IoStore::FOnDemandInstallCache::Reset

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4493 · function

```
FResult UE::IoStore::FOnDemandInstallCache::Reset()
```

AST · строки 4493–4533

```
4495 Объявляет — using namespace UE::IoStore::OnDemand;
4497 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Resetting install cache in directory '%ls'", *CacheDirectory)
4499 Объявляет — IFileManager& Ifm = IFileManager::Get();
4500 Объявляет — const bool bTree = true;
4502 Если (Ifm.DeleteDirectory(*CacheDirectory, false, bTree) == false)
4504   Возвращает MakeCasError<void>( EOnDemandInstallCasType::None, ECasErrorCode::InitializeFailed, EIoErrorCode::DeleteError, FString::Printf(TEXT("Failed to delete cache directory '%s'"), *CacheDirectory))
4508 Если (Ifm.MakeDirectory(*CacheDirectory, bTree) == false)
4510   Возвращает MakeCasError<void>( EOnDemandInstallCasType::None, ECasErrorCode::InitializeFailed, EIoErrorCode::WriteError, FString::Printf(TEXT("Failed to create cache directory '%s'"), *CacheDirectory))
4514 Перебор — for (FCacheState& CacheState : CacheStates)
4516   Объявляет — FString CasRootDir = CacheState.Cas.GetRootDirectory();
4517   Если (FResult Result = CacheState.Cas.Initialize(CasRootDir); Result.HasError())
4519     Возвращает Result
4522   Записывает в CacheState.CurrentBlock значение FCasBlockId::Invalid
4525 Объявляет — const FString JournalFile = GetJournalFilename();
4526 Если (FResult Result = FCasJournal::Create(JournalFile); Result.HasError())
4528   Возвращает Result
4531 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Created CAS journal '%ls'", *JournalFile)
4532 Возвращает MakeValue()
```

<a id="sym-1425197"></a>

## UE::IoStore::FOnDemandInstallCache::InitialVerify

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4535 · function

```
FResult UE::IoStore::FOnDemandInstallCache::InitialVerify()
```

AST · строки 4535–4621

```
4538 Перебор — for (FCacheState& CacheState : CacheStates)
4542   Объявляет — TArray<FCasAddr> RemovedChunks;
4543   Объявляет — TMap<FCasBlockId, uint64> OverBudgetBlocks;
4544   Объявляет — FResult Verify = CacheState.Cas.Verify(RemovedChunks, OverBudgetBlocks);
4546   Объявляет — uint64 TotalBlockBytesOverBudget = 0;
4547   Перебор — for (const TPair<FCasBlockId, uint64>& Kv : OverBudgetBlocks)
4549     Если (ensure(Kv.Value > CacheState.Cas.GetMaxBlockSize()))
4551       Обновляет TotalBlockBytesOverBudget операцией += с (Kv.Value - CacheState.Cas.GetMaxBlockSize())
4555   Вызывает FOnDemandInstallCacheStats::OnCasVerification(CacheState.Cas.GetType(), Verify, RemovedChunks.Num(), TotalBlockBytesOverBudget)
4557   Если (Verify.HasError())
4560     Объявляет — FCasJournal::FTransaction Transaction = FCasJournal::Begin(CacheState.Cas.GetType(), GetJournalFilename());
4561     Перебор — for (const FCasAddr& Addr : RemovedChunks)
4563       Вызывает Transaction.ChunkLocation(FCasLocation::Invalid, Addr)
4566     Если (FResult Result = FCasJournal::Commit(MoveTemp(Transaction)); Result.HasError())
4568       Возвращает Result
4575   Объявляет — FCasBlockInfoMap BlockInfo;
4576   Объявляет — uint64 CacheSize = CacheState.Cas.GetBlockInfo(BlockInfo);
4578   Если (CacheSize > CacheState.MaxCacheSize)
4580     Объявляет — const uint64 TotalBytesToPurge = CacheSize - CacheState.MaxCacheSize;
4581     Объявляет — uint64 TotalPurgedBytes = 0;
4583     Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Cache size is greater than disk quota for CAS %ls - Purging install cache, MaxCacheSize=%.2lf MiB, TotalSize=%.2lf MiB, TotalBytesToPurge=%.2lf MiB", LexToString(CacheState.Cas.GetType()), ToMiB(CacheState.MaxCacheSize), ToMiB(CacheSize), ToMiB(TotalBytesToPurge))
4586     Если (FResult Result = PurgeInternal(CacheState, BlockInfo, TotalBytesToPurge, TotalPurgedBytes); Result.HasError())
4588       Объявляет — const FString ErrorMessage = FString::Printf(TEXT("Failed to purge %.2lf MiB from CAS %s reason '%s'"), ToMiB(TotalBytesToPurge), LexToString(CacheState.Cas.GetType()), *LexToString(Result.GetError()));
4591       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "%ls", *ErrorMessage)
4592       Возвращает Result
4595     Если (TotalPurgedBytes < TotalBytesToPurge)
4598       Объявляет — const FString ErrorMessage = FString::Printf(TEXT("Failed to purge %.2lf MiB from CAS %s. Actually purged %.2lf MiB"), ToMiB(TotalBytesToPurge), LexToString(CacheState.Cas.GetType()), ToMiB(TotalPurgedBytes));
4601       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "%ls", *ErrorMessage)
4602       Объявляет — UE::IoStore::OnDemand::FInstallCacheErrorState State = MakeInstallCacheErrorState(CacheState, CacheSize, TotalBytesToPurge);
4603       Возвращает MakeError(UE::IoStore::OnDemand::InstallCachePurgeError(MoveTemp(State)))
4606     Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Successfully purged %.2lf MiB from CAS %ls", ToMiB(TotalPurgedBytes), LexToString(CacheState.Cas.GetType()))
4610   Если (!CacheState.Cas.ContainsBlock(CacheState.CurrentBlock))
4612     Объявляет — const FCasBlockId OldCurrentBlock = CacheState.CurrentBlock.exchange(FCasBlockId::Invalid);
4613     Если (OldCurrentBlock != FCasBlockId::Invalid)
4615       Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Current Block %u was not found for CAS %ls, resetting", OldCurrentBlock.Id, LexToString(CacheState.Cas.GetType()))
4620 Возвращает MakeValue()
```

<a id="sym-1425198"></a>

## UE::IoStore::FOnDemandInstallCache::AddReferencesToBlocks

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4623 · function

```
void UE::IoStore::FOnDemandInstallCache::AddReferencesToBlocks(const FCacheState & InCacheState,const TArray<FSharedOnDemandContainer> & Containers,const TArray<TBitArray<>> & ChunkEntryIndices,FCasBlockInfoMap & BlockInfoMap,uint64 & OutTotalReferencedBytes) const
```

AST · строки 4623–4732

```
4630 Записывает в OutTotalReferencedBytes значение 0
4632 Объявляет — TSet<FCasAddr> VisitedReferencedChunks;
4634 Объявляет — int32 ReserveSize = 0;
4635 Перебор — for (int32 Index = 0; FSharedOnDemandContainer Container : Containers)
4637   Объявляет — const TBitArray<>& IsReferenced = ChunkEntryIndices[Index++];
4638   Обновляет ReserveSize операцией += с IsReferenced.CountSetBits()
4641 Вызывает VisitedReferencedChunks.Reserve(ReserveSize)
4644 Перебор — for (int32 Index = 0; FSharedOnDemandContainer Container : Containers)
4646   Объявляет — const TBitArray<>& IsReferenced = ChunkEntryIndices[Index++];
4647   Перебор — for (int32 EntryIndex = 0; const FOnDemandChunkEntry& Entry : Container->ChunkEntries)
4649     Объявляет — const bool bIsReferenced = IsReferenced[EntryIndex];
4650     Если (!bIsReferenced)
4652       Операция — EntryIndex++
4653       Переходит к следующей итерации — continue;
4656     Объявляет — bool bAlreadyVisited = false;
4657     Вызывает VisitedReferencedChunks.Add(Entry.Hash, &bAlreadyVisited)
4658     Если (bAlreadyVisited)
4660       Операция — EntryIndex++
4661       Переходит к следующей итерации — continue;
4664     Объявляет — const uint64 ChunkDiskSize = Entry.GetDiskSize();
4666     Если (InCacheState.Cas.GetType() == GetCasType(Container->ChunkIds[EntryIndex].GetChunkType()))
4668       Обновляет OutTotalReferencedBytes операцией += с ChunkDiskSize
4671     Объявляет — auto VisitChunk = [&InCacheState, &BlockInfoMap, &Container, EntryIndex, ChunkDiskSize] (const FCacheState& CacheState, const FOnDemandChunkHash& Hash, bool bSearchPending) -> bool { bool bFound = false; if (FCasLocation Loc = CacheState.Cas.FindChunk(Hash); Loc.IsValid()) { bFound = true; if (&CacheState == &InCacheState) { FCasBlockInfo* BlockInfo = BlockInfoMap.Find(Loc.BlockId); if (!BlockInfo) { UE_LOGF(LogIoStoreOnDemand, Error, "Failed to find CAS block info for referenced chunk, CAS=%ls, ChunkId='%ls', Container='%ls'", LexToString(CacheState.Cas.GetType()), *LexToString(Container->ChunkIds[EntryIndex]), *Container->Name()); } else { BlockInfo->RefSize += ChunkDiskSize; } } } else if (bSearchPending) { // Check pending list TSharedLock SharedLock(CacheState.PendingChunks.SharedMutex); bFound = CacheState.PendingChunks.ContainsChunk(Hash); } return bFound; };
4703     Если (CVars::GIoStoreOnDemandVerifyReferencedChunksOnPurge)
4705       Объявляет — bool bFound = false;
4706       Объявляет — constexpr bool bSearchPendingTrue = true;
4707       Перебор — for (const FCacheState& CacheState : CacheStates)
4709         Записывает в bFound значение VisitChunk(CacheState, Entry.Hash, bSearchPendingTrue)
4711         Если (bFound)
4713           Выходит из ближайшего цикла или switch — break;
4718       Вызывает UE_CLOGF(!bFound, LogIoStoreOnDemand, Error, "Failed to find CAS location or pending chunk for chunk reference, CAS=%ls, ChunkId='%ls', Container='%ls'", LexToString(InCacheState.Cas.GetType()), *LexToString(Container->ChunkIds[EntryIndex]), *Container->Name())
4721       Вызывает ensure(bFound)
4723     Иначе
4725       Объявляет — constexpr bool bSearchPendingFalse = false;
4726       Вызывает VisitChunk(InCacheState, Entry.Hash, bSearchPendingFalse)
4729     Операция — EntryIndex++
```

<a id="sym-1425199"></a>

## UE::IoStore::FOnDemandInstallCache::AddReferencesToBlocks::__anon0ae5afea1702

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4674 · function

```
bool UE::IoStore::FOnDemandInstallCache::AddReferencesToBlocks::__anon0ae5afea1702(const FCacheState& CacheState, const FOnDemandChunkHash& Hash, bool bSearchPending)
```

Лямбда AST · строки 4674–4701

```
4672 Захват лямбды — [&InCacheState, &BlockInfoMap, &Container, EntryIndex, ChunkDiskSize]
4675 Объявляет — bool bFound = false;
4676 Если (FCasLocation Loc = CacheState.Cas.FindChunk(Hash); Loc.IsValid())
4678   Записывает в bFound значение true
4679   Если (&CacheState == &InCacheState)
4681     Объявляет — FCasBlockInfo* BlockInfo = BlockInfoMap.Find(Loc.BlockId);
4682     Если (!BlockInfo)
4684       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to find CAS block info for referenced chunk, CAS=%ls, ChunkId='%ls', Container='%ls'", LexToString(CacheState.Cas.GetType()), *LexToString(Container->ChunkIds[EntryIndex]), *Container->Name())
4687     Иначе
4689       Обновляет BlockInfo->RefSize операцией += с ChunkDiskSize
4693 Иначе
4693   Если (bSearchPending)
4696     Объявляет — TSharedLock SharedLock(CacheState.PendingChunks.SharedMutex);
4697     Записывает в bFound значение CacheState.PendingChunks.ContainsChunk(Hash)
4700 Возвращает bFound
```

<a id="sym-1425200"></a>

## UE::IoStore::FOnDemandInstallCache::PurgeInternal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4734 · function

```
FResult UE::IoStore::FOnDemandInstallCache::PurgeInternal(FCacheState & CacheState,FCasBlockInfoMap & BlockInfo,const uint64 TotalBytesToPurge,uint64 & OutTotalPurgedBytes)
```

AST · строки 4734–4804

```
4740 Вызывает BlockInfo.ValueSort([](const FCasBlockInfo& LHS, const FCasBlockInfo& RHS) { return LHS.LastAccess < RHS.LastAccess; })
4745 Записывает в OutTotalPurgedBytes значение 0
4747 Цикл — for (auto It = BlockInfo.CreateIterator(); It; ++It)
4749   Объявляет — const FCasBlockId BlockId = It->Key;
4750   Объявляет — const FCasBlockInfo& Info = It->Value;
4751   Если (Info.RefSize > 0)
4753     Переходит к следующей итерации — continue;
4756   Объявляет — FCasJournal::FTransaction Transaction = FCasJournal::Begin(CacheState.Cas.GetType(), GetJournalFilename());
4758   Объявляет — auto HandleChunkRemoved = [&Transaction](const FCasAddr& Addr) { Transaction.ChunkLocation(FCasLocation::Invalid, Addr); };
4763   Если (FResult Result = CacheState.Cas.DeleteBlock(BlockId, HandleChunkRemoved); Result.HasError())
4766     Если (CacheState.Cas.GetType() == EOnDemandInstallCasType::MMap)
4768       Объявляет — using namespace UE::IoStore::OnDemand;
4770       Если (const FCasError* Payload = Result.GetError().GetErrorContext<CasError>(); Payload && Payload->CasErrorCode == ECasErrorCode::DeleteBlockFailed && Payload->IoErrorCode == EIoErrorCode::FileHandleOpen)
4773         Переходит к следующей итерации — continue;
4777     Возвращает Result
4780   Объявляет — constexpr bool bFromDefragFalse = false;
4781   Вызывает FOnDemandInstallCacheStats::OnBlockDeleted(CacheState.Cas.GetType(), Info.LastAccess, Info.LastModification, bFromDefragFalse)
4784   Объявляет — FCasBlockId MaybeCurrentBlock = BlockId;
4785   Вызывает CacheState.CurrentBlock.compare_exchange_strong(MaybeCurrentBlock, FCasBlockId::Invalid)
4787   Обновляет OutTotalPurgedBytes операцией += с Info.FileSize
4789   Вызывает It.RemoveCurrent()
4790   Вызывает Transaction.BlockDeleted(BlockId)
4792   Если (FResult Result = FCasJournal::Commit(MoveTemp(Transaction)); Result.HasError())
4794     Возвращает Result
4797   Если (OutTotalPurgedBytes >= TotalBytesToPurge)
4799     Выходит из ближайшего цикла или switch — break;
4803 Возвращает MakeValue()
```

<a id="sym-1425201"></a>

## UE::IoStore::FOnDemandInstallCache::PurgeInternal::__anon0ae5afea1802

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4741 · function

```
UE::IoStore::FOnDemandInstallCache::PurgeInternal::__anon0ae5afea1802(const FCasBlockInfo& LHS, const FCasBlockInfo& RHS)
```

Лямбда AST · строки 4741–4743

```
4740 Захват лямбды — []
4742 Возвращает LHS.LastAccess < RHS.LastAccess
```

<a id="sym-1425202"></a>

## UE::IoStore::FOnDemandInstallCache::PurgeInternal::__anon0ae5afea1902

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4759 · function

```
UE::IoStore::FOnDemandInstallCache::PurgeInternal::__anon0ae5afea1902(const FCasAddr& Addr)
```

Лямбда AST · строки 4759–4761

```
4758 Захват лямбды — [&Transaction]
4760 Вызывает Transaction.ChunkLocation(FCasLocation::Invalid, Addr)
```

<a id="sym-1425203"></a>

## UE::IoStore::FOnDemandInstallCache::Defrag

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4806 · function

```
FResult UE::IoStore::FOnDemandInstallCache::Defrag(FCacheState & CacheState,const TArray<FSharedOnDemandContainer> & Containers,const TArray<TBitArray<>> & ChunkEntryIndices,FCasBlockInfoMap & BlockInfo,const uint64 * TotalBytesToFree,uint64 * OutTotalFreedBytes)
```

AST с фрагментами · строки 4806–5245

```
4814 Объявляет — using namespace UE::IoStore::OnDemand;
4816 Если (OutTotalFreedBytes)
4818   Записывает в *OutTotalFreedBytes значение 0
4821 Если (TotalBytesToFree && *TotalBytesToFree == 0)
4823   Возвращает MakeValue()
4826 Объявляет — uint64 TotalCachedBytes = 0;
4827 Объявляет — uint64 TotalFragmentedBytes = 0;
4828 Объявляет — uint64 BlocksToDefragFragmentedSize = 0;
4829 Объявляет — uint64 BlocksToDefragTotalSize = 0;
4831 Операция — struct FDefragBlockReferencedChunk { FOnDemandChunkHash Hash; FIoChunkId ChunkId; uint32 BlockOffset = 0; uint32 DiskSize = 0; }
4839 Операция — struct FDefragBlock { FCasBlockId BlockId; int64 LastAccess = 0; int64 LastModification = 0; TArray<FDefragBlockReferencedChunk> ReferencedChunks; FDefragBlock(const FCasBlockId InBlockId, const FCasBlockInfo& InBlockInfo) : BlockId(InBlockId) , LastAccess(InBlockInfo.LastAccess) , LastModification(InBlockInfo.LastModification) { } }
4854 Объявляет — TArray<FDefragBlock> BlocksToDefrag;
4857 Вызывает BlockInfo.ValueSort([](const FCasBlockInfo& LHS, const FCasBlockInfo& RHS) { return LHS.RefSize < RHS.RefSize; })
4863 Операция — ON_SCOPE_EXIT { CacheState.Cas.ResetAllPendingDefrag(); }
4868 Объявляет — TDynamicUniqueLock<FCas> CasUniqueLock;
4869 Объявляет — const UE::FDeferLock* SkipLock = nullptr;
4870 Если (CacheState.Cas.GetType() == EOnDemandInstallCasType::MMap)
4874   Записывает в CasUniqueLock значение TDynamicUniqueLock(CacheState.Cas)
4875   Записывает в SkipLock значение &UE::DeferLock
4878 Если (TotalBytesToFree)
4881   Объявляет — bool bPossibleToFreeBytes = false;
4883   Объявляет — uint64 FreedBlockBytes = 0;
4884   Объявляет — uint64 NewBlockBytes = 0;
4886   Перебор — for (const TPair<FCasBlockId, FCasBlockInfo>& Kv : BlockInfo)
4888     Объявляет — const FCasBlockId BlockId = Kv.Key;
4889     Объявляет — const FCasBlockInfo& Info = Kv.Value;
4891     Обновляет TotalCachedBytes операцией += с Info.FileSize
4892     Обновляет TotalFragmentedBytes операцией += с ensure(Info.RefSize <= Info.FileSize) ? (Info.FileSize - Info.RefSize) : Info.FileSize
4895     Если (!bPossibleToFreeBytes && Info.RefSize < Info.FileSize)
4898       Если (CacheState.Cas.SetPendingDefrag(BlockId, SkipLock))
4900         Обновляет BlocksToDefragFragmentedSize операцией += с (Info.FileSize - Info.RefSize)
4901         Обновляет BlocksToDefragTotalSize операцией += с Info.FileSize
4903         Обновляет FreedBlockBytes операцией += с Info.FileSize
4904         Обновляет NewBlockBytes операцией += с Info.RefSize
4906         Вызывает BlocksToDefrag.Emplace(BlockId, Info)
4908         Если (FreedBlockBytes >= NewBlockBytes && FreedBlockBytes - NewBlockBytes >= *TotalBytesToFree)
4910           Записывает в bPossibleToFreeBytes значение true
4914     Иначе
4914       Если (Info.FileSize < CacheState.Cas.GetMinBlockSize())
4917         Если (CacheState.Cas.SetPendingDefrag(BlockId, SkipLock))
4919           Если (ensure(Info.RefSize <= Info.FileSize))
4921             Обновляет BlocksToDefragFragmentedSize операцией += с (Info.FileSize - Info.RefSize)
4924           Обновляет BlocksToDefragTotalSize операцией += с Info.FileSize
4926           Вызывает BlocksToDefrag.Emplace(BlockId, Info)
4931   Если (!bPossibleToFreeBytes)
4933     Объявляет — FStringView ErrorMessage(TEXTVIEW("Failed to defrag the install cache due to too much data being referenced by the game"));
4934     Вызывает UE_LOGFMT(LogIoStoreOnDemand, Error, "{ErrorMessage}", ErrorMessage)
4935     Объявляет — FInstallCacheErrorState State = MakeInstallCacheErrorState(CacheState, TotalCachedBytes, *TotalBytesToFree);
4936     Записывает в State.IoError значение FIoStatus(EIoErrorCode::OutOfDiskSpace, ErrorMessage)
4937     Объявляет — FResult Result = MakeError(InstallCacheDefragError(MoveTemp(State)));
4938     Вызывает FOnDemandInstallCacheStats::OnDefrag(CacheState.Cas.GetType(), Result, TotalFragmentedBytes, TotalCachedBytes, BlocksToDefragFragmentedSize, BlocksToDefragTotalSize)
4939     Возвращает Result
4942 Иначе
4944   Объявляет — bool bSkippedFragmentedBlock = false;
4947   Перебор — for (const TPair<FCasBlockId, FCasBlockInfo>& Kv : BlockInfo)
4949     Объявляет — const FCasBlockId BlockId = Kv.Key;
4950     Объявляет — const FCasBlockInfo& Info = Kv.Value;
4952     Обновляет TotalCachedBytes операцией += с Info.FileSize
4953     Обновляет TotalFragmentedBytes операцией += с ensure(Info.RefSize <= Info.FileSize) ? (Info.FileSize - Info.RefSize) : Info.FileSize
4956     Если (Info.RefSize < Info.FileSize)
4959       Если (CacheState.Cas.SetPendingDefrag(BlockId, SkipLock))
4961         Обновляет BlocksToDefragFragmentedSize операцией += с (Info.FileSize - Info.RefSize)
4962         Обновляет BlocksToDefragTotalSize операцией += с Info.FileSize
4964         Вызывает BlocksToDefrag.Emplace(BlockId, Info)
4966       Иначе
4968         Записывает в bSkippedFragmentedBlock значение true
4971     Иначе
4971       Если (Info.FileSize < CacheState.Cas.GetMinBlockSize())
4974         Если (CacheState.Cas.SetPendingDefrag(BlockId, SkipLock))
4976           Если (ensure(Info.RefSize <= Info.FileSize))
4978             Обновляет BlocksToDefragFragmentedSize операцией += с (Info.FileSize - Info.RefSize)
4981           Обновляет BlocksToDefragTotalSize операцией += с Info.FileSize
4983           Вызывает BlocksToDefrag.Emplace(BlockId, Info)
4985         Иначе
4987           Записывает в bSkippedFragmentedBlock значение true
4992   Если (BlocksToDefrag.IsEmpty())
4994     Если (bSkippedFragmentedBlock)
4996       Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "No %ls cache blocks are eligable for defrag.", LexToString(CacheState.Cas.GetType()))
4998     Иначе
5001       Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%ls cache not fragmented.", LexToString(CacheState.Cas.GetType()))
5004     Объявляет — FResult Result = MakeValue();
5005     Вызывает FOnDemandInstallCacheStats::OnDefrag(CacheState.Cas.GetType(), Result, TotalFragmentedBytes, TotalCachedBytes, BlocksToDefragFragmentedSize, BlocksToDefragTotalSize)
5006     Возвращает Result
5010 Если (CasUniqueLock)
5012   Вызывает CasUniqueLock.Unlock()
5013   Записывает в SkipLock значение nullptr
5016 Вызывает UE_LOG(LogIoStoreOnDemand, Display, TEXT("Defrag found %" UINT64_FMT " fragmented bytes of %" UINT64_FMT " total bytes in %i blocks."), BlocksToDefragFragmentedSize, BlocksToDefragTotalSize, BlocksToDefrag.Num())
5019 Если (TotalCachedBytes > CacheState.MaxCacheSize)
5022   Объявляет — const FString ErrorMsg = FString::Printf(TEXT("Cache size is greater than disk quota for %s - Cannot Defragment!, MaxCacheSize=%.2lf MiB"), LexToString(CacheState.Cas.GetType()), ToMiB(CacheState.MaxCacheSize));
5024   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "%ls", *ErrorMsg)
5026   Объявляет — FInstallCacheErrorState State = MakeInstallCacheErrorState(CacheState, TotalCachedBytes, TotalBytesToFree ? *TotalBytesToFree : TotalFragmentedBytes);
5027   Записывает в State.IoError значение FIoStatus(EIoErrorCode::OutOfDiskSpace, ErrorMsg)
5028   Объявляет — FResult Result = MakeError(InstallCacheDefragError(MoveTemp(State)));
5031   Объявляет — FCasJournal::FTransaction Transaction = FCasJournal::Begin(CacheState.Cas.GetType(), GetJournalFilename());
5032   Вызывает Transaction.CriticalError(FCasJournal::EErrorCode::DefragOutOfDiskSpace)
5033   Если (FResult CommitResult = FCasJournal::Commit(MoveTemp(Transaction)); CommitResult.HasError())
5035     Вызывает UE_LOGFMT(LogIoStoreOnDemand, Error, "Failed to commit critical errors to CAS journal ({Error})", CommitResult.GetError())
5038   Вызывает FOnDemandInstallCacheStats::OnDefrag(CacheState.Cas.GetType(), Result, TotalFragmentedBytes, TotalCachedBytes, BlocksToDefragFragmentedSize, BlocksToDefragTotalSize)
5039   Возвращает Result
5047 Записывает в CacheState.CurrentBlock значение FCasBlockId::Invalid
5049 Объявляет — uint64 TotalRefBytes = 0;
5052 Перебор — for (int32 Index = 0; FSharedOnDemandContainer Container : Containers)
5054   Объявляет — const TBitArray<>& IsReferenced = ChunkEntryIndices[Index++];
5055   Перебор — for (int32 EntryIndex = 0; const FOnDemandChunkEntry& Entry : Container->ChunkEntries)
5057     Объявляет — const FIoChunkId& ChunkId = Container->ChunkIds[EntryIndex];
5058     Если (bool bIsReferenced = IsReferenced[EntryIndex++]; bIsReferenced == false)
5060       Переходит к следующей итерации — continue;
5063     Если (FCasLocation Loc = CacheState.Cas.FindChunk(Entry.Hash); Loc.IsValid())
5065       Если (FDefragBlock* DefragBlock = Algo::FindBy(BlocksToDefrag, Loc.BlockId, &FDefragBlock::BlockId))
5068         Если (nullptr == Algo::FindBy(DefragBlock->ReferencedChunks, Entry.Hash, &FDefragBlockReferencedChunk::Hash))
5070           Вызывает DefragBlock->ReferencedChunks.Add(FDefragBlockReferencedChunk { .Hash = Entry.Hash, .ChunkId = ChunkId, // May not be unique, just return the first found for debugging purposes .BlockOffset = Loc.BlockOffset, .DiskSize = Entry.GetDiskSize(), })
5077           Обновляет TotalRefBytes операцией += с Entry.GetDiskSize()
5084 Если (BlocksToDefragTotalSize - BlocksToDefragFragmentedSize != TotalRefBytes)
5086   Вызывает UE_LOGFMT(LogIoStoreOnDemand, Error, "Possibly corrupt CAS blocks - TotalBlockSize {TotalBlockSize}, FragmentedBytes {FragmentedBytes}, TotalRefBytes {TotalRefBytes}", BlocksToDefragTotalSize, BlocksToDefragFragmentedSize, TotalRefBytes)
5088   Вызывает ensure(false)
5092 Объявляет — FPendingChunks DefragPendingChunks;
5093 Перебор — for (const FDefragBlock& DefragBlock : BlocksToDefrag)
5095   Если (DefragBlock.ReferencedChunks.IsEmpty() == false)
5097     Объявляет — constexpr bool bAllowReadFromMMapCas = true;
5098     Объявляет — TResult<FSharedFileHandle> FileOpenResult = CacheState.Cas.OpenRead(DefragBlock.BlockId, bAllowReadFromMMapCas);
5099     Если (FileOpenResult.HasError())
5101       Вызывает UE_LOGFMT(LogIoStoreOnDemand, Error, "Defrag failed to open CAS block for reading {Error}", FileOpenResult.GetError())
5103       Объявляет — FInstallCacheErrorState State = MakeInstallCacheErrorState(CacheState, TotalCachedBytes, TotalBytesToFree ? *TotalBytesToFree : TotalFragmentedBytes);
5104       Вызывает FileOpenResult.GetError().PushErrorContext(FInstallCacheErrorContext{.State = MoveTemp(State)})
5105       Объявляет — FResult Result = MakeError(FileOpenResult.StealError());
5106       Вызывает FOnDemandInstallCacheStats::OnDefrag(CacheState.Cas.GetType(), Result, TotalFragmentedBytes, TotalCachedBytes, BlocksToDefragFragmentedSize, BlocksToDefragTotalSize)
5107       Возвращает Result
5110     Объявляет — FSharedFileHandle FileHandle = FileOpenResult.StealValue();
5112     Вызывает Algo::SortBy(DefragBlock.ReferencedChunks, &FDefragBlockReferencedChunk::BlockOffset)
5114     Перебор — for (const FDefragBlockReferencedChunk& ReffedChunk : DefragBlock.ReferencedChunks)
5116       Объявляет — FIoBuffer Buffer(ReffedChunk.DiskSize);
5117       Объявляет — FResult ReadResult = MakeValue();
5119       Цикл — for (int32 Attempt = 0, MaxAttempts = 3; Attempt < MaxAttempts; ++Attempt)
5121         Если (FileHandle->Seek(ReffedChunk.BlockOffset) == false)
5123           Записывает в ReadResult значение MakeCasError<void>( CacheState.Cas.GetType(), ECasErrorCode::ReadBlockFailed, EIoErrorCode::FileSeekFailed, FString::Printf(TEXT("Failed to seek to offset %u in cache block %u"), ReffedChunk.BlockOffset, DefragBlock.BlockId.Id))
5127           Переходит к следующей итерации — continue;
5129         Если (FileHandle->Read(Buffer.GetData(), Buffer.GetSize()) == false)
5131           Записывает в ReadResult значение MakeCasError<void>( CacheState.Cas.GetType(), ECasErrorCode::ReadBlockFailed, EIoErrorCode::ReadError, FString::Printf(TEXT("Failed to read %" UINT64_FMT " bytes at offset %u in cache block %u"), Buffer.GetSize(), ReffedChunk.BlockOffset, DefragBlock.BlockId.Id))
5135           Переходит к следующей итерации — continue;
5138         Записывает в ReadResult значение MakeValue()
5139         Выходит из ближайшего цикла или switch — break;
5142       Если (ReadResult.HasError())
5144         Объявляет — FInstallCacheErrorState State = MakeInstallCacheErrorState(CacheState, TotalCachedBytes, TotalBytesToFree ? *TotalBytesToFree : TotalFragmentedBytes);
5145         Вызывает ReadResult.GetError().PushErrorContext(FInstallCacheErrorContext{.State = MoveTemp(State)})
5146         Объявляет — FResult Result = MakeError(ReadResult.StealError());
5147         Вызывает FOnDemandInstallCacheStats::OnDefrag(CacheState.Cas.GetType(), Result, TotalFragmentedBytes, TotalCachedBytes, BlocksToDefragFragmentedSize, BlocksToDefragTotalSize)
5148         Возвращает Result
5151       Объявляет — const FOnDemandChunkHash ChunkHash = FOnDemandChunkHash::HashBuffer(Buffer.GetView());
5152       Если (ChunkHash != ReffedChunk.Hash)
5154         Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Found chunk with invalid hash while defragging block, ChunkId='%ls', BlockId=%u, BlockOffset=%u", *LexToString(ReffedChunk.ChunkId), DefragBlock.BlockId.Id, ReffedChunk.BlockOffset)
5158         Объявляет — FCasJournal::FTransaction Transaction = FCasJournal::Begin(CacheState.Cas.GetType(), GetJournalFilename());
5159         Вызывает Transaction.CriticalError(FCasJournal::EErrorCode::DefragHashMismatch)
5160         Если (FResult CommitResult = FCasJournal::Commit(MoveTemp(Transaction)); CommitResult.HasError())
5162           Вызывает UE_LOGFMT(LogIoStoreOnDemand, Error, "Failed to commit critical errors to CAS journal ({Error})", CommitResult.GetError())
5165         Если (FResult Result = FlushPendingChunks(CacheState, DefragPendingChunks, DefragBlock.LastAccess, DefragBlock.LastModification); Result.HasError())
5167           Вызывает FOnDemandInstallCacheStats::OnDefrag(CacheState.Cas.GetType(), Result, TotalFragmentedBytes, TotalCachedBytes, BlocksToDefragFragmentedSize, BlocksToDefragTotalSize)
5168           Возвращает Result
5170         Вызывает check(DefragPendingChunks.IsEmpty())
5172         Объявляет — FResult Result = MakeError(InstallCacheDefragHashMismatchError( FInstallCacheDefragHashMismatchError { .ChunkId = ReffedChunk.ChunkId, // May not be unique, just return the first found for debugging purposes .ExpectedHash = LexToString(ReffedChunk.Hash), .ActualHash = LexToString(ChunkHash), .CasType = CacheState.Cas.GetType() }));
5180         Вызывает FOnDemandInstallCacheStats::OnDefrag(CacheState.Cas.GetType(), Result, TotalFragmentedBytes, TotalCachedBytes, BlocksToDefragFragmentedSize, BlocksToDefragTotalSize)
5181         Возвращает Result
5184       Если (DefragPendingChunks.TotalSize > FPendingChunks::MaxPendingBytes)
5186         Если (FResult Result = FlushPendingChunks(CacheState, DefragPendingChunks, DefragBlock.LastAccess, DefragBlock.LastModification); Result.HasError())
5188           Вызывает FOnDemandInstallCacheStats::OnDefrag(CacheState.Cas.GetType(), Result, TotalFragmentedBytes, TotalCachedBytes, BlocksToDefragFragmentedSize, BlocksToDefragTotalSize)
5189           Возвращает Result
5191         Вызывает check(DefragPendingChunks.IsEmpty())
5194       Вызывает DefragPendingChunks.Append(MoveTemp(Buffer), ReffedChunk.Hash)
5197     Вызывает FileHandle.Reset()
5199     Если (FResult Result = FlushPendingChunks(CacheState, DefragPendingChunks, DefragBlock.LastAccess, DefragBlock.LastModification); Result.HasError())
5201       Вызывает FOnDemandInstallCacheStats::OnDefrag(CacheState.Cas.GetType(), Result, TotalFragmentedBytes, TotalCachedBytes, BlocksToDefragFragmentedSize, BlocksToDefragTotalSize)
5202       Возвращает Result
5204     Вызывает check(DefragPendingChunks.IsEmpty())
5207   Объявляет — FCasJournal::FTransaction Transaction = FCasJournal::Begin(CacheState.Cas.GetType(), GetJournalFilename());
5209   Объявляет — auto HandleChunkRemoved = [&Transaction](const FCasAddr& Addr) { Transaction.ChunkLocation(FCasLocation::Invalid, Addr); };
5216   Если (FResult Result = CacheState.Cas.DeleteBlock(DefragBlock.BlockId, HandleChunkRemoved); Result.HasError())
5218     Вызывает FOnDemandInstallCacheStats::OnDefrag(CacheState.Cas.GetType(), Result, TotalFragmentedBytes, TotalCachedBytes, BlocksToDefragFragmentedSize, BlocksToDefragTotalSize)
5219     Возвращает Result
5222   Объявляет — constexpr bool bFromDefragTrue = true;
5223   Вызывает FOnDemandInstallCacheStats::OnBlockDeleted(CacheState.Cas.GetType(), DefragBlock.LastAccess, DefragBlock.LastModification, bFromDefragTrue)
5225   Вызывает Transaction.BlockDeleted(DefragBlock.BlockId)
5227   Если (FResult Result = FCasJournal::Commit(MoveTemp(Transaction)); Result.HasError())
5229     Вызывает FOnDemandInstallCacheStats::OnDefrag(CacheState.Cas.GetType(), Result, TotalFragmentedBytes, TotalCachedBytes, BlocksToDefragFragmentedSize, BlocksToDefragTotalSize)
5230     Возвращает Result
5234 Вызывает UE_LOG(LogIoStoreOnDemand, Display, TEXT("Defrag removed %" UINT64_FMT " fragmented bytes of %" UINT64_FMT " total bytes in %i blocks from CAS %s."), BlocksToDefragFragmentedSize, BlocksToDefragTotalSize, BlocksToDefrag.Num(), LexToString(CacheState.Cas.GetType()))
5237 Если (OutTotalFreedBytes)
5239   Записывает в *OutTotalFreedBytes значение BlocksToDefragFragmentedSize
5242 Объявляет — FResult Result = MakeValue();
5243 Вызывает FOnDemandInstallCacheStats::OnDefrag(CacheState.Cas.GetType(), Result, TotalFragmentedBytes, TotalCachedBytes, BlocksToDefragFragmentedSize, BlocksToDefragTotalSize)
5244 Возвращает Result
```

<a id="sym-1425204"></a>

## UE::IoStore::FOnDemandInstallCache::Defrag::FDefragBlock::FDefragBlock

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4846 · function

```
UE::IoStore::FOnDemandInstallCache::Defrag::FDefragBlock::FDefragBlock(const FCasBlockId InBlockId,const FCasBlockInfo & InBlockInfo)
```

AST · строки 4846–4850

```
4847 Инициализирует — : BlockId(InBlockId) , LastAccess(InBlockInfo.LastAccess) , LastModification(InBlockInfo.LastModification)
4850 Пустое тело функции.
```

<a id="sym-1425205"></a>

## UE::IoStore::FOnDemandInstallCache::Defrag::__anon0ae5afea1a02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 4858 · function

```
UE::IoStore::FOnDemandInstallCache::Defrag::__anon0ae5afea1a02(const FCasBlockInfo& LHS, const FCasBlockInfo& RHS)
```

Лямбда AST · строки 4858–4860

```
4857 Захват лямбды — []
4859 Возвращает LHS.RefSize < RHS.RefSize
```

<a id="sym-1425206"></a>

## UE::IoStore::FOnDemandInstallCache::Defrag::__anon0ae5afea1b02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5210 · function

```
UE::IoStore::FOnDemandInstallCache::Defrag::__anon0ae5afea1b02(const FCasAddr& Addr)
```

Лямбда AST · строки 5210–5212

```
5209 Захват лямбды — [&Transaction]
5211 Вызывает Transaction.ChunkLocation(FCasLocation::Invalid, Addr)
```

<a id="sym-1425207"></a>

## UE::IoStore::FOnDemandInstallCache::FlushLastAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5247 · function

```
FResult UE::IoStore::FOnDemandInstallCache::FlushLastAccess(const TStaticArray<bool,EOnDemandInstallCasType::Count> & bFlushCasLastAccess)
```

AST · строки 5247–5283

```
5249 Перебор — for (EOnDemandInstallCasType CasType : TEnumRange<EOnDemandInstallCasType>())
5251   Если (bFlushCasLastAccess[CasType] == false)
5253     Переходит к следующей итерации — continue;
5256   Объявляет — FCacheState* CacheState = GetCacheState(CasType);
5257   Если (CacheState == nullptr)
5259     Переходит к следующей итерации — continue;
5262   Объявляет — const FCas::FLastAccess DirtyLastAccess = CacheState->Cas.GetAndClearDirtyLastAccess();
5263   Если (DirtyLastAccess.IsEmpty())
5265     Переходит к следующей итерации — continue;
5268   Объявляет — const FString JournalFile = GetJournalFilename();
5269   Объявляет — FCasJournal::FTransaction Transaction = FCasJournal::Begin(CasType, JournalFile);
5270   Вызывает JournalLastAccess(Transaction, DirtyLastAccess)
5272   Если (FResult Result = FCasJournal::Commit(MoveTemp(Transaction)); Result.HasError())
5274     Объявляет — using namespace UE::IoStore::OnDemand;
5275     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to update CAS journal '%ls' with block timestamp(s), reason '%ls'", *JournalFile, *LexToString(Result.GetError()))
5277     Вызывает Result.GetError().PushErrorContext(FInstallCacheErrorContext{.State = MakeInstallCacheErrorState(*CacheState)})
5278     Возвращает Result
5282 Возвращает MakeValue()
```

<a id="sym-1425208"></a>

## UE::IoStore::FOnDemandInstallCache::UpdateLastAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5285 · function

```
void UE::IoStore::FOnDemandInstallCache::UpdateLastAccess(TConstArrayView<FCasAddr> ChunkAddrs,TStaticArray<bool,EOnDemandInstallCasType::Count> & bInOutLastAccessDirty)
```

AST · строки 5285–5313

```
5287 Если (ChunkAddrs.IsEmpty())
5289   Завершает вызов без значения
5292 Объявляет — const int64 Now = FDateTime::UtcNow().GetTicks();
5293 Объявляет — constexpr const bool bDirty = true;
5295 Перебор — for (FCacheState& CacheState : CacheStates)
5297   Объявляет — const EOnDemandInstallCasType CasType = CacheState.Cas.GetType();
5298   Объявляет — TUniqueLock Lock(CacheState.Cas);
5300   Перебор — for (const FCasAddr& Addr : ChunkAddrs)
5302     Если (FCasLocation* CasLoc = CacheState.Cas.Lookup.Find(Addr))
5304       Объявляет — const FCasBlockId BlockId = CasLoc->BlockId;
5305       Объявляет — const uint32 BlockIdHash = GetTypeHash(BlockId);
5306       Объявляет — const bool bUpdatedLastAccess = CacheState.Cas.UnlockedTrackAccessIf( ECasTrackAccessType::Granular, BlockIdHash, BlockId, Now, bDirty);
5309       Записывает в bInOutLastAccessDirty[CasType] значение bInOutLastAccessDirty[CasType] || bUpdatedLastAccess
```

<a id="sym-1425209"></a>

## UE::IoStore::FOnDemandInstallCache::GetCacheUsage

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5315 · function

```
FOnDemandInstallCacheUsage UE::IoStore::FOnDemandInstallCache::GetCacheUsage()
```

AST · строки 5315–5372

```
5322 Объявляет — FOnDemandInstallCacheUsage CacheUsage;
5324 Перебор — for (EOnDemandInstallCasType CasType : TEnumRange<EOnDemandInstallCasType>())
5326   Объявляет — FOnDemandInstallCacheUsage::FCasUsage& CasUsage = CacheUsage.CasUsage[CasType];
5327   Записывает в CasUsage.CasType значение CasType
5329   Объявляет — FCacheState* CacheState = GetCacheState(CasType);
5330   Если (CacheState == nullptr)
5332     Переходит к следующей итерации — continue;
5335   Объявляет — FCasBlockInfoMap BlockInfo;
5336   Объявляет — const uint64 TotalCachedBytes = CacheState->Cas.GetBlockInfo(BlockInfo);
5338   Объявляет — TArray<FSharedOnDemandContainer> Containers;
5339   Объявляет — TArray<TBitArray<>> ChunkEntryIndices;
5340   Вызывает IoStore.GetReferencedContent(Containers, ChunkEntryIndices)
5341   Вызывает check(Containers.Num() == ChunkEntryIndices.Num())
5343   Объявляет — uint64 ReferencedBytes = 0;
5344   Вызывает AddReferencesToBlocks(*CacheState, Containers, ChunkEntryIndices, BlockInfo, ReferencedBytes)
5346   Объявляет — uint64 FragmentedBytes = 0;
5347   Объявляет — uint64 ReferencedBlockBytes = 0;
5348   Перебор — for (const TPair<FCasBlockId, FCasBlockInfo>& Kv : BlockInfo)
5350     Объявляет — const FCasBlockId BlockId = Kv.Key;
5351     Объявляет — const FCasBlockInfo& Info = Kv.Value;
5353     Если (Info.RefSize < Info.FileSize)
5355       Обновляет FragmentedBytes операцией += с (Info.FileSize - Info.RefSize)
5358     Если (Info.RefSize > 0)
5360       Обновляет ReferencedBlockBytes операцией += с Info.FileSize
5364   Записывает в CasUsage.MaxSize значение CacheState->MaxCacheSize
5365   Записывает в CasUsage.TotalSize значение TotalCachedBytes
5366   Записывает в CasUsage.ReferencedBlockSize значение ReferencedBlockBytes
5367   Записывает в CasUsage.ReferencedSize значение ReferencedBytes
5368   Записывает в CasUsage.FragmentedChunksSize значение FragmentedBytes
5371 Возвращает CacheUsage
```

<a id="sym-1425210"></a>

## UE::IoStore::FOnDemandInstallCache::Flush

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5374 · function

```
FResult UE::IoStore::FOnDemandInstallCache::Flush(EOnDemandInstallCasType CasType)
```

AST · строки 5374–5392

```
5376 Объявляет — using namespace UE::IoStore::OnDemand;
5377 Объявляет — FCacheState* CacheState = GetCacheState(CasType);
5378 Если (CacheState == nullptr)
5380   Возвращает MakeCasError<void>( CasType, ECasErrorCode::WriteBlockFailed, EIoErrorCode::InvalidParameter, FString::Printf(TEXT("CAS %s is not configured"), LexToString(CasType)))
5384 Если (FResult Result = FlushPendingChunks(*CacheState, CacheState->PendingChunks); Result.HasError())
5386   Возвращает Result
5388 Вызывает check(CacheState->PendingChunks.IsEmpty())
5390 Вызывает CacheState->Cas.Compact()
5391 Возвращает MakeValue()
```

<a id="sym-1425211"></a>

## UE::IoStore::FOnDemandInstallCache::FlushPendingChunks

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5394 · function

```
FResult UE::IoStore::FOnDemandInstallCache::FlushPendingChunks(FCacheState & CacheState,FPendingChunks & Chunks,int64 UtcAccessTicks,int64 UtcModificationTicks)
```

AST с фрагментами · строки 5394–5426

```
5396 Если (Chunks.IsEmpty())
5398   Возвращает MakeValue()
5401 Ветка препроцессора — #if UE_ONDEMANDINSTALLCACHE_EXCLUSIVE_WRITE
5402   Объявляет — UE::Tasks::TTask<FResult> Task = CacheState.ExclusivePipe.Launch(UE_SOURCE_LOCATION, [this, &CacheState, &Chunks, UtcAccessTicks, UtcModificationTicks] { ON_SCOPE_EXIT { TUniqueLock Lock(Chunks.SharedMutex); Chunks.Reset(); };
5410   Возвращает FlushPendingChunksImpl(CacheState, Chunks, UtcAccessTicks, UtcModificationTicks)
5411   Фрагмент с неоднозначным синтаксисом — },
5411   Операция — UE::Tasks::ETaskPriority::BackgroundHigh
5411   Фрагмент с неоднозначным синтаксисом — )
5413   Вызывает Task.Wait()
5415   Возвращает Task.GetResult()
5417   Ветка препроцессора — #else
5418     Операция — ON_SCOPE_EXIT { TUniqueLock Lock(Chunks.SharedMutex)
5421     Вызывает Chunks.Reset()
5422     Фрагмент с неоднозначным синтаксисом — }
5422     Операция — ;
5424     Возвращает FlushPendingChunksImpl(CacheState, Chunks, UtcAccessTicks, UtcModificationTicks)
```

<a id="sym-1425212"></a>

## UE::IoStore::FOnDemandInstallCache::FlushPendingChunks::__anon0ae5afea1c02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5403 · function

```
UE::IoStore::FOnDemandInstallCache::FlushPendingChunks::__anon0ae5afea1c02
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1425212)

<a id="sym-1425213"></a>

## UE::IoStore::FOnDemandInstallCache::FlushPendingChunksImpl

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5428 · function

```
FResult UE::IoStore::FOnDemandInstallCache::FlushPendingChunksImpl(FCacheState & CacheState,const FPendingChunks & Chunks,int64 UtcAccessTicks,int64 UtcModificationTicks)
```

AST с фрагментами · строки 5428–5594

```
5430 Объявляет — using namespace UE::IoStore::OnDemand;
5432 Объявляет — const bool bFromDefrag = (&CacheState.PendingChunks != &Chunks);
5434 Объявляет — uint64 TotalCasBytes = 0;
5435 Объявляет — uint64 TotalJournalBytes = 0;
5436 Объявляет — uint32 TotalOpCount = 0;
5438 Операция — ON_SCOPE_EXIT { Governor.OnInstallCacheFlushed(TotalCasBytes + TotalJournalBytes, TotalOpCount); }
5443 Объявляет — FLargeMemoryWriter Ar(FMath::Min(Chunks.TotalSize, static_cast<uint64>(CacheState.Cas.GetMaxBlockSize())));
5446 Объявляет — FCasBlockId CurrentBlockId = CacheState.CurrentBlock;
5448 Объявляет — int32 ChunkIdx = 0;
5450 Цикл с условием — while (ChunkIdx < Chunks.Chunks.Num())
5452   Объявляет — FCasJournal::FTransaction Transaction = FCasJournal::Begin(CacheState.Cas.GetType(), GetJournalFilename());
5455   Объявляет — const bool bAppendToBlock = CurrentBlockId.IsValid();
5457   Если (CurrentBlockId.IsValid() == false)
5459     Записывает в CurrentBlockId значение CacheState.Cas.CreateBlock()
5460     Вызывает ensure(CurrentBlockId.IsValid())
5461     Записывает в CacheState.CurrentBlock значение CurrentBlockId
5462     Вызывает Transaction.BlockCreated(CurrentBlockId)
5465   Объявляет — TResult<FUniqueFileHandle> OpenWriteResult = CacheState.Cas.OpenWrite(CurrentBlockId, bAppendToBlock);
5466   Если (OpenWriteResult.HasError())
5468     Вызывает OpenWriteResult.GetError().PushErrorContext(FInstallCacheErrorContext{.State = MakeInstallCacheErrorState(CacheState)})
5469     Объявляет — FResult Result = MakeError(OpenWriteResult.StealError());
5470     Вызывает FOnDemandInstallCacheStats::OnFlush(CacheState.Cas.GetType(), Result, TotalCasBytes, bFromDefrag)
5471     Возвращает Result
5474   Объявляет — FUniqueFileHandle CasFileHandle = OpenWriteResult.StealValue();
5475   Объявляет — const int64 CasBlockOffset = CasFileHandle->Tell();
5477   Объявляет — TArray<int64> Offsets;
5478   Объявляет — const FCasAddr* ChunkAddrBegin = &Chunks.ChunkAddrs[ChunkIdx];
5480   Цикл с условием — while (ChunkIdx < Chunks.Chunks.Num())
5482     Если (CasBlockOffset > 0 && CasBlockOffset + Ar.Tell() + Chunks.Chunks[ChunkIdx].GetSize() > CacheState.Cas.GetMaxBlockSize())
5484       Выходит из ближайшего цикла или switch — break;
5487     Если (!ensure(Chunks.Chunks[ChunkIdx].GetSize() <= CacheState.Cas.GetMaxBlockSize()))
5489       Вызывает UE_LOGFMT(LogIoStoreOnDemand, Error, "{CasType} CAS - Chunk is larger then block size ({ChunkAddr})", ("CasType", LexToString(CacheState.Cas.GetType())), ("ChunkAddr", LexToString(Chunks.ChunkAddrs[ChunkIdx])))
5494     Объявляет — const FIoBuffer& Chunk = Chunks.Chunks[ChunkIdx];
5495     Вызывает Offsets.Add(CasBlockOffset + Ar.Tell())
5496     Вызывает Ar.Serialize(const_cast<uint8*>(Chunk.GetData()), Chunk.GetSize())
5498     Операция — ++ChunkIdx
5501   Объявляет — TConstArrayView<FCasAddr> ChunkAddrs = MakeArrayView(ChunkAddrBegin, Offsets.Num());
5502   Объявляет — const int64 BytesToWrite = Ar.Tell();
5504   Если (BytesToWrite > 0)
5506     Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Writing %.2lf MiB to %ls CAS block %u", ToMiB(Ar.Tell()), LexToString(CacheState.Cas.GetType()), CurrentBlockId.Id)
5509     Вызывает check(CasBlockOffset + BytesToWrite <= CacheState.Cas.GetMaxBlockSize())
5511     Если (CasFileHandle->Write(Ar.GetData(), BytesToWrite) == false)
5513       Объявляет — FResult Result = MakeCasError<void>( CacheState.Cas.GetType(), ECasErrorCode::WriteBlockFailed, EIoErrorCode::WriteError, FString::Printf(TEXT("Failed to write %" INT64_FMT " bytes to CAS block %u"), BytesToWrite, CurrentBlockId.Id));
5516       Вызывает Result.GetError().PushErrorContext(FInstallCacheErrorContext{.State = MakeInstallCacheErrorState(CacheState)})
5517       Вызывает FOnDemandInstallCacheStats::OnFlush(CacheState.Cas.GetType(), Result, TotalCasBytes, bFromDefrag)
5518       Возвращает Result
5520     Операция — TotalOpCount++
5521     Обновляет TotalCasBytes операцией += с uint64(BytesToWrite)
5523     Если (CasFileHandle->Flush() == false)
5525       Объявляет — FResult Result = MakeCasError<void>( CacheState.Cas.GetType(), ECasErrorCode::WriteBlockFailed, EIoErrorCode::FileFlushFailed, FString::Printf(TEXT("Failed to flush %" INT64_FMT " bytes to CAS block %u"), BytesToWrite, CurrentBlockId.Id));
5528       Вызывает Result.GetError().PushErrorContext(FInstallCacheErrorContext{.State = MakeInstallCacheErrorState(CacheState)})
5529       Вызывает FOnDemandInstallCacheStats::OnFlush(CacheState.Cas.GetType(), Result, TotalCasBytes, bFromDefrag)
5530       Возвращает Result
5532     Операция — TotalOpCount++
5534     Объявляет — constexpr const bool bDirty = false;
5535     Если (UtcAccessTicks)
5537       Если (CacheState.Cas.TrackAccessIf(ECasTrackAccessType::Newer, CurrentBlockId, UtcAccessTicks, bDirty))
5539         Вызывает Transaction.BlockAccess(CurrentBlockId, UtcAccessTicks)
5542     Иначе
5544       Объявляет — const int64 Now = FDateTime::UtcNow().GetTicks();
5545       Вызывает verify(CacheState.Cas.TrackAccessIf(ECasTrackAccessType::Always, CurrentBlockId, Now, bDirty))
5546       Вызывает Transaction.BlockAccess(CurrentBlockId, Now)
5549     Если (UtcModificationTicks)
5551       Если (CacheState.Cas.TrackModificationIf(ECasTrackModificationType::Newer, CurrentBlockId, UtcModificationTicks))
5553         Вызывает Transaction.BlockModification(CurrentBlockId, UtcModificationTicks)
5556     Иначе
5558       Объявляет — const int64 Now = FDateTime::UtcNow().GetTicks();
5559       Вызывает verify(CacheState.Cas.TrackModificationIf(ECasTrackModificationType::Always, CurrentBlockId, Now))
5560       Вызывает Transaction.BlockModification(CurrentBlockId, Now)
5563     Вызывает CacheState.Cas.UpdateBlock(CurrentBlockId, IntCastChecked<uint32>(BytesToWrite), ChunkAddrs, Offsets, [&Transaction](const FCasAddr& CasAddr, const FCasLocation& Loc) { Transaction.ChunkLocation(Loc, CasAddr); } )
5570     Вызывает Ar.Seek(0)
5573   Объявляет — uint64 JrnlBytesWritten = 0;
5574   Объявляет — uint32 JrnlOps = 0;
5575   Если (FResult Result = FCasJournal::Commit(MoveTemp(Transaction), JrnlBytesWritten, JrnlOps); Result.HasError())
5577     Вызывает Result.GetError().PushErrorContext(FInstallCacheErrorContext{.State = MakeInstallCacheErrorState(CacheState)})
5578     Вызывает FOnDemandInstallCacheStats::OnFlush(CacheState.Cas.GetType(), Result, TotalCasBytes, bFromDefrag)
5579     Возвращает Result
5582   Обновляет TotalJournalBytes операцией += с JrnlBytesWritten
5583   Обновляет TotalOpCount операцией += с JrnlOps
5585   Если (ChunkIdx < Chunks.Chunks.Num())
5587     Записывает в CurrentBlockId значение FCasBlockId::Invalid
5591 Объявляет — FResult Result = MakeValue();
5592 Вызывает FOnDemandInstallCacheStats::OnFlush(CacheState.Cas.GetType(), Result, TotalCasBytes, bFromDefrag)
5593 Возвращает Result
```

<a id="sym-1425214"></a>

## UE::IoStore::FOnDemandInstallCache::FlushPendingChunksImpl::__anon0ae5afea1d02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5565 · function

```
UE::IoStore::FOnDemandInstallCache::FlushPendingChunksImpl::__anon0ae5afea1d02(const FCasAddr& CasAddr, const FCasLocation& Loc)
```

Лямбда AST · строки 5565–5567

```
5564 Захват лямбды — [&Transaction]
5566 Вызывает Transaction.ChunkLocation(Loc, CasAddr)
```

<a id="sym-1425215"></a>

## UE::IoStore::FOnDemandInstallCache::CompleteRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5596 · function

```
void UE::IoStore::FOnDemandInstallCache::CompleteRequest(FIoRequestImpl * Request,EIoErrorCode Status)
```

AST · строки 5596–5657

```
5598 Объявляет — uint64 EncodedSize = 0;
5599 Если (Status == EIoErrorCode::Ok && !Request->IsCancelled())
5601   Объявляет — FChunkRequest& ChunkRequest = FChunkRequest::GetRef(*Request);
5602   Объявляет — const FOnDemandChunkInfo& ChunkInfo = ChunkRequest.ChunkInfo;
5603   Объявляет — FIoBuffer EncodedChunk = MoveTemp(ChunkRequest.EncodedChunk);
5604   Записывает в EncodedSize значение EncodedChunk.GetSize()
5606   Если (EncodedChunk.GetSize() > 0)
5608     Объявляет — FIoChunkDecodingParams Params;
5609     Записывает в Params.CompressionFormat значение ChunkInfo.CompressionFormat()
5610     Записывает в Params.EncryptionKey значение ChunkInfo.EncryptionKey()
5611     Записывает в Params.BlockSize значение ChunkInfo.BlockSize()
5612     Записывает в Params.TotalRawSize значение ChunkInfo.RawSize()
5613     Записывает в Params.RawOffset значение Request->Options.GetOffset()
5614     Записывает в Params.EncodedOffset значение ChunkRequest.ChunkRange.GetOffset()
5615     Записывает в Params.EncodedBlockSize значение ChunkInfo.Blocks()
5616     Записывает в Params.BlockHash значение ChunkInfo.BlockHashes()
5618     Вызывает Request->CreateBuffer(ChunkRequest.RawSize)
5619     Объявляет — FMutableMemoryView RawChunk = Request->GetBuffer().GetMutableView();
5621     Если (FIoChunkEncoding::Decode(Params, EncodedChunk.GetView(), RawChunk) == false)
5623       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to decode chunk, ChunkId='%ls'", *LexToString(Request->ChunkId))
5624       Записывает в Status значение EIoErrorCode::CompressionError
5629 Если (Status != EIoErrorCode::Ok)
5631   Вызывает Request->SetLastBackendError(Status)
5632   Вызывает Request->SetResult(FIoBuffer())
5633   Вызывает TRACE_IOSTORE_BACKEND_REQUEST_FAILED(Request)
5635 Иначе
5638   Вызывает checkf(Request->HasBuffer(), TEXT("Missing buffer when IoRequest status was reported as Ok, ChunkId=%s"), *LexToString(Request->ChunkId))
5639   Вызывает TRACE_IOSTORE_BACKEND_REQUEST_COMPLETED(Request, Request->GetBuffer().GetSize())
5643 Объявляет — EOnDemandInstallCasType CasType = EOnDemandInstallCasType::None;
5644 Если (const FChunkRequest* ChunkRequest = FChunkRequest::Get(*Request))
5646   Записывает в CasType значение ChunkRequest->CasType
5650 Объявляет — UE::TUniqueLock Lock(Mutex);
5651 Вызывает CompletedRequests.AddTail(Request)
5654 Вызывает FOnDemandInstallCacheStats::OnReadCompleted(CasType, Status, EncodedSize)
5656 Вызывает BackendContext->WakeUpDispatcherThreadDelegate.Execute()
```

<a id="sym-1425216"></a>

## UE::IoStore::FOnDemandInstallCache::GetCacheState

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5659 · function

```
FOnDemandInstallCache::FCacheState * UE::IoStore::FOnDemandInstallCache::GetCacheState(EOnDemandInstallCasType CacheType)
```

AST · строки 5659–5662

```
5661 Возвращает Algo::FindBy(CacheStates, CacheType, Projection(&FCacheState::Cas, &FCas::GetType))
```

<a id="sym-1425217"></a>

## UE::IoStore::FOnDemandInstallCache::GetCacheState

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5664 · function

```
const FOnDemandInstallCache::FCacheState * UE::IoStore::FOnDemandInstallCache::GetCacheState(EOnDemandInstallCasType CacheType) const
```

AST · строки 5664–5667

```
5666 Возвращает Algo::FindBy(CacheStates, CacheType, Projection(&FCacheState::Cas, &FCas::GetType))
```

<a id="sym-1425218"></a>

## UE::IoStore::FOnDemandInstallCache::MakeInstallCacheErrorState

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5669 · function

```
UE::IoStore::OnDemand::FInstallCacheErrorState UE::IoStore::FOnDemandInstallCache::MakeInstallCacheErrorState(FCacheState & CacheState,uint64 TotalCachedBytes,uint64 RequestedBytes,uint32 LineNo)
```

AST · строки 5669–5682

```
5671 Объявляет — UE::IoStore::OnDemand::FInstallCacheErrorState OutState;
5673 Объявляет — const FString CachRootDirectory = CacheState.Cas.GetRootDirectory();
5674 Записывает в OutState.CasType значение LexToString(CacheState.Cas.GetType())
5675 Записывает в OutState.bDiskQuerySucceeded значение FPlatformMisc::GetDiskTotalAndFreeSpace(CachRootDirectory, OutState.DiskTotalBytes, OutState.DiskFreeBytes)
5676 Записывает в OutState.MaxCacheSize значение CacheState.MaxCacheSize
5677 Записывает в OutState.CacheSize значение TotalCachedBytes
5678 Записывает в OutState.RequestedSize значение RequestedBytes
5679 Записывает в OutState.LineNo значение LineNo
5681 Возвращает OutState
```

<a id="sym-1425219"></a>

## UE::IoStore::MakeOnDemandInstallCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5685 · function

```
TSharedPtr<IOnDemandInstallCache> UE::IoStore::MakeOnDemandInstallCache(FOnDemandIoStore & IoStore,const FOnDemandInstallCacheConfig & Config,FString RootDirectory,FDiskCacheGovernor & Governor)
```

AST · строки 5685–5706

```
5691 Объявляет — IFileManager& Ifm = IFileManager::Get();
5692 Если (Config.bDropCache)
5694   Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Deleting install cache directory '%ls'", *RootDirectory)
5695   Вызывает Ifm.DeleteDirectory(*RootDirectory, false, true)
5698 Объявляет — const bool bTree = true;
5699 Если (!Ifm.MakeDirectory(*RootDirectory, bTree))
5701   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to create directory '%ls'", *RootDirectory)
5702   Возвращает TSharedPtr<IOnDemandInstallCache>()
5705 Возвращает MakeShared<FOnDemandInstallCache>(Config, MoveTemp(RootDirectory), IoStore, Governor)
```

<a id="sym-1425220"></a>

## UE::IoStore::FTmpDirectoryScope::FTmpDirectoryScope

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5714 · function

```
UE::IoStore::FTmpDirectoryScope::FTmpDirectoryScope(const FString & InDir)
```

AST · строки 5714–5722

```
5715 Инициализирует — : Ifm(IFileManager::Get()) , Dir(InDir)
5718 Объявляет — const bool bTree = true;
5719 Объявляет — const bool bRequireExists = false;
5720 Вызывает Ifm.DeleteDirectory(*Dir, bRequireExists, bTree)
5721 Вызывает Ifm.MakeDirectory(*Dir, bTree)
```

<a id="sym-1425221"></a>

## UE::IoStore::FTmpDirectoryScope::~FTmpDirectoryScope

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5724 · function

```
UE::IoStore::FTmpDirectoryScope::~FTmpDirectoryScope()
```

AST · строки 5724–5729

```
5726 Объявляет — const bool bTree = true;
5727 Объявляет — const bool bRequireExists = false;
5728 Вызывает Ifm.DeleteDirectory(*Dir, bRequireExists, bTree)
```

<a id="sym-1425222"></a>

## UE::IoStore::CreateCasTestAddr

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5735 · function

```
FCasAddr UE::IoStore::CreateCasTestAddr(uint64 Value)
```

AST · строки 5735–5738

```
5737 Возвращает FCasAddr::From(reinterpret_cast<const uint8*>(&Value), sizeof(uint64))
```

<a id="sym-1425223"></a>

## UE::IoStore::_

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5746 · prototype

```
FTmpDirectoryScope UE::IoStore::_(TestBaseDir)
```

[Одноимённые определения макроса](macros.md#macro-2059)

<a id="sym-1425224"></a>

## UE::IoStore::_

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5754 · prototype

```
FTmpDirectoryScope UE::IoStore::_(TestBaseDir)
```

[Одноимённые определения макроса](macros.md#macro-2059)

<a id="sym-1425225"></a>

## UE::IoStore::Add

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5774 · prototype

```
ExpectedAddresses. UE::IoStore::Add(FCasAddr::From (reinterpret_cast<const uint8 * > (& Idx),sizeof (uint32)))
```

Реализация для этой записи пока не установлена.

<a id="sym-1425226"></a>

## UE::IoStore::Add

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5775 · prototype

```
ExpectedBlockOffsets. UE::IoStore::Add(Idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425227"></a>

## UE::IoStore::_

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5779 · prototype

```
FTmpDirectoryScope UE::IoStore::_(TestBaseDir)
```

[Одноимённые определения макроса](macros.md#macro-2059)

Комментарий исходника

```
Act
```

<a id="sym-1425228"></a>

## UE::IoStore::ChunkLocation

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5787 · prototype

```
Transaction. UE::IoStore::ChunkLocation(FCasLocation{ .BlockId = ExpectedBlockId, .BlockOffset = ExpectedBlockOffsets[Idx] },Addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425229"></a>

## UE::IoStore::__anon0ae5afea1e02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5804 · function

```
UE::IoStore::__anon0ae5afea1e02(const FCasJournal::FEntry& JournalEntry)
```

Лямбда AST · строки 5804–5818

```
5803 Захват лямбды — [&Locs]
5805 Выбор ветви — switch(JournalEntry.Type())
5807   Ветка FCasJournal::FEntry::EType::ChunkLocation
5809     Вызывает Locs.Add(JournalEntry.ChunkLocation)
5810     Выходит из ближайшего цикла или switch — break;
5812   Ветка default
5813     Вызывает CHECK(false)
5814     Выходит из ближайшего цикла или switch — break;
5815 Операция — ;
5817 Возвращает MakeValue()
```

<a id="sym-1425230"></a>

## UE::IoStore::_

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5839 · prototype

```
FTmpDirectoryScope UE::IoStore::_(TestBaseDir)
```

[Одноимённые определения макроса](macros.md#macro-2059)

Комментарий исходника

```
Act
```

<a id="sym-1425231"></a>

## UE::IoStore::BlockCreated

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5846 · prototype

```
Tx. UE::IoStore::BlockCreated(ExpectedBlockId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425232"></a>

## UE::IoStore::BlockDeleted

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5847 · prototype

```
Tx. UE::IoStore::BlockDeleted(ExpectedBlockId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425233"></a>

## UE::IoStore::__anon0ae5afea1f02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5859 · function

```
UE::IoStore::__anon0ae5afea1f02(const FCasJournal::FEntry& JournalEntry)
```

Лямбда AST · строки 5859–5878

```
5858 Захват лямбды — [&CreatedBlockId, &DeletedBlockId]
5860 Выбор ветви — switch(JournalEntry.Type())
5862   Ветка FCasJournal::FEntry::EType::BlockCreated
5864     Записывает в CreatedBlockId значение JournalEntry.BlockOperation.BlockId
5865     Выходит из ближайшего цикла или switch — break;
5867   Ветка FCasJournal::FEntry::EType::BlockDeleted
5869     Записывает в DeletedBlockId значение JournalEntry.BlockOperation.BlockId
5870     Выходит из ближайшего цикла или switch — break;
5872   Ветка default
5873     Вызывает CHECK(false)
5874     Выходит из ближайшего цикла или switch — break;
5875 Операция — ;
5877 Возвращает MakeValue()
```

<a id="sym-1425234"></a>

## UE::IoStore::_

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5892 · prototype

```
FTmpDirectoryScope UE::IoStore::_(TestBaseDir)
```

[Одноимённые определения макроса](macros.md#macro-2059)

Комментарий исходника

```
Act
```

<a id="sym-1425235"></a>

## UE::IoStore::BlockAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5899 · prototype

```
Tx. UE::IoStore::BlockAccess(ExpectedBlockId,ExpectedTicks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425236"></a>

## UE::IoStore::__anon0ae5afea2002

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5911 · function

```
UE::IoStore::__anon0ae5afea2002(const FCasJournal::FEntry& JournalEntry)
```

Лямбда AST · строки 5911–5927

```
5910 Захват лямбды — [&BlockId, &Ticks]
5912 Выбор ветви — switch(JournalEntry.Type())
5914   Ветка FCasJournal::FEntry::EType::BlockAccess
5916     Объявляет — const FCasJournal::FEntry::FBlockOperation& Op = JournalEntry.BlockOperation;
5917     Записывает в BlockId значение Op.BlockId
5918     Записывает в Ticks значение Op.UtcTicks
5919     Выходит из ближайшего цикла или switch — break;
5921   Ветка default
5922     Вызывает CHECK(false)
5923     Выходит из ближайшего цикла или switch — break;
5924 Операция — ;
5926 Возвращает MakeValue()
```

<a id="sym-1425237"></a>

## UE::IoStore::_

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5941 · prototype

```
FTmpDirectoryScope UE::IoStore::_(TestBaseDir)
```

[Одноимённые определения макроса](macros.md#macro-2059)

Комментарий исходника

```
Act
```

<a id="sym-1425238"></a>

## UE::IoStore::BlockModification

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5948 · prototype

```
Tx. UE::IoStore::BlockModification(ExpectedBlockId,ExpectedTicks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425239"></a>

## UE::IoStore::__anon0ae5afea2102

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5960 · function

```
UE::IoStore::__anon0ae5afea2102(const FCasJournal::FEntry& JournalEntry)
```

Лямбда AST · строки 5960–5976

```
5959 Захват лямбды — [&BlockId, &Ticks]
5961 Выбор ветви — switch (JournalEntry.Type())
5963   Ветка FCasJournal::FEntry::EType::BlockModification
5965     Объявляет — const FCasJournal::FEntry::FBlockOperation& Op = JournalEntry.BlockOperation;
5966     Записывает в BlockId значение Op.BlockId
5967     Записывает в Ticks значение Op.UtcTicks
5968     Выходит из ближайшего цикла или switch — break;
5970   Ветка default
5971     Вызывает CHECK(false)
5972     Выходит из ближайшего цикла или switch — break;
5973 Операция — ;
5975 Возвращает MakeValue()
```

<a id="sym-1425240"></a>

## UE::IoStore::Add

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 5999 · prototype

```
ExpectedCasState.Blocks. UE::IoStore::Add(FCasSnapshot::FBlock{ .BlockId = FCasBlockId(Id), .LastAccess = Now + Id, .ModTime = Now + 10 + Id })
```

Реализация для этой записи пока не установлена.

<a id="sym-1425241"></a>

## UE::IoStore::Emplace

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 6014 · prototype

```
ExpectedCasState.ChunkLocations. UE::IoStore::Emplace(CasAddr,Loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425242"></a>

## UE::IoStore::_

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 6020 · prototype

```
FTmpDirectoryScope UE::IoStore::_(TestBaseDir)
```

[Одноимённые определения макроса](macros.md#macro-2059)

Комментарий исходника

```
Act
```

<a id="sym-1425243"></a>

## UE::IoStore::_

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 6051 · prototype

```
FTmpDirectoryScope UE::IoStore::_(TestBaseDir)
```

[Одноимённые определения макроса](macros.md#macro-2059)

Комментарий исходника

```
Arrange
```

<a id="sym-1425244"></a>

## UE::IoStore::BlockCreated

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 6066 · prototype

```
Tx. UE::IoStore::BlockCreated(Block1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425245"></a>

## UE::IoStore::BlockModification

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 6067 · prototype

```
Tx. UE::IoStore::BlockModification(Block1,Now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425246"></a>

## UE::IoStore::BlockCreated

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 6087 · prototype

```
Tx. UE::IoStore::BlockCreated(ExpectedCurrentBlockId)
```

Комментарий исходника

```
Add a second block and some chunk locations
```

<a id="sym-1425247"></a>

## UE::IoStore::BlockModification

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 6088 · prototype

```
Tx. UE::IoStore::BlockModification(ExpectedCurrentBlockId,ExpectedModTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425248"></a>

## UE::IoStore::BlockAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 6089 · prototype

```
Tx. UE::IoStore::BlockAccess(ExpectedCurrentBlockId,ExpectedLastAccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425249"></a>

## UE::IoStore::ChunkLocation

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 6092 · prototype

```
Tx. UE::IoStore::ChunkLocation(FCasLocation{ .BlockId = ExpectedCurrentBlockId, .BlockOffset = uint32(Idx) * 256 },CreateCasTestAddr (Idx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1425250"></a>

## UE::IoStore::__anon0ae5afea2202

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 6123 · function

```
UE::IoStore::__anon0ae5afea2202(const FCasSnapshot::FChunkLocation& L)
```

Лямбда AST · строки 6123–6123

```
6123 Захват лямбды — [&Addr]
6123 Возвращает L.Get<0>() == Addr
```

<a id="sym-1425251"></a>

## UE::IoStore::Add

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 6144 · prototype

```
ExpectedCasState.Blocks. UE::IoStore::Add(FCasSnapshot::FBlock{ .BlockId = FCasBlockId(Id), .LastAccess = Now + Id, .ModTime = Now + 10 + Id })
```

Реализация для этой записи пока не установлена.

<a id="sym-1425252"></a>

## UE::IoStore::Emplace

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 6159 · prototype

```
ExpectedCasState.ChunkLocations. UE::IoStore::Emplace(CasAddr,Loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425253"></a>

## UE::IoStore::_

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 6164 · prototype

```
FTmpDirectoryScope UE::IoStore::_(TestBaseDir)
```

[Одноимённые определения макроса](macros.md#macro-2059)

<a id="sym-1425254"></a>

## UE::IoStore::BlockCreated

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.cpp, строка 6178 · prototype

```
Tx. UE::IoStore::BlockCreated(Block11)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425255"></a>

## UE::IoStore::FInstallCacheHandle::~FInstallCacheHandle

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 38 · prototype

```
UE::IoStore::FInstallCacheHandle::~FInstallCacheHandle()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425085)

<a id="sym-1425256"></a>

## UE::IoStore::IOnDemandInstallCache::~IOnDemandInstallCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 54 · prototype

```
UE::IoStore::IOnDemandInstallCache::~IOnDemandInstallCache()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1425257"></a>

## UE::IoStore::IOnDemandInstallCache::BeginInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 55 · prototype

```
TUniquePtr<FInstallCacheHandle> UE::IoStore::IOnDemandInstallCache::BeginInstall()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425258"></a>

## UE::IoStore::IOnDemandInstallCache::PinCachedChunks

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 56 · prototype

```
void UE::IoStore::IOnDemandInstallCache::PinCachedChunks(FInstallCacheHandle & Handle,const FOnDemandInternalContentHandle & ContentHandle,const FOnDemandChunkInfoList & Chunks,TFunctionRef<void (int32,bool)> OnChunkFound)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425259"></a>

## UE::IoStore::IOnDemandInstallCache::PinChunks

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 57 · prototype

```
void UE::IoStore::IOnDemandInstallCache::PinChunks(FInstallCacheHandle & Handle,const FOnDemandInternalContentHandle & ContentHandle,const FOnDemandChunkInfoList & Chunks,TFunctionRef<void (int32)> OnChunkFound)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425260"></a>

## UE::IoStore::IOnDemandInstallCache::PutChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 58 · prototype

```
FResult UE::IoStore::IOnDemandInstallCache::PutChunk(EIoChunkType ChunkType,FIoBuffer && Chunk,const FCasAddr & CasAddr)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425261"></a>

## UE::IoStore::IOnDemandInstallCache::PostPutChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 59 · prototype

```
void UE::IoStore::IOnDemandInstallCache::PostPutChunk(FInstallCacheHandle & Handle,EIoChunkType ChunkType)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425262"></a>

## UE::IoStore::IOnDemandInstallCache::BeginPurge

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 60 · prototype

```
FInstallCachePurgeHandle UE::IoStore::IOnDemandInstallCache::BeginPurge(EIoChunkType ChunkType)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425263"></a>

## UE::IoStore::IOnDemandInstallCache::AddToPurge

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 61 · prototype

```
void UE::IoStore::IOnDemandInstallCache::AddToPurge(FInstallCachePurgeHandle & Handle,EIoChunkType ChunkType,uint64 Size)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425264"></a>

## UE::IoStore::IOnDemandInstallCache::Purge

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 62 · prototype

```
FResult UE::IoStore::IOnDemandInstallCache::Purge(const FInstallCachePurgeHandle & Handle)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425265"></a>

## UE::IoStore::IOnDemandInstallCache::PurgeAllUnreferenced

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 63 · prototype

```
FResult UE::IoStore::IOnDemandInstallCache::PurgeAllUnreferenced(EOnDemandInstallCasType CasType,bool bDefrag,const uint64 * BytesToPurge=nullptr)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425266"></a>

## UE::IoStore::IOnDemandInstallCache::DefragAll

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 64 · prototype

```
FResult UE::IoStore::IOnDemandInstallCache::DefragAll(EOnDemandInstallCasType CasType,const uint64 * BytesToFree=nullptr)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425267"></a>

## UE::IoStore::IOnDemandInstallCache::EagerDefrag

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 65 · prototype

```
FResult UE::IoStore::IOnDemandInstallCache::EagerDefrag(FInstallCacheHandle & Handle)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425268"></a>

## UE::IoStore::IOnDemandInstallCache::IsEagerDefragRequired

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 66 · prototype

```
bool UE::IoStore::IOnDemandInstallCache::IsEagerDefragRequired(FInstallCacheHandle & Handle)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425269"></a>

## UE::IoStore::IOnDemandInstallCache::ConditionallyFlushInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 67 · prototype

```
FResult UE::IoStore::IOnDemandInstallCache::ConditionallyFlushInstall(FInstallCacheHandle & Handle)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425270"></a>

## UE::IoStore::IOnDemandInstallCache::Verify

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 68 · prototype

```
FResult UE::IoStore::IOnDemandInstallCache::Verify()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425271"></a>

## UE::IoStore::IOnDemandInstallCache::FlushLastAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 69 · prototype

```
FResult UE::IoStore::IOnDemandInstallCache::FlushLastAccess(const TStaticArray<bool,EOnDemandInstallCasType::Count> & bFlushCasLastAccess)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425272"></a>

## UE::IoStore::IOnDemandInstallCache::UpdateLastAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 70 · prototype

```
void UE::IoStore::IOnDemandInstallCache::UpdateLastAccess(TConstArrayView<FCasAddr> CasAddrs,TStaticArray<bool,EOnDemandInstallCasType::Count> & bInOutLastAccessDirty)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425273"></a>

## UE::IoStore::IOnDemandInstallCache::GetCacheUsage

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 71 · prototype

```
FOnDemandInstallCacheUsage UE::IoStore::IOnDemandInstallCache::GetCacheUsage()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425274"></a>

## UE::IoStore::MakeOnDemandInstallCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandInstallCache.h, строка 94 · prototype

```
TSharedPtr<IOnDemandInstallCache> UE::IoStore::MakeOnDemandInstallCache(FOnDemandIoStore & IoStore,const FOnDemandInstallCacheConfig & Config,FString RootDirectory,class FDiskCacheGovernor & Governor)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425219)

<a id="sym-1425275"></a>

## UE::IoStore::IsDevModeEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 87 · function

```
bool UE::IoStore::IsDevModeEnabled()
```

AST · строки 87–97

```
89 Ветка препроцессора — #if UE_BUILD_SHIPPING
90   Возвращает false
91   Ветка препроцессора — #else
92     Объявляет — static bool bDevModeEnabled = FParse::Param(FCommandLine::Get(), TEXT("iax.DevMode"));
93     Объявляет — static bool bDevModeDisabled = FParse::Param(FCommandLine::Get(), TEXT("iax.DisableDevMode"));
95     Возвращает !bDevModeDisabled && (GIaxDevModeEnabled || bDevModeEnabled)
```

<a id="sym-1425276"></a>

## UE::IoStore::IsPackageStreamingEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 100 · function

```
bool UE::IoStore::IsPackageStreamingEnabled()
```

AST · строки 100–108

```
102 Ветка препроцессора — #if UE_BUILD_SHIPPING
103   Возвращает false
104   Ветка препроцессора — #else
105     Объявляет — static bool bPackageStreamingEnabled = FParse::Param(FCommandLine::Get(), TEXT("iax.PackageStreamingEnabled"));
106     Возвращает bPackageStreamingEnabled || GIaxPackageStreamingEnabled
```

<a id="sym-1425277"></a>

## UE::IoStore::IsIasEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 111 · function

```
bool UE::IoStore::IsIasEnabled()
```

AST · строки 111–132

```
113 Ветка препроцессора — #if UE_BUILD_SHIPPING
114   Возвращает true
115   Ветка препроцессора — #else
116     Объявляет — bool bEnabled = true;
117     Ветка препроцессора — #if WITH_EDITOR
118       Объявляет — static const bool bEnabledInEditor = [] { bool bConfigValue = false; if (GConfig) { GConfig->GetBool(TEXT("Ias"), TEXT("EnableInEditor"), bConfigValue, GEngineIni); } return bConfigValue; }();
127       Записывает в bEnabled значение bEnabledInEditor
129     Объявляет — static bool bNoIas = FParse::Param(FCommandLine::Get(), TEXT("NoIas"));
130     Возвращает bEnabled && !bNoIas
```

<a id="sym-1425278"></a>

## UE::IoStore::Private::DecodeChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 139 · function

```
TIoStatusOr<FIoBuffer> UE::IoStore::Private::DecodeChunk(const FOnDemandChunkInfo & ChunkInfo,FMemoryView EncodedChunk)
```

AST · строки 139–160

```
141 Объявляет — FIoChunkDecodingParams Params;
142 Записывает в Params.CompressionFormat значение ChunkInfo.CompressionFormat()
143 Записывает в Params.EncryptionKey значение ChunkInfo.EncryptionKey()
144 Записывает в Params.BlockSize значение ChunkInfo.BlockSize()
145 Записывает в Params.TotalRawSize значение ChunkInfo.RawSize()
146 Записывает в Params.RawOffset значение 0
147 Записывает в Params.EncodedOffset значение 0
148 Записывает в Params.EncodedBlockSize значение ChunkInfo.Blocks()
149 Записывает в Params.BlockHash значение ChunkInfo.BlockHashes()
151 Объявляет — FIoBuffer OutRawChunk = FIoBuffer(ChunkInfo.RawSize());
152 Если (FIoChunkEncoding::Decode(Params, EncodedChunk, OutRawChunk.GetMutableView()) == false)
154   Объявляет — FIoStatus Status = FIoStatusBuilder(EIoErrorCode::ReadError) << TEXT("Failed to decode container chunk");
156   Возвращает Status
159 Возвращает OutRawChunk
```

<a id="sym-1425279"></a>

## UE::IoStore::Private::DeserializeContainerHeader

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 163 · function

```
TIoStatusOr<FSharedContainerHeader> UE::IoStore::Private::DeserializeContainerHeader(const FOnDemandChunkInfo & ChunkInfo,FMemoryView EncodedHeaderChunk,bool bReadSoftRefs)
```

AST с фрагментами · строки 163–203

```
165 Объявляет — TIoStatusOr<FIoBuffer> Chunk = DecodeChunk(ChunkInfo, EncodedHeaderChunk);
166 Если (Chunk.IsOk() == false)
168   Возвращает Chunk.Status()
171 Объявляет — FSharedContainerHeader OutHeader = MakeShared<FIoContainerHeader>();
172 Объявляет — FMemoryReaderView Ar(Chunk.ValueOrDie().GetView());
173 Операция — Ar << *OutHeader
174 Если (bReadSoftRefs && OutHeader->SoftPackageReferencesSerialInfo.Size > 0)
176   Если (OutHeader->SoftPackageReferencesSerialInfo.Offset < 0)
178     Объявляет — FIoStatus Status = FIoStatusBuilder(EIoErrorCode::ReadError) << FString::Printf(TEXT("Invalid soft package reference offset '%" INT64_FMT "'"), OutHeader->SoftPackageReferencesSerialInfo.Offset);
180     Возвращает Status
182   Если ((OutHeader->SoftPackageReferencesSerialInfo.Offset + OutHeader->SoftPackageReferencesSerialInfo.Size) > Ar.TotalSize())
184     Объявляет — FIoStatus Status = FIoStatusBuilder(EIoErrorCode::ReadError) << FString::Printf(TEXT("Soft package reference offset '%" INT64_FMT "' and size '%" INT64_FMT "' will seek past the end of archive size '%" INT64_FMT "'"), OutHeader->SoftPackageReferencesSerialInfo.Offset, OutHeader->SoftPackageReferencesSerialInfo.Size, Ar.TotalSize());
189     Возвращает Status
191   Вызывает Ar.Seek(OutHeader->SoftPackageReferencesSerialInfo.Offset)
192   Операция — Ar << OutHeader->SoftPackageReferences
194 Вызывает Ar.Close()
196 Если (Ar.IsError() || Ar.IsCriticalError())
198   Объявляет — FIoStatus Status = FIoStatusBuilder(EIoErrorCode::FileNotOpen) << TEXT("Failed to serialize container header");
199   Возвращает Status
202 Возвращает OutHeader
```

<a id="sym-1425280"></a>

## UE::IoStore::Private::DeserializeContainerHeader

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 206 · function

```
TIoStatusOr<FSharedContainerHeader> UE::IoStore::Private::DeserializeContainerHeader(FSharedOnDemandContainer Container,FMemoryView EncodedHeaderChunk)
```

AST · строки 206–230

```
209 Объявляет — const bool bShouldSerializeHeader = EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::InstallOnDemand) || IsPackageStreamingEnabled();
210 Если (bShouldSerializeHeader == false || EncodedHeaderChunk.IsEmpty())
212   Объявляет — FSharedContainerHeader Empty = MakeShared<FIoContainerHeader>();
213   Возвращает Empty
216 Объявляет — const FIoChunkId ChunkId = CreateContainerHeaderChunkId(Container->ContainerId());
217 Объявляет — const FOnDemandChunkInfo ChunkInfo = FOnDemandChunkInfo::Find(Container, ChunkId);
217 Вызывает ChunkInfo.IsValid()
220 Если (ChunkInfo.IsValid() == false)
222   Объявляет — FSharedContainerHeader Empty = MakeShared<FIoContainerHeader>();
223   Возвращает Empty
226 Возвращает Private::DeserializeContainerHeader( ChunkInfo, EncodedHeaderChunk, EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::WithSoftReferences))
```

<a id="sym-1425281"></a>

## UE::IoStore::Private::LogMounted

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 233 · function

```
void UE::IoStore::Private::LogMounted(FSharedOnDemandContainer Container)
```

AST · строки 233–243

```
235 Объявляет — using namespace UE::IoStore::Serialization;
237 Объявляет — TStringBuilder<128> Sb;
238 Операция — Sb << Container->Flags
239 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Mounting container '%ls', Entries=%d, Flags='%ls', HostGroup='%ls', TocSize=%.2lf KiB, Storage='%ls'", *Container->Name(), Container->ChunkEntries.Num(), Sb.ToString(), *Container->HostGroupName.ToString(), double(Container->Storage.GetView().GetSize()) / 1024.0, Container->Storage.StorageType() == FOnDemandTocStorageType::MemoryMapped ? TEXT("MemoryMapped") : TEXT("Memory"))
```

<a id="sym-1425282"></a>

## UE::IoStore::OnDemandContainerUniqueName

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 251 · function

```
FString UE::IoStore::OnDemandContainerUniqueName(FStringView MountId,FStringView Name)
```

AST · строки 251–254

```
253 Возвращает FString::Printf(TEXT("%.*s-%.*s"), MountId.Len(), MountId.GetData(), Name.Len(), Name.GetData())
```

<a id="sym-1425283"></a>

## UE::IoStore::FOnDemandContainer::UniqueName

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 256 · function

```
FString UE::IoStore::FOnDemandContainer::UniqueName() const
```

AST · строки 256–259

```
258 Возвращает OnDemandContainerUniqueName(MountId, Name())
```

<a id="sym-1425284"></a>

## UE::IoStore::FOnDemandIoStore::FOnDemandIoStore

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 262 · function

```
UE::IoStore::FOnDemandIoStore::FOnDemandIoStore()
```

AST · строки 262–269

```
264 Ветка препроцессора — #if !UE_BUILD_SHIPPING
265   Записывает в DebugCommands значение MakeUnique<FOnDemandDebugCommands>(this)
268 Вызывает FEncryptionKeyManager::Get().OnKeyAdded().AddRaw(this, &FOnDemandIoStore::OnEncryptionKeyAdded)
```

<a id="sym-1425285"></a>

## UE::IoStore::FOnDemandIoStore::~FOnDemandIoStore

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 271 · function

```
UE::IoStore::FOnDemandIoStore::~FOnDemandIoStore()
```

AST · строки 271–300

```
273 Вызывает FEncryptionKeyManager::Get().OnKeyAdded().RemoveAll(this)
275 Если (OnMountPakHandle.IsValid())
277   Вызывает FCoreInternalDelegates::GetOnPakMountOperation().Remove(OnMountPakHandle)
280 Если (OnServerPostForkHandle.IsValid())
282   Вызывает FCoreDelegates::OnPostFork.Remove(OnServerPostForkHandle)
285 Если (TickFuture.IsValid())
287   Вызывает TickFuture.Wait()
290 Вызывает Installer.Reset()
291 Если (FHttpIoDispatcher::IsInitialized())
293   Вызывает FHttpIoDispatcher::OnHostGroupRegistered().RemoveAll(this)
294   Если (FIoStatus Status = FHttpIoDispatcher::Shutdown(); Status.IsOk() == false)
296     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to shutdown HTTP I/O dispatcher, reason: %ls", *Status.ToString())
```

<a id="sym-1425286"></a>

## UE::IoStore::FOnDemandIoStore::Initialize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 302 · function

```
FIoStatus UE::IoStore::FOnDemandIoStore::Initialize()
```

AST с фрагментами · строки 302–393

```
304 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/OnDemandIoStore"))
306 Объявляет — TIoStatusOr<FOnDemandInstallCacheConfig> InstallCacheConfig = Config::TryParseInstallCacheConfig(FCommandLine::Get());
308 Объявляет — FIoStatus InstallCacheStatus = InstallCacheConfig.IsOk() ? InitializeInstallCache(InstallCacheConfig.ValueOrDie()) : InstallCacheConfig.Status();
310 Если (InstallCacheStatus.IsOk())
312   Записывает в Installer значение MakeUnique<FOnDemandContentInstaller>(*this)
314 Иначе
314   Если (InstallCacheStatus.GetErrorCode() == EIoErrorCode::PendingFork)
316     Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Deferring initialization of install cache until post server fork")
317     Записывает в OnServerPostForkHandle значение FCoreDelegates::OnPostFork.AddLambda( [this, InstallCacheConfig = MoveTemp(InstallCacheConfig)](EForkProcessRole ProcessRole) mutable { if (ProcessRole == EForkProcessRole::Child) { FIoStatus InstallCacheStatus = InstallCacheConfig.IsOk() ? InitializeInstallCache(InstallCacheConfig.ValueOrDie()) : InstallCacheConfig.Status(); if (InstallCacheStatus.IsOk()) { Installer = MakeUnique<FOnDemandContentInstaller>(*this); } else { if (InstallCacheStatus.GetErrorCode() == EIoErrorCode::Disabled) { UE_LOGF(LogIoStoreOnDemand, Log, "Install cache disabled"); } else { UE_LOGF(LogIoStoreOnDemand, Error, "Failed to initialize install cache, reason '%ls'", *InstallCacheStatus.ToString()); } } } })
341     Записывает в InstallCacheStatus значение FIoStatus::Ok
343   Иначе
343     Если (InstallCacheStatus.GetErrorCode() == EIoErrorCode::Disabled)
345       Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Install cache disabled")
349 Объявляет — TUniquePtr<IIasCache> HttpCache;
350 Объявляет — FIasCacheConfig CacheConfig = Config::GetStreamingCacheConfig(FCommandLine::Get());
352 Если (CacheConfig.DiskQuota > 0)
354   Если (FPaths::HasProjectPersistentDownloadDir())
356     Записывает в CacheConfig.JournalMagic значение GIasHttpCacheJournalMagic
358     Объявляет — FString CacheDir = FPaths::ProjectPersistentDownloadDir();
359     Записывает в HttpCache значение MakeIasCache(*CacheDir, CacheConfig, DiskCacheGovernor)
361     Вызывает UE_CLOGF(!HttpCache.IsValid(), LogIoStoreOnDemand, Warning, "HTTP cache disabled")
363   Иначе
365     Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "HTTP cache disabled - streaming only (project has no persistent download dir enabled for this platform)")
368 Иначе
370   Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "HTTP cache disabled - streaming only (zero-quota)")
373 Объявляет — TSharedPtr<IOnDemandHttpIoDispatcher> HttpDispatcher = MakeOnDemanHttpIoDispatcher(MoveTemp(HttpCache));
374 Если (FIoStatus Status = FHttpIoDispatcher::Initialize(HttpDispatcher); !Status.IsOk())
376   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to initialize HTTP I/O dispatcher")
379 Объявляет — int32 HttpBackendPriority = -10;
380 Ветка препроцессора — #if !UE_BUILD_SHIPPING
381   Если (FParse::Param(FCommandLine::Get(), TEXT("Ias")))
383     Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Setting HTTP backend priority higher than file system backend")
384     Записывает в HttpBackendPriority значение 10
387 Записывает в HttpIoBackend значение MakeOnDemandHttpIoDispatcherBackend(*this)
388 Вызывает FIoDispatcher::Get().Mount(HttpIoBackend.ToSharedRef(), HttpBackendPriority)
389 Вызывает FHttpIoDispatcher::OnHostGroupRegistered().AddRaw(this, &FOnDemandIoStore::OnHostGroupRegistered)
392 Возвращает InstallCacheStatus
```

<a id="sym-1425287"></a>

## UE::IoStore::FOnDemandIoStore::Initialize::__anonf7419d240102

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 319 · function

```
UE::IoStore::FOnDemandIoStore::Initialize::__anonf7419d240102(EForkProcessRole ProcessRole)
```

Лямбда AST · строки 319–340

```
318 Захват лямбды — [this, InstallCacheConfig = MoveTemp(InstallCacheConfig)]
320 Если (ProcessRole == EForkProcessRole::Child)
322   Объявляет — FIoStatus InstallCacheStatus = InstallCacheConfig.IsOk() ? InitializeInstallCache(InstallCacheConfig.ValueOrDie()) : InstallCacheConfig.Status();
324   Если (InstallCacheStatus.IsOk())
326     Записывает в Installer значение MakeUnique<FOnDemandContentInstaller>(*this)
328   Иначе
330     Если (InstallCacheStatus.GetErrorCode() == EIoErrorCode::Disabled)
332       Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Install cache disabled")
334     Иначе
336       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to initialize install cache, reason '%ls'", *InstallCacheStatus.ToString())
```

<a id="sym-1425288"></a>

## UE::IoStore::FOnDemandIoStore::InitializePostHotfix

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 395 · function

```
FIoStatus UE::IoStore::FOnDemandIoStore::InitializePostHotfix()
```

AST · строки 395–510

```
397 Объявляет — FOnDemandIoStoreConfig Config;
398 Если (TIoStatusOr<FOnDemandIoStoreConfig> Status = Config::TryParseConfig(FCommandLine::Get()); Status.IsOk())
400   Записывает в Config значение Status.ConsumeValueOrDie()
402 Иначе
404   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to parse config, reason '%ls'", *Status.Status().ToString())
407 Объявляет — bool bFirstAttempt = false;
408 Если (FIoStatus Status = LoadDefaultHttpCertificates(bFirstAttempt); !Status.IsOk())
410   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to load certificates, reason '%ls'", *Status.ToString())
413 Перебор — for (const FOnDemandHostGroupConfig& HostConfig : Config.HostConfigs)
415   Если (FIoStatus Status = FHttpIoDispatcher::RegisterHostGroup(HostConfig.HostGroupName, HostConfig.Urls); !Status.IsOk())
417     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to register host group, reason '%ls'", *Status.ToString())
421 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Using per container TOCs=%ls", Config.bUsePerContainerTocs ? TEXT("True") : TEXT("False"))
422 Если (Config.bUsePerContainerTocs)
424   Записывает в OnMountPakHandle значение FCoreInternalDelegates::GetOnPakMountOperation().AddLambda( [this](EMountOperation Operation, const TCHAR* ContainerPath, int32 Order) -> void { IPlatformFile& Ipf = IPlatformFile::GetPlatformPhysical(); const FString OnDemandTocPath = FPathViews::ChangeExtension(ContainerPath, *FOnDemandToc::FileExt); if (Ipf.FileExists(*OnDemandTocPath) == false) { return; } switch (Operation) { case EMountOperation::Mount: { UE::FManualResetEvent DoneEvent; Mount(FOnDemandMountArgs { .MountId = OnDemandTocPath, .FilePath = OnDemandTocPath }, [&DoneEvent](TIoStatusOr<FOnDemandMountResult> Result) { UE_CLOGF(!Result.IsOk(), LogIoStoreOnDemand, Error, "Failed to mount container, reason '%ls'", *Result.Status().ToString()); DoneEvent.Notify(); }); DoneEvent.Wait(); break; } case EMountOperation::Unmount: { const FIoStatus Status = Unmount(OnDemandTocPath); UE_CLOGF(!Status.IsOk(), LogIoStoreOnDemand, Error, "Failed to unmount container, reason '%ls'", *Status.ToString()); break; } default: checkNoEntry(); } } )
468   Объявляет — FCurrentlyMountedPaksDelegate& Delegate = FCoreInternalDelegates::GetCurrentlyMountedPaksDelegate();
469   Если (Delegate.IsBound())
471     Объявляет — IPlatformFile& Ipf = IPlatformFile::GetPlatformPhysical();
472     Объявляет — TArray<FMountedPakInfo> PakInfo = Delegate.Execute();
473     Перебор — for (const FMountedPakInfo& Info : PakInfo)
475       Вызывает check(Info.PakFile != nullptr)
476       Объявляет — const FString FilePath = FPathViews::ChangeExtension(Info.PakFile->PakGetPakFilename(), *FOnDemandToc::FileExt);
477       Если (Ipf.FileExists(*FilePath))
479         Вызывает Config.StartupMountArgs.Add(FOnDemandMountArgs { .MountId = FilePath, .FilePath = FilePath, .Options = EOnDemandMountOptions::WithSoftReferences })
491 Ветка препроцессора — #if !UE_BUILD_SHIPPING
492   Если (FParse::Param(FCommandLine::Get(), TEXT("Iad.RecordReplay")))
496     Объявляет — static FOnDemandContentInstallReplayRecorder Recorder;
497     Вызывает FOnDemandContentInstallReplayRecorder::StartRecording(&Recorder)
501 Перебор — for (FOnDemandMountArgs& MountArgs : Config.StartupMountArgs)
503   Вызывает EnqueueMountRequest(MoveTemp(MountArgs), [](FOnDemandMountResult MountResult) { MountResult.LogResult(); })
509 Возвращает FIoStatus::Ok
```

<a id="sym-1425289"></a>

## UE::IoStore::FOnDemandIoStore::InitializePostHotfix::__anonf7419d240202

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 426 · function

```
void UE::IoStore::FOnDemandIoStore::InitializePostHotfix::__anonf7419d240202(EMountOperation Operation, const TCHAR* ContainerPath, int32 Order)
```

Лямбда AST · строки 426–464

```
425 Захват лямбды — [this]
427 Объявляет — IPlatformFile& Ipf = IPlatformFile::GetPlatformPhysical();
428 Объявляет — const FString OnDemandTocPath = FPathViews::ChangeExtension(ContainerPath, *FOnDemandToc::FileExt);
430 Если (Ipf.FileExists(*OnDemandTocPath) == false)
432   Завершает вызов без значения
435 Выбор ветви — switch (Operation)
437   Ветка EMountOperation::Mount
439     Объявляет — UE::FManualResetEvent DoneEvent;
440     Вызывает Mount(FOnDemandMountArgs { .MountId = OnDemandTocPath, .FilePath = OnDemandTocPath }, [&DoneEvent](TIoStatusOr<FOnDemandMountResult> Result) { UE_CLOGF(!Result.IsOk(), LogIoStoreOnDemand, Error, "Failed to mount container, reason '%ls'", *Result.Status().ToString()); DoneEvent.Notify(); })
451     Вызывает DoneEvent.Wait()
452     Выходит из ближайшего цикла или switch — break;
454   Ветка EMountOperation::Unmount
456     Объявляет — const FIoStatus Status = Unmount(OnDemandTocPath);
457     Вызывает UE_CLOGF(!Status.IsOk(), LogIoStoreOnDemand, Error, "Failed to unmount container, reason '%ls'", *Status.ToString())
459     Выходит из ближайшего цикла или switch — break;
461   Ветка default
462     Вызывает checkNoEntry()
```

<a id="sym-1425290"></a>

## UE::IoStore::FOnDemandIoStore::InitializePostHotfix::__anonf7419d240202::__anonf7419d240302

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 446 · function

```
UE::IoStore::FOnDemandIoStore::InitializePostHotfix::__anonf7419d240202::__anonf7419d240302(TIoStatusOr<FOnDemandMountResult> Result)
```

Лямбда AST · строки 446–450

```
445 Захват лямбды — [&DoneEvent]
447 Вызывает UE_CLOGF(!Result.IsOk(), LogIoStoreOnDemand, Error, "Failed to mount container, reason '%ls'", *Result.Status().ToString())
449 Вызывает DoneEvent.Notify()
```

<a id="sym-1425291"></a>

## UE::IoStore::FOnDemandIoStore::InitializePostHotfix::__anonf7419d240402

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 504 · function

```
UE::IoStore::FOnDemandIoStore::InitializePostHotfix::__anonf7419d240402(FOnDemandMountResult MountResult)
```

Лямбда AST · строки 504–506

```
503 Захват лямбды — []
505 Вызывает MountResult.LogResult()
```

<a id="sym-1425292"></a>

## UE::IoStore::FOnDemandIoStore::RegisterHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 512 · function

```
FOnDemandRegisterHostGroupResult UE::IoStore::FOnDemandIoStore::RegisterHostGroup(FOnDemandRegisterHostGroupArgs && Args)
```

AST · строки 512–568

```
514 Объявляет — using namespace UE::Core;
516 Объявляет — auto SanitizeHostNames = [bUseSecureHttp = Args.bUseSecureHttp](TArrayView<FString> HostNames) -> TArray<FAnsiString> { TArray<FAnsiString> OutHostNames; for (FString& HostName : HostNames) { if (HostName.StartsWith(TEXT("http")) == false) { HostName = TEXT("https://") + HostName; } if (bUseSecureHttp == false) { HostName.ReplaceInline(TEXT("https"), TEXT("http")); } HostName.RemoveFromEnd(TEXT("/")); OutHostNames.Add(FAnsiString(StringCast<ANSICHAR>(*HostName))); } return OutHostNames; };
536 Если (Args.HostGroupName.IsNone())
538   Возвращает FOnDemandRegisterHostGroupResult { .Error = ArgumentError(TEXT("HostGroupName"), TEXT("Host group name cannot be empty")) }
544 Если (Args.HostNames.IsEmpty())
546   Возвращает FOnDemandRegisterHostGroupResult { .Error = ArgumentError(TEXT("HostNames"), TEXT("No host name(s) specified")) }
552 Объявляет — TArray<FAnsiString> HostNames = SanitizeHostNames(Args.HostNames);
553 Объявляет — FAnsiString AnsiTestUrl = FAnsiString(StringCast<ANSICHAR>(*Args.TestUrl));
555 Если (FIoStatus Status = FHttpIoDispatcher::RegisterHostGroup(Args.HostGroupName, HostNames, AnsiTestUrl); !Status.IsOk())
557   Возвращает FOnDemandRegisterHostGroupResult { .Error = ArgumentError(TEXT("Args"), Status.ToString()) }
563 Объявляет — FIASHostGroup RegisteredHostGroup = FHostGroupManager::Get().Find(Args.HostGroupName);
564 Возвращает FOnDemandRegisterHostGroupResult { .HostGroup = RegisteredHostGroup.GetUnderlyingHostGroup() }
```

<a id="sym-1425293"></a>

## UE::IoStore::FOnDemandIoStore::RegisterHostGroup::__anonf7419d240502

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 517 · function

```
TArray<FAnsiString> UE::IoStore::FOnDemandIoStore::RegisterHostGroup::__anonf7419d240502(TArrayView<FString> HostNames)
```

Лямбда AST · строки 517–534

```
516 Захват лямбды — [bUseSecureHttp = Args.bUseSecureHttp]
518 Объявляет — TArray<FAnsiString> OutHostNames;
519 Перебор — for (FString& HostName : HostNames)
521   Если (HostName.StartsWith(TEXT("http")) == false)
523     Записывает в HostName значение TEXT("https://") + HostName
525   Если (bUseSecureHttp == false)
527     Вызывает HostName.ReplaceInline(TEXT("https"), TEXT("http"))
529   Вызывает HostName.RemoveFromEnd(TEXT("/"))
530   Вызывает OutHostNames.Add(FAnsiString(StringCast<ANSICHAR>(*HostName)))
533 Возвращает OutHostNames
```

<a id="sym-1425294"></a>

## UE::IoStore::FOnDemandIoStore::Mount

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 570 · function

```
void UE::IoStore::FOnDemandIoStore::Mount(FOnDemandMountArgs && Args,FOnDemandMountCompleted && OnCompleted)
```

AST · строки 570–584

```
573 Если (FPathViews::GetBaseFilename(Args.FilePath) == TEXTVIEW("global"))
575   Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Trying to mount the global container, please update install bundle configuration")
576   Возвращает OnCompleted(FOnDemandMountResult { .MountId = MoveTemp(Args.MountId), .Status = FIoStatus::Ok })
583 Вызывает EnqueueMountRequest(MoveTemp(Args), MoveTemp(OnCompleted))
```

<a id="sym-1425295"></a>

## UE::IoStore::FOnDemandIoStore::Install

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 586 · function

```
FOnDemandInstallRequest UE::IoStore::FOnDemandIoStore::Install(FOnDemandInstallArgs && Args,FOnDemandInstallCompleted && OnCompleted,FOnDemandInstallProgressed && OnProgress)
```

AST · строки 586–599

```
591 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/OnDemandIoStore"))
593 Объявляет — FSharedInternalInstallRequest InstallRequest = Installer->EnqueueInstallRequest( MoveTemp(Args), MoveTemp(OnCompleted), MoveTemp(OnProgress));
598 Возвращает FOnDemandInstallRequest(InstallRequest)
```

<a id="sym-1425296"></a>

## UE::IoStore::FOnDemandIoStore::Purge

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 601 · function

```
void UE::IoStore::FOnDemandIoStore::Purge(FOnDemandPurgeArgs && Args,FOnDemandPurgeCompleted && OnCompleted)
```

AST · строки 601–605

```
603 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/OnDemandIoStore"))
604 Вызывает Installer->EnqueuePurgeRequest(MoveTemp(Args), MoveTemp(OnCompleted))
```

<a id="sym-1425297"></a>

## UE::IoStore::FOnDemandIoStore::Defrag

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 607 · function

```
void UE::IoStore::FOnDemandIoStore::Defrag(FOnDemandDefragArgs && Args,FOnDemandDefragCompleted && OnCompleted)
```

AST · строки 607–611

```
609 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/OnDemandIoStore"))
610 Вызывает Installer->EnqueueDefragRequest(MoveTemp(Args), MoveTemp(OnCompleted))
```

<a id="sym-1425298"></a>

## UE::IoStore::FOnDemandIoStore::Verify

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 613 · function

```
void UE::IoStore::FOnDemandIoStore::Verify(FOnDemandVerifyCacheCompleted && OnCompleted)
```

AST · строки 613–617

```
615 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/OnDemandIoStore"))
616 Вызывает Installer->EnqueueVerifyRequest(MoveTemp(OnCompleted))
```

<a id="sym-1425299"></a>

## UE::IoStore::FOnDemandIoStore::Unmount

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 619 · function

```
FIoStatus UE::IoStore::FOnDemandIoStore::Unmount(FStringView MountId)
```

AST · строки 619–666

```
621 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/OnDemandIoStore"))
622 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Unmounting '%ls'", *WriteToString<256>(MountId))
624 Объявляет — bool bPendingMount = false;
627 Объявляет — UE::TUniqueLock Lock(RequestMutex);
628 Записывает в bPendingMount значение Algo::AnyOf(MountRequests, [MountId](const FSharedMountRequest& Request) { return Request->Args.MountId == MountId; })
632 Если (bPendingMount)
634   Возвращает FIoStatusBuilder(EIoErrorCode::InvalidParameter) << TEXT("Mount requests pending for MountId")
638 Объявляет — TUniqueLock Lock(ContainerMutex);
640 Объявляет — bool bRemoved = false;
641 Вызывает Containers.SetNum(Algo::RemoveIf(Containers, [this, &MountId, &bRemoved](const FSharedOnDemandContainer& Container) { if (Container->MountId == MountId) { ensureMsgf(Container->ChunkEntryReferences.IsEmpty(), TEXT("Container is still referenced when unmounting, ContainerName='%s', MountId='%s'"), *Container->Name(), *Container->MountId); UE_LOGF(LogIoStoreOnDemand, Log, "Unmounting container, ContainerName='%ls', MountId='%ls'", *Container->Name(), *Container->MountId); bRemoved = true; return true; } return false; }))
659 Если (bRemoved && ensureMsgf(PackageStoreBackend, TEXT("PackageStoreBackend is null, is this a prefork server?")))
661   Вызывает PackageStoreBackend->NeedsUpdate()
665 Возвращает EIoErrorCode::Ok
```

<a id="sym-1425300"></a>

## UE::IoStore::FOnDemandIoStore::Unmount::__anonf7419d240602

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 629 · function

```
UE::IoStore::FOnDemandIoStore::Unmount::__anonf7419d240602(const FSharedMountRequest& Request)
```

Лямбда AST · строки 629–629

```
629 Захват лямбды — [MountId]
629 Возвращает Request->Args.MountId == MountId
```

<a id="sym-1425301"></a>

## UE::IoStore::FOnDemandIoStore::Unmount::__anonf7419d240702

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 642 · function

```
UE::IoStore::FOnDemandIoStore::Unmount::__anonf7419d240702(const FSharedOnDemandContainer& Container)
```

Лямбда AST · строки 642–657

```
641 Захват лямбды — [this, &MountId, &bRemoved]
643 Если (Container->MountId == MountId)
645   Вызывает ensureMsgf(Container->ChunkEntryReferences.IsEmpty(), TEXT("Container is still referenced when unmounting, ContainerName='%s', MountId='%s'"), *Container->Name(), *Container->MountId)
649   Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Unmounting container, ContainerName='%ls', MountId='%ls'", *Container->Name(), *Container->MountId)
652   Записывает в bRemoved значение true
653   Возвращает true
656 Возвращает false
```

<a id="sym-1425302"></a>

## UE::IoStore::FOnDemandIoStore::GetInstallSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 668 · function

```
TIoStatusOr<FOnDemandInstallSizeResult> UE::IoStore::FOnDemandIoStore::GetInstallSize(const FOnDemandGetInstallSizeArgs & Args) const
```

AST · строки 668–709

```
670 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandIoStore::GetInstallSize)
672 Объявляет — using namespace UE::IoStore::Private;
674 Объявляет — TSet<FSharedOnDemandContainer> ContainersForInstallation;
675 Объявляет — TSet<FPackageId> PackageIdsToInstall;
677 Если (FIoStatus Status = GetContainersAndPackagesForInstall( Args.MountId, Args.TagSets, Args.PackageIds, ContainersForInstallation, PackageIdsToInstall); !Status.IsOk())
684   Возвращает Status
687 Объявляет — const bool bIncludeSoftReferences = EnumHasAnyFlags(Args.Options, EOnDemandGetInstallSizeOptions::IncludeSoftReferences);
688 Объявляет — const bool bIncludeOptionalBulkData = EnumHasAnyFlags(Args.Options, EOnDemandGetInstallSizeOptions::IncludeOptionalBulkData);
689 Объявляет — TArray<FOnDemandChunkInfoList> ResolvedChunks;
690 Объявляет — TSet<FIoChunkId> Missing;
692 Вызывает ResolveChunksToInstall( PackageStoreBackend, ContainersForInstallation, PackageIdsToInstall, bIncludeSoftReferences, bIncludeOptionalBulkData, ResolvedChunks, Missing)
701 Объявляет — FOnDemandInstallSizeResult Result;
703 Записывает в Result.InstallSize значение Algo::TransformAccumulate( ResolvedChunks, [](const FOnDemandChunkInfoList& R) { return R.TotalDiskSize(); }, uint64(0))
708 Возвращает Result
```

<a id="sym-1425303"></a>

## UE::IoStore::FOnDemandIoStore::GetInstallSize::__anonf7419d240802

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 705 · function

```
UE::IoStore::FOnDemandIoStore::GetInstallSize::__anonf7419d240802(const FOnDemandChunkInfoList& R)
```

Лямбда AST · строки 705–705

```
705 Захват лямбды — []
705 Возвращает R.TotalDiskSize()
```

<a id="sym-1425304"></a>

## UE::IoStore::FOnDemandIoStore::GetInstallSizesByMountId

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 711 · function

```
FIoStatus UE::IoStore::FOnDemandIoStore::GetInstallSizesByMountId(const FOnDemandGetInstallSizeArgs & Args,TMap<FString,uint64> & OutSizesByMountId) const
```

AST · строки 711–750

```
713 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandIoStore::GetInstallSizesByMountId)
715 Объявляет — using namespace UE::IoStore::Private;
717 Объявляет — TSet<FSharedOnDemandContainer> ContainersForInstallation;
718 Объявляет — TSet<FPackageId> PackageIdsToInstall;
720 Если (FIoStatus Status = GetContainersAndPackagesForInstall( Args.MountId, Args.TagSets, Args.PackageIds, ContainersForInstallation, PackageIdsToInstall); !Status.IsOk())
727   Возвращает Status
730 Объявляет — const bool bIncludeSoftReferences = EnumHasAnyFlags(Args.Options, EOnDemandGetInstallSizeOptions::IncludeSoftReferences);
731 Объявляет — const bool bIncludeOptionalBulkData = EnumHasAnyFlags(Args.Options, EOnDemandGetInstallSizeOptions::IncludeOptionalBulkData);
732 Объявляет — TArray<FOnDemandChunkInfoList> ResolvedChunks;
733 Объявляет — TSet<FIoChunkId> Missing;
735 Вызывает ResolveChunksToInstall( PackageStoreBackend, ContainersForInstallation, PackageIdsToInstall, bIncludeSoftReferences, bIncludeOptionalBulkData, ResolvedChunks, Missing)
744 Перебор — for (const FOnDemandChunkInfoList& R : ResolvedChunks)
746   Обновляет OutSizesByMountId.FindOrAdd(R.SharedContainer->MountId, 0) операцией += с R.TotalDiskSize()
749 Возвращает EIoErrorCode::Ok
```

<a id="sym-1425305"></a>

## UE::IoStore::FOnDemandIoStore::GetIsOnDemand

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 752 · function

```
FIoStatus UE::IoStore::FOnDemandIoStore::GetIsOnDemand(TConstArrayView<FOnDemandIsOnDemandArgs> InArgs,TArrayView<FOnDemandIsOnDemandResult> OutResults) const
```

AST · строки 752–809

```
754 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandIoStore::GetIsOnDemand)
756 Объявляет — using namespace UE::IoStore::Private;
758 Если (InArgs.Num() != OutResults.Num())
760   Объявляет — FIoStatus Status = FIoStatusBuilder(EIoErrorCode::InvalidParameter) << TEXT("Result count must match arg count");
762   Возвращает Status
765 Если (InArgs.Num() == 0)
768   Возвращает EIoErrorCode::Ok
771 Объявляет — TSet<FSharedOnDemandContainer> ContainersForInstallation;
772 Если (FIoStatus Status = GetContainersForInstall({}, ContainersForInstallation); Status.IsOk() == false)
775   Возвращает Status
778 Объявляет — FPackageStoreReadScope ReadScope(FPackageStore::Get());
781 Перебор — for (int Index = 0; const FOnDemandIsOnDemandArgs& Args : InArgs)
783   Объявляет — FOnDemandIsOnDemandResult& Result = OutResults[Index++];
784   Записывает в Result.bIsOnDemand значение false
786   Объявляет — const bool bIncludeSoftReferences = EnumHasAnyFlags(Args.Options, EOnDemandIsOnDemandOptions::IncludeSoftReferences);
787   Вызывает VisitPackageDependencies( PackageStoreBackend, TSet<FPackageId>(Args.PackageIds), bIncludeSoftReferences, [&Result]( FPackageId PackageId, EPackageStoreEntryStatus EntryStatus, const FPackageStoreEntry& PackageStoreEntry, bool bIsOnDemand) { if (bIsOnDemand && (EntryStatus == EPackageStoreEntryStatus::Ok || EntryStatus == EPackageStoreEntryStatus::NotInstalled)) { Result.bIsOnDemand = true; return false; } return true; }, &ReadScope )
808 Возвращает EIoErrorCode::Ok
```

<a id="sym-1425306"></a>

## UE::IoStore::FOnDemandIoStore::GetIsOnDemand::__anonf7419d240902

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 796 · function

```
UE::IoStore::FOnDemandIoStore::GetIsOnDemand::__anonf7419d240902( FPackageId PackageId, EPackageStoreEntryStatus EntryStatus, const FPackageStoreEntry& PackageStoreEntry, bool bIsOnDemand)
```

Лямбда AST · строки 796–803

```
791 Захват лямбды — [&Result]
797 Если (bIsOnDemand && (EntryStatus == EPackageStoreEntryStatus::Ok || EntryStatus == EPackageStoreEntryStatus::NotInstalled))
799   Записывает в Result.bIsOnDemand значение true
800   Возвращает false
802 Возвращает true
```

<a id="sym-1425307"></a>

## UE::IoStore::FOnDemandIoStore::GetStreamingChunkInfo

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 811 · function

```
FOnDemandChunkInfo UE::IoStore::FOnDemandIoStore::GetStreamingChunkInfo(const FIoChunkId & ChunkId)
```

AST · строки 811–833

```
813 Объявляет — const EOnDemandContainerFlags ContainerFlags = IsPackageStreamingEnabled() ? EOnDemandContainerFlags::Mounted : EOnDemandContainerFlags::Mounted | EOnDemandContainerFlags::StreamOnDemand;
817 Объявляет — TUniqueLock Lock(ContainerMutex);
819 Перебор — for (FSharedOnDemandContainer& Container : Containers)
821   Если (!EnumHasAllFlags(Container->Flags, ContainerFlags))
823     Переходит к следующей итерации — continue;
826   Если (const FOnDemandChunkEntry* Entry = Container->FindChunkEntry(ChunkId))
828     Возвращает FOnDemandChunkInfo(Container, *Entry)
832 Возвращает FOnDemandChunkInfo()
```

<a id="sym-1425308"></a>

## UE::IoStore::FOnDemandIoStore::GetInstalledChunkInfo

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 835 · function

```
FOnDemandChunkInfo UE::IoStore::FOnDemandIoStore::GetInstalledChunkInfo(const FIoChunkId & ChunkId,EIoErrorCode & OutErrorCode)
```

AST · строки 835–866

```
837 Объявляет — const EOnDemandContainerFlags ContainerFlags = EOnDemandContainerFlags::Mounted | EOnDemandContainerFlags::InstallOnDemand;
839 Объявляет — TUniqueLock Lock(ContainerMutex);
841 Перебор — for (FSharedOnDemandContainer& Container : Containers)
843   Если (!EnumHasAllFlags(Container->Flags, ContainerFlags))
845     Переходит к следующей итерации — continue;
848   Объявляет — int32 EntryIndex = INDEX_NONE;
849   Если (const FOnDemandChunkEntry* Entry = Container->FindChunkEntry(ChunkId, &EntryIndex))
851     Объявляет — TUniqueLock RefsLock(Container->ReferencesMutex);
853     Если (Container->IsReferenced(EntryIndex))
855       Записывает в OutErrorCode значение EIoErrorCode::Ok
856       Возвращает FOnDemandChunkInfo(Container, *Entry)
859     Записывает в OutErrorCode значение EIoErrorCode::NotInstalled
860     Возвращает FOnDemandChunkInfo()
864 Записывает в OutErrorCode значение EIoErrorCode::UnknownChunkID
865 Возвращает FOnDemandChunkInfo()
```

<a id="sym-1425309"></a>

## UE::IoStore::FOnDemandIoStore::DebugFindStreamingChunkIds

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 869 · function

```
TArray<FIoChunkId> UE::IoStore::FOnDemandIoStore::DebugFindStreamingChunkIds(int32 NumToFind)
```

AST · строки 869–898

```
871 Объявляет — TArray<FIoChunkId> IdsContainer;
872 Вызывает IdsContainer.Reserve(NumToFind)
874 Объявляет — TUniqueLock Lock(ContainerMutex);
876 Перебор — for (FSharedOnDemandContainer& Container : Containers)
878   Если (EnumHasAllFlags(Container->Flags, EOnDemandContainerFlags::Mounted | EOnDemandContainerFlags::StreamOnDemand))
880     Перебор — for(const FIoChunkId& Id : Container->ChunkIds)
882       Если (EnumHasAllFlags(StreamingOptions, EOnDemandStreamingOptions::OptionalBulkDataDisabled) && Id.GetChunkType() == EIoChunkType::OptionalBulkData)
884         Переходит к следующей итерации — continue;
887       Вызывает IdsContainer.Add(Id)
889       Если (IdsContainer.Num() == NumToFind)
891         Возвращает IdsContainer
897 Возвращает IdsContainer
```

<a id="sym-1425310"></a>

## UE::IoStore::FOnDemandIoStore::InitializeInstallCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 901 · function

```
FIoStatus UE::IoStore::FOnDemandIoStore::InitializeInstallCache(FOnDemandInstallCacheConfig & OnDemandInstallCacheConfig)
```

AST с фрагментами · строки 901–1045

```
903 Если (FForkProcessHelper::IsForkRequested() && !FForkProcessHelper::IsForkedChildProcess())
905   Возвращает FIoStatusBuilder(EIoErrorCode::PendingFork) << TEXT("Install cache waiting for fork")
908 Объявляет — FString RootDirectory = Config::GetInstallCacheDirectory(FCommandLine::Get());
911 Объявляет — int32 SelectedCacheIndex = 0;
912 Если (OnDemandInstallCacheConfig.IndexedCacheStorageName.IsEmpty() == false)
915   Объявляет — const uint64 MetaDataSize = 2 * OnDemandInstallCacheConfig.JournalMaxSize + (2 << 20);
916   Объявляет — uint64 OnDemandInstallRequestedSize = MetaDataSize + Algo::TransformAccumulate(OnDemandInstallCacheConfig.CasConfig, &FOnDemandInstallCasConfig::DiskQuota, uint64(0));
920   Вызывает FModuleManager::Get().LoadModule(TEXT("IndexedCacheStorage"))
922   Записывает в SelectedCacheIndex значение Experimental::FIndexedCacheStorageManager::Get().GetStorageIndex(OnDemandInstallCacheConfig.IndexedCacheStorageName)
923   Если (SelectedCacheIndex > 0)
928     Объявляет — const uint64 EarlyStartupSize = Experimental::FIndexedCacheStorageManager::Get().GetCacheEarlyStartupSize(SelectedCacheIndex);
929     Если (EarlyStartupSize > 0)
931       Вызывает UE_CLOGF(EarlyStartupSize < OnDemandInstallRequestedSize, LogIoStoreOnDemand, Fatal, "EarlyStartupSize must be >= %" UINT64_FMT, OnDemandInstallRequestedSize)
932       Записывает в OnDemandInstallRequestedSize значение EarlyStartupSize
936     Цикл с условием — while (true)
938       Если (!Experimental::FIndexedCacheStorageManager::Get().CreateCacheStorage(OnDemandInstallRequestedSize, SelectedCacheIndex))
940         Переходит к следующей итерации — continue;
943       Объявляет — FString MountPath = Experimental::FIndexedCacheStorageManager::Get().MountCacheStorage(SelectedCacheIndex);
944       Если (MountPath.IsEmpty())
946         Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to mount indexed cache storage %d (%ls) even though it was created", SelectedCacheIndex, *OnDemandInstallCacheConfig.IndexedCacheStorageName)
947         Вызывает Experimental::FIndexedCacheStorageManager::Get().DestroyCacheStorage(SelectedCacheIndex)
948         Переходит к следующей итерации — continue;
951       Объявляет — FString RelativeDir(MountPath / RootDirectory.Replace(*FPaths::ProjectPersistentDownloadDir(), TEXT("")));
952       Записывает в RootDirectory значение RelativeDir
953       Выходит из ближайшего цикла или switch — break;
958 Записывает в InstallCache значение MakeOnDemandInstallCache(*this, OnDemandInstallCacheConfig, MoveTemp(RootDirectory), DiskCacheGovernor)
959 Если (InstallCache.IsValid())
961   Объявляет — int32 BackendPriority = -5;
962   Ветка препроцессора — #if !UE_BUILD_SHIPPING
963     Если (IsDevModeEnabled() || FParse::Param(FCommandLine::Get(), TEXT("Iad")))
966       Записывает в BackendPriority значение 5
969   Вызывает FIoDispatcher::Get().Mount(InstallCache.ToSharedRef(), BackendPriority)
970   Записывает в PackageStoreBackend значение MakeOnDemandPackageStoreBackend(AsShared().ToWeakPtr())
971   Вызывает FPackageStore::Get().Mount(PackageStoreBackend.ToSharedRef(), BackendPriority)
973 Иначе
975   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to initialize install cache")
977   Если (SelectedCacheIndex > 0)
979     Вызывает Experimental::FIndexedCacheStorageManager::Get().DestroyCacheStorage(SelectedCacheIndex)
982   Возвращает FIoStatusBuilder(EIoErrorCode::InvalidParameter) << TEXT("Failed to initialize install cache")
985 Ветка препроцессора — #if !(UE_BUILD_SHIPPING|UE_BUILD_TEST)
986   Объявляет — FString ParamValue;
987   Если (FParse::Value(FCommandLine::Get(), TEXT("-Iad.Fill="), ParamValue))
989     Вызывает ParamValue.TrimStartAndEndInline()
990     Объявляет — int64 FillSize = -1;
991     Вызывает LexFromString(FillSize, ParamValue)
993     Если (FillSize > 0)
995       Если (ParamValue.EndsWith(TEXT("GB")))
997         Записывает в FillSize значение FillSize << 30
999       Если (ParamValue.EndsWith(TEXT("MB")))
1001         Записывает в FillSize значение FillSize << 20
1004       Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Filling install cache with %.2lf MiB of dummy data", double(FillSize) / 1024.0 / 1024.0)
1006       Объявляет — TUniquePtr<FInstallCacheHandle> CacheHandle = InstallCache->BeginInstall();
1008       Объявляет — FResult Result = MakeValue();
1009       Объявляет — uint64 Seed = 1;
1010       Цикл с условием — while (FillSize >= 0 && Result.HasError() == false)
1012         Объявляет — const uint64 ChunkSize = 256 << 10;
1013         Объявляет — FIoBuffer Chunk(ChunkSize);
1014         Объявляет — TArrayView<uint64> Values(reinterpret_cast<uint64*>(Chunk.GetData()), ChunkSize / sizeof(uint64));
1016         Перебор — for (uint64& Value : Values)
1018           Записывает в Value значение Seed
1021         Объявляет — const FOnDemandChunkHash ChunkAddr = FOnDemandChunkHash::HashBuffer(Chunk.GetView());
1022         Объявляет — FResult PutResult = InstallCache->PutChunk(EIoChunkType::ExportBundleData, MoveTemp(Chunk), ChunkAddr);
1023         Если (PutResult.HasError())
1025           Записывает в Result значение MoveTemp(PutResult)
1028         Вызывает InstallCache->PostPutChunk(*CacheHandle, EIoChunkType::ExportBundleData)
1030         Операция — Seed++
1031         Обновляет FillSize операцией -= с ChunkSize
1034       Если (Result.HasError() == false)
1036         Записывает в Result значение InstallCache->ConditionallyFlushInstall(*CacheHandle)
1039       Вызывает UE_CLOGF(Result.HasError(), LogIoStoreOnDemand, Warning, "Failed to fill install cache with dummy data, reason '%ls'", *LexToString(Result.GetError()))
1044 Возвращает EIoErrorCode::Ok
```

<a id="sym-1425311"></a>

## UE::IoStore::FOnDemandIoStore::TryEnterTickLoop

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1047 · function

```
void UE::IoStore::FOnDemandIoStore::TryEnterTickLoop()
```

AST · строки 1047–1073

```
1049 Объявляет — bool bEnterTickLoop = false;
1051 Объявляет — UE::TUniqueLock Lock(RequestMutex);
1052 Записывает в bTickRequested значение true
1053 Если (bTicking == false)
1055   Записывает в bTicking значение bEnterTickLoop = true
1059 Если (bEnterTickLoop == false)
1061   Вызывает UE_LOGF(LogIoStoreOnDemand, Verbose, "I/O store already ticking")
1062   Завершает вызов без значения
1065 Если (FPlatformProcess::SupportsMultithreading() && GIOThreadPool != nullptr)
1067   Записывает в TickFuture значение AsyncPool(*GIOThreadPool, [this] { TickLoop(); }, nullptr, EQueuedWorkPriority::Low)
1069 Иначе
1071   Вызывает TickLoop()
```

<a id="sym-1425312"></a>

## UE::IoStore::FOnDemandIoStore::TryEnterTickLoop::__anonf7419d240a02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1067 · function

```
UE::IoStore::FOnDemandIoStore::TryEnterTickLoop::__anonf7419d240a02
```

Лямбда AST · строки 1067–1067

```
1067 Захват лямбды — [this]
1067 Вызывает TickLoop()
```

<a id="sym-1425313"></a>

## UE::IoStore::FOnDemandIoStore::TickLoop

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1075 · function

```
void UE::IoStore::FOnDemandIoStore::TickLoop()
```

AST с фрагментами · строки 1075–1095

```
1077 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/OnDemandIoStore"))
1078 Операция — ON_SCOPE_EXIT { UE_LOGF(LogIoStoreOnDemand, Verbose, "Exiting I/O store tick loop"); }
1080 Вызывает UE_LOGF(LogIoStoreOnDemand, Verbose, "Entering I/O store tick loop")
1081 Цикл — for (;;)
1083   Объявляет — const bool bTicked = Tick();
1084   Если (bTicked == false)
1086     Объявляет — UE::TUniqueLock Lock(RequestMutex);
1087     Если (bTickRequested == false)
1089       Записывает в bTicking значение false
1090       Выходит из ближайшего цикла или switch — break;
1092     Записывает в bTickRequested значение false
```

<a id="sym-1425314"></a>

## UE::IoStore::FOnDemandIoStore::Tick

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1097 · function

```
bool UE::IoStore::FOnDemandIoStore::Tick()
```

AST · строки 1097–1127

```
1099 Объявляет — TArray<FSharedMountRequest> LocalMountRequests;
1101 Объявляет — UE::TUniqueLock Lock(RequestMutex);
1102 Записывает в LocalMountRequests значение MountRequests
1105 Объявляет — bool bTicked = LocalMountRequests.IsEmpty() == false;
1108 Перебор — for (FSharedMountRequest& Request : LocalMountRequests)
1110   Объявляет — FIoStatus MountStatus = ProcessMountRequest(*Request);
1113   Объявляет — UE::TUniqueLock Lock(RequestMutex);
1114   Вызывает MountRequests.Remove(Request)
1117   Вызывает CompleteMountRequest(*Request, FOnDemandMountResult { .MountId = MoveTemp(Request->Args.MountId), .Status = MoveTemp(MountStatus), .DurationInSeconds = Request->DurationInSeconds })
1126 Возвращает bTicked
```

<a id="sym-1425315"></a>

## UE::IoStore::FOnDemandIoStore::EnqueueMountRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1129 · function

```
void UE::IoStore::FOnDemandIoStore::EnqueueMountRequest(FOnDemandMountArgs && Args,FOnDemandMountCompleted && OnCompleted)
```

AST · строки 1129–1141

```
1131 Объявляет — FSharedMountRequest MountRequest = MakeShared<FMountRequest>();
1132 Записывает в MountRequest->Args значение MoveTemp(Args)
1133 Записывает в MountRequest->OnCompleted значение MoveTemp(OnCompleted)
1136 Объявляет — UE::TUniqueLock Lock(RequestMutex);
1137 Вызывает MountRequests.Add(MoveTemp(MountRequest))
1140 Вызывает TryEnterTickLoop()
```

<a id="sym-1425316"></a>

## UE::IoStore::FOnDemandIoStore::ProcessMountRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1143 · function

```
FIoStatus UE::IoStore::FOnDemandIoStore::ProcessMountRequest(FMountRequest & MountRequest)
```

AST с фрагментами · строки 1143–1298

```
1145 Вызывает UE_LOGF(LogIoStoreOnDemand, Verbose, "Processing mount request, MountId='%ls'", *MountRequest.Args.MountId)
1147 Объявляет — bool bWasLoaded = false;
1148 Если (FIoStatus CertStatus = LoadDefaultHttpCertificates(bWasLoaded); CertStatus.IsOk() == false)
1150   Если (bWasLoaded)
1152     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to load certificates, reason '%ls'", *CertStatus.ToString())
1156 Объявляет — const double StartTime = FPlatformTime::Seconds();
1157 Операция — ON_SCOPE_EXIT { MountRequest.DurationInSeconds = FPlatformTime::Seconds() - StartTime; }
1162 Объявляет — FOnDemandMountArgs& Args = MountRequest.Args;
1164 Если (Args.MountId.IsEmpty())
1166   Записывает в Args.MountId значение Args.FilePath
1167   Если (Args.MountId.IsEmpty())
1169     Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid mount ID"))
1173 Если (Args.FilePath.IsEmpty())
1175   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid TOC file path"))
1178 Объявляет — EIoErrorCode MountResult = EIoErrorCode::Ok;
1179 Объявляет — TArray<FIoContainerId> ExistingContainers;
1183 Объявляет — UE::TUniqueLock Lock(ContainerMutex);
1184 Перебор — for (const FSharedOnDemandContainer& Container : Containers)
1186   Если (Container->MountId != Args.MountId)
1188     Переходит к следующей итерации — continue;
1191   Вызывает ExistingContainers.Add(Container->ContainerId())
1193   Если (EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::PendingEncryptionKey))
1195     Записывает в MountResult значение EIoErrorCode::PendingEncryptionKey
1198   Если (EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::PendingHostGroup))
1200     Записывает в MountResult значение EIoErrorCode::PendingHostGroup
1205 Объявляет — TArray<FSharedOnDemandContainer> RequestedContainers;
1206 Если (FIoStatus Status = CreateContainersFromToc(Args, ExistingContainers, RequestedContainers); !Status.IsOk())
1208   Возвращает Status
1212 Вызывает RequestedContainers.SetNum(Algo::RemoveIf( RequestedContainers, [](const FSharedOnDemandContainer& Container) { if (EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::StreamOnDemand) && !IsIasEnabled()) { UE_LOGF(LogIoStoreOnDemand, Log, "Skipping container '%ls', streaming containers disabled", *Container->Name()); return true; } return false; }))
1224 Перебор — for (FSharedOnDemandContainer& Container : RequestedContainers)
1226   Если (EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::StreamOnDemand | EOnDemandContainerFlags::InstallOnDemand) == false)
1228     Возвращает FIoStatusBuilder(EIoErrorCode::InvalidParameter) << TEXT("Does not have either a 'StreamOnDemand' or 'InstallOnDemand' EOnDemandContainerFlags flag")
1231   Если (EnumHasAnyFlags(Args.Options, EOnDemandMountOptions::WithSoftReferences))
1233     Вызывает EnumAddFlags(Container->Flags, EOnDemandContainerFlags::WithSoftReferences)
1236   Если (const FIoStatus Status = SetupHostGroup(Container, Args); !Status.IsOk())
1238     Если (Status.GetErrorCode() == EIoErrorCode::PendingHostGroup)
1240       Вызывает EnumAddFlags(Container->Flags, EOnDemandContainerFlags::PendingHostGroup)
1241       Записывает в MountResult значение EIoErrorCode::PendingHostGroup
1242       Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Deferring container '%ls' until host group '%ls' becomes available", *Container->Name(), *Container->HostGroupName.ToString())
1245     Иначе
1247       Возвращает Status
1251   Если (EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::Encrypted) && Container->EncryptionKey.IsValid() == false)
1254     Если (FEncryptionKeyManager::Get().TryGetKey(Container->EncryptionKeyGuid(), Container->EncryptionKey) == false)
1256       Вызывает EnumAddFlags(Container->Flags, EOnDemandContainerFlags::PendingEncryptionKey)
1257       Записывает в MountResult значение EIoErrorCode::PendingEncryptionKey
1258       Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Deferring container '%ls' until encryption key '%ls' becomes available", *Container->Name(), *LexToString(Container->EncryptionKeyGuid()))
1264   Если (EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::PendingEncryptionKey) == false)
1266     Объявляет — FIoBuffer ContainerHeaderChunk = MoveTemp(Container->ContainerHeaderChunk);
1267     Объявляет — TIoStatusOr<FSharedContainerHeader> Header = Private::DeserializeContainerHeader(Container, ContainerHeaderChunk.GetView());
1268     Если (Header.IsOk())
1270       Записывает в Container->Header значение Header.ConsumeValueOrDie()
1272     Иначе
1274       Возвращает Header.Status()
1278   Если (EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::PendingEncryptionKey | EOnDemandContainerFlags::PendingHostGroup))
1280     Переходит к следующей итерации — continue;
1283   Вызывает Private::LogMounted(Container)
1284   Вызывает EnumAddFlags(Container->Flags, EOnDemandContainerFlags::Mounted)
1288 Объявляет — UE::TUniqueLock Lock(ContainerMutex);
1289 Вызывает Containers.Append(MoveTemp(RequestedContainers))
1292 Если (ensureMsgf(PackageStoreBackend, TEXT("PackageStoreBackend is null, is this a prefork server?")))
1294   Вызывает PackageStoreBackend->NeedsUpdate()
1297 Возвращает MountResult
```

<a id="sym-1425317"></a>

## UE::IoStore::FOnDemandIoStore::ProcessMountRequest::__anonf7419d240b02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1214 · function

```
UE::IoStore::FOnDemandIoStore::ProcessMountRequest::__anonf7419d240b02(const FSharedOnDemandContainer& Container)
```

Лямбда AST · строки 1214–1221

```
1213 Захват лямбды — []
1215 Если (EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::StreamOnDemand) && !IsIasEnabled())
1217   Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Skipping container '%ls', streaming containers disabled", *Container->Name())
1218   Возвращает true
1220 Возвращает false
```

<a id="sym-1425318"></a>

## UE::IoStore::FOnDemandIoStore::CompleteMountRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1300 · function

```
void UE::IoStore::FOnDemandIoStore::CompleteMountRequest(FMountRequest & Request,FOnDemandMountResult && MountResult)
```

AST · строки 1300–1321

```
1302 Если (!Request.OnCompleted)
1304   Завершает вызов без значения
1307 Если (EnumHasAnyFlags(Request.Args.Options, EOnDemandMountOptions::CallbackOnGameThread))
1309   Вызывает ExecuteOnGameThread( UE_SOURCE_LOCATION, [OnCompleted = MoveTemp(Request.OnCompleted), MountResult = MoveTemp(MountResult)]() mutable { OnCompleted(MoveTemp(MountResult)); })
1316 Иначе
1318   Объявляет — FOnDemandMountCompleted OnCompleted = MoveTemp(Request.OnCompleted);
1319   Вызывает OnCompleted(MoveTemp(MountResult))
```

<a id="sym-1425319"></a>

## UE::IoStore::FOnDemandIoStore::CompleteMountRequest::__anonf7419d240c02

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1312 · function

```
UE::IoStore::FOnDemandIoStore::CompleteMountRequest::__anonf7419d240c02()
```

Лямбда AST · строки 1312–1314

```
1311 Захват лямбды — [OnCompleted = MoveTemp(Request.OnCompleted), MountResult = MoveTemp(MountResult)]
1313 Вызывает OnCompleted(MoveTemp(MountResult))
```

<a id="sym-1425320"></a>

## UE::IoStore::FOnDemandIoStore::OnEncryptionKeyAdded

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1323 · function

```
void UE::IoStore::FOnDemandIoStore::OnEncryptionKeyAdded(const FGuid & Id,const FAES::FAESKey & Key)
```

AST · строки 1323–1368

```
1325 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandIoStore::OnEncryptionKeyAdded)
1327 Объявляет — TUniqueLock Lock(ContainerMutex);
1329 Объявляет — bool bAddedContainerHeaders = false;
1331 Перебор — for (FSharedOnDemandContainer& Container : Containers)
1333   Если (EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::PendingEncryptionKey) == false)
1335     Переходит к следующей итерации — continue;
1338   Если (FEncryptionKeyManager::Get().TryGetKey(Container->EncryptionKeyGuid(), Container->EncryptionKey) == false)
1340     Переходит к следующей итерации — continue;
1343   Вызывает Private::LogMounted(Container)
1344   Вызывает EnumRemoveFlags(Container->Flags, EOnDemandContainerFlags::PendingEncryptionKey)
1345   Вызывает EnumAddFlags(Container->Flags, EOnDemandContainerFlags::Mounted)
1348   Объявляет — FIoBuffer ContainerHeaderChunk = MoveTemp(Container->ContainerHeaderChunk);
1349   Объявляет — TIoStatusOr<FSharedContainerHeader> Header = Private::DeserializeContainerHeader(Container, ContainerHeaderChunk.GetView());
1350   Если (Header.IsOk())
1352     Записывает в Container->Header значение Header.ConsumeValueOrDie()
1353     Записывает в bAddedContainerHeaders значение true
1355   Иначе
1357     Вызывает EnumRemoveFlags(Container->Flags, EOnDemandContainerFlags::Mounted)
1358     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to deserialize header when mounting container '%ls', Entries=%d, Flags='%ls'", *Container->Name(), Container->ChunkEntries.Num(), *LexToString(Container->Flags))
1364 Если (bAddedContainerHeaders && ensureMsgf(PackageStoreBackend, TEXT("PackageStoreBackend is null, is this a prefork server?")))
1366   Вызывает PackageStoreBackend->NeedsUpdate()
```

<a id="sym-1425321"></a>

## UE::IoStore::FOnDemandIoStore::OnHostGroupRegistered

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1370 · function

```
void UE::IoStore::FOnDemandIoStore::OnHostGroupRegistered(const FName & HostGroup)
```

AST · строки 1370–1384

```
1372 Объявляет — TUniqueLock Lock(ContainerMutex);
1373 Перебор — for (FSharedOnDemandContainer& Container : Containers)
1375   Если (!EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::PendingHostGroup) || Container->HostGroupName != HostGroup)
1377     Переходит к следующей итерации — continue;
1380   Вызывает Private::LogMounted(Container)
1381   Вызывает EnumRemoveFlags(Container->Flags, EOnDemandContainerFlags::PendingHostGroup)
1382   Вызывает EnumAddFlags(Container->Flags, EOnDemandContainerFlags::Mounted)
```

<a id="sym-1425322"></a>

## UE::IoStore::FOnDemandIoStore::CreateContainersFromToc

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1386 · function

```
FIoStatus UE::IoStore::FOnDemandIoStore::CreateContainersFromToc(FOnDemandMountArgs & MountArgs,TConstArrayView<FIoContainerId> Existing,TArray<FSharedOnDemandContainer> & Out)
```

AST · строки 1386–1494

```
1391 Объявляет — using namespace UE::IoStore::Serialization;
1392 Объявляет — using namespace UE::IoStore::Serialization::V2;
1394 Вызывает check(!MountArgs.MountId.IsEmpty())
1395 Вызывает check(!MountArgs.FilePath.IsEmpty())
1397 Объявляет — const static FName AssetClassName("OnDemandIoStore");
1398 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/OnDemandIoStore"))
1399 Вызывает LLM_TAGSET_SCOPE(FName(MountArgs.MountId), ELLMTagSet::Assets)
1400 Вызывает LLM_TAGSET_SCOPE(AssetClassName, ELLMTagSet::AssetClasses)
1401 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(FName(MountArgs.MountId), AssetClassName, FName(MountArgs.FilePath))
1403 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Loading TOC from file '%ls'", *MountArgs.FilePath)
1404 Объявляет — TIoStatusOr<FOnDemandTocReader> MaybeReader = FOnDemandTocReader::Read(*MountArgs.FilePath);
1405 Если (MaybeReader.IsOk() == false)
1407   Возвращает MaybeReader.Status()
1410 Объявляет — FOnDemandTocReader Reader = MaybeReader.ConsumeValueOrDie();
1412 Объявляет — const FStringView TocPath = FPathViews::GetExtension(MountArgs.TocRelativeUrl).IsEmpty() ? MountArgs.TocRelativeUrl : FPathViews::GetPath(MountArgs.TocRelativeUrl);
1416 Объявляет — TStringBuilder<128> Sb;
1417 Объявляет — FStringView ChunksDirectory;
1419 Если (TocPath.IsEmpty() == false)
1421   Вызывает FPathViews::Append(Sb, TocPath)
1423 Иначе
1425   Вызывает FPathViews::Append(Sb, FString(Reader.ChunksDirectory()))
1427 Вызывает FPathViews::Append(Sb, TEXT("chunks"))
1429 Записывает в ChunksDirectory значение Sb
1430 Если (ChunksDirectory.StartsWith('/'))
1432   Вызывает ChunksDirectory.RemovePrefix(1)
1434 Если (ChunksDirectory.EndsWith('/'))
1436   Вызывает ChunksDirectory.RemoveSuffix(1)
1440 Перебор — for (const FOnDemandContainerEntry& ContainerEntry : Reader.Containers())
1442   Если (Existing.Contains(ContainerEntry.ContainerId))
1444     Переходит к следующей итерации — continue;
1447   Объявляет — FSharedOnDemandContainer Container = MakeShared<FOnDemandContainer>();
1448   Объявляет — EOnDemandTocReaderOptions Options = GIaxMemoryMapTocEnabled ? EOnDemandTocReaderOptions::MemoryMap : EOnDemandTocReaderOptions::None;
1449   Объявляет — TIoStatusOr<FOnDemandContainerTocView> MaybeView = Reader.ReadContainer(ContainerEntry, Container->Storage, Options);
1451   Если (MaybeView.IsOk() == false)
1453     Возвращает MaybeView.Status()
1456   Записывает в Container->MountId значение MountArgs.MountId
1457   Объявляет — FOnDemandContainerTocView View = MaybeView.ConsumeValueOrDie();
1458   Записывает в Container->HeaderView значение View.Header
1459   Записывает в Container->ContainerHeaderChunk значение MoveTemp(View.ContainerHeaderChunk)
1460   Записывает в Container->PartitionEntries значение View.PartitionEntries
1461   Записывает в Container->ChunkIds значение View.ChunkIds
1462   Записывает в Container->ChunkEntries значение View.ChunkEntries
1463   Записывает в Container->BlockSizes значение View.BlockSizes
1464   Записывает в Container->BlockHashes значение View.BlockHashes
1465   Записывает в Container->TagSets значение View.TagSets
1466   Записывает в Container->TagSetIndices значение View.TagSetIndices
1467   Записывает в Container->RelativeUrl значение UE::FIoRelativeUrl::From(FAnsiString(ChunksDirectory))
1468   Записывает в Container->CompressionFormat значение FName(FString(Reader.CompressionFormat()))
1469   Записывает в Container->HostGroupName значение FName(Reader.HostGroupName())
1471   Если (EnumHasAnyFlags(View.Header.FileContainerFlags(), EIoContainerFlags::Encrypted))
1473     Вызывает EnumAddFlags(Container->Flags, EOnDemandContainerFlags::Encrypted)
1475   Если (EnumHasAnyFlags(View.Header.ContainerFlags(), EOnDemandContainerEntryFlags::InstallOnDemand))
1477     Вызывает EnumAddFlags(Container->Flags, EOnDemandContainerFlags::InstallOnDemand)
1479   Иначе
1479     Если (EnumHasAnyFlags(View.Header.ContainerFlags(), EOnDemandContainerEntryFlags::StreamOnDemand))
1481       Вызывает EnumAddFlags(Container->Flags, EOnDemandContainerFlags::StreamOnDemand)
1484   Вызывает check(Algo::IsSorted(Container->ChunkIds))
1487   Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
1488   Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
1489   Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
1490   Вызывает Out.Add(MoveTemp(Container))
1493 Возвращает FIoStatus::Ok
```

<a id="sym-1425323"></a>

## UE::IoStore::FOnDemandIoStore::SetupHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1496 · function

```
FIoStatus UE::IoStore::FOnDemandIoStore::SetupHostGroup(const FSharedOnDemandContainer & Container,const FOnDemandMountArgs & MountArgs)
```

AST · строки 1496–1523

```
1498 Если (Container->HostGroupName.IsNone())
1500   Записывает в Container->HostGroupName значение MountArgs.HostGroupName.IsNone() ? FOnDemandHostGroup::DefaultName : MountArgs.HostGroupName
1504 Иначе
1504   Если (!MountArgs.HostGroupName.IsNone() && MountArgs.HostGroupName != Container->HostGroupName)
1506     Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Overriding container host group '%ls' with '%ls' from mount option", *Container->HostGroupName.ToString(), *MountArgs.HostGroupName.ToString())
1508     Записывает в Container->HostGroupName значение MountArgs.HostGroupName
1511 Если (FHttpIoDispatcher::IsHostGroupRegistered(Container->HostGroupName))
1513   Вызывает FHostGroupManager::Get().TrySetTestPath(Container->HostGroupName, Container->GetTestUrl())
1514   Возвращает FIoStatus::Ok
1517 Если (MountArgs.HostGroup.IsEmpty() == false)
1519   Возвращает FHttpIoDispatcher::RegisterHostGroup(Container->HostGroupName, MountArgs.HostGroup.Hosts(), Container->GetTestUrl())
1522 Возвращает FIoStatus(EIoErrorCode::PendingHostGroup)
```

<a id="sym-1425324"></a>

## UE::IoStore::FOnDemandIoStore::GetContainers

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1525 · function

```
TArray<FSharedOnDemandContainer> UE::IoStore::FOnDemandIoStore::GetContainers(EOnDemandContainerFlags ContainerFlags) const
```

AST · строки 1525–1541

```
1527 Объявляет — TArray<FSharedOnDemandContainer> Out;
1528 Вызывает Out.Reserve(Containers.Num())
1530 Объявляет — UE::TUniqueLock Lock(ContainerMutex);
1531 Перебор — for (const FSharedOnDemandContainer& Container : Containers)
1533   Если (ContainerFlags == EOnDemandContainerFlags::None || Container->HasAllFlags(ContainerFlags))
1535     Вызывает Out.Add(Container)
1540 Возвращает Out
```

<a id="sym-1425325"></a>

## UE::IoStore::FOnDemandIoStore::FlushLastAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1543 · function

```
void UE::IoStore::FOnDemandIoStore::FlushLastAccess(FOnDemandFlushLastAccessArgs && Args,FOnDemandFlushLastAccessCompleted && OnCompleted)
```

AST · строки 1543–1547

```
1545 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/OnDemandIoStore"))
1546 Вызывает Installer->EnqueueFlushLastAccessRequest(MoveTemp(Args), MoveTemp(OnCompleted))
```

<a id="sym-1425326"></a>

## UE::IoStore::FOnDemandIoStore::GetContainersForInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1549 · function

```
FIoStatus UE::IoStore::FOnDemandIoStore::GetContainersForInstall(FStringView MountId,TSet<FSharedOnDemandContainer> & OutContainersForInstallation) const
```

AST · строки 1549–1586

```
1553 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandIoStore::GetContainersForInstall)
1555 Объявляет — UE::TUniqueLock Lock(ContainerMutex);
1557 Вызывает OutContainersForInstallation.Reserve(Containers.Num())
1558 Перебор — for (const FSharedOnDemandContainer& Container : Containers)
1560   Если (Container->HasAnyFlags(EOnDemandContainerFlags::InstallOnDemand) == false)
1562     Переходит к следующей итерации — continue;
1565   Если (Container->HasAnyFlags(EOnDemandContainerFlags::PendingEncryptionKey))
1567     Вызывает check(Container->HasAnyFlags(EOnDemandContainerFlags::Mounted) == false)
1568     Если (MountId == Container->MountId)
1570       Вызывает check(EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::Mounted) == false)
1571       Объявляет — FIoStatus Status = FIoStatusBuilder(EIoErrorCode::PendingEncryptionKey) << TEXT("Trying to install content from encrypted container '") << Container->Name() << TEXT("'");
1575       Возвращает Status
1578     Переходит к следующей итерации — continue;
1581   Вызывает check(Container->HasAnyFlags(EOnDemandContainerFlags::Mounted))
1582   Вызывает OutContainersForInstallation.Add(Container)
1585 Возвращает FIoStatus::Ok
```

<a id="sym-1425327"></a>

## UE::IoStore::FOnDemandIoStore::GetContainersAndPackagesForInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1588 · function

```
FIoStatus UE::IoStore::FOnDemandIoStore::GetContainersAndPackagesForInstall(FStringView MountId,const TArray<FString> & TagSets,const TArray<FPackageId> & PackageIds,TSet<FSharedOnDemandContainer> & OutContainersForInstallation,TSet<FPackageId> & OutPackageIdsToInstall) const
```

AST с фрагментами · строки 1588–1669

```
1595 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandIoStore::GetContainersAndPackagesForInstall)
1597 Вызывает OutContainersForInstallation.Reset()
1598 Если (FIoStatus Status = GetContainersForInstall(MountId, OutContainersForInstallation); Status.IsOk() == false)
1601   Возвращает Status
1605 Если (MountId.IsEmpty() && TagSets.IsEmpty() && PackageIds.IsEmpty())
1607   Вызывает OutContainersForInstallation.Reset()
1608   Объявляет — FIoStatus Status = FIoStatusBuilder(EIoErrorCode::InvalidCode) << TEXT("Trying to install content from all mounted containers");
1610   Возвращает Status
1613 Объявляет — const bool bInstallAllPackages = TagSets.IsEmpty() && PackageIds.IsEmpty();
1614 Если (bInstallAllPackages)
1616   Вызывает check(MountId.IsEmpty() == false)
1617   Перебор — for (const FSharedOnDemandContainer& Container : OutContainersForInstallation)
1619     Если (Container->Header.IsValid() == false || MountId != Container->MountId)
1621       Переходит к следующей итерации — continue;
1623     Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Installing all %d package(s) from container '%ls'", Container->ChunkIds.Num(), *Container->UniqueName())
1626     Вызывает OutPackageIdsToInstall.Append(Container->Header->PackageIds)
1629   Возвращает FIoStatus::Ok
1633 Перебор — for (const FSharedOnDemandContainer& Container : OutContainersForInstallation)
1635   Если (Container->Header.IsValid() == false || (!MountId.IsEmpty() && MountId != Container->MountId))
1637     Переходит к следующей итерации — continue;
1640   Перебор — for (const FString& Tag : TagSets)
1642     Объявляет — const int32 NumBeforeTag = OutPackageIdsToInstall.Num();
1643     Перебор — for (const FOnDemandTagSet& TagSet : Container->TagSets)
1646       Объявляет — const FString TagSetTag = FString(Container->HeaderView.GetString(TagSet.Tag));
1647       Если (TagSetTag == Tag)
1649         Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Installing %u package(s) with tag '%ls' from container '%ls'", TagSet.Count, *Tag, *Container->UniqueName())
1652         Вызывает OutPackageIdsToInstall.Reserve(TagSet.Count)
1653         Объявляет — TConstArrayView<uint32> PackageIndicies = Container->TagSetIndices.Mid(TagSet.Offset, TagSet.Count);
1654         Перебор — for (const uint32 PackageIndex : PackageIndicies)
1656           Объявляет — const FPackageId PackageId = Container->Header->PackageIds[IntCastChecked<int32>(PackageIndex)];
1657           Вызывает OutPackageIdsToInstall.Add(PackageId)
1661     Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Installing total %d package(s) with tag '%ls'", OutPackageIdsToInstall.Num() - NumBeforeTag, *Tag)
1666 Вызывает OutPackageIdsToInstall.Append(PackageIds)
1668 Возвращает FIoStatus::Ok
```

<a id="sym-1425328"></a>

## UE::IoStore::FOnDemandIoStore::ReleaseContent

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1671 · function

```
void UE::IoStore::FOnDemandIoStore::ReleaseContent(FOnDemandInternalContentHandle & ContentHandle)
```

AST · строки 1671–1687

```
1673 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/OnDemandIoStore"))
1674 Вызывает UE_LOGF(LogIoStoreOnDemand, Verbose, "Releasing content handle, %ls", *LexToString(ContentHandle))
1676 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1677   Если (FOnDemandContentInstallReplayRecorder* Recorder = FOnDemandContentInstallReplayRecorder::Get())
1679     Вызывает Recorder->RecordContentHandleDestroyed(ContentHandle.HandleId())
1683 Если (Installer.IsValid())
1685   Вызывает Installer->ScheduleReleaseContentRequestTask(ContentHandle.HandleId())
```

<a id="sym-1425329"></a>

## UE::IoStore::FOnDemandIoStore::GetReferencedContent

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1689 · function

```
void UE::IoStore::FOnDemandIoStore::GetReferencedContent(TArray<FSharedOnDemandContainer> & OutContainers,TArray<TBitArray<>> & OutChunkEntryIndices,bool bPackageStore)
```

AST · строки 1689–1725

```
1691 Объявляет — UE::TUniqueLock Lock(ContainerMutex);
1692 Перебор — for (FSharedOnDemandContainer& Container : Containers)
1694   Если (EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::StreamOnDemand) && !IsPackageStreamingEnabled())
1696     Переходит к следующей итерации — continue;
1699   Если (Container->HasAnyFlags(EOnDemandContainerFlags::PendingEncryptionKey))
1701     Переходит к следующей итерации — continue;
1704   Если (bPackageStore && Container->Header.IsValid() == false)
1707     Переходит к следующей итерации — continue;
1710   Объявляет — TUniqueLock RefsLock(Container->ReferencesMutex);
1712   Объявляет — TBitArray<> Indices = Container->GetReferencedChunkEntries();
1713   Если (Indices.IsEmpty() && bPackageStore)
1716     Вызывает Indices.SetNum(Container->ChunkEntries.Num(), false)
1719   Если (Indices.IsEmpty() == false)
1721     Вызывает OutContainers.Add(Container)
1722     Вызывает OutChunkEntryIndices.Add(MoveTemp(Indices))
```

<a id="sym-1425330"></a>

## UE::IoStore::FOnDemandIoStore::GetReferencedContent

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1727 · function

```
TBitArray<> UE::IoStore::FOnDemandIoStore::GetReferencedContent(const FSharedOnDemandContainer & Container)
```

AST · строки 1727–1731

```
1729 Объявляет — TUniqueLock RefsLock(Container->ReferencesMutex);
1730 Возвращает Container->GetReferencedChunkEntries()
```

<a id="sym-1425331"></a>

## UE::IoStore::FOnDemandIoStore::GetReferencedContentByHandle

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1733 · function

```
void UE::IoStore::FOnDemandIoStore::GetReferencedContentByHandle(TMap<FOnDemandWeakContentHandle,TArray<FOnDemandContainerChunkEntryReferences>> & OutReferencesByHandle) const
```

AST · строки 1733–1756

```
1735 Объявляет — UE::TUniqueLock Lock(ContainerMutex);
1736 Перебор — for (const FSharedOnDemandContainer& Container : Containers)
1738   Объявляет — TUniqueLock RefsLock(Container->ReferencesMutex);
1739   Перебор — for (const FOnDemandChunkEntryReferences& Refs : Container->ChunkEntryReferences)
1741     Объявляет — FOnDemandWeakContentHandle WeakHandle = FOnDemandWeakContentHandle::FromUnsafeHandle(Refs.ContentHandleId);
1742     Если (WeakHandle.IsValid() == false)
1744       Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Found invalid content handle in container '%ls'", *Container->Name())
1745       Переходит к следующей итерации — continue;
1748     Объявляет — TArray<FOnDemandContainerChunkEntryReferences>& Entries = OutReferencesByHandle.FindOrAdd(WeakHandle);
1749     Вызывает Entries.Add(FOnDemandContainerChunkEntryReferences { .Container = Container, .Indices = Refs.Indices })
```

<a id="sym-1425332"></a>

## UE::IoStore::FOnDemandIoStore::CancelInstallRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1758 · function

```
void UE::IoStore::FOnDemandIoStore::CancelInstallRequest(FSharedInternalInstallRequest InstallRequest)
```

AST · строки 1758–1762

```
1760 Вызывает check(InstallRequest.IsValid())
1761 Вызывает Installer->CancelInstallRequest(InstallRequest)
```

<a id="sym-1425333"></a>

## UE::IoStore::FOnDemandIoStore::UpdateInstallRequestPriority

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1764 · function

```
void UE::IoStore::FOnDemandIoStore::UpdateInstallRequestPriority(FSharedInternalInstallRequest InstallRequest,int32 NewPriority)
```

Передаёт управление Installer->UpdateInstallRequestPriority с аргументами InstallRequest, NewPriority. Сам вызов записан как отдельная инструкция.

AST · строки 1764–1767

```
1766 Вызывает Installer->UpdateInstallRequestPriority(InstallRequest, NewPriority)
```

<a id="sym-1425334"></a>

## UE::IoStore::FOnDemandIoStore::GetCacheUsage

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1769 · function

```
FOnDemandCacheUsage UE::IoStore::FOnDemandIoStore::GetCacheUsage(const FOnDemandGetCacheUsageArgs & Args) const
```

AST · строки 1769–1832

```
1771 Объявляет — FOnDemandCacheUsage CacheUsage;
1773 Если (InstallCache.IsValid())
1775   Записывает в CacheUsage.InstallCache значение InstallCache->GetCacheUsage()
1777   Если (EnumHasAnyFlags(Args.Options, EOnDemandGetCacheUsageOptions::DumpHandlesToLog | EOnDemandGetCacheUsageOptions::DumpHandlesToResults))
1779     Объявляет — TMap<FOnDemandWeakContentHandle, TArray<FOnDemandContainerChunkEntryReferences>> RefsByHandle;
1780     Вызывает GetReferencedContentByHandle(RefsByHandle)
1782     Если (EnumHasAnyFlags(Args.Options, EOnDemandGetCacheUsageOptions::DumpHandlesToResults))
1784       Вызывает CacheUsage.InstallCache.ReferencedBytesByHandle.Reserve(RefsByHandle.Num())
1787     Перебор — for (const TPair<FOnDemandWeakContentHandle, TArray<FOnDemandContainerChunkEntryReferences>>& Kv : RefsByHandle)
1789       Объявляет — const FOnDemandWeakContentHandle& WeakHandle = Kv.Key;
1790       Объявляет — const TArray<FOnDemandContainerChunkEntryReferences>& ContainerReferences = Kv.Value;
1792       Объявляет — uint64 ReferencedBytesByHandle = 0;
1793       Перебор — for (const FOnDemandContainerChunkEntryReferences& Refs : ContainerReferences)
1795         Перебор — for (int32 EntryIndex = 0; const FOnDemandChunkEntry & ChunkEntry : Refs.Container->ChunkEntries)
1797           Если (Refs.Indices[EntryIndex])
1799             Обновляет ReferencedBytesByHandle операцией += с ChunkEntry.GetDiskSize()
1801           Операция — EntryIndex++
1805       Если (ReferencedBytesByHandle > 0)
1807         Если (EnumHasAnyFlags(Args.Options, EOnDemandGetCacheUsageOptions::DumpHandlesToLog))
1809           Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "HandleId=0x%llX, DebugName='%ls', ReferencedBytes=%.2lf KiB", WeakHandle.HandleId, *WeakHandle.DebugName, double(ReferencedBytesByHandle) / 1024.0)
1813         Если (EnumHasAnyFlags(Args.Options, EOnDemandGetCacheUsageOptions::DumpHandlesToResults))
1815           Вызывает CacheUsage.InstallCache.ReferencedBytesByHandle.Add( FOnDemandInstallHandleCacheUsage { .HandleId = WeakHandle.HandleId, .DebugName = WeakHandle.DebugName, .ReferencedBytes = ReferencedBytesByHandle } )
1829 Вызывает FOnDemandIoBackendStats::Get()->GetIasCacheStats(CacheUsage.StreamingCache.TotalSize, CacheUsage.StreamingCache.MaxSize)
1831 Возвращает CacheUsage
```

<a id="sym-1425335"></a>

## UE::IoStore::FOnDemandIoStore::DumpMountedContainersToLog

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1834 · function

```
void UE::IoStore::FOnDemandIoStore::DumpMountedContainersToLog() const
```

AST · строки 1834–1894

```
1836 Объявляет — TStringBuilder<128> FlagsSb;
1838 Объявляет — TUniqueLock Lock(ContainerMutex);
1840 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Containers:")
1841 Перебор — for (const FSharedOnDemandContainer& Container : Containers)
1843   Вызывает FlagsSb.Reset()
1844   Объявляет — bool bFirst = true;
1846   Если (EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::StreamOnDemand))
1848     Операция — FlagsSb << TEXT("StreamOnDemand")
1849     Записывает в bFirst значение false
1851   Если (EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::InstallOnDemand))
1853     Если (!bFirst)
1855       Операция — FlagsSb << TEXT(", ")
1858     Операция — FlagsSb << TEXT("InstallOnDemand")
1859     Записывает в bFirst значение false
1861   Если (EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::Mounted))
1863     Если (!bFirst)
1865       Операция — FlagsSb << TEXT(", ")
1868     Операция — FlagsSb << TEXT("Mounted")
1869     Записывает в bFirst значение false
1871   Если (EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::PendingEncryptionKey))
1873     Если (!bFirst)
1875       Операция — FlagsSb << TEXT(", ")
1878     Операция — FlagsSb << TEXT("PendingEncryptionKey")
1879     Записывает в bFirst значение false
1881   Если (EnumHasAnyFlags(Container->Flags, EOnDemandContainerFlags::PendingHostGroup))
1883     Если (!bFirst)
1885       Операция — FlagsSb << TEXT(", ")
1888     Операция — FlagsSb << TEXT("PendingHostGroup")
1889     Записывает в bFirst значение false
1892   Вызывает UE_LOGFMT(LogIoStoreOnDemand, Display, "\t Container: {Name}, Flags: {Flags}", *Container->UniqueName(), FlagsSb)
```

<a id="sym-1425336"></a>

## UE::IoStore::FOnDemandIoStore::IsOnDemandStreamingEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1896 · function

```
bool UE::IoStore::FOnDemandIoStore::IsOnDemandStreamingEnabled() const
```

Возвращает результат HttpIoBackend.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1896–1899

```
1898 Возвращает HttpIoBackend.IsValid()
```

<a id="sym-1425337"></a>

## UE::IoStore::FOnDemandIoStore::SetStreamingOptions

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1901 · function

```
void UE::IoStore::FOnDemandIoStore::SetStreamingOptions(EOnDemandStreamingOptions Options)
```

AST · строки 1901–1908

```
1903 Записывает в StreamingOptions значение Options
1904 Если (HttpIoBackend.IsValid())
1906   Вызывает HttpIoBackend->SetOptionalBulkDataEnabled(EnumHasAnyFlags(Options, EOnDemandStreamingOptions::OptionalBulkDataDisabled) == false)
```

<a id="sym-1425338"></a>

## UE::IoStore::FOnDemandIoStore::GetHttpStats

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1910 · function

```
void UE::IoStore::FOnDemandIoStore::GetHttpStats(FOnDemandHttpStats & Out) const
```

Передаёт управление FHttpIoDispatcher::GetHttpStats с аргументами Out. Сам вызов записан как отдельная инструкция.

AST · строки 1910–1913

```
1912 Вызывает FHttpIoDispatcher::GetHttpStats(Out)
```

<a id="sym-1425339"></a>

## UE::IoStore::FOnDemandIoStore::ReportAnalytics

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1915 · function

```
void UE::IoStore::FOnDemandIoStore::ReportAnalytics(TArray<FAnalyticsEventAttribute> & OutAnalyticsArray) const
```

AST · строки 1915–1926

```
1917 Если (Installer.IsValid())
1919   Вызывает Installer->ReportAnalytics(OutAnalyticsArray)
1922 Если (HttpIoBackend.IsValid())
1924   Вызывает HttpIoBackend->ReportAnalytics(OutAnalyticsArray)
```

<a id="sym-1425340"></a>

## UE::IoStore::FOnDemandIoStore::StartAnalyticsRecording

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1928 · function

```
TUniquePtr<IAnalyticsRecording> UE::IoStore::FOnDemandIoStore::StartAnalyticsRecording() const
```

AST · строки 1928–1931

```
1930 Возвращает TUniquePtr<IAnalyticsRecording>()
```

<a id="sym-1425341"></a>

## UE::IoStore::FOnDemandIoStore::OnImmediateAnalytic

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1933 · function

```
void UE::IoStore::FOnDemandIoStore::OnImmediateAnalytic(FOnDemandImmediateAnalyticHandler EventHandler)
```

AST · строки 1933–1936

```
1935 Вызывает OnDemandSetImmediateAnalyticHandler(MoveTemp(EventHandler))
```

<a id="sym-1425342"></a>

## UE::IoStore::FOnDemandIoStore::SetDevelopmentExtension

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1938 · function

```
void UE::IoStore::FOnDemandIoStore::SetDevelopmentExtension(TSharedPtr<IOnDemandDevelopmentExtension> Ext)
```

Выполняет присваивание DevExt из Ext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1938–1941

```
1940 Записывает в DevExt значение Ext
```

<a id="sym-1425343"></a>

## UE::IoStore::FOnDemandIoStore::IsDevelopmentModeEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1943 · function

```
bool UE::IoStore::FOnDemandIoStore::IsDevelopmentModeEnabled() const
```

Возвращает результат IsDevModeEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1943–1946

```
1945 Возвращает IsDevModeEnabled()
```

<a id="sym-1425344"></a>

## operator <<

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1951 · function

```
FStringBuilderBase & operator <<(FStringBuilderBase & Sb,UE::IoStore::EOnDemandContainerFlags Flags)
```

Границы Ctags · строки 1951–1991

```
1953 Объявляет — using namespace UE::IoStore;
1955 Объявляет — static const TCHAR* Names[] { TEXT("None"), TEXT("PendingEncryptionKey"), TEXT("Mounted"), TEXT("StreamOnDemand"), TEXT("InstallOnDemand"), TEXT("Encrypted"), TEXT("WithSoftReferences"), TEXT("PendingHostGroup") };
1967 Если (Flags == EOnDemandContainerFlags::None)
1969   Операция — Sb << TEXT("None")
1970   Возвращает Sb
1973 Объявляет — constexpr uint32 BitCount = 1 + FMath::CountTrailingZeros( static_cast<std::underlying_type_t<EOnDemandContainerFlags>>(EOnDemandContainerFlags::Last));
1975 Операция — static_assert(UE_ARRAY_COUNT(Names) == BitCount + 1, "Please update names list");
1977 Цикл — for (int32 Idx = 0; Idx < BitCount; ++Idx)
1979   Объявляет — const EOnDemandContainerFlags FlagToTest = static_cast<EOnDemandContainerFlags>(1 << Idx);
1980   Если (EnumHasAnyFlags(Flags, FlagToTest))
1982     Если (Sb.Len())
1984       Операция — Sb << TEXT("|")
1986     Операция — Sb << Names[Idx + 1]
1990 Возвращает Sb
```

<a id="sym-1425345"></a>

## LexToString

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.cpp, строка 1993 · function

```
FString LexToString(UE::IoStore::EOnDemandContainerFlags Flags)
```

AST · строки 1993–1998

```
1995 Объявляет — TStringBuilder<128> Sb;
1996 Операция — Sb << Flags
1997 Возвращает FString::ConstructFromPtrSize(Sb.ToString(), Sb.Len())
```

<a id="sym-1425346"></a>

## UE::IoStore::IsDevModeEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 43 · prototype

```
bool UE::IoStore::IsDevModeEnabled()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425275)

<a id="sym-1425347"></a>

## UE::IoStore::IsPackageStreamingEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 44 · prototype

```
bool UE::IoStore::IsPackageStreamingEnabled()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425276)

<a id="sym-1425348"></a>

## UE::IoStore::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 59 · prototype

```
UE::IoStore::ENUM_CLASS_FLAGS(EOnDemandContainerFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1425349"></a>

## UE::IoStore::FOnDemandContainer::UniqueName

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 89 · prototype

```
FString UE::IoStore::FOnDemandContainer::UniqueName() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425283)

<a id="sym-1425350"></a>

## UE::IoStore::FOnDemandContainer::Name

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 90 · prototype

```
FString UE::IoStore::FOnDemandContainer::Name() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425363)

<a id="sym-1425351"></a>

## UE::IoStore::FOnDemandContainer::ContainerId

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 91 · function

```
FIoContainerId UE::IoStore::FOnDemandContainer::ContainerId() const
```

Возвращает результат HeaderView.ContainerId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает HeaderView.ContainerId()
```

<a id="sym-1425352"></a>

## UE::IoStore::FOnDemandContainer::EncryptionKeyGuid

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 92 · function

```
const FGuid & UE::IoStore::FOnDemandContainer::EncryptionKeyGuid() const
```

Возвращает результат HeaderView.EncryptionKeyGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92–92

```
92 Возвращает HeaderView.EncryptionKeyGuid()
```

<a id="sym-1425353"></a>

## UE::IoStore::FOnDemandContainer::BlockSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 93 · function

```
uint32 UE::IoStore::FOnDemandContainer::BlockSize() const
```

Возвращает результат HeaderView.BlockSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает HeaderView.BlockSize()
```

<a id="sym-1425354"></a>

## UE::IoStore::FOnDemandContainer::GetNumChunks

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 94 · prototype

```
int32 UE::IoStore::FOnDemandContainer::GetNumChunks() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425364)

<a id="sym-1425355"></a>

## UE::IoStore::FOnDemandContainer::FindChunkEntryIndex

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 95 · prototype

```
int32 UE::IoStore::FOnDemandContainer::FindChunkEntryIndex(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425365)

<a id="sym-1425356"></a>

## UE::IoStore::FOnDemandContainer::FindChunkEntry

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 96 · prototype

```
const FOnDemandChunkEntry * UE::IoStore::FOnDemandContainer::FindChunkEntry(const FIoChunkId & ChunkId,int32 * OutIndex=nullptr) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425366)

<a id="sym-1425357"></a>

## UE::IoStore::FOnDemandContainer::FindOrAddChunkEntryReferences

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 97 · prototype

```
FOnDemandChunkEntryReferences & UE::IoStore::FOnDemandContainer::FindOrAddChunkEntryReferences(const FOnDemandInternalContentHandle & ContentHandle)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425367)

<a id="sym-1425358"></a>

## UE::IoStore::FOnDemandContainer::GetReferencedChunkEntries

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 98 · prototype

```
TBitArray<> UE::IoStore::FOnDemandContainer::GetReferencedChunkEntries() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425368)

<a id="sym-1425359"></a>

## UE::IoStore::FOnDemandContainer::IsReferenced

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 99 · prototype

```
bool UE::IoStore::FOnDemandContainer::IsReferenced(int32 ChunkEntryIndex) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425369)

<a id="sym-1425360"></a>

## UE::IoStore::FOnDemandContainer::GetTestUrl

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 101 · prototype

```
FAnsiString UE::IoStore::FOnDemandContainer::GetTestUrl()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425370)

<a id="sym-1425361"></a>

## UE::IoStore::FOnDemandContainer::HasAnyFlags

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 102 · function

```
bool UE::IoStore::FOnDemandContainer::HasAnyFlags(EOnDemandContainerFlags Contains) const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, Contains. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает EnumHasAnyFlags(Flags, Contains)
```

<a id="sym-1425362"></a>

## UE::IoStore::FOnDemandContainer::HasAllFlags

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 103 · function

```
bool UE::IoStore::FOnDemandContainer::HasAllFlags(EOnDemandContainerFlags Contains) const
```

Возвращает результат EnumHasAllFlags с аргументами Flags, Contains. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает EnumHasAllFlags(Flags, Contains)
```

<a id="sym-1425363"></a>

## UE::IoStore::FOnDemandContainer::Name

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 128 · function

```
FString UE::IoStore::FOnDemandContainer::Name() const
```

AST · строки 128–131

```
130 Возвращает FString(HeaderView.ContainerName())
```

<a id="sym-1425364"></a>

## UE::IoStore::FOnDemandContainer::GetNumChunks

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 133 · function

```
int32 UE::IoStore::FOnDemandContainer::GetNumChunks() const
```

Возвращает результат ChunkIds.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает ChunkIds.Num()
```

<a id="sym-1425365"></a>

## UE::IoStore::FOnDemandContainer::FindChunkEntryIndex

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 138 · function

```
int32 UE::IoStore::FOnDemandContainer::FindChunkEntryIndex(const FIoChunkId & ChunkId) const
```

AST · строки 138–149

```
140 Если (const int32 Index = Algo::LowerBound(ChunkIds, ChunkId); Index < ChunkIds.Num())
142   Если (ChunkIds[Index] == ChunkId)
144     Возвращает Index
148 Возвращает INDEX_NONE
```

<a id="sym-1425366"></a>

## UE::IoStore::FOnDemandContainer::FindChunkEntry

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 151 · function

```
const FOnDemandChunkEntry * UE::IoStore::FOnDemandContainer::FindChunkEntry(const FIoChunkId & ChunkId,int32 * OutIndex) const
```

AST · строки 151–163

```
153 Если (int32 Index = FindChunkEntryIndex(ChunkId); Index != INDEX_NONE)
155   Если (OutIndex != nullptr)
157     Записывает в *OutIndex значение Index
159   Возвращает &ChunkEntries[Index]
162 Возвращает nullptr
```

<a id="sym-1425367"></a>

## UE::IoStore::FOnDemandContainer::FindOrAddChunkEntryReferences

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 165 · function

```
FOnDemandChunkEntryReferences & UE::IoStore::FOnDemandContainer::FindOrAddChunkEntryReferences(const FOnDemandInternalContentHandle & ContentHandle)
```

Границы Ctags · строки 165–182

```
167 Объявляет — const UPTRINT ContentHandleId = ContentHandle.HandleId();
168 Вызывает check(ContentHandleId != 0)
170 Перебор — for (FOnDemandChunkEntryReferences& Refs : ChunkEntryReferences)
172   Если (Refs.ContentHandleId == ContentHandleId)
174     Возвращает Refs
178 Объявляет — FOnDemandChunkEntryReferences& NewRef = ChunkEntryReferences.AddDefaulted_GetRef();
179 Записывает в NewRef.ContentHandleId значение ContentHandleId
180 Вызывает NewRef.Indices.SetNum(ChunkEntries.Num(), false)
181 Возвращает NewRef
```

<a id="sym-1425368"></a>

## UE::IoStore::FOnDemandContainer::GetReferencedChunkEntries

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 184 · function

```
TBitArray<> UE::IoStore::FOnDemandContainer::GetReferencedChunkEntries() const
```

AST · строки 184–195

```
186 Объявляет — TBitArray<> Indices;
187 Перебор — for (const FOnDemandChunkEntryReferences& Refs : ChunkEntryReferences)
189   Вызывает check(Refs.ContentHandleId != 0)
190   Вызывает check(Refs.Indices.Num() == ChunkEntries.Num())
191   Вызывает Indices.CombineWithBitwiseOR(Refs.Indices, EBitwiseOperatorFlags::MaxSize)
194 Возвращает Indices
```

<a id="sym-1425369"></a>

## UE::IoStore::FOnDemandContainer::IsReferenced

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 197 · function

```
bool UE::IoStore::FOnDemandContainer::IsReferenced(int32 ChunkEntryIndex) const
```

AST · строки 197–208

```
199 Перебор — for (const FOnDemandChunkEntryReferences& Refs : ChunkEntryReferences)
201   Если (Refs.Indices[ChunkEntryIndex])
203     Возвращает true
207 Возвращает false
```

<a id="sym-1425370"></a>

## UE::IoStore::FOnDemandContainer::GetTestUrl

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 210 · function

```
FAnsiString UE::IoStore::FOnDemandContainer::GetTestUrl()
```

AST · строки 210–227

```
212 Если (ChunkEntries.IsEmpty())
214   Возвращает FAnsiString()
217 Объявляет — TAnsiStringBuilder<41> HashString;
218 Операция — HashString << PartitionEntries[ChunkEntries[0].PartitionIndex].Hash
220 Объявляет — TAnsiStringBuilder<256> Url;
221 Операция — Url << RelativeUrl.GetView() << "/" << HashString.ToView().Left(2) << "/" << HashString << UE::IoStore::Serialization::FOnDemandFileExt::Partition
226 Возвращает Url.ToString()
```

<a id="sym-1425371"></a>

## UE::IoStore::FOnDemandChunkInfo::FOnDemandChunkInfo

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 232 · prototype

```
UE::IoStore::FOnDemandChunkInfo::FOnDemandChunkInfo()
```

Явное объявление · строки 232–232

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1425372"></a>

## UE::IoStore::FOnDemandChunkInfo::FOnDemandChunkInfo

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 233 · function

```
UE::IoStore::FOnDemandChunkInfo::FOnDemandChunkInfo(const FOnDemandChunkInfo & Other)
```

AST · строки 233–235

```
234 Инициализирует — : SharedContainer(Other.SharedContainer) , Entry(Other.Entry)
235 Пустое тело функции.
```

<a id="sym-1425373"></a>

## UE::IoStore::FOnDemandChunkInfo::FOnDemandChunkInfo

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 236 · function

```
UE::IoStore::FOnDemandChunkInfo::FOnDemandChunkInfo(FOnDemandChunkInfo && Other)
```

AST · строки 236–238

```
237 Инициализирует — : SharedContainer(MoveTemp(Other.SharedContainer)) , Entry(Other.Entry)
238 Пустое тело функции.
```

<a id="sym-1425374"></a>

## UE::IoStore::FOnDemandChunkInfo::Hash

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 240 · function

```
const FOnDemandChunkHash & UE::IoStore::FOnDemandChunkInfo::Hash() const
```

Границы Ctags · строки 240–240

```
240 Возвращает Entry.Hash
```

<a id="sym-1425375"></a>

## UE::IoStore::FOnDemandChunkInfo::Id

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 241 · prototype

```
const FIoChunkId & UE::IoStore::FOnDemandChunkInfo::Id() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425394)

<a id="sym-1425376"></a>

## UE::IoStore::FOnDemandChunkInfo::PartitionHash

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 242 · function

```
const FIoHash & UE::IoStore::FOnDemandChunkInfo::PartitionHash() const
```

Границы Ctags · строки 242–242

```
242 Возвращает SharedContainer->PartitionEntries[Entry.PartitionIndex].Hash
```

<a id="sym-1425377"></a>

## UE::IoStore::FOnDemandChunkInfo::PartitionOffset

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 243 · function

```
uint32 UE::IoStore::FOnDemandChunkInfo::PartitionOffset() const
```

AST · строки 243–243

```
243 Возвращает Entry.PartitionOffset
```

<a id="sym-1425378"></a>

## UE::IoStore::FOnDemandChunkInfo::RawSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 244 · function

```
uint32 UE::IoStore::FOnDemandChunkInfo::RawSize() const
```

AST · строки 244–244

```
244 Возвращает Entry.RawSize
```

<a id="sym-1425379"></a>

## UE::IoStore::FOnDemandChunkInfo::EncodedSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 245 · function

```
uint32 UE::IoStore::FOnDemandChunkInfo::EncodedSize() const
```

AST · строки 245–245

```
245 Возвращает Entry.EncodedSize
```

<a id="sym-1425380"></a>

## UE::IoStore::FOnDemandChunkInfo::DiskSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 246 · function

```
uint32 UE::IoStore::FOnDemandChunkInfo::DiskSize() const
```

Возвращает результат Entry.GetDiskSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает Entry.GetDiskSize()
```

<a id="sym-1425381"></a>

## UE::IoStore::FOnDemandChunkInfo::BlockSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 247 · function

```
uint32 UE::IoStore::FOnDemandChunkInfo::BlockSize() const
```

Возвращает результат SharedContainer->BlockSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает SharedContainer->BlockSize()
```

<a id="sym-1425382"></a>

## UE::IoStore::FOnDemandChunkInfo::CompressionFormat

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 248 · function

```
FName UE::IoStore::FOnDemandChunkInfo::CompressionFormat() const
```

AST · строки 248–248

```
248 Возвращает SharedContainer->CompressionFormat
```

<a id="sym-1425383"></a>

## UE::IoStore::FOnDemandChunkInfo::EncryptionKey

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 249 · function

```
FMemoryView UE::IoStore::FOnDemandChunkInfo::EncryptionKey() const
```

Возвращает результат FMemoryView с аргументами SharedContainer->EncryptionKey.Key, FAES::FAESKey::KeySize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает FMemoryView(SharedContainer->EncryptionKey.Key, FAES::FAESKey::KeySize)
```

<a id="sym-1425384"></a>

## UE::IoStore::FOnDemandChunkInfo::Blocks

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 250 · prototype

```
TConstArrayView<uint32> UE::IoStore::FOnDemandChunkInfo::Blocks() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425395)

<a id="sym-1425385"></a>

## UE::IoStore::FOnDemandChunkInfo::BlockHashes

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 251 · prototype

```
TConstArrayView<FIoBlockHash> UE::IoStore::FOnDemandChunkInfo::BlockHashes() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425396)

<a id="sym-1425386"></a>

## UE::IoStore::FOnDemandChunkInfo::RelativeUrl

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 252 · function

```
FIoRelativeUrl UE::IoStore::FOnDemandChunkInfo::RelativeUrl() const
```

AST · строки 252–252

```
252 Возвращает SharedContainer->RelativeUrl
```

<a id="sym-1425387"></a>

## UE::IoStore::FOnDemandChunkInfo::ChunkEntry

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 253 · function

```
const FOnDemandChunkEntry & UE::IoStore::FOnDemandChunkInfo::ChunkEntry() const
```

Границы Ctags · строки 253–253

```
253 Возвращает Entry
```

<a id="sym-1425388"></a>

## UE::IoStore::FOnDemandChunkInfo::HostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 254 · prototype

```
const FIASHostGroup & UE::IoStore::FOnDemandChunkInfo::HostGroup() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425397)

<a id="sym-1425389"></a>

## UE::IoStore::FOnDemandChunkInfo::HostGroupName

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 255 · function

```
FName UE::IoStore::FOnDemandChunkInfo::HostGroupName() const
```

AST · строки 255–255

```
255 Возвращает SharedContainer->HostGroupName
```

<a id="sym-1425390"></a>

## UE::IoStore::FOnDemandChunkInfo::IsValid

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 257 · function

```
bool UE::IoStore::FOnDemandChunkInfo::IsValid() const
```

Возвращает результат SharedContainer.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–257

```
257 Возвращает SharedContainer.IsValid()
```

<a id="sym-1425391"></a>

## UE::IoStore::FOnDemandChunkInfo::operator bool

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 258 · function

```
UE::IoStore::FOnDemandChunkInfo::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 258–258

```
258 Возвращает IsValid()
```

<a id="sym-1425392"></a>

## UE::IoStore::FOnDemandChunkInfo::Find

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 260 · prototype

```
FOnDemandChunkInfo UE::IoStore::FOnDemandChunkInfo::Find(FSharedOnDemandContainer Container,const FIoChunkId & ChunkId)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425398)

<a id="sym-1425393"></a>

## UE::IoStore::FOnDemandChunkInfo::FOnDemandChunkInfo

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 264 · function

```
UE::IoStore::FOnDemandChunkInfo::FOnDemandChunkInfo(FSharedOnDemandContainer InContainer,const FOnDemandChunkEntry & InEntry=FOnDemandChunkInfo::NullEntry)
```

AST · строки 264–276

```
265 Инициализирует — : SharedContainer(InContainer) , Entry(InEntry)
268 Вызывает check( (&Entry == &NullEntry) || ( (SharedContainer != nullptr) && (SharedContainer->ChunkEntries.Num() > 0) && (&Entry >= SharedContainer->ChunkEntries.GetData()) && (&Entry <= &SharedContainer->ChunkEntries.Last()) ) )
```

<a id="sym-1425394"></a>

## UE::IoStore::FOnDemandChunkInfo::Id

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 282 · function

```
const FIoChunkId & UE::IoStore::FOnDemandChunkInfo::Id() const
```

Границы Ctags · строки 282–291

```
284 Если (&Entry == &NullEntry)
286   Возвращает FIoChunkId::InvalidChunkId
289 Объявляет — const int32 Index = IntCastChecked<int32>(&Entry - SharedContainer->ChunkEntries.GetData());
290 Возвращает SharedContainer->ChunkIds[Index]
```

<a id="sym-1425395"></a>

## UE::IoStore::FOnDemandChunkInfo::Blocks

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 293 · function

```
TConstArrayView<uint32> UE::IoStore::FOnDemandChunkInfo::Blocks() const
```

AST · строки 293–299

```
296 Возвращает Entry.BlockInfo.Count() > 1 ? TConstArrayView<uint32>(SharedContainer->BlockSizes.GetData() + Entry.BlockInfo.Offset(), Entry.BlockInfo.Count()) : TConstArrayView<uint32>(Entry.BlockInfo.Data(), 1)
```

<a id="sym-1425396"></a>

## UE::IoStore::FOnDemandChunkInfo::BlockHashes

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 301 · function

```
TConstArrayView<FIoBlockHash> UE::IoStore::FOnDemandChunkInfo::BlockHashes() const
```

AST · строки 301–309

```
304 Возвращает SharedContainer->BlockHashes.IsEmpty() ? TConstArrayView<FIoBlockHash>() : Entry.BlockInfo.Count() > 1 ? TConstArrayView<FIoBlockHash>(SharedContainer->BlockHashes.GetData() + Entry.BlockInfo.Offset(), Entry.BlockInfo.Count()) : TConstArrayView<FIoBlockHash>(Entry.BlockInfo.Data() + 1, 1)
```

<a id="sym-1425397"></a>

## UE::IoStore::FOnDemandChunkInfo::HostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 311 · function

```
const FIASHostGroup & UE::IoStore::FOnDemandChunkInfo::HostGroup() const
```

Границы Ctags · строки 311–314

```
313 Возвращает SharedContainer->HostGroup
```

<a id="sym-1425398"></a>

## UE::IoStore::FOnDemandChunkInfo::Find

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 316 · function

```
FOnDemandChunkInfo UE::IoStore::FOnDemandChunkInfo::Find(FSharedOnDemandContainer Container,const FIoChunkId & ChunkId)
```

AST · строки 316–325

```
318 Вызывает check(Container.IsValid())
319 Если (const FOnDemandChunkEntry* Entry = Container->FindChunkEntry(ChunkId))
321   Возвращает FOnDemandChunkInfo(Container, *Entry)
324 Возвращает FOnDemandChunkInfo()
```

<a id="sym-1425399"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::FOnDemandChunkInfoListBase

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 330 · prototype

```
UE::IoStore::FOnDemandChunkInfoListBase::FOnDemandChunkInfoListBase()
```

Явное объявление · строки 330–330

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1425400"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::FOnDemandChunkInfoListBase

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 331 · function

```
UE::IoStore::FOnDemandChunkInfoListBase::FOnDemandChunkInfoListBase(FSharedOnDemandContainer InContainer)
```

AST · строки 331–333

```
332 Инициализирует — : SharedContainer(MoveTemp(InContainer))
333 Пустое тело функции.
```

<a id="sym-1425401"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::Hash

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 335 · function

```
const FOnDemandChunkHash & UE::IoStore::FOnDemandChunkInfoListBase::Hash(int32 Index) const
```

Границы Ctags · строки 335–335

```
335 Возвращает ChunkEntry(Index).Hash
```

<a id="sym-1425402"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::Id

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 336 · function

```
const FIoChunkId & UE::IoStore::FOnDemandChunkInfoListBase::Id(int32 Index) const
```

Возвращает результат индексирования SharedContainer->ChunkIds значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа SharedContainer->ChunkIds.

Границы Ctags · строки 336–336

```
336 Возвращает SharedContainer->ChunkIds[Index]
```

<a id="sym-1425403"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::PartitionHash

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 337 · function

```
const FIoHash & UE::IoStore::FOnDemandChunkInfoListBase::PartitionHash(int32 Index) const
```

Границы Ctags · строки 337–337

```
337 Возвращает SharedContainer->PartitionEntries[ChunkEntry(Index).PartitionIndex].Hash
```

<a id="sym-1425404"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::PartitionOffset

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 338 · function

```
uint32 UE::IoStore::FOnDemandChunkInfoListBase::PartitionOffset(int32 Index) const
```

AST · строки 338–338

```
338 Возвращает ChunkEntry(Index).PartitionOffset
```

<a id="sym-1425405"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::RawSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 339 · function

```
uint32 UE::IoStore::FOnDemandChunkInfoListBase::RawSize(int32 Index) const
```

AST · строки 339–339

```
339 Возвращает ChunkEntry(Index).RawSize
```

<a id="sym-1425406"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::EncodedSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 340 · function

```
uint32 UE::IoStore::FOnDemandChunkInfoListBase::EncodedSize(int32 Index) const
```

AST · строки 340–340

```
340 Возвращает ChunkEntry(Index).EncodedSize
```

<a id="sym-1425407"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::DiskSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 341 · function

```
uint32 UE::IoStore::FOnDemandChunkInfoListBase::DiskSize(int32 Index) const
```

AST · строки 341–341

```
341 Возвращает ChunkEntry(Index).GetDiskSize()
```

<a id="sym-1425408"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::BlockSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 342 · function

```
uint32 UE::IoStore::FOnDemandChunkInfoListBase::BlockSize() const
```

Возвращает результат SharedContainer->BlockSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–342

```
342 Возвращает SharedContainer->BlockSize()
```

<a id="sym-1425409"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::CompressionFormat

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 343 · function

```
FName UE::IoStore::FOnDemandChunkInfoListBase::CompressionFormat() const
```

AST · строки 343–343

```
343 Возвращает SharedContainer->CompressionFormat
```

<a id="sym-1425410"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::EncryptionKey

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 344 · function

```
FMemoryView UE::IoStore::FOnDemandChunkInfoListBase::EncryptionKey() const
```

Возвращает результат FMemoryView с аргументами SharedContainer->EncryptionKey.Key, FAES::FAESKey::KeySize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–344

```
344 Возвращает FMemoryView(SharedContainer->EncryptionKey.Key, FAES::FAESKey::KeySize)
```

<a id="sym-1425411"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::Blocks

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 345 · prototype

```
TConstArrayView<uint32> UE::IoStore::FOnDemandChunkInfoListBase::Blocks(int32 Index) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425419)

<a id="sym-1425412"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::BlockHashes

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 346 · prototype

```
TConstArrayView<FIoBlockHash> UE::IoStore::FOnDemandChunkInfoListBase::BlockHashes(int32 Index) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425420)

<a id="sym-1425413"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::RelativeUrl

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 347 · function

```
FIoRelativeUrl UE::IoStore::FOnDemandChunkInfoListBase::RelativeUrl() const
```

AST · строки 347–347

```
347 Возвращает SharedContainer->RelativeUrl
```

<a id="sym-1425414"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::ChunkEntry

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 348 · function

```
const FOnDemandChunkEntry & UE::IoStore::FOnDemandChunkInfoListBase::ChunkEntry(int32 Index) const
```

Возвращает результат индексирования SharedContainer->ChunkEntries значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа SharedContainer->ChunkEntries.

Границы Ctags · строки 348–348

```
348 Возвращает SharedContainer->ChunkEntries[Index]
```

<a id="sym-1425415"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::HostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 349 · prototype

```
const FIASHostGroup & UE::IoStore::FOnDemandChunkInfoListBase::HostGroup() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425421)

<a id="sym-1425416"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::HostGroupName

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 350 · function

```
FName UE::IoStore::FOnDemandChunkInfoListBase::HostGroupName() const
```

AST · строки 350–350

```
350 Возвращает SharedContainer->HostGroupName
```

<a id="sym-1425417"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::IsValid

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 352 · function

```
bool UE::IoStore::FOnDemandChunkInfoListBase::IsValid() const
```

Возвращает результат SharedContainer.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–352

```
352 Возвращает SharedContainer.IsValid()
```

<a id="sym-1425418"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::operator bool

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 353 · function

```
UE::IoStore::FOnDemandChunkInfoListBase::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 353–353

```
353 Возвращает IsValid()
```

<a id="sym-1425419"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::Blocks

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 358 · function

```
TConstArrayView<uint32> UE::IoStore::FOnDemandChunkInfoListBase::Blocks(int32 Index) const
```

AST · строки 358–365

```
360 Объявляет — const FOnDemandChunkEntry& E = ChunkEntry(Index);
362 Возвращает E.BlockInfo.Count() > 1 ? TConstArrayView<uint32>(SharedContainer->BlockSizes.GetData() + E.BlockInfo.Offset(), E.BlockInfo.Count()) : TConstArrayView<uint32>(E.BlockInfo.Data(), 1)
```

<a id="sym-1425420"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::BlockHashes

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 367 · function

```
TConstArrayView<FIoBlockHash> UE::IoStore::FOnDemandChunkInfoListBase::BlockHashes(int32 Index) const
```

AST · строки 367–376

```
369 Объявляет — const FOnDemandChunkEntry& E = ChunkEntry(Index);
371 Возвращает SharedContainer->BlockHashes.IsEmpty() ? TConstArrayView<FIoBlockHash>() : E.BlockInfo.Count() > 1 ? TConstArrayView<FIoBlockHash>(SharedContainer->BlockHashes.GetData() + E.BlockInfo.Offset(), E.BlockInfo.Count()) : TConstArrayView<uint32>(E.BlockInfo.Data() + 1, 1)
```

<a id="sym-1425421"></a>

## UE::IoStore::FOnDemandChunkInfoListBase::HostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 378 · function

```
const FIASHostGroup & UE::IoStore::FOnDemandChunkInfoListBase::HostGroup() const
```

Границы Ctags · строки 378–381

```
380 Возвращает SharedContainer->HostGroup
```

<a id="sym-1425422"></a>

## UE::IoStore::TOnDemandChunkInfoList::TOnDemandChunkInfoList

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 386 · prototype

```
UE::IoStore::TOnDemandChunkInfoList::TOnDemandChunkInfoList()
```

Явное объявление · строки 386–386

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1425423"></a>

## UE::IoStore::TOnDemandChunkInfoList::TOnDemandChunkInfoList

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 388 · function

```
UE::IoStore::TOnDemandChunkInfoList::TOnDemandChunkInfoList(const TOnDemandChunkInfoList<OtherAllocator> & Other)
```

AST · строки 388–391

```
389 Инициализирует — : FOnDemandChunkInfoListBase(Other.SharedContainer) , Indices(Other.Indices)
391 Пустое тело функции.
```

<a id="sym-1425424"></a>

## UE::IoStore::TOnDemandChunkInfoList::TOnDemandChunkInfoList

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 392 · function

```
UE::IoStore::TOnDemandChunkInfoList::TOnDemandChunkInfoList(TOnDemandChunkInfoList && Other)
```

AST · строки 392–395

```
393 Инициализирует — : FOnDemandChunkInfoListBase(MoveTemp(Other.SharedContainer)) , Indices(MoveTemp(Other.Indices))
395 Пустое тело функции.
```

<a id="sym-1425425"></a>

## UE::IoStore::TOnDemandChunkInfoList::TOnDemandChunkInfoList

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 397 · function

```
UE::IoStore::TOnDemandChunkInfoList::TOnDemandChunkInfoList(FSharedOnDemandContainer InContainer)
```

AST · строки 397–399

```
398 Инициализирует — : FOnDemandChunkInfoListBase(MoveTemp(InContainer))
399 Пустое тело функции.
```

<a id="sym-1425426"></a>

## UE::IoStore::TOnDemandChunkInfoList::TOnDemandChunkInfoList

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 402 · function

```
UE::IoStore::TOnDemandChunkInfoList::TOnDemandChunkInfoList(FSharedOnDemandContainer InContainer,const TArray<int32,OtherAllocator> & InIndices)
```

AST · строки 402–405

```
403 Инициализирует — : FOnDemandChunkInfoListBase(MoveTemp(InContainer)) , Indices(InIndices)
405 Пустое тело функции.
```

<a id="sym-1425427"></a>

## UE::IoStore::TOnDemandChunkInfoList::TOnDemandChunkInfoList

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 408 · function

```
UE::IoStore::TOnDemandChunkInfoList::TOnDemandChunkInfoList(FSharedOnDemandContainer InContainer,TArray<int32,OtherAllocator> && InIndices)
```

AST · строки 408–411

```
409 Инициализирует — : FOnDemandChunkInfoListBase(MoveTemp(InContainer)) , Indices(MoveTemp(InIndices))
411 Пустое тело функции.
```

<a id="sym-1425428"></a>

## UE::IoStore::TOnDemandChunkInfoList::TotalDiskSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 413 · function

```
uint64 UE::IoStore::TOnDemandChunkInfoList::TotalDiskSize() const
```

AST · строки 413–422

```
415 Объявляет — uint64 OutDiskSize = 0;
416 Перебор — for (int32 Idx : Indices)
418   Обновляет OutDiskSize операцией += с DiskSize(Idx)
421 Возвращает OutDiskSize
```

<a id="sym-1425429"></a>

## UE::IoStore::TOnDemandChunkInfoList::Find

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 424 · function

```
TOnDemandChunkInfoList UE::IoStore::TOnDemandChunkInfoList::Find(FSharedOnDemandContainer Container,TConstArrayView<FIoChunkId> ChunkIds)
```

AST · строки 424–438

```
426 Вызывает check(Container.IsValid())
427 Объявляет — TArray<int32, Allocator> FoundIndices;
428 Вызывает FoundIndices.Reserve(ChunkIds.Num())
429 Перебор — for (const FIoChunkId& ChunkId : ChunkIds)
431   Если (const int32 EntryIndex = Container->FindChunkEntryIndex(ChunkId); EntryIndex != INDEX_NONE)
433     Вызывает FoundIndices.Add(EntryIndex)
436 Вызывает FoundIndices.Sort()
437 Возвращает TOnDemandChunkInfoList(MoveTemp(Container), MoveTemp(FoundIndices))
```

<a id="sym-1425430"></a>

## UE::IoStore::FOnDemandFlushLastAccessResult::IsOk

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 457 · function

```
bool UE::IoStore::FOnDemandFlushLastAccessResult::IsOk() const
```

AST · строки 457–457

```
457 Возвращает Error.IsSet() == false
```

<a id="sym-1425431"></a>

## UE::IoStore::FOnDemandIoStore::UE_NONCOPYABLE

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 482 · prototype

```
UE::IoStore::FOnDemandIoStore::UE_NONCOPYABLE(FOnDemandIoStore)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1425432"></a>

## UE::IoStore::FOnDemandIoStore::FOnDemandIoStore

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 484 · prototype

```
UE::IoStore::FOnDemandIoStore::FOnDemandIoStore()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425284)

<a id="sym-1425433"></a>

## UE::IoStore::FOnDemandIoStore::~FOnDemandIoStore

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 485 · prototype

```
UE::IoStore::FOnDemandIoStore::~FOnDemandIoStore()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425285)

<a id="sym-1425434"></a>

## UE::IoStore::FOnDemandIoStore::GetStreamingChunkInfo

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 487 · prototype

```
FOnDemandChunkInfo UE::IoStore::FOnDemandIoStore::GetStreamingChunkInfo(const FIoChunkId & ChunkId)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425307)

<a id="sym-1425435"></a>

## UE::IoStore::FOnDemandIoStore::GetInstalledChunkInfo

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 488 · prototype

```
FOnDemandChunkInfo UE::IoStore::FOnDemandIoStore::GetInstalledChunkInfo(const FIoChunkId & ChunkId,EIoErrorCode & OutErrorCode)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425308)

<a id="sym-1425436"></a>

## UE::IoStore::FOnDemandIoStore::DebugFindStreamingChunkIds

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 492 · prototype

```
TArray<FIoChunkId> UE::IoStore::FOnDemandIoStore::DebugFindStreamingChunkIds(int32 NumToFind)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425309)

Комментарий исходника

```
Used to access a number of FIoChunkId that exist in the system when running tests and is not intended for production use
```

<a id="sym-1425437"></a>

## UE::IoStore::FOnDemandIoStore::GetReferencedContent

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 494 · prototype

```
void UE::IoStore::FOnDemandIoStore::GetReferencedContent(TArray<FSharedOnDemandContainer> & OutContainers,TArray<TBitArray<>> & OutChunkEntryIndices,bool bPackageStore=false)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425329)

<a id="sym-1425438"></a>

## UE::IoStore::FOnDemandIoStore::GetReferencedContent

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 495 · prototype

```
TBitArray<> UE::IoStore::FOnDemandIoStore::GetReferencedContent(const FSharedOnDemandContainer & Container)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425330)

<a id="sym-1425439"></a>

## UE::IoStore::FOnDemandIoStore::GetReferencedContentByHandle

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 496 · prototype

```
void UE::IoStore::FOnDemandIoStore::GetReferencedContentByHandle(TMap<FOnDemandWeakContentHandle,TArray<FOnDemandContainerChunkEntryReferences>> & OutReferencesByHandle) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425331)

<a id="sym-1425440"></a>

## UE::IoStore::FOnDemandIoStore::Initialize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 499 · prototype

```
FIoStatus UE::IoStore::FOnDemandIoStore::Initialize()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425286)

Комментарий исходника

```
IOnDemandIoStore interface
```

<a id="sym-1425441"></a>

## UE::IoStore::FOnDemandIoStore::InitializePostHotfix

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 500 · prototype

```
FIoStatus UE::IoStore::FOnDemandIoStore::InitializePostHotfix()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425288)

<a id="sym-1425442"></a>

## UE::IoStore::FOnDemandIoStore::RegisterHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 501 · prototype

```
FOnDemandRegisterHostGroupResult UE::IoStore::FOnDemandIoStore::RegisterHostGroup(FOnDemandRegisterHostGroupArgs && Args)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425292)

<a id="sym-1425443"></a>

## UE::IoStore::FOnDemandIoStore::Mount

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 502 · prototype

```
void UE::IoStore::FOnDemandIoStore::Mount(FOnDemandMountArgs && Args,FOnDemandMountCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425294)

<a id="sym-1425444"></a>

## UE::IoStore::FOnDemandIoStore::Install

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 503 · prototype

```
FOnDemandInstallRequest UE::IoStore::FOnDemandIoStore::Install(FOnDemandInstallArgs && Args,FOnDemandInstallCompleted && OnCompleted,FOnDemandInstallProgressed && OnProgress=nullptr)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425295)

<a id="sym-1425445"></a>

## UE::IoStore::FOnDemandIoStore::Purge

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 506 · prototype

```
void UE::IoStore::FOnDemandIoStore::Purge(FOnDemandPurgeArgs && Args,FOnDemandPurgeCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425296)

<a id="sym-1425446"></a>

## UE::IoStore::FOnDemandIoStore::Defrag

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 507 · prototype

```
void UE::IoStore::FOnDemandIoStore::Defrag(FOnDemandDefragArgs && Args,FOnDemandDefragCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425297)

<a id="sym-1425447"></a>

## UE::IoStore::FOnDemandIoStore::Verify

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 508 · prototype

```
void UE::IoStore::FOnDemandIoStore::Verify(FOnDemandVerifyCacheCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425298)

<a id="sym-1425448"></a>

## UE::IoStore::FOnDemandIoStore::Unmount

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 509 · prototype

```
FIoStatus UE::IoStore::FOnDemandIoStore::Unmount(FStringView MountId)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425299)

<a id="sym-1425449"></a>

## UE::IoStore::FOnDemandIoStore::GetInstallSize

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 510 · prototype

```
TIoStatusOr<FOnDemandInstallSizeResult> UE::IoStore::FOnDemandIoStore::GetInstallSize(const FOnDemandGetInstallSizeArgs & Args) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425302)

<a id="sym-1425450"></a>

## UE::IoStore::FOnDemandIoStore::GetInstallSizesByMountId

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 511 · prototype

```
FIoStatus UE::IoStore::FOnDemandIoStore::GetInstallSizesByMountId(const FOnDemandGetInstallSizeArgs & Args,TMap<FString,uint64> & OutSizesByMountId) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425304)

<a id="sym-1425451"></a>

## UE::IoStore::FOnDemandIoStore::GetIsOnDemand

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 512 · prototype

```
FIoStatus UE::IoStore::FOnDemandIoStore::GetIsOnDemand(TConstArrayView<FOnDemandIsOnDemandArgs> Args,TArrayView<FOnDemandIsOnDemandResult> OutResults) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425305)

<a id="sym-1425452"></a>

## UE::IoStore::FOnDemandIoStore::GetCacheUsage

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 513 · prototype

```
FOnDemandCacheUsage UE::IoStore::FOnDemandIoStore::GetCacheUsage(const FOnDemandGetCacheUsageArgs & Args) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425334)

<a id="sym-1425453"></a>

## UE::IoStore::FOnDemandIoStore::DumpMountedContainersToLog

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 514 · prototype

```
void UE::IoStore::FOnDemandIoStore::DumpMountedContainersToLog() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425335)

<a id="sym-1425454"></a>

## UE::IoStore::FOnDemandIoStore::IsOnDemandStreamingEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 515 · prototype

```
bool UE::IoStore::FOnDemandIoStore::IsOnDemandStreamingEnabled() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425336)

<a id="sym-1425455"></a>

## UE::IoStore::FOnDemandIoStore::SetStreamingOptions

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 516 · prototype

```
void UE::IoStore::FOnDemandIoStore::SetStreamingOptions(EOnDemandStreamingOptions Options)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425337)

<a id="sym-1425456"></a>

## UE::IoStore::FOnDemandIoStore::GetHttpStats

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 517 · prototype

```
void UE::IoStore::FOnDemandIoStore::GetHttpStats(FOnDemandHttpStats & Out) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425338)

<a id="sym-1425457"></a>

## UE::IoStore::FOnDemandIoStore::ReportAnalytics

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 518 · prototype

```
void UE::IoStore::FOnDemandIoStore::ReportAnalytics(TArray<FAnalyticsEventAttribute> & OutAnalyticsArray) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425339)

<a id="sym-1425458"></a>

## UE::IoStore::FOnDemandIoStore::StartAnalyticsRecording

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 519 · prototype

```
TUniquePtr<IAnalyticsRecording> UE::IoStore::FOnDemandIoStore::StartAnalyticsRecording() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425340)

<a id="sym-1425459"></a>

## UE::IoStore::FOnDemandIoStore::OnImmediateAnalytic

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 520 · prototype

```
void UE::IoStore::FOnDemandIoStore::OnImmediateAnalytic(FOnDemandImmediateAnalyticHandler EventHandler)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425341)

<a id="sym-1425460"></a>

## UE::IoStore::FOnDemandIoStore::SetDevelopmentExtension

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 521 · prototype

```
void UE::IoStore::FOnDemandIoStore::SetDevelopmentExtension(FSharedOnDemandDevelopmentExtension Ext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425461"></a>

## UE::IoStore::FOnDemandIoStore::IsDevelopmentModeEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 522 · prototype

```
bool UE::IoStore::FOnDemandIoStore::IsDevelopmentModeEnabled() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425343)

<a id="sym-1425462"></a>

## UE::IoStore::FOnDemandIoStore::CancelInstallRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 523 · prototype

```
void UE::IoStore::FOnDemandIoStore::CancelInstallRequest(FSharedInternalInstallRequest InstallRequest)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425332)

<a id="sym-1425463"></a>

## UE::IoStore::FOnDemandIoStore::UpdateInstallRequestPriority

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 524 · prototype

```
void UE::IoStore::FOnDemandIoStore::UpdateInstallRequestPriority(FSharedInternalInstallRequest InstallRequest,int32 NewPriority)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425333)

<a id="sym-1425464"></a>

## UE::IoStore::FOnDemandIoStore::ReleaseContent

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 525 · prototype

```
void UE::IoStore::FOnDemandIoStore::ReleaseContent(FOnDemandInternalContentHandle & ContentHandle)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425328)

<a id="sym-1425465"></a>

## UE::IoStore::FOnDemandIoStore::TryGetDevelopmentExtension

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 527 · function

```
IOnDemandDevelopmentExtension * UE::IoStore::FOnDemandIoStore::TryGetDevelopmentExtension()
```

Возвращает результат DevExt.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–527

```
527 Возвращает DevExt.Get()
```

<a id="sym-1425466"></a>

## UE::IoStore::FOnDemandIoStore::GetContainers

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 528 · prototype

```
TArray<FSharedOnDemandContainer> UE::IoStore::FOnDemandIoStore::GetContainers(EOnDemandContainerFlags ContainerFlags=EOnDemandContainerFlags::None) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425324)

<a id="sym-1425467"></a>

## UE::IoStore::FOnDemandIoStore::FlushLastAccess

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 529 · prototype

```
void UE::IoStore::FOnDemandIoStore::FlushLastAccess(FOnDemandFlushLastAccessArgs && Args,FOnDemandFlushLastAccessCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425325)

<a id="sym-1425468"></a>

## UE::IoStore::FOnDemandIoStore::GetContainersForInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 534 · prototype

```
FIoStatus UE::IoStore::FOnDemandIoStore::GetContainersForInstall(FStringView MountId,TSet<FSharedOnDemandContainer> & OutContainersForInstallation) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425326)

<a id="sym-1425469"></a>

## UE::IoStore::FOnDemandIoStore::GetContainersAndPackagesForInstall

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 537 · prototype

```
FIoStatus UE::IoStore::FOnDemandIoStore::GetContainersAndPackagesForInstall(FStringView MountId,const TArray<FString> & TagSets,const TArray<FPackageId> & PackageIds,TSet<FSharedOnDemandContainer> & OutContainersForInstallation,TSet<FPackageId> & OutPackageIdsToInstall) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425327)

<a id="sym-1425470"></a>

## UE::IoStore::FOnDemandIoStore::InitializeInstallCache

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 543 · prototype

```
FIoStatus UE::IoStore::FOnDemandIoStore::InitializeInstallCache(FOnDemandInstallCacheConfig & OnDemandInstallCacheConfig)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425310)

<a id="sym-1425471"></a>

## UE::IoStore::FOnDemandIoStore::TryEnterTickLoop

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 544 · prototype

```
void UE::IoStore::FOnDemandIoStore::TryEnterTickLoop()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425311)

<a id="sym-1425472"></a>

## UE::IoStore::FOnDemandIoStore::TickLoop

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 545 · prototype

```
void UE::IoStore::FOnDemandIoStore::TickLoop()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425313)

<a id="sym-1425473"></a>

## UE::IoStore::FOnDemandIoStore::Tick

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 546 · prototype

```
bool UE::IoStore::FOnDemandIoStore::Tick()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425314)

<a id="sym-1425474"></a>

## UE::IoStore::FOnDemandIoStore::EnqueueMountRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 547 · prototype

```
void UE::IoStore::FOnDemandIoStore::EnqueueMountRequest(FOnDemandMountArgs && Args,FOnDemandMountCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425315)

<a id="sym-1425475"></a>

## UE::IoStore::FOnDemandIoStore::ProcessMountRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 548 · prototype

```
FIoStatus UE::IoStore::FOnDemandIoStore::ProcessMountRequest(FMountRequest & MountRequest)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425316)

<a id="sym-1425476"></a>

## UE::IoStore::FOnDemandIoStore::CompleteMountRequest

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 549 · prototype

```
void UE::IoStore::FOnDemandIoStore::CompleteMountRequest(FMountRequest & MountRequest,FOnDemandMountResult && MountResult)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425318)

<a id="sym-1425477"></a>

## UE::IoStore::FOnDemandIoStore::OnEncryptionKeyAdded

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 550 · prototype

```
void UE::IoStore::FOnDemandIoStore::OnEncryptionKeyAdded(const FGuid & Id,const FAES::FAESKey & Key)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425320)

<a id="sym-1425478"></a>

## UE::IoStore::FOnDemandIoStore::OnHostGroupRegistered

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 551 · prototype

```
void UE::IoStore::FOnDemandIoStore::OnHostGroupRegistered(const FName & HostGroup)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425321)

<a id="sym-1425479"></a>

## UE::IoStore::FOnDemandIoStore::CreateContainersFromToc

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 552 · prototype

```
FIoStatus UE::IoStore::FOnDemandIoStore::CreateContainersFromToc(FOnDemandMountArgs & MountArgs,TConstArrayView<FIoContainerId> Existing,TArray<FSharedOnDemandContainer> & Out)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425322)

<a id="sym-1425480"></a>

## UE::IoStore::FOnDemandIoStore::SetupHostGroup

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 556 · prototype

```
FIoStatus UE::IoStore::FOnDemandIoStore::SetupHostGroup(const FSharedOnDemandContainer & Container,const FOnDemandMountArgs & MountArgs)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425323)

<a id="sym-1425481"></a>

## operator <<

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 586 · prototype

```
FStringBuilderBase & operator <<(FStringBuilderBase & Sb,UE::IoStore::EOnDemandContainerFlags Flags)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425344)

<a id="sym-1425482"></a>

## LexToString

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandIoStore.h, строка 587 · prototype

```
FString LexToString(UE::IoStore::EOnDemandContainerFlags Flags)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425345)

<a id="sym-1425483"></a>

## UE::IoStore::TryConvertChunkIdToPackageName

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandMisc.cpp, строка 17 · function

```
FStringView UE::IoStore::TryConvertChunkIdToPackageName(const FIoChunkId & ChunkId,FUtf8StringBuilderBase & OutFilename,FStringBuilderBase & OutPackageName,FStringBuilderBase * OutError)
```

AST · строки 17–75

```
23 Объявляет — FUtf8StringView ContainerName;
24 Объявляет — FUtf8StringView Filename = FIoDispatcherInternal::GetFilename(ChunkId, OutFilename, ContainerName);
26 Если (Filename.IsEmpty())
28   Если (OutError != nullptr)
30     Операция — *OutError << TEXT("Filename missing for chunk ID '") << LexToString(ChunkId) << TEXT("'")
32   Возвращает FStringView()
35 Объявляет — bool bPackageDataChunk = false;
36 Выбор ветви — switch (ChunkId.GetChunkType())
38   Ветка EIoChunkType::ExportBundleData
39   Ветка EIoChunkType::BulkData
40   Ветка EIoChunkType::OptionalBulkData
41   Ветка EIoChunkType::MemoryMappedBulkData
42     Записывает в bPackageDataChunk значение true
43   Ветка default
44     Выходит из ближайшего цикла или switch — break;
45 Операция — ;
47 Если (bPackageDataChunk == false)
49   Если (OutError != nullptr)
51     Операция — *OutError << TEXT("Non package chunk ID '") << ChunkId << TEXT("'")
53   Возвращает FStringView()
56 Объявляет — FPackageId PackageId;
57 Вызывает FMemory::Memcpy(&PackageId, &ChunkId, sizeof(FPackageId))
59 Если (PackageId.IsValid() == false)
61   Если (OutError != nullptr)
63     Операция — *OutError << TEXT("Invalid package ID '") << LexToString(PackageId) << TEXT("'")
65   Возвращает FStringView()
68 Объявляет — FString Tmp(Filename);
69 Если (FPackageName::TryConvertFilenameToLongPackageName(Tmp, OutPackageName, OutError))
71   Возвращает OutPackageName.ToView()
74 Возвращает FStringView()
```

<a id="sym-1425484"></a>

## UE::IoStore::TryConvertChunkIdToPackageName

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandMisc.cpp, строка 77 · function

```
FString UE::IoStore::TryConvertChunkIdToPackageName(const FIoChunkId & ChunkId,FString & OutFilename,FStringBuilderBase * OutError)
```

AST · строки 77–87

```
82 Объявляет — TStringBuilder<128> Packagename;
83 Объявляет — TUtf8StringBuilder<128> Filename;
84 Объявляет — FStringView View = TryConvertChunkIdToPackageName(ChunkId, Filename, Packagename, OutError);
85 Записывает в OutFilename значение FString(Filename.ToView())
86 Возвращает FString(View)
```

<a id="sym-1425485"></a>

## UE::IoStore::TryConvertChunkIdToPackageName

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandMisc.h, строка 15 · prototype

```
UE_API FStringView UE::IoStore::TryConvertChunkIdToPackageName(const FIoChunkId & ChunkId,FUtf8StringBuilderBase & OutFilename,FStringBuilderBase & OutPackageName,FStringBuilderBase * OutError=nullptr)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425483)

<a id="sym-1425486"></a>

## UE::IoStore::TryConvertChunkIdToPackageName

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandMisc.h, строка 21 · prototype

```
UE_API FString UE::IoStore::TryConvertChunkIdToPackageName(const FIoChunkId & ChunkId,FString & OutFilename,FStringBuilderBase * OutError=nullptr)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425484)

<a id="sym-1425487"></a>

## UE::IoStore::FPlatformSocketSystem::Startup

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandModule.cpp, строка 25 · function

```
void UE::IoStore::FPlatformSocketSystem::Startup()
```

AST · строки 25–38

```
27 Объявляет — WSADATA WSAData;
28 Объявляет — const int Result = WSAStartup(MAKEWORD(2, 2), &WSAData);
29 Если (Result == 0)
31   Записывает в bLoaded значение true
33 Иначе
36   Вызывает LogError(TEXT("WSAStartup"), Result)
```

<a id="sym-1425488"></a>

## UE::IoStore::FPlatformSocketSystem::Cleanup

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandModule.cpp, строка 40 · function

```
void UE::IoStore::FPlatformSocketSystem::Cleanup()
```

AST · строки 40–55

```
42 Если (!bLoaded)
44   Завершает вызов без значения
47 Объявляет — const int Result = WSACleanup();
49 Если (Result != 0)
52   Объявляет — const int SystemError = WSAGetLastError();
53   Вызывает LogError(TEXT("WSACleanup"), SystemError)
```

<a id="sym-1425489"></a>

## UE::IoStore::FPlatformSocketSystem::LogError

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandModule.cpp, строка 59 · function

```
void UE::IoStore::FPlatformSocketSystem::LogError(const TCHAR * ErrorFunction,int ErrorCode)
```

AST · строки 59–64

```
61 Объявляет — TCHAR SystemErrorMsg[MAX_SPRINTF] = { 0 };
62 Вызывает FPlatformMisc::GetSystemErrorMessage(SystemErrorMsg, UE_ARRAY_COUNT(SystemErrorMsg), ErrorCode)
63 Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "%ls failed due to: %ls (%d)", ErrorFunction, SystemErrorMsg, ErrorCode)
```

<a id="sym-1425490"></a>

## UE::IoStore::FOnDemandIoStoreFactory::CreateInstance

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandModule.cpp, строка 85 · function

```
IOnDemandIoStore * UE::IoStore::FOnDemandIoStoreFactory::CreateInstance()
```

AST · строки 85–91

```
87 Вызывает check(IoStore == nullptr)
89 Записывает в IoStore значение MakeShared<FOnDemandIoStore>()
90 Возвращает IoStore.Get()
```

<a id="sym-1425491"></a>

## UE::IoStore::FOnDemandIoStoreFactory::DestroyInstance

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandModule.cpp, строка 93 · function

```
void UE::IoStore::FOnDemandIoStoreFactory::DestroyInstance(IOnDemandIoStore * Instance)
```

Передаёт управление IoStore.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает IoStore.Reset()
```

<a id="sym-1425492"></a>

## UE::IoStore::FIoStoreOnDemandModule::StartupModule

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandModule.cpp, строка 107 · prototype

```
void UE::IoStore::FIoStoreOnDemandModule::StartupModule()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425495)

<a id="sym-1425493"></a>

## UE::IoStore::FIoStoreOnDemandModule::ShutdownModule

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandModule.cpp, строка 108 · prototype

```
void UE::IoStore::FIoStoreOnDemandModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425496)

<a id="sym-1425494"></a>

## UE::IoStore::IMPLEMENT_MODULE

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandModule.cpp, строка 114 · prototype

```
UE::IoStore::IMPLEMENT_MODULE(UE::IoStore::FIoStoreOnDemandModule,IoStoreOnDemand)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1425495"></a>

## UE::IoStore::FIoStoreOnDemandModule::StartupModule

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandModule.cpp, строка 117 · function

```
void UE::IoStore::FIoStoreOnDemandModule::StartupModule()
```

AST · строки 117–121

```
119 Вызывает PlatformSocketSystem.Startup()
120 Вызывает IModularFeatures::Get().RegisterModularFeature(IOnDemandIoStoreFactory::FeatureName, Factory.Get())
```

<a id="sym-1425496"></a>

## UE::IoStore::FIoStoreOnDemandModule::ShutdownModule

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandModule.cpp, строка 123 · function

```
void UE::IoStore::FIoStoreOnDemandModule::ShutdownModule()
```

AST · строки 123–127

```
125 Вызывает IModularFeatures::Get().UnregisterModularFeature(IOnDemandIoStoreFactory::FeatureName, Factory.Get())
126 Вызывает PlatformSocketSystem.Cleanup()
```

<a id="sym-1425497"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::FOnDemandPackageStoreBackend

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 55 · prototype

```
UE::IoStore::FOnDemandPackageStoreBackend::FOnDemandPackageStoreBackend(TWeakPtr<FOnDemandIoStore> OnDemandIoStore)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425510)

<a id="sym-1425498"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::~FOnDemandPackageStoreBackend

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 56 · prototype

```
UE::IoStore::FOnDemandPackageStoreBackend::~FOnDemandPackageStoreBackend()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425511)

<a id="sym-1425499"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::NeedsUpdate

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 58 · prototype

```
void UE::IoStore::FOnDemandPackageStoreBackend::NeedsUpdate(EOnDemandPackageStoreUpdateMode Mode)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425512)

<a id="sym-1425500"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::OnMounted

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 60 · prototype

```
void UE::IoStore::FOnDemandPackageStoreBackend::OnMounted(TSharedRef<const FPackageStoreBackendContext> Context)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425513)

<a id="sym-1425501"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::BeginRead

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 61 · prototype

```
void UE::IoStore::FOnDemandPackageStoreBackend::BeginRead()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425514)

<a id="sym-1425502"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::EndRead

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 62 · prototype

```
void UE::IoStore::FOnDemandPackageStoreBackend::EndRead()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425515)

<a id="sym-1425503"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::GetPackageRedirectInfo

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 64 · prototype

```
bool UE::IoStore::FOnDemandPackageStoreBackend::GetPackageRedirectInfo(FPackageId PackageId,FName & OutSourcePackageName,FPackageId & OutRedirectedToPackageId)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425518)

<a id="sym-1425504"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::GetPackageStoreEntry

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 69 · prototype

```
EPackageStoreEntryStatus UE::IoStore::FOnDemandPackageStoreBackend::GetPackageStoreEntry(FPackageId PackageId,FName PackageName,FPackageStoreEntry & OutPackageStoreEntry)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425516)

<a id="sym-1425505"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::GetPackageStoreEntryInternal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 73 · prototype

```
EPackageStoreEntryStatus UE::IoStore::FOnDemandPackageStoreBackend::GetPackageStoreEntryInternal(FPackageId PackageId,FPackageStoreEntry & OutPackageStoreEntry)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425517)

<a id="sym-1425506"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::GetSoftReferences

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 76 · prototype

```
TConstArrayView<uint32> UE::IoStore::FOnDemandPackageStoreBackend::GetSoftReferences(FPackageId PackageId,TConstArrayView<FPackageId> & OutPackageIds)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425519)

<a id="sym-1425507"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::FindPackageEntry

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 79 · prototype

```
const FOnDemandPackageStoreEntry * UE::IoStore::FOnDemandPackageStoreBackend::FindPackageEntry(const FPackageId & PackageId,FPackageStoreEntry & OutPackageStoreEntry) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1425508"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::UpdateLookupTables

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 82 · prototype

```
void UE::IoStore::FOnDemandPackageStoreBackend::UpdateLookupTables(const TArray<FSharedOnDemandContainer> & AllContainers,const TArray<TBitArray<>> & ReferencedChunkEntryIndices)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425521)

<a id="sym-1425509"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::UpdateReferencedPackages

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 83 · prototype

```
void UE::IoStore::FOnDemandPackageStoreBackend::UpdateReferencedPackages(const TArray<TBitArray<>> & ReferencedChunkEntryIndices)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425522)

<a id="sym-1425510"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::FOnDemandPackageStoreBackend

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 92 · function

```
UE::IoStore::FOnDemandPackageStoreBackend::FOnDemandPackageStoreBackend(TWeakPtr<FOnDemandIoStore> OnDemandIoStore)
```

AST · строки 92–95

```
93 Инициализирует — : OnDemandIoStore(MoveTemp(OnDemandIoStore))
94 Пустое тело функции.
```

<a id="sym-1425511"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::~FOnDemandPackageStoreBackend

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 97 · function

```
UE::IoStore::FOnDemandPackageStoreBackend::~FOnDemandPackageStoreBackend()
```

AST · строки 97–99

```
98 Пустое тело функции.
```

<a id="sym-1425512"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::NeedsUpdate

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 101 · function

```
void UE::IoStore::FOnDemandPackageStoreBackend::NeedsUpdate(EOnDemandPackageStoreUpdateMode Mode)
```

AST · строки 101–112

```
103 Если (Mode == EOnDemandPackageStoreUpdateMode::Full)
105   Вызывает NeedsUpdateMode.store(EOnDemandPackageStoreUpdateMode::Full)
107 Иначе
107   Если (Mode == EOnDemandPackageStoreUpdateMode::ReferencedPackages)
109     Объявляет — EOnDemandPackageStoreUpdateMode Expected = EOnDemandPackageStoreUpdateMode::None;
110     Вызывает NeedsUpdateMode.compare_exchange_strong(Expected, EOnDemandPackageStoreUpdateMode::ReferencedPackages)
```

<a id="sym-1425513"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::OnMounted

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 114 · function

```
void UE::IoStore::FOnDemandPackageStoreBackend::OnMounted(TSharedRef<const FPackageStoreBackendContext> Context)
```

AST · строки 114–116

```
115 Пустое тело функции.
```

<a id="sym-1425514"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::BeginRead

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 118 · function

```
void UE::IoStore::FOnDemandPackageStoreBackend::BeginRead()
```

AST · строки 118–157

```
120 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOnDemandPackageStoreBackend::BeginRead)
122 Объявляет — EOnDemandPackageStoreUpdateMode LocalNeedsUpdate = NeedsUpdateMode.exchange(EOnDemandPackageStoreUpdateMode::None);
124 Если (LocalNeedsUpdate == EOnDemandPackageStoreUpdateMode::None)
126   Вызывает Mutex.Lock()
127   Завершает вызов без значения
130 Объявляет — TArray<TBitArray<>> ReferencedChunkEntryIndices;
131 Объявляет — TSharedPtr<FOnDemandIoStore> PinOnDemandIoStore = OnDemandIoStore.Pin();
133 Если (LocalNeedsUpdate == EOnDemandPackageStoreUpdateMode::Full)
135   Объявляет — TArray<FSharedOnDemandContainer> AllContainers;
136   Если (PinOnDemandIoStore.IsValid())
138     Объявляет — const bool bPackageStore = true;
139     Вызывает PinOnDemandIoStore->GetReferencedContent(AllContainers, ReferencedChunkEntryIndices, bPackageStore)
141   Вызывает Mutex.Lock()
142   Вызывает UpdateLookupTables(AllContainers, ReferencedChunkEntryIndices)
144 Иначе
146   Вызывает ensure(LocalNeedsUpdate == EOnDemandPackageStoreUpdateMode::ReferencedPackages)
147   Если (PinOnDemandIoStore.IsValid())
149     Перебор — for (const FContainer& Container : Containers)
151       Вызывает ReferencedChunkEntryIndices.Add(PinOnDemandIoStore->GetReferencedContent(Container.Container))
154   Вызывает Mutex.Lock()
155   Вызывает UpdateReferencedPackages(ReferencedChunkEntryIndices)
```

<a id="sym-1425515"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::EndRead

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 159 · function

```
void UE::IoStore::FOnDemandPackageStoreBackend::EndRead()
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает Mutex.Unlock()
```

<a id="sym-1425516"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::GetPackageStoreEntry

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 164 · function

```
EPackageStoreEntryStatus UE::IoStore::FOnDemandPackageStoreBackend::GetPackageStoreEntry(FPackageId PackageId,FName PackageName,FPackageStoreEntry & OutPackageStoreEntry)
```

AST · строки 164–211

```
169 Объявляет — const FOnDemandPackageStoreEntry* PackageEntry = FindPackageEntry(PackageId, OutPackageStoreEntry);
170 Если (PackageEntry == nullptr)
172   Возвращает EPackageStoreEntryStatus::Missing
175 Если (PackageEntry->IsReferenced || IsPackageStreamingEnabled())
177   Возвращает EPackageStoreEntryStatus::Ok
180 Объявляет — EPackageStoreEntryStatus EntryStatus = EPackageStoreEntryStatus::NotInstalled;
181 Ветка препроцессора — #if !UE_BUILD_SHIPPING
182   Если (TSharedPtr<FOnDemandIoStore> Pinned = OnDemandIoStore.Pin(); Pinned.IsValid())
184     Если (IOnDemandDevelopmentExtension* Ext = Pinned->TryGetDevelopmentExtension())
186       Если (PackageName.IsNone())
188         Объявляет — TUtf8StringBuilder<128> Filename;
189         Объявляет — TStringBuilder<128> Sb;
191         Если (FStringView PackageNameView = TryConvertChunkIdToPackageName(CreatePackageDataChunkId(PackageId), Filename, Sb); PackageNameView.IsEmpty() == false)
195           Записывает в PackageName значение FName(PackageNameView)
199       Если (EPackageStoreEntryStatus Override = Ext->GetUnreferencedPackageStoreEntryStatus( PackageName, PackageId, OutPackageStoreEntry, IsDevModeEnabled()); Override == EPackageStoreEntryStatus::Missing)
205         Записывает в EntryStatus значение Override
210 Возвращает EntryStatus
```

<a id="sym-1425517"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::GetPackageStoreEntryInternal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 213 · function

```
EPackageStoreEntryStatus UE::IoStore::FOnDemandPackageStoreBackend::GetPackageStoreEntryInternal(FPackageId PackageId,FPackageStoreEntry & OutPackageStoreEntry)
```

AST · строки 213–223

```
217 Если (const FOnDemandPackageStoreEntry* PackageEntry = FindPackageEntry(PackageId, OutPackageStoreEntry))
219   Возвращает EPackageStoreEntryStatus::Ok
222 Возвращает EPackageStoreEntryStatus::Missing
```

<a id="sym-1425518"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::GetPackageRedirectInfo

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 225 · function

```
bool UE::IoStore::FOnDemandPackageStoreBackend::GetPackageRedirectInfo(FPackageId PackageId,FName & OutSourcePackageName,FPackageId & OutRedirectedToPackageId)
```

AST · строки 225–256

```
230 Перебор — for (const FContainer& Container : Containers)
232   Если (const FRedirect* Redirect = Container.RedirectMap.Find(PackageId))
234     Записывает в OutSourcePackageName значение Redirect->Key
235     Записывает в OutRedirectedToPackageId значение Redirect->Value
236     Возвращает true
239   Если (const FName* SourcePkgName = Container.LocalizedMap.Find(PackageId))
241     Объявляет — const FName LocalizedPkgName = FPackageLocalizationManager::Get().FindLocalizedPackageName(*SourcePkgName);
242     Если (LocalizedPkgName.IsNone() == false)
244       Объявляет — const FPackageId LocalizedPkgId = FPackageId::FromName(LocalizedPkgName);
245       Если (Container.EntryMap.Find(LocalizedPkgId))
247         Записывает в OutSourcePackageName значение *SourcePkgName
248         Записывает в OutRedirectedToPackageId значение LocalizedPkgId
249         Возвращает true
255 Возвращает false
```

<a id="sym-1425519"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::GetSoftReferences

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 258 · function

```
TConstArrayView<uint32> UE::IoStore::FOnDemandPackageStoreBackend::GetSoftReferences(FPackageId PackageId,TConstArrayView<FPackageId> & OutPackageIds)
```

AST · строки 258–269

```
260 Перебор — for (const FContainer& Container : Containers)
262   Если (const FFilePackageStoreEntrySoftReferences* SoftRefs = Container.SoftRefs.FindRef(PackageId))
264     Записывает в OutPackageIds значение Container.Container->Header->SoftPackageReferences.PackageIds
265     Возвращает TConstArrayView<uint32>(SoftRefs->Indices.Data(), SoftRefs->Indices.Num())
268 Возвращает TConstArrayView<uint32>()
```

<a id="sym-1425520"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::FindPackageEntry

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 271 · function

```
const FOnDemandPackageStoreBackend::FOnDemandPackageStoreEntry * UE::IoStore::FOnDemandPackageStoreBackend::FindPackageEntry(const FPackageId & PackageId,FPackageStoreEntry & OutPackageStoreEntry) const
```

AST · строки 271–293

```
275 Перебор — for (const FContainer& Container : Containers)
277   Если (const FOnDemandPackageStoreEntry* PackageEntry = Container.EntryMap.Find(PackageId))
279     Объявляет — const FIoContainerHeader& ContainerHeader = *Container.Container->Header;
280     Объявляет — const FFilePackageStoreEntry* PackageStoreEntries = reinterpret_cast<const FFilePackageStoreEntry*>(ContainerHeader.StoreEntries.GetData());
281     Объявляет — const FFilePackageStoreEntry& PackageStoreEntry = *(PackageStoreEntries + PackageEntry->PackageEntryIndex);
283     Записывает в OutPackageStoreEntry.ImportedPackageIds значение MakeArrayView(PackageStoreEntry.ImportedPackages.Data(), PackageStoreEntry.ImportedPackages.Num())
285     Записывает в OutPackageStoreEntry.ShaderMapHashes значение MakeArrayView(PackageStoreEntry.ShaderMapHashes.Data(), PackageStoreEntry.ShaderMapHashes.Num())
288     Возвращает PackageEntry
292 Возвращает nullptr
```

<a id="sym-1425521"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::UpdateLookupTables

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 295 · function

```
void UE::IoStore::FOnDemandPackageStoreBackend::UpdateLookupTables(const TArray<FSharedOnDemandContainer> & AllContainers,const TArray<TBitArray<>> & ReferencedChunkEntryIndices)
```

AST · строки 295–382

```
297 Вызывает check(Mutex.IsLocked())
298 Вызывает check(ReferencedChunkEntryIndices.Num() == AllContainers.Num())
300 Вызывает Containers.Empty(AllContainers.Num())
302 Перебор — for (int32 ContainerIdx = 0; const FSharedOnDemandContainer& SharedContainer : AllContainers)
304   Объявляет — FContainer& Container = Containers.AddDefaulted_GetRef();
305   Записывает в Container.Container значение SharedContainer
306   Объявляет — FEntryMap& EntryMap = Container.EntryMap;
307   Объявляет — const FIoContainerHeader& Hdr = *SharedContainer->Header;
309   Вызывает EntryMap.Reserve(Hdr.PackageIds.Num())
311   Объявляет — TConstArrayView<FFilePackageStoreEntry> Entries( reinterpret_cast<const FFilePackageStoreEntry*>(Hdr.StoreEntries.GetData()), Hdr.PackageIds.Num());
315   Объявляет — TConstArrayView<FFilePackageStoreEntrySoftReferences> AllSoftReferences;
316   Если (Hdr.SoftPackageReferences.bContainsSoftPackageReferences)
318     Записывает в AllSoftReferences значение MakeArrayView<const FFilePackageStoreEntrySoftReferences>( reinterpret_cast<const FFilePackageStoreEntrySoftReferences*>(Hdr.SoftPackageReferences.PackageIndices.GetData()), Hdr.PackageIds.Num())
321     Вызывает Container.SoftRefs.Reserve(Hdr.PackageIds.Num())
324   Вызывает check(ReferencedChunkEntryIndices[ContainerIdx].Num() == SharedContainer->GetNumChunks())
326   Перебор — for (int32 EntryIdx = 0; const FFilePackageStoreEntry& Entry : Entries)
328     Объявляет — const FPackageId PkgId = Hdr.PackageIds[EntryIdx];
329     Объявляет — const FIoChunkId PkgChunkId = CreatePackageDataChunkId(PkgId);
330     Объявляет — const int32 PkgChunkIdx = SharedContainer->FindChunkEntryIndex(PkgChunkId);
331     Вызывает check(PkgChunkIdx != INDEX_NONE)
332     Объявляет — const bool IsReferenced = ReferencedChunkEntryIndices[ContainerIdx][PkgChunkIdx];
334     Вызывает EntryMap.Add(PkgId, FOnDemandPackageStoreEntry { .PackageEntryIndex = uint32(EntryIdx), .IsReferenced = uint32(IsReferenced), .ChunkEntryIndex = PkgChunkIdx })
341     Если (AllSoftReferences.IsEmpty() == false)
343       Объявляет — const FFilePackageStoreEntrySoftReferences& SoftRefs = AllSoftReferences[EntryIdx];
344       Если (SoftRefs.Indices.Num() > 0)
346         Вызывает Container.SoftRefs.Add(PkgId, &SoftRefs)
349     Операция — ++EntryIdx
351   Вызывает EntryMap.Shrink()
352   Вызывает Container.SoftRefs.Shrink()
354   Объявляет — FLocalizedMap& LocalizedMap = Container.LocalizedMap;
355   Перебор — for (const FIoContainerHeaderLocalizedPackage& Localized : Hdr.LocalizedPackages)
357     Объявляет — FName& SourcePackageName = LocalizedMap.FindOrAdd(Localized.SourcePackageId);
358     Если (SourcePackageName.IsNone())
360       Объявляет — FDisplayNameEntryId NameEntry = Hdr.RedirectsNameMap[Localized.SourcePackageName.GetIndex()];
361       Записывает в SourcePackageName значение NameEntry.ToName(Localized.SourcePackageName.GetNumber())
364   Вызывает LocalizedMap.Shrink()
366   Объявляет — FRedirectMap& RedirectMap = Container.RedirectMap;
367   Перебор — for (const FIoContainerHeaderPackageRedirect& Redirect : Hdr.PackageRedirects)
369     Объявляет — FRedirect& RedirectEntry = RedirectMap.FindOrAdd(Redirect.SourcePackageId);
370     Объявляет — FName& SourcePackageName = RedirectEntry.Key;
371     Если (SourcePackageName.IsNone())
373       Объявляет — FDisplayNameEntryId NameEntry = Hdr.RedirectsNameMap[Redirect.SourcePackageName.GetIndex()];
374       Записывает в SourcePackageName значение NameEntry.ToName(Redirect.SourcePackageName.GetNumber())
375       Записывает в RedirectEntry.Value значение Redirect.TargetPackageId
378   Вызывает RedirectMap.Shrink()
380   Операция — ++ContainerIdx
```

<a id="sym-1425522"></a>

## UE::IoStore::FOnDemandPackageStoreBackend::UpdateReferencedPackages

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 384 · function

```
void UE::IoStore::FOnDemandPackageStoreBackend::UpdateReferencedPackages(const TArray<TBitArray<>> & ReferencedChunkEntryIndices)
```

AST · строки 384–422

```
386 Вызывает check(Mutex.IsLocked())
388 Если (ReferencedChunkEntryIndices.IsEmpty())
390   Перебор — for (FContainer& Container : Containers)
392     Перебор — for (TPair<FPackageId, FOnDemandPackageStoreEntry>& Kv : Container.EntryMap)
394       Записывает в Kv.Value.IsReferenced значение 0
398 Иначе
400   Вызывает check(ReferencedChunkEntryIndices.Num() == Containers.Num())
401   Перебор — for (int32 ContainerIdx = 0; FContainer& Container : Containers)
403     Объявляет — const TBitArray<>& Refs = ReferencedChunkEntryIndices[ContainerIdx];
404     Если (Refs.IsEmpty())
406       Перебор — for (TPair<FPackageId, FOnDemandPackageStoreEntry>& Kv : Container.EntryMap)
408         Записывает в Kv.Value.IsReferenced значение false
411     Иначе
413       Вызывает ensure(Container.Container->GetNumChunks() == Refs.Num())
414       Перебор — for (TPair<FPackageId, FOnDemandPackageStoreEntry>& Kv : Container.EntryMap)
416         Записывает в Kv.Value.IsReferenced значение Refs[Kv.Value.ChunkEntryIndex]
419     Операция — ++ContainerIdx
```

<a id="sym-1425523"></a>

## UE::IoStore::MakeOnDemandPackageStoreBackend

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.cpp, строка 425 · function

```
TSharedPtr<IOnDemandPackageStoreBackend> UE::IoStore::MakeOnDemandPackageStoreBackend(TWeakPtr<FOnDemandIoStore> OnDemandIoStore)
```

AST · строки 425–428

```
427 Возвращает MakeShared<FOnDemandPackageStoreBackend>(MoveTemp(OnDemandIoStore))
```

<a id="sym-1425524"></a>

## UE::IoStore::IOnDemandPackageStoreBackend::~IOnDemandPackageStoreBackend

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.h, строка 27 · prototype

```
UE::IoStore::IOnDemandPackageStoreBackend::~IOnDemandPackageStoreBackend()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1425525"></a>

## UE::IoStore::IOnDemandPackageStoreBackend::GetPackageStoreEntryInternal

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.h, строка 29 · prototype

```
EPackageStoreEntryStatus UE::IoStore::IOnDemandPackageStoreBackend::GetPackageStoreEntryInternal(FPackageId PackageId,FPackageStoreEntry & Out)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425526"></a>

## UE::IoStore::IOnDemandPackageStoreBackend::NeedsUpdate

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.h, строка 30 · prototype

```
void UE::IoStore::IOnDemandPackageStoreBackend::NeedsUpdate(EOnDemandPackageStoreUpdateMode Mode=EOnDemandPackageStoreUpdateMode::Full)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425527"></a>

## UE::IoStore::MakeOnDemandPackageStoreBackend

Source/Runtime/Experimental/IoStore/OnDemand/Private/OnDemandPackageStoreBackend.h, строка 33 · prototype

```
TSharedPtr<IOnDemandPackageStoreBackend> UE::IoStore::MakeOnDemandPackageStoreBackend(TWeakPtr<FOnDemandIoStore> OnDemandIoStore)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425523)

<a id="sym-1425528"></a>

## LLM_DEFINE_TAG

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 22 · prototype

```
LLM_DEFINE_TAG(Ias)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1425529"></a>

## UE::IoStore::IsDevModeEnabled

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 31 · prototype

```
bool UE::IoStore::IsDevModeEnabled()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425275)

<a id="sym-1425530"></a>

## UE::IoStore::CalculateRequestQueueLengthMax

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 35 · prototype

```
int32 UE::IoStore::CalculateRequestQueueLengthMax()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424750)

<a id="sym-1425531"></a>

## UE::IoStore::GetHttpRateLimitKiBPerSecond

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 36 · prototype

```
int32 UE::IoStore::GetHttpRateLimitKiBPerSecond()
```

[Разбор связанной реализации](symbols-1425.md#sym-1424751)

<a id="sym-1425532"></a>

## UE::IoStore::__anon998469240102

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 83 · function

```
UE::IoStore::__anon998469240102()
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — []
84 Вызывает FOnDemandContentInstallerStats::LogAnalytics()
```

<a id="sym-1425533"></a>

## UE::IoStore::OnDemandSetImmediateAnalyticHandler

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 93 · function

```
void UE::IoStore::OnDemandSetImmediateAnalyticHandler(FOnDemandImmediateAnalyticHandler && EventHandler)
```

AST · строки 93–110

```
95 Объявляет — TUniqueLock Lock(OnDemandImmediateAnalyticEventHandlerMutex);
96 Записывает в OnDemandImmediateAnalyticEventHandler значение MoveTemp(EventHandler)
98 Если (OnDemandImmediateAnalyticEventHandler.EventHandler)
100   Если (GIaxImmediateAnalyticsChance > 0.0f && FMath::FRand() <= GIaxImmediateAnalyticsChance)
102     Перебор — for (FOnDemandImmediateAnalytic& QueuedEvent : QueuedOnDemandImmediateAnalyticEventStartupEvents)
104       Вызывает OnDemandImmediateAnalyticEventHandler.EventHandler(MoveTemp(QueuedEvent))
108   Вызывает QueuedOnDemandImmediateAnalyticEventStartupEvents.Empty()
```

<a id="sym-1425534"></a>

## UE::IoStore::SendImmediateAnalytic

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 112 · function

```
void UE::IoStore::SendImmediateAnalytic(FOnDemandImmediateAnalytic && Event)
```

AST · строки 112–130

```
114 Если (GIaxImmediateAnalyticsChance > 0.0f && FMath::FRand() <= GIaxImmediateAnalyticsChance)
116   Объявляет — TUniqueLock Lock(OnDemandImmediateAnalyticEventHandlerMutex);
118   Если (OnDemandImmediateAnalyticEventHandler.EventHandler)
120     Вызывает OnDemandImmediateAnalyticEventHandler.EventHandler(MoveTemp(Event))
122   Иначе
124     Если (ensure(QueuedOnDemandImmediateAnalyticEventStartupEvents.Num() < 16))
126       Вызывает QueuedOnDemandImmediateAnalyticEventStartupEvents.Add(MoveTemp(Event))
```

<a id="sym-1425535"></a>

## UE::IoStore::MakeAnalyticsEventFromResult

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 132 · function

```
FOnDemandImmediateAnalytic UE::IoStore::MakeAnalyticsEventFromResult(const TCHAR * EventName,const FResult & Result)
```

AST · строки 132–153

```
134 Объявляет — FString ErrorCode;
135 Объявляет — FString ErrorJson;
137 Если (!Result.HasError())
139   Записывает в ErrorCode значение TEXTVIEW("Success")
140   Записывает в ErrorJson значение TEXTVIEW("{\"Root\":{\"ErrorCodeString\":\"Success\", \"ModuleIdString\":\"UnifiedError\"}}")
142 Иначе
144   Записывает в ErrorCode значение FString(Result.GetError().GetModuleIdAndErrorCodeString())
145   Записывает в ErrorJson значение Result.GetError().SerializeToJsonForAnalytics()
148 Возвращает FOnDemandImmediateAnalytic { .EventName = EventName, .AnalyticsArray = MakeAnalyticsEventAttributeArray(TEXT("ErrorCode"), ErrorCode, TEXT("ErrorJson"), FJsonFragment(MoveTemp(ErrorJson))) }
```

<a id="sym-1425536"></a>

## UE::IoStore::TryGetLineNo

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 156 · function

```
int32 UE::IoStore::TryGetLineNo(const UE::UnifiedError::FError & Error)
```

AST · строки 156–166

```
158 Объявляет — int32 LineNo = -1;
159 Объявляет — const UE::IoStore::OnDemand::FInstallCacheErrorContext* ErrorCtx = Error.GetErrorContext<UE::IoStore::OnDemand::FInstallCacheErrorContext>();
161 Если (ErrorCtx)
163   Записывает в LineNo значение ErrorCtx->State.LineNo
165 Возвращает LineNo
```

<a id="sym-1425537"></a>

## UE::IoStore::TryGetLineNo

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 168 · function

```
int32 UE::IoStore::TryGetLineNo(const FResult & Result)
```

AST · строки 168–176

```
170 Объявляет — int32 LineNo = -1;
171 Если (Result.HasError())
173   Записывает в LineNo значение TryGetLineNo(Result.GetError())
175 Возвращает LineNo
```

<a id="sym-1425538"></a>

## UE::IoStore::BytesToApproxMB

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 179 · function

```
int32 UE::IoStore::BytesToApproxMB(uint64 Bytes)
```

Возвращает результат int32 с аргументами Bytes >> 20. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает int32(Bytes >> 20)
```

<a id="sym-1425539"></a>

## UE::IoStore::BytesToApproxKB

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 180 · function

```
int32 UE::IoStore::BytesToApproxKB(uint64 Bytes)
```

Возвращает результат int32 с аргументами Bytes >> 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает int32(Bytes >> 10)
```

<a id="sym-1425540"></a>

## UE::IoStore::FIncrementalVariance::FIncrementalVariance

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 190 · function

```
UE::IoStore::FIncrementalVariance::FIncrementalVariance()
```

AST · строки 190–196

```
191 Инициализирует — : Count(0) , Mean(0.0) , VarianceAccumulator(0.0)
194 Пустое тело функции.
```

<a id="sym-1425541"></a>

## UE::IoStore::FIncrementalVariance::GetCount

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 198 · function

```
uint64 UE::IoStore::FIncrementalVariance::GetCount() const
```

AST · строки 198–201

```
200 Возвращает Count
```

<a id="sym-1425542"></a>

## UE::IoStore::FIncrementalVariance::GetMean

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 203 · function

```
double UE::IoStore::FIncrementalVariance::GetMean() const
```

AST · строки 203–206

```
205 Возвращает Mean
```

<a id="sym-1425543"></a>

## UE::IoStore::FIncrementalVariance::GetVariance

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 213 · function

```
double UE::IoStore::FIncrementalVariance::GetVariance() const
```

AST · строки 213–224

```
215 Объявляет — double Result = 0.0;
217 Если (Count > 1)
220   Записывает в Result значение VarianceAccumulator / double(Count - 1)
223 Возвращает Result
```

<a id="sym-1425544"></a>

## UE::IoStore::FIncrementalVariance::GetDeviation

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 231 · function

```
double UE::IoStore::FIncrementalVariance::GetDeviation() const
```

AST · строки 231–245

```
233 Объявляет — double Result = 0.0;
235 Если (Count > 1)
238   Объявляет — double DeviationSqrd = VarianceAccumulator / double(Count - 1);
241   Записывает в Result значение sqrt(DeviationSqrd)
244 Возвращает Result
```

<a id="sym-1425545"></a>

## UE::IoStore::FIncrementalVariance::Increment

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 252 · function

```
void UE::IoStore::FIncrementalVariance::Increment(const double InSample)
```

AST · строки 252–258

```
254 Операция — Count++
255 Объявляет — const double OldMean = Mean;
256 Обновляет Mean операцией += с ((InSample - Mean) / double(Count))
257 Обновляет VarianceAccumulator операцией += с ((InSample - Mean) * (InSample - OldMean))
```

<a id="sym-1425546"></a>

## UE::IoStore::FIncrementalVariance::Merge

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 265 · function

```
void UE::IoStore::FIncrementalVariance::Merge(const FIncrementalVariance & Other)
```

AST · строки 265–295

```
268 Если (Other.Count == 0)
270   Завершает вызов без значения
274 Если (Count == 0)
276   Записывает в Count значение Other.Count
277   Записывает в Mean значение Other.Mean
278   Записывает в VarianceAccumulator значение Other.VarianceAccumulator
279   Завершает вызов без значения
282 Объявляет — const double TotalPopulation = static_cast<double>(Count + Other.Count);
283 Объявляет — const double MeanDifference = Mean - Other.Mean;
284 Объявляет — const double A = (double(Count - 1) * GetVariance()) + (double(Other.Count - 1) * Other.GetVariance());
285 Объявляет — const double B = (MeanDifference) * (MeanDifference) * (double(Count) * double(Other.Count) / TotalPopulation);
286 Объявляет — const double MergedVariance = (A + B) / (TotalPopulation - 1);
288 Объявляет — const uint64 NewCount = Count + Other.Count;
289 Объявляет — const double NewMean = ((Mean * double(Count)) + (Other.Mean * double(Other.Count))) / double(NewCount);
290 Объявляет — const double NewVarianceAccumulator = MergedVariance * double(NewCount - 1);
292 Записывает в Count значение NewCount
293 Записывает в Mean значение NewMean
294 Записывает в VarianceAccumulator значение NewVarianceAccumulator
```

<a id="sym-1425547"></a>

## UE::IoStore::FIncrementalVariance::Reset

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 300 · function

```
void UE::IoStore::FIncrementalVariance::Reset()
```

AST · строки 300–305

```
302 Записывает в Count значение 0
303 Записывает в Mean значение 0.0
304 Записывает в VarianceAccumulator значение 0.0
```

<a id="sym-1425548"></a>

## UE::IoStore::FDeltaTracking::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 316 · function

```
int64 UE::IoStore::FDeltaTracking::Get(FStringView Name,int64 Value)
```

AST · строки 316–330

```
318 Если (int64* PrevValue = IntTotals.FindByHash(GetTypeHash(Name), Name))
320   Объявляет — const int64 Delta = Value - *PrevValue;
321   Записывает в *PrevValue значение Value
323   Возвращает Delta
325 Иначе
327   Вызывает IntTotals.Add(FString(Name), Value)
328   Возвращает Value
```

<a id="sym-1425549"></a>

## UE::IoStore::FDeltaTracking::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 332 · function

```
uint32 UE::IoStore::FDeltaTracking::Get(FStringView Name,uint32 Value)
```

AST · строки 332–335

```
334 Возвращает static_cast<uint32>(Get(Name, static_cast<int64>(Value)))
```

<a id="sym-1425550"></a>

## UE::IoStore::FDeltaTracking::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 337 · function

```
double UE::IoStore::FDeltaTracking::Get(FStringView Name,double Value)
```

AST · строки 337–351

```
339 Если (double* PrevValue = RealTotals.FindByHash(GetTypeHash(Name), Name))
341   Объявляет — const double Delta = Value - *PrevValue;
342   Записывает в *PrevValue значение Value
344   Возвращает Delta
346 Иначе
348   Вызывает RealTotals.Add(FString(Name), 0.0)
349   Возвращает Value
```

<a id="sym-1425551"></a>

## UE::IoStore::FDiskWriteRate::FDiskWriteRate

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 363 · function

```
UE::IoStore::FDiskWriteRate::FDiskWriteRate(double InWindowSpanSeconds=5.0,double InBucketWidthSeconds=0.050)
```

AST · строки 363–370

```
364 Инициализирует — : WindowSpan(InWindowSpanSeconds) , BucketWidth(InBucketWidthSeconds) , StartTime(FPlatformTime::Seconds()) , NumBuckets(FMath::Max(1, FMath::CeilToInt32(InWindowSpanSeconds / InBucketWidthSeconds)))
369 Вызывает Buckets.SetNumZeroed(NumBuckets)
```

<a id="sym-1425552"></a>

## UE::IoStore::FDiskWriteRate::SubmitWrite

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 372 · function

```
void UE::IoStore::FDiskWriteRate::SubmitWrite(uint64 Bytes)
```

AST · строки 372–379

```
374 Объявляет — TUniqueLock Lock(BucketCS);
375 Объявляет — const int64 Idx = CurrentIndex();
376 Вызывает Advance(Idx)
377 Обновляет Buckets[Idx % NumBuckets] операцией += с Bytes
378 Обновляет TotalBytes операцией += с Bytes
```

<a id="sym-1425553"></a>

## UE::IoStore::FDiskWriteRate::GetBytesPerSecond

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 381 · function

```
double UE::IoStore::FDiskWriteRate::GetBytesPerSecond()
```

AST · строки 381–386

```
383 Объявляет — TUniqueLock Lock(BucketCS);
384 Вызывает Advance(CurrentIndex())
385 Возвращает static_cast<double>(TotalBytes) / WindowSpan
```

<a id="sym-1425554"></a>

## UE::IoStore::FDiskWriteRate::GetMegabytesPerSecond

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 388 · function

```
double UE::IoStore::FDiskWriteRate::GetMegabytesPerSecond()
```

AST · строки 388–391

```
390 Возвращает GetBytesPerSecond() / (1024.0 * 1024.0)
```

<a id="sym-1425555"></a>

## UE::IoStore::FDiskWriteRate::CurrentIndex

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 394 · function

```
int64 UE::IoStore::FDiskWriteRate::CurrentIndex() const
```

AST · строки 394–397

```
396 Возвращает static_cast<int64>((FPlatformTime::Seconds() - StartTime) / BucketWidth)
```

<a id="sym-1425556"></a>

## UE::IoStore::FDiskWriteRate::Advance

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 399 · function

```
void UE::IoStore::FDiskWriteRate::Advance(int64 Idx)
```

AST · строки 399–423

```
401 Если (Idx <= LastBucketIndex)
403   Завершает вызов без значения
406 Объявляет — const int64 Delta = Idx - LastBucketIndex;
407 Если (Delta >= NumBuckets)
409   Вызывает FMemory::Memzero(Buckets.GetData(), Buckets.Num() * sizeof(Buckets[0]))
410   Записывает в TotalBytes значение 0
412 Иначе
414   Цикл — for (int64 i = LastBucketIndex + 1; i <= Idx; ++i)
416     Объявляет — const int32 Slot = i % NumBuckets;
417     Обновляет TotalBytes операцией -= с Buckets[Slot]
418     Записывает в Buckets[Slot] значение 0
422 Записывает в LastBucketIndex значение Idx
```

<a id="sym-1425557"></a>

## UE::IoStore::TCounterInt::TCounterInt

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 448 · function

```
UE::IoStore::TCounterInt::TCounterInt(...)
```

AST · строки 448–448

```
448 Пустое тело функции.
```

<a id="sym-1425558"></a>

## UE::IoStore::TCounterInt::Set

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 449 · function

```
void UE::IoStore::TCounterInt::Set(int64 i)
```

Выполняет присваивание V из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 449–449

```
449 Записывает в V значение i
```

<a id="sym-1425559"></a>

## UE::IoStore::TCounterInt::Add

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 450 · function

```
void UE::IoStore::TCounterInt::Add(int64 d)
```

AST · строки 450–450

```
450 Обновляет V операцией += с d
```

<a id="sym-1425560"></a>

## UE::IoStore::TCounterInt::Subtract

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 451 · function

```
void UE::IoStore::TCounterInt::Subtract(int64 d)
```

AST · строки 451–451

```
451 Обновляет V операцией -= с d
```

<a id="sym-1425561"></a>

## UE::IoStore::TCounterInt::Increment

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 452 · function

```
void UE::IoStore::TCounterInt::Increment()
```

AST · строки 452–452

```
452 Операция — V++
```

<a id="sym-1425562"></a>

## UE::IoStore::TCounterInt::Decrement

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 453 · function

```
void UE::IoStore::TCounterInt::Decrement()
```

AST · строки 453–453

```
453 Операция — --V
```

<a id="sym-1425563"></a>

## UE::IoStore::TCounterInt::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 454 · function

```
int64 UE::IoStore::TCounterInt::Get() const
```

AST · строки 454–454

```
454 Возвращает V
```

<a id="sym-1425564"></a>

## UE::IoStore::TCounterFloat::TCounterFloat

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 460 · function

```
UE::IoStore::TCounterFloat::TCounterFloat(...)
```

AST · строки 460–460

```
460 Пустое тело функции.
```

<a id="sym-1425565"></a>

## UE::IoStore::TCounterFloat::Set

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 461 · function

```
void UE::IoStore::TCounterFloat::Set(Type i)
```

Выполняет присваивание V из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 461–461

```
461 Записывает в V значение i
```

<a id="sym-1425566"></a>

## UE::IoStore::TCounterFloat::Add

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 462 · function

```
void UE::IoStore::TCounterFloat::Add(Type d)
```

AST · строки 462–462

```
462 Обновляет V операцией += с d
```

<a id="sym-1425567"></a>

## UE::IoStore::TCounterFloat::Increment

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 463 · function

```
void UE::IoStore::TCounterFloat::Increment()
```

AST · строки 463–463

```
463 Обновляет V операцией += с 1
```

<a id="sym-1425568"></a>

## UE::IoStore::TCounterFloat::Decrement

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 464 · function

```
void UE::IoStore::TCounterFloat::Decrement()
```

AST · строки 464–464

```
464 Обновляет V операцией -= с 1
```

<a id="sym-1425569"></a>

## UE::IoStore::TCounterFloat::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 465 · function

```
Type UE::IoStore::TCounterFloat::Get() const
```

AST · строки 465–465

```
465 Возвращает V
```

<a id="sym-1425570"></a>

## UE::IoStore::TCounterFloat::TCounterFloat

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 472 · function

```
UE::IoStore::TCounterFloat::TCounterFloat(...)
```

AST · строки 472–472

```
472 Пустое тело функции.
```

<a id="sym-1425571"></a>

## UE::IoStore::TCounterFloat::Set

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 473 · function

```
void UE::IoStore::TCounterFloat::Set(Type i)
```

Передаёт управление V.store с аргументами i , std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 473–473

```
473 Вызывает V.store(i , std::memory_order_relaxed)
```

<a id="sym-1425572"></a>

## UE::IoStore::TCounterFloat::Add

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 474 · function

```
void UE::IoStore::TCounterFloat::Add(Type d)
```

Передаёт управление V.fetch_add с аргументами d, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 474–474

```
474 Вызывает V.fetch_add(d, std::memory_order_relaxed)
```

<a id="sym-1425573"></a>

## UE::IoStore::TCounterFloat::Increment

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 475 · function

```
void UE::IoStore::TCounterFloat::Increment()
```

Передаёт управление V.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 475–475

```
475 Вызывает V.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1425574"></a>

## UE::IoStore::TCounterFloat::Decrement

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 476 · function

```
void UE::IoStore::TCounterFloat::Decrement()
```

Передаёт управление V.fetch_add с аргументами -1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 476–476

```
476 Вызывает V.fetch_add(-1, std::memory_order_relaxed)
```

<a id="sym-1425575"></a>

## UE::IoStore::TCounterFloat::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 477 · function

```
Type UE::IoStore::TCounterFloat::Get() const
```

Возвращает результат V.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–477

```
477 Возвращает V.load(std::memory_order_relaxed)
```

<a id="sym-1425576"></a>

## UE::IoStore::UE_IAX_COUNTER

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 516 · prototype

```
UE::IoStore::UE_IAX_COUNTER(HttpGetCount,FCounterInt)
```

[Одноимённые определения макроса](macros.md#macro-1943)

<a id="sym-1425577"></a>

## UE::IoStore::UE_IAX_COUNTER

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 517 · prototype

```
UE::IoStore::UE_IAX_COUNTER(HttpErrorCount,FCounterInt)
```

[Одноимённые определения макроса](macros.md#macro-1943)

<a id="sym-1425578"></a>

## UE::IoStore::UE_IAX_COUNTER

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 518 · prototype

```
UE::IoStore::UE_IAX_COUNTER(HttpDecodeErrorCount,FCounterAtomicInt)
```

[Одноимённые определения макроса](macros.md#macro-1943)

<a id="sym-1425579"></a>

## UE::IoStore::UE_IAX_COUNTER

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 519 · prototype

```
UE::IoStore::UE_IAX_COUNTER(HttpRetryCount,FCounterInt)
```

[Одноимённые определения макроса](macros.md#macro-1943)

<a id="sym-1425580"></a>

## UE::IoStore::UE_IAX_COUNTER

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 520 · prototype

```
UE::IoStore::UE_IAX_COUNTER(HttpCancelCount,FCounterInt)
```

[Одноимённые определения макроса](macros.md#macro-1943)

<a id="sym-1425581"></a>

## UE::IoStore::UE_IAX_COUNTER

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 521 · prototype

```
UE::IoStore::UE_IAX_COUNTER(HttpPendingCount,FCounterAtomicInt)
```

[Одноимённые определения макроса](macros.md#macro-1943)

<a id="sym-1425582"></a>

## UE::IoStore::UE_IAX_MEMORY_COUNTER

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 522 · prototype

```
UE::IoStore::UE_IAX_MEMORY_COUNTER(HttpPendingBytes,FCounterAtomicInt)
```

[Одноимённые определения макроса](macros.md#macro-1944)

<a id="sym-1425583"></a>

## UE::IoStore::UE_IAX_COUNTER

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 523 · prototype

```
UE::IoStore::UE_IAX_COUNTER(HttpInflightCount,FCounterInt)
```

[Одноимённые определения макроса](macros.md#macro-1943)

<a id="sym-1425584"></a>

## UE::IoStore::UE_IAX_MEMORY_COUNTER

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 524 · prototype

```
UE::IoStore::UE_IAX_MEMORY_COUNTER(HttpDownloadedBytes,FCounterInt)
```

[Одноимённые определения макроса](macros.md#macro-1944)

<a id="sym-1425585"></a>

## UE::IoStore::UE_IAX_COUNTER

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 525 · prototype

```
UE::IoStore::UE_IAX_COUNTER(HttpDurationMs,FCounterInt)
```

[Одноимённые определения макроса](macros.md#macro-1943)

<a id="sym-1425586"></a>

## UE::IoStore::UE_IAX_COUNTER

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 526 · prototype

```
UE::IoStore::UE_IAX_COUNTER(HttpBandwidthMbps,FCounterFloat)
```

[Одноимённые определения макроса](macros.md#macro-1943)

<a id="sym-1425587"></a>

## UE::IoStore::FHttpRecentHistoryStatistics::OnGet

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 543 · function

```
void UE::IoStore::FHttpRecentHistoryStatistics::OnGet(uint64 SizeBytes,uint64 DurationMs)
```

AST · строки 543–557

```
545 Объявляет — int64 OldDuration = Duration[Index];
546 Объявляет — int64 NewDuration = (int64)DurationMs;
548 Обновляет TotalDuration операцией -= с OldDuration
549 Обновляет TotalDuration операцией += с NewDuration
550 Записывает в Duration[Index] значение NewDuration
552 Обновляет TotalBytes операцией -= с Bytes[Index]
553 Обновляет TotalBytes операцией += с SizeBytes
554 Записывает в Bytes[Index] значение SizeBytes
556 Записывает в Index значение (Index + 1) % HistoryCount
```

<a id="sym-1425588"></a>

## UE::IoStore::FHttpRecentHistoryStatistics::GetBandwidthMbps

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 559 · function

```
double UE::IoStore::FHttpRecentHistoryStatistics::GetBandwidthMbps() const
```

AST · строки 559–562

```
561 Возвращает double(TotalBytes * 8) / double(TotalDuration + 1) / 1000.0
```

<a id="sym-1425589"></a>

## UE::IoStore::FHttpRecentHistoryStatistics::GetAverage

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 564 · function

```
double UE::IoStore::FHttpRecentHistoryStatistics::GetAverage() const
```

AST · строки 564–567

```
566 Возвращает static_cast<double>(TotalDuration) / static_cast<double>(HistoryCount)
```

<a id="sym-1425590"></a>

## UE::IoStore::CSV_DEFINE_CATEGORY

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 580 · prototype

```
UE::IoStore::CSV_DEFINE_CATEGORY(Ias,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1425591"></a>

## UE::IoStore::CSV_DEFINE_CATEGORY

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 581 · prototype

```
UE::IoStore::CSV_DEFINE_CATEGORY(Iad,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1425592"></a>

## UE::IoStore::CSV_DEFINE_CATEGORY

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 585 · prototype

```
UE::IoStore::CSV_DEFINE_CATEGORY(Iax,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

Комментарий исходника

```

IAX CSV Counters
```

<a id="sym-1425593"></a>

## UE::IoStore::CSV_DEFINE_STAT

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 587 · prototype

```
UE::IoStore::CSV_DEFINE_STAT(Iax,HttpGetCount)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1425594"></a>

## UE::IoStore::CSV_DEFINE_STAT

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 588 · prototype

```
UE::IoStore::CSV_DEFINE_STAT(Iax,HttpGetMiB)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1425595"></a>

## UE::IoStore::CSV_DEFINE_STAT

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 589 · prototype

```
UE::IoStore::CSV_DEFINE_STAT(Iax,HttpRetryCount)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1425596"></a>

## UE::IoStore::CSV_DEFINE_STAT

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 590 · prototype

```
UE::IoStore::CSV_DEFINE_STAT(Iax,HttpErrorCount)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1425597"></a>

## UE::IoStore::CSV_DEFINE_STAT

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 591 · prototype

```
UE::IoStore::CSV_DEFINE_STAT(Iax,HttpDurationAvgMs)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1425598"></a>

## UE::IoStore::CSV_DEFINE_STAT

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 593 · prototype

```
UE::IoStore::CSV_DEFINE_STAT(Iax,InstallerInstallCount)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1425599"></a>

## UE::IoStore::CSV_DEFINE_STAT

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 594 · prototype

```
UE::IoStore::CSV_DEFINE_STAT(Iax,InstallerInflightCount)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1425600"></a>

## UE::IoStore::CSV_DEFINE_STAT

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 595 · prototype

```
UE::IoStore::CSV_DEFINE_STAT(Iax,InstallerDownloadedMiB)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1425601"></a>

## UE::IoStore::CSV_DEFINE_STAT

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 596 · prototype

```
UE::IoStore::CSV_DEFINE_STAT(Iax,InstallerDurationAvgMs)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1425602"></a>

## UE::IoStore::CSV_DEFINE_STAT

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 597 · prototype

```
UE::IoStore::CSV_DEFINE_STAT(Iax,InstallerAvgCacheHitPct)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1425603"></a>

## UE::IoStore::CSV_DEFINE_STAT

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 611 · prototype

```
DEFINE_CAS_STATS_FOR_CSV UE::IoStore::CSV_DEFINE_STAT(Iax,StreamingCacheWriteCount)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1425604"></a>

## UE::IoStore::CSV_DEFINE_STAT

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 612 · prototype

```
UE::IoStore::CSV_DEFINE_STAT(Iax,StreamingCacheWriteMiB)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1425605"></a>

## UE::IoStore::CSV_DEFINE_STAT

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 613 · prototype

```
UE::IoStore::CSV_DEFINE_STAT(Iax,StreamingCacheDecodeErrorCount)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1425606"></a>

## UE::IoStore::CSV_DEFINE_STAT

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 615 · prototype

```
UE::IoStore::CSV_DEFINE_STAT(Iax,DiskWriteRateMBps)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1425607"></a>

## UE::IoStore::CSV_DEFINE_STAT

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 616 · prototype

```
UE::IoStore::CSV_DEFINE_STAT(Iax,StreamingCacheReadDiskMiB)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1425608"></a>

## UE::IoStore::CSV_DEFINE_STAT

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 617 · prototype

```
UE::IoStore::CSV_DEFINE_STAT(Iax,StreamingCacheReadMemoryMiB)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1425609"></a>

## UE::IoStore::CSV_DEFINE_STAT

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 618 · prototype

```
UE::IoStore::CSV_DEFINE_STAT(Iax,StreamingCacheReadMiB)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1425610"></a>

## UE::IoStore::FHttpCounters::FHttpCounters

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 623 · function

```
UE::IoStore::FHttpCounters::FHttpCounters()
```

AST · строки 623–631

```
624 Инициализирует — : GetCount(TEXT("Iax/Http/GetCount"), TraceCounterDisplayHint_None) , GetBytes(TEXT("Iax/Http/GetBytes"), TraceCounterDisplayHint_Memory) , CancelCount(TEXT("Iax/Http/CancelCount"), TraceCounterDisplayHint_None) , RetryCount(TEXT("Iax/Http/RetryCount"), TraceCounterDisplayHint_None) , ErrorCount(TEXT("Iax/Http/ErrorCount"), TraceCounterDisplayHint_None) , DurationTotalMs(TEXT("Iax/Http/DurationTotalMs"), TraceCounterDisplayHint_None) , DurationAvgMs(TEXT("Iax/Http/DurationAvgMs"), TraceCounterDisplayHint_None)
631 Пустое тело функции.
```

<a id="sym-1425611"></a>

## UE::IoStore::FInstallerCounters::FInstallerCounters

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 646 · function

```
UE::IoStore::FInstallerCounters::FInstallerCounters()
```

AST · строки 646–652

```
647 Инициализирует — : InstallCount(TEXT("Iax/Installer/InstallCount"), TraceCounterDisplayHint_None) , InflightCount(TEXT("Iax/Installer/InflightCount"), TraceCounterDisplayHint_None) , DownloadedBytes(TEXT("Iax/Installer/DownloadedBytes"), TraceCounterDisplayHint_Memory) , DurationAvgMs(TEXT("Iax/Installer/DurationAvgMs"), TraceCounterDisplayHint_None) , CacheHitAvgPct(TEXT("Iax/Installer/CacheHitAvgPct."), TraceCounterDisplayHint_None)
652 Пустое тело функции.
```

<a id="sym-1425612"></a>

## UE::IoStore::FInstallerAnalytics::Lock

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 667 · function

```
void UE::IoStore::FInstallerAnalytics::Lock()
```

Передаёт управление Mutex.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 667–667

```
667 Вызывает Mutex.Lock()
```

<a id="sym-1425613"></a>

## UE::IoStore::FInstallerAnalytics::Unlock

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 668 · function

```
void UE::IoStore::FInstallerAnalytics::Unlock()
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 668–668

```
668 Вызывает Mutex.Unlock()
```

<a id="sym-1425614"></a>

## UE::IoStore::FInstallCacheAnalytics::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 723 · function

```
FInstallCacheAnalytics & UE::IoStore::FInstallCacheAnalytics::Get(EOnDemandInstallCasType CasType)
```

Границы Ctags · строки 723–741

```
725 Вызывает check(CasType != EOnDemandInstallCasType::None)
728 Операция — static_assert(EOnDemandInstallCasType::Count == 2);
730 Если (FPlatformProperties::SupportsMemoryMappedFiles())
732   Если (CasType == EOnDemandInstallCasType::MMap)
734     Объявляет — static FInstallCacheAnalytics MMapCacheAnalytics{ .CasType = EOnDemandInstallCasType::MMap };
735     Возвращает MMapCacheAnalytics
739 Объявляет — static FInstallCacheAnalytics InstallCacheAnalytics{ .CasType = EOnDemandInstallCasType::General };
740 Возвращает InstallCacheAnalytics
```

<a id="sym-1425615"></a>

## UE::IoStore::FInstallCacheCounters::FInstallCacheCounters

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 749 · function

```
UE::IoStore::FInstallCacheCounters::FInstallCacheCounters(EOnDemandInstallCasType InCasType)
```

AST · строки 749–763

```
750 Инициализирует — : MaxCacheSize(TraceCounterNameType_Dynamic, *FString::Printf(TEXT("Iax/InstallCache/%s/MaxCacheSize"), LexToString(InCasType)), TraceCounterDisplayHint_Memory) , CacheSize(TraceCounterNameType_Dynamic, *FString::Printf(TEXT("Iax/InstallCache/%s/CacheSize"), LexToString(InCasType)), TraceCounterDisplayHint_Memory) , FlushedBytes(TraceCounterNameType_Dynamic, *FString::Printf(TEXT("Iax/InstallCache/%s/WriteBytes"), LexToString(InCasType)), TraceCounterDisplayHint_Memory) , FlushCount(TraceCounterNameType_Dynamic, *FString::Printf(TEXT("Iax/InstallCache/%s/WriteCount"), LexToString(InCasType)), TraceCounterDisplayHint_None) , InMemoryBytes(TraceCounterNameType_Dynamic, *FString::Printf(TEXT("Iax/InstallCache/%s/InMemoryBytes"), LexToString(InCasType)), TraceCounterDisplayHint_Memory) , InMemoryCount(TraceCounterNameType_Dynamic, *FString::Printf(TEXT("Iax/InstallCache/%s/InMemoryCount"), LexToString(InCasType)), TraceCounterDisplayHint_None) , ReadBytes(TraceCounterNameType_Dynamic, *FString::Printf(TEXT("Iax/InstallCache/%s/ReadBytes"), LexToString(InCasType)), TraceCounterDisplayHint_Memory) , ReadCount(TraceCounterNameType_Dynamic, *FString::Printf(TEXT("Iax/InstallCache/%s/ReadCount"), LexToString(InCasType)), TraceCounterDisplayHint_None) , PurgeCount(TraceCounterNameType_Dynamic, *FString::Printf(TEXT("Iax/InstallCache/%s/PurgeCount"), LexToString(InCasType)), TraceCounterDisplayHint_None) , DefragCount(TraceCounterNameType_Dynamic, *FString::Printf(TEXT("Iax/InstallCache/%s/DefragCount"), LexToString(InCasType)), TraceCounterDisplayHint_None) , ReadErrorCount(TraceCounterNameType_Dynamic, *FString::Printf(TEXT("Iax/InstallCache/%s/ReadErrorCount"), LexToString(InCasType)), TraceCounterDisplayHint_None) , ReadDecodeErrorCount(TraceCounterNameType_Dynamic, *FString::Printf(TEXT("Iax/InstallCache/%s/ReadDecodeErrorCount"), LexToString(InCasType)), TraceCounterDisplayHint_None) , CasType(InCasType)
763 Пустое тело функции.
```

<a id="sym-1425616"></a>

## UE::IoStore::FInstallCacheCounters::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 788 · function

```
FInstallCacheCounters & UE::IoStore::FInstallCacheCounters::Get(EOnDemandInstallCasType CasType)
```

Границы Ctags · строки 788–806

```
790 Вызывает check(CasType != EOnDemandInstallCasType::None)
793 Операция — static_assert(EOnDemandInstallCasType::Count == 2);
795 Если (FPlatformProperties::SupportsMemoryMappedFiles())
797   Если (CasType == EOnDemandInstallCasType::MMap)
799     Объявляет — static FInstallCacheCounters MMapCacheCounters{ EOnDemandInstallCasType::MMap };
800     Возвращает MMapCacheCounters
804 Объявляет — static FInstallCacheCounters InstallCacheCounters{ EOnDemandInstallCasType::General };
805 Возвращает InstallCacheCounters
```

<a id="sym-1425617"></a>

## UE::IoStore::FOnDemandIoBackendStats::FOnDemandIoBackendStats

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 813 · function

```
UE::IoStore::FOnDemandIoBackendStats::FOnDemandIoBackendStats(FBackendStatus & InStatus)
```

AST · строки 813–856

```
814 Инициализирует — : BackendStatus(InStatus)
816 Объявляет — static constexpr float OneOver1024 = 1.0f / 1024.0f;
818 Вызывает check(GStatistics == nullptr)
819 Записывает в GStatistics значение this
821 Записывает в GAnalyticsStartTiming значение FPlatformTime::Seconds()
823 Записывает в OnApplicationResumeHandle значение FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddRaw(this, &FOnDemandIoBackendStats::OnApplicationResume)
825 Записывает в EndFrameDelegateHandle значение FCoreDelegates::OnEndFrame.AddLambda([this]() { GCacheWriteRate.Set(GWriteRate.GetMegabytesPerSecond()); UpdateCSVValues(); PrintPeriodicLogging(); })
832 Ветка препроцессора — #if UE_ENABLE_ONSCREEN_STATISTICS
833   Записывает в OnScreenDelegateHandle значение FCoreDelegates::OnGetOnScreenMessages.AddLambda( [this] (FCoreDelegates::FSeverityMessageMap& OutMessages) { if (!GIasDisplayOnScreenStatistics) { return; } PrintOnScreenStatistics(OutMessages); })
844   Записывает в ResetStatisticsCommand значение FConsoleCommandPtr(IConsoleManager::Get().RegisterConsoleCommand( TEXT("iax.ResetOnScreenStatistics"), TEXT("Resets the values shown by 'DisplayOnScreenStatistics'"), FConsoleCommandDelegate::CreateLambda([this]() -> void { ResetOnScreenStatistics(); }), ECVF_Default))
853 Ветка препроцессора — #if CSV_PROFILER_STATS
854   Записывает в CSVProfileEndRequestedHandle значение FCsvProfiler::Get()->OnCSVProfileEndRequested().AddRaw(this, &FOnDemandIoBackendStats::OnCSVProfileEndRequested)
```

<a id="sym-1425618"></a>

## UE::IoStore::FOnDemandIoBackendStats::FOnDemandIoBackendStats::__anon998469240202

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 826 · function

```
UE::IoStore::FOnDemandIoBackendStats::FOnDemandIoBackendStats::__anon998469240202()
```

Лямбда AST · строки 826–830

```
825 Захват лямбды — [this]
827 Вызывает GCacheWriteRate.Set(GWriteRate.GetMegabytesPerSecond())
828 Вызывает UpdateCSVValues()
829 Вызывает PrintPeriodicLogging()
```

<a id="sym-1425619"></a>

## UE::IoStore::FOnDemandIoBackendStats::FOnDemandIoBackendStats::__anon998469240302

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 835 · function

```
UE::IoStore::FOnDemandIoBackendStats::FOnDemandIoBackendStats::__anon998469240302(FCoreDelegates::FSeverityMessageMap& OutMessages)
```

Лямбда AST · строки 835–842

```
834 Захват лямбды — [this]
836 Если (!GIasDisplayOnScreenStatistics)
838   Завершает вызов без значения
841 Вызывает PrintOnScreenStatistics(OutMessages)
```

<a id="sym-1425620"></a>

## UE::IoStore::FOnDemandIoBackendStats::FOnDemandIoBackendStats::__anon998469240402

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 848 · function

```
void UE::IoStore::FOnDemandIoBackendStats::FOnDemandIoBackendStats::__anon998469240402()
```

Лямбда AST · строки 848–850

```
847 Захват лямбды — [this]
849 Вызывает ResetOnScreenStatistics()
```

<a id="sym-1425621"></a>

## UE::IoStore::FOnDemandIoBackendStats::~FOnDemandIoBackendStats

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 858 · function

```
UE::IoStore::FOnDemandIoBackendStats::~FOnDemandIoBackendStats()
```

AST · строки 858–868

```
860 Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.Remove(OnApplicationResumeHandle)
861 Вызывает FCoreDelegates::OnEndFrame.Remove(EndFrameDelegateHandle)
862 Вызывает FCoreDelegates::OnGetOnScreenMessages.Remove(OnScreenDelegateHandle)
863 Ветка препроцессора — #if CSV_PROFILER_STATS
864   Вызывает FCsvProfiler::Get()->OnCSVProfileEndRequested().Remove(CSVProfileEndRequestedHandle)
867 Записывает в GStatistics значение nullptr
```

<a id="sym-1425622"></a>

## UE::IoStore::FOnDemandIoBackendStats::Get

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 870 · function

```
FOnDemandIoBackendStats * UE::IoStore::FOnDemandIoBackendStats::Get()
```

AST · строки 870–873

```
872 Возвращает GStatistics
```

<a id="sym-1425623"></a>

## UE::IoStore::FOnDemandIoBackendStats::UpdateCSVValues

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 877 · function

```
void UE::IoStore::FOnDemandIoBackendStats::UpdateCSVValues()
```

AST с фрагментами · строки 877–938

```
879 Объявляет — static constexpr float OneOver1024 = 1.0f / 1024.0f;
881 Вызывает CSV_CUSTOM_STAT_DEFINED(DiskWriteRateMBps, GCacheWriteRate.Get(), ECsvCustomStatOp::Set)
885 Вызывает CSV_CUSTOM_STAT_DEFINED(StreamingCacheWriteCount, int32(GCacheWriteCount.Get()), ECsvCustomStatOp::Set)
886 Вызывает CSV_CUSTOM_STAT_DEFINED(StreamingCacheWriteMiB, BytesToApproxMB(GCacheWrittenBytes.Get()), ECsvCustomStatOp::Set)
887 Вызывает CSV_CUSTOM_STAT_DEFINED(StreamingCacheDecodeErrorCount, int32(GCacheDecodeErrorCount.Get()), ECsvCustomStatOp::Set)
888 Вызывает CSV_CUSTOM_STAT_DEFINED(StreamingCacheReadMiB, BytesToApproxMB(GCacheReadBytes.Get()), ECsvCustomStatOp::Set)
889 Вызывает CSV_CUSTOM_STAT_DEFINED(StreamingCacheReadMemoryMiB, BytesToApproxMB(GCacheReadMemory.Get()), ECsvCustomStatOp::Set)
890 Вызывает CSV_CUSTOM_STAT_DEFINED(StreamingCacheReadDiskMiB, BytesToApproxMB(GCacheReadDisk.Get()), ECsvCustomStatOp::Set)
895 Операция — #define DEFINE_CUSTOM_CAS_STATS_FOR_CSV(InCasType) \ { \ FInstallCacheCounters& InstallCacheCounters = FInstallCacheCounters::Get(EOnDemandInstallCasType::InCasType); \ if (InstallCacheCounters.CasType == EOnDemandInstallCasType::InCasType) /* If a CAS type is not enabled, if will fall back to EOnDemandInstallCasType::General*/
900 Вызывает CSV_CUSTOM_STAT_DEFINED(InCasType##_InstallCachePurgeCount, int32(InstallCacheCounters.PurgeCount.Get()), ECsvCustomStatOp::Set)
901 Вызывает CSV_CUSTOM_STAT_DEFINED(InCasType##_InstallCacheDefragCount, int32(InstallCacheCounters.DefragCount.Get()), ECsvCustomStatOp::Set)
902 Вызывает CSV_CUSTOM_STAT_DEFINED(InCasType##_InstallCacheWriteCount, int32(InstallCacheCounters.FlushCount.Get()), ECsvCustomStatOp::Set)
903 Вызывает CSV_CUSTOM_STAT_DEFINED(InCasType##_InstallCacheWriteMiB, BytesToApproxMB(InstallCacheCounters.FlushedBytes.Get()), ECsvCustomStatOp::Set)
904 Вызывает CSV_CUSTOM_STAT_DEFINED(InCasType##_InstallCacheDecodeErrorCount, int32(InstallCacheCounters.ReadDecodeErrorCount.Get()), ECsvCustomStatOp::Set)
905 Вызывает CSV_CUSTOM_STAT_DEFINED(InCasType##_InstallCacheReadMiB, BytesToApproxMB(InstallCacheCounters.ReadBytes.Get()), ECsvCustomStatOp::Set)
906 Вызывает CSV_CUSTOM_STAT_DEFINED(InCasType##_InstallCacheReadCount, int32(InstallCacheCounters.ReadCount.Get()), ECsvCustomStatOp::Set)
910 Вызывает ON_DEMAND_INSTALL_CAS_TYPE_LIST(DEFINE_CUSTOM_CAS_STATS_FOR_CSV)
911 Операция — #undef DEFINE_CUSTOM_CAS_STATS_FOR_CSV
```

<a id="sym-1425624"></a>

## UE::IoStore::FOnDemandIoBackendStats::PrintPeriodicLogging

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 940 · function

```
void UE::IoStore::FOnDemandIoBackendStats::PrintPeriodicLogging()
```

AST · строки 940–1020

```
942 Если (GIasStatisticsLogInterval <= 0.f)
944   Завершает вызов без значения
947 Объявляет — static double LastLogTime = 0.0;
948 Если (double Time = FPlatformTime::Seconds(); Time - LastLogTime > (double)GIasStatisticsLogInterval)
950   Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Stats:")
951   Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "===============")
953   Объявляет — static constexpr float OneOver1024 = 1.0f / 1024.0f;
955   Объявляет — int32 CGetCount = int32(GCacheGetCount.Get());
956   Объявляет — int32 CErrorCount = int32(GCacheErrorCount.Get());
957   Объявляет — int32 CPutCount = int32(GCachePutCount.Get());
958   Объявляет — int32 CPutExistingCount = int32(GCachePutExistingCount.Get());
959   Объявляет — int32 CPutRejectCount = int32(GCachePutRejectCount.Get());
961   Объявляет — float CCachedKiB = (float)GCacheCachedBytes.Get() * OneOver1024;
962   Объявляет — float CWrittenKiB = (float)GCacheWrittenBytes.Get() * OneOver1024;
963   Объявляет — float CEvictedKiB = (float)GCacheEvictedBytes.Get() * OneOver1024;
964   Объявляет — float CReadKiB = (float)GCacheReadBytes.Get() * OneOver1024;
965   Объявляет — float CRejectedKiB = (float)GCacheRejectBytes.Get() * OneOver1024;
967   Если (BackendStatus.IsCacheEnabled())
969     Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "StreamingCache: Count=%d, CachedKiB=%d, WrittenKiB=%d, ReadKiB=%d, EvictedKiB=%d, RejectedKiB=%d, Get=%d, Error=%d, Put=%d, PutReject=%d, PutExisting=%d", (int32)GCacheCachedEntries.Get(), (int32)CCachedKiB, (int32)CWrittenKiB, (int32)CReadKiB, (int32)CEvictedKiB, (int32)CRejectedKiB, CGetCount, CErrorCount, CPutCount, CPutRejectCount, CPutExistingCount)
973   Иначе
975     Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "StreamingCache: Disabled")
978   Объявляет — auto HttpLog = [](const TCHAR* Title, EHttpRequestType Type) { UE_LOGF(LogIoStoreOnDemand, Log, "Http: Category: %ls, DownloadedKiB=%d, Get=%d, Retry=%d, Cancel=%d, Error=%d, CurPending=%d, CurDurationMsAvg=%d, CurDurationMsMax=%d", Title, (int32)((float)GHttpDownloadedBytes[(uint8)Type].Get() * OneOver1024), (int32)GHttpGetCount[(uint8)Type].Get(), (int32)GHttpRetryCount[(uint8)Type].Get(), (int32)GHttpCancelCount[(uint8)Type].Get(), (int32)GHttpErrorCount[(uint8)Type].Get(), (int32)GHttpPendingCount[(uint8)Type].Get(), (int32)GHttpDurationMsAvg[(uint8)Type], GHttpDurationMsMax[(uint8)Type]); };
992   Вызывает HttpLog(TEXT("Streaming"), EHttpRequestType::Streaming)
993   Вызывает HttpLog(TEXT("Install"), EHttpRequestType::Installed)
996   Объявляет — const int64 InstallCount = InstallerCounters.InstallCount.Get();
997   Объявляет — const uint64 DurationTotalMs = InstallerCounters.DurationTotalMs;
998   Объявляет — const double DurationAvgMs = InstallCount > 0 ? double(DurationTotalMs) / double(InstallCount) : 0;
999   Объявляет — const int64 CacheHitTotalPct = InstallerCounters.CacheHitTotalPct;
1000   Объявляет — const double CacheHitAvgPct = InstallCount > 0 ? double(CacheHitTotalPct) / double(InstallCount) : 0;
1002   Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Installer: InstallCount=%lld, AvgDuration: %d, AvgCacheHitPct=%.2lf", InstallCount, int32(DurationAvgMs), CacheHitAvgPct)
1006   Перебор — for (EOnDemandInstallCasType CasType : TEnumRange<EOnDemandInstallCasType>())
1008     Объявляет — FInstallCacheCounters& InstallCacheCounters = FInstallCacheCounters::Get(CasType);
1009     Если (InstallCacheCounters.CasType == CasType)
1011       Объявляет — const int64 WriteCount = InstallCacheCounters.FlushCount.Get();
1012       Объявляет — const int64 WriteBytes = InstallCacheCounters.FlushedBytes.Get();
1013       Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "%ls InstallCache: WriteCount=%lld, WriteBytes=%.2lf MiB", LexToString(CasType), WriteCount, double(WriteBytes) / 1024.0 / 1024.0)
1018   Записывает в LastLogTime значение Time
```

<a id="sym-1425625"></a>

## UE::IoStore::FOnDemandIoBackendStats::PrintPeriodicLogging::__anon998469240502

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 979 · function

```
UE::IoStore::FOnDemandIoBackendStats::PrintPeriodicLogging::__anon998469240502(const TCHAR* Title, EHttpRequestType Type)
```

Лямбда AST · строки 979–990

```
978 Захват лямбды — []
980 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Http: Category: %ls, DownloadedKiB=%d, Get=%d, Retry=%d, Cancel=%d, Error=%d, CurPending=%d, CurDurationMsAvg=%d, CurDurationMsMax=%d", Title, (int32)((float)GHttpDownloadedBytes[(uint8)Type].Get() * OneOver1024), (int32)GHttpGetCount[(uint8)Type].Get(), (int32)GHttpRetryCount[(uint8)Type].Get(), (int32)GHttpCancelCount[(uint8)Type].Get(), (int32)GHttpErrorCount[(uint8)Type].Get(), (int32)GHttpPendingCount[(uint8)Type].Get(), (int32)GHttpDurationMsAvg[(uint8)Type], GHttpDurationMsMax[(uint8)Type])
```

<a id="sym-1425626"></a>

## UE::IoStore::FOnDemandIoBackendStats::ResetOnScreenStatistics

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1022 · function

```
void UE::IoStore::FOnDemandIoBackendStats::ResetOnScreenStatistics()
```

AST · строки 1022–1054

```
1024 Ветка препроцессора — #if UE_ENABLE_ONSCREEN_STATISTICS
1026   Операция — #define UE_IAX_RESET_COUNTER(Counter) {for(auto& Value:Counter){Value.Set(0);}}
1027   Операция — #define UE_IAX_RESET_VALUE(Counter) {for(auto& Value:Counter){Value = 0;}}
1029   Вызывает UE_IAX_RESET_COUNTER(GHttpDownloadedBytes)
1030   Вызывает UE_IAX_RESET_COUNTER(GHttpGetCount)
1031   Вызывает UE_IAX_RESET_VALUE(GHttpDurationMsAvg)
1032   Вызывает UE_IAX_RESET_COUNTER(GHttpRetryCount)
1034   Записывает в GHttpCdnCacheHit значение 0
1035   Записывает в GHttpCdnCacheMiss значение 0
1036   Записывает в GHttpCdnCacheUnknown значение 0
1038   Вызывает GCacheRejectBytes.Set(0)
1039   Вызывает GCacheReadBytes.Set(0)
1040   Вызывает GCacheWrittenBytes.Set(0)
1041   Вызывает GCacheGetCount.Set(0)
1042   Вызывает GCacheEvictedBytes.Set(0)
1044   Вызывает GCacheDecodeErrorCount.Set(0)
1046   Вызывает UE_IAX_RESET_COUNTER(GHttpDecodeErrorCount)
1047   Вызывает UE_IAX_RESET_COUNTER(GHttpErrorCount)
1049   Записывает в bValuesValidForAnalytics значение false
1051   Операция — #undef UE_IAX_RESET_COUNTER
```

<a id="sym-1425627"></a>

## UE::IoStore::FOnDemandIoBackendStats::PrintOnScreenStatistics

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1056 · function

```
void UE::IoStore::FOnDemandIoBackendStats::PrintOnScreenStatistics(FCoreDelegates::FSeverityMessageMap & OutMessages)
```

AST · строки 1056–1285

```
1058 Ветка препроцессора — #if UE_ENABLE_ONSCREEN_STATISTICS
1062   Объявляет — TStringBuilder<256> BackendStatusText;
1063   Операция — BackendStatusText << TEXT("IAS Backend Status: ")
1064   Вызывает BackendStatus.ToString(BackendStatusText)
1067   Вызывает BackendStatusText.Append(" | HttpMaxRange: ")
1069   Объявляет — const int32 MaxRange = GHttpIoDispatcherMaxRangeKiB;
1070   Если (MaxRange < 0)
1072     Вызывает BackendStatusText.Append("Unlimited")
1074   Иначе
1074     Если (MaxRange == 0)
1076       Вызывает BackendStatusText.Append("Single")
1078     Иначе
1080       Вызывает BackendStatusText.Appendf(TEXT("%d KiB"), MaxRange)
1083   Вызывает BackendStatusText.Append(" | DevMode: ")
1084   Вызывает BackendStatusText.Append(IsDevModeEnabled() ? TEXT("Enabled") : TEXT("Disabled"))
1087   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromStringView(BackendStatusText.ToView()))
1091   Вызывает FHostGroupManager::Get().ForEachHostGroup([&OutMessages](const FIASHostGroup& HostGroup) { FCoreDelegates::EOnScreenMessageSeverity Verbosity = FCoreDelegates::EOnScreenMessageSeverity::Info; TStringBuilder<256> Text; Text << TEXT("HostGroup [") << HostGroup.GetName() << TEXT("] "); if (HostGroup.IsConnected()) { Text << HostGroup.GetPrimaryHostUrl(); Text << TEXT(" (") << HostGroup.GetPrimaryHostIndex() << TEXT("/") << HostGroup.GetHostUrls().Num() << TEXT(")"); } else if (HostGroup.IsResolved()) { Text << TEXT("Resolving..."); } else { Text << TEXT("Disconnected"); Verbosity = FCoreDelegates::EOnScreenMessageSeverity::Error; } OutMessages.Add(Verbosity, FText::FromStringView(Text.ToView())); })
1117   Объявляет — auto HttpStats = [&OutMessages](const TCHAR* Title, EHttpRequestType Type) { TStringBuilder<256> Builder; Builder.Appendf( TEXT("%s Http: Downloaded: %s (%d) Avg %d ms | Retries: %d | Pending: %d"), Title, *FText::AsMemory(GHttpDownloadedBytes[(uint8)Type].Get()).ToString(), GHttpGetCount[(uint8)Type].Get(), (int32)GHttpDurationMsAvg[(uint8)Type], GHttpRetryCount[(uint8)Type].Get(), GHttpPendingCount[(uint8)Type].Get() ); uint32 NumPaused = GHttpNumPausedRequests[(uint8)Type]; if (NumPaused > 0) { Builder.Appendf(TEXT(" | Paused: %d"), NumPaused); } OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromStringView(Builder.ToView())); };
1140   Объявляет — static uint32 RateKiBps = 0;
1141   Объявляет — static uint32 DownKiB = 0;
1142   Объявляет — static uint32 TtfbMs = 0;
1143   Если (IOnDemandIoStore* Store = TryGetOnDemandIoStore(); Store != nullptr)
1145     Объявляет — double Time = FPlatformTime::Seconds();
1146     Если (static double LastSampleTime = Time; Time - LastSampleTime > 0.5)
1148       Обновляет LastSampleTime операцией -= с 0.5
1149       Если (LastSampleTime > 0.5)
1151         Записывает в LastSampleTime значение Time
1154       Объявляет — static FOnDemandHttpStats Stats;
1155       Вызывает Store->GetHttpStats(Stats)
1156       Записывает в RateKiBps значение Stats.GetRecvKiBps()
1157       Записывает в DownKiB значение Stats.GetTotalRecvKiB()
1158       Записывает в TtfbMs значение Stats.GetTimeToFirstByteMs()
1162   Объявляет — TStringBuilder<32> RateLimit;
1163   Объявляет — const int32 RateLimitKiBPerSecond = GetHttpRateLimitKiBPerSecond();
1164   Если (RateLimitKiBPerSecond > 0)
1166     Операция — RateLimit << RateLimitKiBPerSecond
1168   Иначе
1170     Операция — RateLimit << TEXT("\u221E")
1173   Объявляет — TStringBuilder<256> Builder;
1174   Операция — Builder << TEXT("IAX Http:")
1175   Операция — Builder << TEXT(" - Downloaded: ") << FText::AsMemory(uint64(DownKiB) << 10).ToString()
1176   Операция — Builder << TEXT(" - Rate/limit: ") << RateKiBps << TEXT(" / ") << RateLimit << TEXT(" KiB/s")
1177   Операция — Builder << TEXT(" - TTFB: ") << TtfbMs << TEXT("ms")
1179   Объявляет — const int32 NumConcurrentRequests = GHttpNumConcurrentRequests;
1180   Объявляет — const int32 MaxConcurrentRequests = CalculateRequestQueueLengthMax();
1181   Операция — Builder << TEXT(" - Queue: ") << NumConcurrentRequests << TEXT("/") << MaxConcurrentRequests
1182   Если (NumConcurrentRequests > MaxConcurrentRequests)
1184     Операция — Builder << TEXT("(saturated)")
1187   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromStringView(Builder.ToView()))
1190   Вызывает HttpStats(TEXT("IAS"), EHttpRequestType::Streaming)
1191   Вызывает HttpStats(TEXT("IAD"), EHttpRequestType::Installed)
1195   Ветка препроцессора — #if UE_TRACK_CDN_HIT_STATUS
1197     Объявляет — TStringBuilder<256> Builder;
1198     Операция — Builder << TEXT("IAX CDN: Hit/Miss/NoHdr: ")
1200     Операция — Builder << GHttpCdnCacheHit
1201     Операция — Builder << TEXT("/") << GHttpCdnCacheMiss
1202     Операция — Builder << TEXT("/") << GHttpCdnCacheUnknown
1204     Если (uint32 Total = GHttpCdnCacheHit + GHttpCdnCacheMiss + GHttpCdnCacheUnknown; Total)
1206       Объявляет — auto AsPercent = [Total](uint32 Value) { return (Value * 100 + (Total >> 1)) / Total; };
1207       Операция — Builder << TEXT(" - ") << AsPercent(GHttpCdnCacheHit)
1208       Операция — Builder << TEXT("%/") << AsPercent(GHttpCdnCacheMiss)
1209       Операция — Builder << TEXT("%/") << AsPercent(GHttpCdnCacheUnknown)
1210       Операция — Builder << TEXT("%")
1213     Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromStringView(Builder.ToView()))
1219   Объявляет — TStringBuilder<256> CachingText;
1220   Операция — CachingText << TEXT("Streaming Cache: ")
1221   Если (BackendStatus.IsCacheEnabled())
1223     Объявляет — const float CacheUsagePercent = GCacheMaxBytes > 0 ? 100.f * (float(GCacheCachedBytes.Get()) / float(GCacheMaxBytes)) : 0.f;
1225     Вызывает CachingText.Appendf(TEXT(" (%.1f%%) "), CacheUsagePercent)
1226     Операция — CachingText << FText::AsMemory(GCacheCachedBytes.Get()).ToString()
1227     Операция — CachingText << TEXT(" - (") << GCacheGetCount.Get() << TEXT(")")
1229     Операция — CachingText << TEXT(" | Write: ") << FText::AsMemory(GCacheWrittenBytes.Get()).ToString()
1230     Операция — CachingText << TEXT(" | Read: ") << FText::AsMemory(GCacheReadBytes.Get()).ToString()
1231     Операция — CachingText << TEXT(" | Evict: ") << FText::AsMemory(GCacheEvictedBytes.Get()).ToString()
1232     Если (GCacheRejectBytes.Get() > 0)
1234       Операция — CachingText << TEXT(" | Rejected: ") << FText::AsMemory(GCacheRejectBytes.Get()).ToString()
1237     Операция — CachingText << TEXT(" (Boot: ") << GCacheBootMs << TEXT("ms)")
1239     Объявляет — const double SuspendedSeconds = GCacheSuspendedSeconds.Get();
1240     Если (SuspendedSeconds > 0.0)
1242       Вызывает CachingText.Appendf(TEXT(" (Suspended: %.2lfs)"), SuspendedSeconds)
1245   Иначе
1247     Операция — CachingText << TEXTVIEW("Streaming Cache: Disabled")
1250   Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromStringView(CachingText.ToView()))
1254   Если (GHttpDecodeErrorCount[(uint8)EHttpRequestType::Streaming].Get() > 0 || GCacheDecodeErrorCount.Get() > 0 || GHttpErrorCount[(uint8)EHttpRequestType::Streaming].Get() > 0)
1256     Объявляет — TStringBuilder<256> Builder;
1257     Вызывает Builder.Appendf(TEXT("Streaming Cache Errors: Cache Decode: %d | Http Decode: %d | Http: %d"), GCacheDecodeErrorCount.Get(), GHttpDecodeErrorCount[(uint8)EHttpRequestType::Streaming].Get(), GHttpErrorCount[(uint8)EHttpRequestType::Streaming].Get() )
1263     Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Error, FText::FromStringView(Builder.ToView()))
1267   Перебор — for (EOnDemandInstallCasType CasType : TEnumRange<EOnDemandInstallCasType>())
1269     Объявляет — FInstallCacheCounters& InstallCacheCounters = FInstallCacheCounters::Get(CasType);
1270     Если (InstallCacheCounters.CasType == CasType)
1272       Объявляет — TStringBuilder<256> Sb;
1273       Операция — Sb << LexToString(CasType)
1274       Операция — Sb << TEXT(" Install Cache: ")
1275       Операция — Sb << TEXT(" Memory: ") << FText::AsMemory(InstallCacheCounters.InMemoryBytes.Get()).ToString()
1276       Операция — Sb << TEXT(" (") << InstallCacheCounters.InMemoryCount.Get() << TEXT(")")
1277       Операция — Sb << TEXT(" | Write: ") << FText::AsMemory(InstallCacheCounters.FlushedBytes.Get()).ToString()
1278       Операция — Sb << TEXT(" (") << InstallCacheCounters.FlushCount.Get() << TEXT(")")
1279       Операция — Sb << TEXT(" | Read: ") << FText::AsMemory(InstallCacheCounters.ReadBytes.Get()).ToString()
1280       Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromStringView(Sb.ToView()))
```

<a id="sym-1425628"></a>

## UE::IoStore::FOnDemandIoBackendStats::PrintOnScreenStatistics::__anon998469240602

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1092 · function

```
UE::IoStore::FOnDemandIoBackendStats::PrintOnScreenStatistics::__anon998469240602(const FIASHostGroup& HostGroup)
```

Лямбда AST · строки 1092–1113

```
1091 Захват лямбды — [&OutMessages]
1093 Объявляет — FCoreDelegates::EOnScreenMessageSeverity Verbosity = FCoreDelegates::EOnScreenMessageSeverity::Info;
1094 Объявляет — TStringBuilder<256> Text;
1095 Операция — Text << TEXT("HostGroup [") << HostGroup.GetName() << TEXT("] ")
1097 Если (HostGroup.IsConnected())
1099   Операция — Text << HostGroup.GetPrimaryHostUrl()
1100   Операция — Text << TEXT(" (") << HostGroup.GetPrimaryHostIndex() << TEXT("/") << HostGroup.GetHostUrls().Num() << TEXT(")")
1102 Иначе
1102   Если (HostGroup.IsResolved())
1104     Операция — Text << TEXT("Resolving...")
1106   Иначе
1108     Операция — Text << TEXT("Disconnected")
1109     Записывает в Verbosity значение FCoreDelegates::EOnScreenMessageSeverity::Error
1112 Вызывает OutMessages.Add(Verbosity, FText::FromStringView(Text.ToView()))
```

<a id="sym-1425629"></a>

## UE::IoStore::FOnDemandIoBackendStats::PrintOnScreenStatistics::__anon998469240702

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1118 · function

```
UE::IoStore::FOnDemandIoBackendStats::PrintOnScreenStatistics::__anon998469240702(const TCHAR* Title, EHttpRequestType Type)
```

Лямбда AST · строки 1118–1137

```
1117 Захват лямбды — [&OutMessages]
1119 Объявляет — TStringBuilder<256> Builder;
1120 Вызывает Builder.Appendf( TEXT("%s Http: Downloaded: %s (%d) Avg %d ms | Retries: %d | Pending: %d"), Title, *FText::AsMemory(GHttpDownloadedBytes[(uint8)Type].Get()).ToString(), GHttpGetCount[(uint8)Type].Get(), (int32)GHttpDurationMsAvg[(uint8)Type], GHttpRetryCount[(uint8)Type].Get(), GHttpPendingCount[(uint8)Type].Get() )
1130 Объявляет — uint32 NumPaused = GHttpNumPausedRequests[(uint8)Type];
1131 Если (NumPaused > 0)
1133   Вызывает Builder.Appendf(TEXT(" | Paused: %d"), NumPaused)
1136 Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Info, FText::FromStringView(Builder.ToView()))
```

<a id="sym-1425630"></a>

## UE::IoStore::FOnDemandIoBackendStats::PrintOnScreenStatistics::__anon998469240802

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1206 · function

```
UE::IoStore::FOnDemandIoBackendStats::PrintOnScreenStatistics::__anon998469240802(uint32 Value)
```

Лямбда AST · строки 1206–1206

```
1206 Захват лямбды — [Total]
1206 Возвращает (Value * 100 + (Total >> 1)) / Total
```

<a id="sym-1425631"></a>

## UE::IoStore::FOnDemandIoBackendStats::ReportGeneralAnalytics

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1289 · function

```
void UE::IoStore::FOnDemandIoBackendStats::ReportGeneralAnalytics(TArray<FAnalyticsEventAttribute> & OutAnalyticsArray) const
```

AST · строки 1289–1302

```
1291 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
1292 Объявляет — const int64 TimeSpent = FMath::RoundToInt64(CurrentTime - GAnalyticsStartTiming);
1293 Записывает в GAnalyticsStartTiming значение CurrentTime
1295 Вызывает AppendAnalyticsEventAttributeArray(OutAnalyticsArray , TEXT("IaxTimeSpent"), TimeSpent , TEXT("IasAppResumeCount"), GAppResumeCount , TEXT("IasHttpHasEverConnected"), GHttpConnectCount.Get() > 0 // Report if the system has ever actually managed to make a connection )
1301 Записывает в GAppResumeCount значение 0
```

<a id="sym-1425632"></a>

## UE::IoStore::FOnDemandIoBackendStats::ReportEndPointAnalytics

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1304 · function

```
void UE::IoStore::FOnDemandIoBackendStats::ReportEndPointAnalytics(TArray<FAnalyticsEventAttribute> & OutAnalyticsArray) const
```

AST · строки 1304–1378

```
1306 Если (GIasReportHttpAnalyticsEnabled && bValuesValidForAnalytics)
1308   Объявляет — auto ReportHttpStats = [&OutAnalyticsArray](const TCHAR* Prefix, EHttpRequestType Type) { #define UE_PREFIX(Name) WriteToString<128>(Prefix, Name) #define UE_TRACK_DELTA(Name, Value) *Name, GDeltaTracking.Get(Name, Value) const int64 ByteCount = GDeltaTracking.Get(UE_PREFIX(TEXT("HttpDownloadedBytes")), GHttpDownloadedBytes[(uint8)Type].Get()); const int64 GetCount = GDeltaTracking.Get(UE_PREFIX(TEXT("HttpGetCount")), GHttpGetCount[(uint8)Type].Get()); const double DataRateBPS = GHttpDurationMsSum[(uint8)Type] > 0 ? static_cast<double>(ByteCount) / (static_cast<double>(GHttpDurationMsSum[(uint8)Type]) / 1000.0) : 0.0; const double DurationMean = GetCount ? static_cast<double>(GHttpDurationMsSum[(uint8)Type]) / static_cast<double>(GetCount) : 0.0; AppendAnalyticsEventAttributeArray(OutAnalyticsArray , UE_TRACK_DELTA(UE_PREFIX("HttpErrorCount"), GHttpErrorCount[(uint8)Type].Get()) , UE_TRACK_DELTA(UE_PREFIX("HttpDecodeErrors"), GHttpDecodeErrorCount[(uint8)Type].Get()) , UE_TRACK_DELTA(UE_PREFIX("HttpRetryCount"), GHttpRetryCount[(uint8)Type].Get()) , *UE_PREFIX(TEXT("HttpGetCount")), GetCount , *UE_PREFIX(TEXT("HttpDownloadedBytes")), ByteCount , *UE_PREFIX(TEXT("HttpDurationMean")), DurationMean , *UE_PREFIX(TEXT("HttpDurationSum")), GHttpDurationMsSum[(uint8)Type] , *UE_PREFIX(TEXT("HttpDataRateMean")), DataRateBPS ); // These values we can just reset as they are only being used with analytics GHttpDurationMsSum[(uint8)Type] = 0; #undef UE_TRACK_DELTA #undef UE_PREFIX };
1336   Объявляет — uint32 TtfbMs = 0;
1337   Если (IOnDemandIoStore* Store = TryGetOnDemandIoStore(); Store != nullptr)
1339     Объявляет — FOnDemandHttpStats Stats;
1340     Вызывает Store->GetHttpStats(Stats)
1342     Записывает в TtfbMs значение Stats.GetTimeToFirstByteMs()
1345   Вызывает AppendAnalyticsEventAttributeArray(OutAnalyticsArray, TEXT("IaxTtfbMs"), TtfbMs)
1346   Вызывает ReportHttpStats(TEXT("Ias"), EHttpRequestType::Streaming)
1347   Вызывает ReportHttpStats(TEXT("Iad"), EHttpRequestType::Installed)
1350 Если (GIasReportCacheAnalyticsEnabled)
1352   Операция — #define UE_TRACK_DELTA(Name, Value) TEXT(Name), GDeltaTracking.Get(TEXTVIEW(Name), Value)
1353   Объявляет — const float CacheUsagePercent = GCacheMaxBytes > 0 ? 100.f * (float(GCacheCachedBytes.Get()) / float(GCacheMaxBytes)) : 0.f;
1355   Вызывает AppendAnalyticsEventAttributeArray(OutAnalyticsArray , TEXT("IasCacheEnabled"), BackendStatus.IsCacheEnabled() , UE_TRACK_DELTA("IasCacheErrorCount", GCacheErrorCount.Get()) , UE_TRACK_DELTA("IasCacheDecodeErrors", GCacheDecodeErrorCount.Get()) , UE_TRACK_DELTA("IasCacheGetCount", GCacheGetCount.Get()) , UE_TRACK_DELTA("IasCachePutCount", GCachePutCount.Get()) , TEXT("IasCacheCachedBytes"), GCacheCachedBytes.Get() , TEXT("IasCacheCachedEntries"), GCacheCachedEntries.Get() , TEXT("IasCacheMaxBytes"), GCacheMaxBytes , TEXT("IasCacheUsagePercent"), CacheUsagePercent , UE_TRACK_DELTA("IasCacheWriteBytes", GCacheWrittenBytes.Get()) , UE_TRACK_DELTA("IasCacheEvictedBytes", GCacheEvictedBytes.Get()) , UE_TRACK_DELTA("IasCacheReadBytes", GCacheReadBytes.Get()) , UE_TRACK_DELTA("IasCacheReadMemoryBytes", GCacheReadMemory.Get()) , UE_TRACK_DELTA("IasCacheReadDiskBytes", GCacheReadDisk.Get()) , UE_TRACK_DELTA("IasCacheRejectBytes", GCacheRejectBytes.Get()) )
1376   Операция — #undef UE_TRACK_DELTA
```

<a id="sym-1425633"></a>

## UE::IoStore::FOnDemandIoBackendStats::ReportEndPointAnalytics::__anon998469240902

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1309 · function

```
UE::IoStore::FOnDemandIoBackendStats::ReportEndPointAnalytics::__anon998469240902(const TCHAR* Prefix, EHttpRequestType Type)
```

Лямбда AST · строки 1309–1334

```
1308 Захват лямбды — [&OutAnalyticsArray]
1310 Операция — #define UE_PREFIX(Name) WriteToString<128>(Prefix, Name)
1311 Операция — #define UE_TRACK_DELTA(Name, Value) *Name, GDeltaTracking.Get(Name, Value)
1313 Объявляет — const int64 ByteCount = GDeltaTracking.Get(UE_PREFIX(TEXT("HttpDownloadedBytes")), GHttpDownloadedBytes[(uint8)Type].Get());
1314 Объявляет — const int64 GetCount = GDeltaTracking.Get(UE_PREFIX(TEXT("HttpGetCount")), GHttpGetCount[(uint8)Type].Get());
1316 Объявляет — const double DataRateBPS = GHttpDurationMsSum[(uint8)Type] > 0 ? static_cast<double>(ByteCount) / (static_cast<double>(GHttpDurationMsSum[(uint8)Type]) / 1000.0) : 0.0;
1317 Объявляет — const double DurationMean = GetCount ? static_cast<double>(GHttpDurationMsSum[(uint8)Type]) / static_cast<double>(GetCount) : 0.0;
1319 Вызывает AppendAnalyticsEventAttributeArray(OutAnalyticsArray , UE_TRACK_DELTA(UE_PREFIX("HttpErrorCount"), GHttpErrorCount[(uint8)Type].Get()) , UE_TRACK_DELTA(UE_PREFIX("HttpDecodeErrors"), GHttpDecodeErrorCount[(uint8)Type].Get()) , UE_TRACK_DELTA(UE_PREFIX("HttpRetryCount"), GHttpRetryCount[(uint8)Type].Get()) , *UE_PREFIX(TEXT("HttpGetCount")), GetCount , *UE_PREFIX(TEXT("HttpDownloadedBytes")), ByteCount , *UE_PREFIX(TEXT("HttpDurationMean")), DurationMean , *UE_PREFIX(TEXT("HttpDurationSum")), GHttpDurationMsSum[(uint8)Type] , *UE_PREFIX(TEXT("HttpDataRateMean")), DataRateBPS )
1331 Записывает в GHttpDurationMsSum[(uint8)Type] значение 0
1332 Операция — #undef UE_TRACK_DELTA
1333 Операция — #undef UE_PREFIX
```

<a id="sym-1425634"></a>

## UE::IoStore::FAnalyticsRecording::FAnalyticsRecording

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1385 · prototype

```
UE::IoStore::FAnalyticsRecording::FAnalyticsRecording()
```

Явное объявление · строки 1385–1385

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1425635"></a>

## UE::IoStore::FAnalyticsRecording::FAnalyticsRecording

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1387 · function

```
UE::IoStore::FAnalyticsRecording::FAnalyticsRecording(const FBackendStatus & InBackendStatus)
```

AST · строки 1387–1391

```
1388 Инициализирует — : BackendStatus(InBackendStatus)
1389 Пустое тело функции.
```

<a id="sym-1425636"></a>

## UE::IoStore::FAnalyticsRecording::~FAnalyticsRecording

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1393 · prototype

```
UE::IoStore::FAnalyticsRecording::~FAnalyticsRecording()
```

Явное объявление · строки 1393–1393

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1425637"></a>

## UE::IoStore::FAnalyticsRecording::StopRecording

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1397 · function

```
void UE::IoStore::FAnalyticsRecording::StopRecording()
```

AST · строки 1397–1421

```
1399 Если (!bRecording)
1401   Завершает вызов без значения
1404 Вызывает Http.ErrorCount.Stop()
1405 Вызывает Http.DecodeErrorCount.Stop()
1406 Вызывает Http.RetryCount.Stop()
1407 Вызывает Http.GetCount.Stop()
1408 Вызывает Http.DownloadedBytes.Stop()
1409 Вызывает Http.TotalDuration.Stop()
1411 Вызывает Cache.ErrorCount.Stop()
1412 Вызывает Cache.DecodeErrorCount.Stop()
1413 Вызывает Cache.GetCount.Stop()
1414 Вызывает Cache.PutCount.Stop()
1416 Вызывает Cache.WrittenBytes.Stop()
1417 Вызывает Cache.ReadBytes.Stop()
1418 Вызывает Cache.RejectBytes.Stop()
1420 Записывает в bRecording значение false
```

<a id="sym-1425638"></a>

## UE::IoStore::FAnalyticsRecording::Report

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1423 · function

```
void UE::IoStore::FAnalyticsRecording::Report(TArray<FAnalyticsEventAttribute> & OutAnalyticsArray) const
```

AST · строки 1423–1471

```
1426 Вызывает AppendAnalyticsEventAttributeArray(OutAnalyticsArray ,TEXT("IasHttpHasEverConnected"), GHttpConnectCount.Get() > 0 )
1430 Если (GIasReportHttpAnalyticsEnabled)
1432   Объявляет — const double DataRateBPS = Http.TotalDuration.GetValue() > 0 ? static_cast<double>(Http.DownloadedBytes.GetValue()) / (static_cast<double>(Http.TotalDuration.GetValue()) / 1000.0) : 0.0;
1433   Объявляет — const double DurationMean = Http.GetCount.GetValue() ? static_cast<double>(Http.TotalDuration.GetValue()) / static_cast<double>(Http.GetCount.GetValue()) : 0.0;
1435   Вызывает AppendAnalyticsEventAttributeArray(OutAnalyticsArray , TEXT("IasHttpErrorCount"), Http.ErrorCount.GetValue() , TEXT("IasHttpDecodeErrorCount"), Http.DecodeErrorCount.GetValue() , TEXT("IasHttpRetryCount"), Http.RetryCount.GetValue() , TEXT("IasHttpGetCount"), Http.GetCount.GetValue() , TEXT("IasHttpDownloadedBytes"), Http.DownloadedBytes.GetValue() , TEXT("IasHttpDurationMean"), DurationMean , TEXT("IasHttpDurationSum"), Http.TotalDuration.GetValue() , TEXT("IasHttpDataRateMean"), DataRateBPS )
1447 Если (GIasReportCacheAnalyticsEnabled)
1449   Объявляет — const float CacheUsagePercent = GCacheMaxBytes > 0 ? 100.f * (float(GCacheCachedBytes.Get()) / float(GCacheMaxBytes)) : 0.f;
1451   Вызывает AppendAnalyticsEventAttributeArray(OutAnalyticsArray , TEXT("IasCacheEnabled"), this->BackendStatus.IsCacheEnabled() , TEXT("IasCacheMaxBytes"), GCacheMaxBytes , TEXT("IasCacheCachedBytes"), GCacheCachedBytes.Get() , TEXT("IasCacheUsagePercent"), CacheUsagePercent , TEXT("IasCacheErrorCount"), Cache.ErrorCount.GetValue() , TEXT("IasCacheDecodeErrorCount"), Cache.DecodeErrorCount.GetValue() , TEXT("IasCacheGetCount"), Cache.GetCount.GetValue() , TEXT("IasCachePutCount"), Cache.PutCount.GetValue() , TEXT("IasCacheWriteBytes"), Cache.WrittenBytes.GetValue() , TEXT("IasCacheEvictedBytes"), Cache.EvictedBytes.GetValue() , TEXT("IasCacheReadBytes"), Cache.ReadBytes.GetValue() , TEXT("IasCacheReadMemoryBytes"), Cache.ReadMemoryBytes.GetValue() , TEXT("IasCacheReadDiskBytes"), Cache.ReadDiskBytes.GetValue() , TEXT("IasCacheRejectBytes"), Cache.RejectBytes.GetValue() )
```

<a id="sym-1425639"></a>

## UE::IoStore::FAnalyticsRecording::TTrackedValue::TTrackedValue

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1480 · function

```
UE::IoStore::FAnalyticsRecording::TTrackedValue::TTrackedValue()
```

AST · строки 1480–1483

```
1482 Записывает в Value значение GetCurrentValue()
```

<a id="sym-1425640"></a>

## UE::IoStore::FAnalyticsRecording::TTrackedValue::Stop

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1485 · function

```
void UE::IoStore::FAnalyticsRecording::TTrackedValue::Stop()
```

AST · строки 1485–1489

```
1487 Записывает в Value значение GetCurrentValue() - Value
1488 Записывает в bRecording значение false
```

<a id="sym-1425641"></a>

## UE::IoStore::FAnalyticsRecording::TTrackedValue::GetValue

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1491 · function

```
int64 UE::IoStore::FAnalyticsRecording::TTrackedValue::GetValue() const
```

AST · строки 1491–1501

```
1493 Если (bRecording)
1495   Возвращает GetCurrentValue() - Value
1497 Иначе
1499   Возвращает Value
```

<a id="sym-1425642"></a>

## UE::IoStore::FAnalyticsRecording::TTrackedValue::GetCurrentValue

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1504 · function

```
int64 UE::IoStore::FAnalyticsRecording::TTrackedValue::GetCurrentValue() const
```

AST · строки 1504–1514

```
1506 Если (std::is_integral_v<CounterType>)
1508   Возвращает Counter
1510 Иначе
1512   Возвращает Counter.Get()
```

<a id="sym-1425643"></a>

## UE::IoStore::FOnDemandIoBackendStats::StartAnalyticsRecording

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1554 · function

```
TUniquePtr<IAnalyticsRecording> UE::IoStore::FOnDemandIoBackendStats::StartAnalyticsRecording() const
```

AST · строки 1554–1562

```
1556 Ветка препроцессора — #if UE_ENABLE_ANALYTICS_RECORDING
1557   Объявляет — TUniquePtr<FAnalyticsRecording> Recording = MakeUnique<FAnalyticsRecording>(BackendStatus);
1558   Возвращает Recording
1559   Ветка препроцессора — #else
1560     Возвращает nullptr
```

<a id="sym-1425644"></a>

## UE::IoStore::FOnDemandIoBackendStats::GetIasCacheStats

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1564 · function

```
void UE::IoStore::FOnDemandIoBackendStats::GetIasCacheStats(uint64 & OutUsed,uint64 & OutMaxSize) const
```

AST · строки 1564–1568

```
1566 Записывает в OutUsed значение GCacheCachedBytes.Get()
1567 Записывает в OutMaxSize значение GCacheMaxBytes
```

<a id="sym-1425645"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnCacheBootMs

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1570 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnCacheBootMs(uint64 TimeMs)
```

AST · строки 1570–1573

```
1572 Записывает в GCacheBootMs значение uint32(TimeMs)
```

<a id="sym-1425646"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnCacheError

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1575 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnCacheError()
```

Передаёт управление GCacheErrorCount.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1575–1578

```
1577 Вызывает GCacheErrorCount.Increment()
```

<a id="sym-1425647"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnCacheDecodeError

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1580 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnCacheDecodeError()
```

Передаёт управление GCacheDecodeErrorCount.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1580–1583

```
1582 Вызывает GCacheDecodeErrorCount.Increment()
```

<a id="sym-1425648"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnCacheGet

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1585 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnCacheGet(uint64 DataSize,ECacheType Type)
```

AST · строки 1585–1601

```
1587 Вызывает GCacheGetCount.Increment()
1588 Вызывает GCacheReadBytes.Add(DataSize)
1590 Выбор ветви — switch(Type)
1592   Ветка ECacheType::Memory
1593     Вызывает GCacheReadMemory.Add(DataSize)
1594     Выходит из ближайшего цикла или switch — break;
1595   Ветка ECacheType::Disk
1596     Вызывает GCacheReadDisk.Add(DataSize)
1597     Выходит из ближайшего цикла или switch — break;
1598   Ветка default
1599     Вызывает checkNoEntry()
```

<a id="sym-1425649"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnCachePut

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1603 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnCachePut()
```

Передаёт управление GCachePutCount.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1603–1606

```
1605 Вызывает GCachePutCount.Increment()
```

<a id="sym-1425650"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnCachePutExisting

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1608 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnCachePutExisting(uint64)
```

Передаёт управление GCachePutExistingCount.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1608–1611

```
1610 Вызывает GCachePutExistingCount.Increment()
```

<a id="sym-1425651"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnCachePutReject

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1613 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnCachePutReject(uint64 DataSize)
```

AST · строки 1613–1617

```
1615 Вызывает GCachePutRejectCount.Increment()
1616 Вызывает GCacheRejectBytes.Add(DataSize)
```

<a id="sym-1425652"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnCachePendingBytes

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1619 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnCachePendingBytes(uint64 TotalSize)
```

Передаёт управление GCachePendingBytes.Set с аргументами TotalSize. Сам вызов записан как отдельная инструкция.

AST · строки 1619–1622

```
1621 Вызывает GCachePendingBytes.Set(TotalSize)
```

<a id="sym-1425653"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnCachePersistedBytes

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1624 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnCachePersistedBytes(uint64 TotalSize,int32 NumEntries)
```

AST · строки 1624–1628

```
1626 Вызывает GCacheCachedBytes.Set(TotalSize)
1627 Вызывает GCacheCachedEntries.Set(NumEntries)
```

<a id="sym-1425654"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnCacheWriteBytes

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1630 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnCacheWriteBytes(uint64 WriteSize)
```

AST · строки 1630–1635

```
1632 Вызывает GCacheWriteCount.Increment()
1633 Вызывает GCacheWrittenBytes.Add(WriteSize)
1634 Вызывает GWriteRate.SubmitWrite(WriteSize)
```

<a id="sym-1425655"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnCacheEvictedBytes

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1637 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnCacheEvictedBytes(uint64 EvictedSize)
```

Передаёт управление GCacheEvictedBytes.Add с аргументами EvictedSize. Сам вызов записан как отдельная инструкция.

AST · строки 1637–1640

```
1639 Вызывает GCacheEvictedBytes.Add(EvictedSize)
```

<a id="sym-1425656"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnCacheSetMaxBytes

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1642 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnCacheSetMaxBytes(uint64 TotalSize)
```

Выполняет присваивание GCacheMaxBytes из TotalSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1642–1645

```
1644 Записывает в GCacheMaxBytes значение TotalSize
```

<a id="sym-1425657"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnCacheSuspended

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1647 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnCacheSuspended(double Seconds)
```

Передаёт управление GCacheSuspendedSeconds.Set с аргументами Seconds. Сам вызов записан как отдельная инструкция.

AST · строки 1647–1650

```
1649 Вызывает GCacheSuspendedSeconds.Set(Seconds)
```

<a id="sym-1425658"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnHttpConnected

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1652 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnHttpConnected()
```

Передаёт управление GHttpConnectCount.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1652–1655

```
1654 Вызывает GHttpConnectCount.Increment()
```

<a id="sym-1425659"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnHttpDisconnected

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1657 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnHttpDisconnected()
```

Передаёт управление GHttpDisconnectCount.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1657–1660

```
1659 Вызывает GHttpDisconnectCount.Increment()
```

<a id="sym-1425660"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnHttpEnqueued

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1662 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnHttpEnqueued(EHttpRequestType Type,uint64 RangeSize)
```

AST · строки 1662–1666

```
1664 Вызывает GHttpPendingCount[(uint8)Type].Increment()
1665 Вызывает GHttpPendingBytes[(uint8)Type].Add(RangeSize)
```

<a id="sym-1425661"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnHttpDequeued

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1668 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnHttpDequeued(EHttpRequestType Type,uint64 RangeSize,bool bWasCanceled)
```

AST · строки 1668–1677

```
1670 Объявляет — const uint8 Index = (uint8)Type;
1671 Если (bWasCanceled)
1673   Вызывает GHttpCancelCount[Index].Increment()
1675 Вызывает GHttpPendingCount[Index].Decrement()
1676 Вызывает GHttpPendingBytes[(uint8)Type].Subtract(RangeSize)
```

<a id="sym-1425662"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnHttpDecodeError

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1679 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnHttpDecodeError(EHttpRequestType Type)
```

AST · строки 1679–1682

```
1681 Вызывает GHttpDecodeErrorCount[(uint8)Type].Increment()
```

<a id="sym-1425663"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnHttpStarted

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1684 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnHttpStarted(EHttpRequestType Type)
```

AST · строки 1684–1688

```
1686 Операция — ++GHttpNumConcurrentRequests
1687 Вызывает GHttpInflightCount[uint8(Type)].Increment()
```

<a id="sym-1425664"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnHttpCompleted

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1690 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnHttpCompleted(EHttpRequestType Type,uint32 StatusCode,uint64 SizeBytes,uint64 DurationMs,uint32 RetryCount,int8 CDNCacheStatus,bool bCanceled)
```

AST · строки 1690–1747

```
1699 Объявляет — const uint8 Index = (uint8)Type;
1700 Объявляет — const bool bHttpOk = StatusCode >= 200 && StatusCode < 300;
1702 Операция — --GHttpNumConcurrentRequests
1703 Вызывает GHttpInflightCount[Index].Decrement()
1705 Если (RetryCount > 0)
1707   Вызывает HttpCounters.RetryCount.Add(RetryCount)
1708   Вызывает GHttpRetryCount[Index].Increment()
1711 Если (bHttpOk)
1713   Вызывает HttpCounters.GetCount.Increment()
1714   Вызывает HttpCounters.GetBytes.Add(SizeBytes)
1715   Вызывает HttpCounters.DurationTotalMs.Add(DurationMs)
1716   Вызывает HttpCounters.DurationAvgMs.Set(int64(double(HttpCounters.DurationTotalMs.Get()) / double(HttpCounters.GetCount.Get())))
1718   Вызывает GHttpGetCount[Index].Increment()
1719   Вызывает GHttpDownloadedBytes[Index].Add(SizeBytes)
1720   Обновляет GHttpDurationMsSum[Index] операцией += с DurationMs
1721   Вызывает GHttpDurationMs[Index].Set(DurationMs)
1723   Вызывает GHttpHistory[Index].OnGet(SizeBytes, DurationMs)
1725   Вызывает GHttpBandwidthMbps[Index].Set(GHttpHistory[Index].GetBandwidthMbps())
1726   Записывает в GHttpDurationMsAvg[Index] значение GHttpHistory[Index].GetAverage()
1728   Записывает в GHttpDurationMsMax[Index] значение FMath::Max(GHttpDurationMsMax[Index], (int32)DurationMs)
1730   Выбор ветви — switch (CDNCacheStatus)
1732     Ветка -1
1732       Обновляет GHttpCdnCacheUnknown операцией += с 1
1732       Выходит из ближайшего цикла или switch — break;
1733     Ветка 0
1733       Обновляет GHttpCdnCacheMiss операцией += с 1
1733       Выходит из ближайшего цикла или switch — break;
1734     Ветка default
1734       Обновляет GHttpCdnCacheHit операцией += с 1
1734       Выходит из ближайшего цикла или switch — break;
1737 Иначе
1737   Если (bCanceled)
1739     Вызывает HttpCounters.CancelCount.Increment()
1740     Вызывает GHttpCancelCount[Index].Increment()
1742   Иначе
1744     Вызывает HttpCounters.ErrorCount.Increment()
1745     Вызывает GHttpErrorCount[Index].Increment()
```

<a id="sym-1425665"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnHttpOnRemovedPending

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1749 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnHttpOnRemovedPending(EHttpRequestType Type)
```

AST · строки 1749–1752

```
1751 Вызывает GHttpPendingCount[(uint8)Type].Decrement()
```

<a id="sym-1425666"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnHttpPaused

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1754 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnHttpPaused(EHttpRequestType Type)
```

AST · строки 1754–1757

```
1756 Операция — ++GHttpNumPausedRequests[(uint8)Type]
```

<a id="sym-1425667"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnHttpUnpaused

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1759 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnHttpUnpaused(EHttpRequestType Type)
```

AST · строки 1759–1762

```
1761 Операция — --GHttpNumPausedRequests[(uint8)Type]
```

<a id="sym-1425668"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnApplicationResume

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1764 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnApplicationResume()
```

AST · строки 1764–1767

```
1766 Операция — ++GAppResumeCount
```

<a id="sym-1425669"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnCSVProfileEndRequested

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1769 · function

```
void UE::IoStore::FOnDemandIoBackendStats::OnCSVProfileEndRequested()
```

AST · строки 1769–1774

```
1771 Ветка препроцессора — #if CSV_PROFILER_STATS
1772   Вызывает CSV_METADATA(TEXT("IaxDevMode"), IsDevModeEnabled() ? TEXT("1") : TEXT("0"))
```

<a id="sym-1425670"></a>

## UE::IoStore::FOnDemandContentInstallerStats::OnRequestEnqueued

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1777 · function

```
void UE::IoStore::FOnDemandContentInstallerStats::OnRequestEnqueued()
```

Передаёт управление InstallerCounters.InflightCount.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1777–1780

```
1779 Вызывает InstallerCounters.InflightCount.Increment()
```

<a id="sym-1425671"></a>

## UE::IoStore::FOnDemandContentInstallerStats::OnRequestCompleted

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1782 · function

```
void UE::IoStore::FOnDemandContentInstallerStats::OnRequestCompleted(const FResult & Result,uint64 RequestedChunkCount,uint64 RequestedBytes,uint64 DownloadedChunkCount,uint64 DownloadedBytes,double CacheHitRatio,uint64 DurationCycles)
```

AST · строки 1782–1827

```
1791 Вызывает InstallerCounters.InflightCount.Decrement()
1793 Если (RequestedChunkCount == 0)
1795   Завершает вызов без значения
1799 Вызывает InstallerCounters.InstallCount.Increment()
1800 Объявляет — const int64 CurrentInstallCount = InstallerCounters.InstallCount.Get();
1801 Вызывает InstallerCounters.DownloadedBytes.Add(DownloadedBytes)
1802 Вызывает InstallerCounters.DurationTotalMs.fetch_add(uint64(FPlatformTime::ToMilliseconds64(DurationCycles)))
1803 Вызывает InstallerCounters.DurationAvgMs.Set( int64(double(InstallerCounters.DurationTotalMs) / double(CurrentInstallCount)))
1805 Объявляет — const int64 CacheHitPct = FMath::RoundToInt64(100.0 * CacheHitRatio);
1806 Объявляет — const int64 TotalCacheHitPct = CacheHitPct + InstallerCounters.CacheHitTotalPct.fetch_add(CacheHitPct);
1807 Объявляет — const double AvgCacheHitPec = double(TotalCacheHitPct) / double(CurrentInstallCount);
1808 Вызывает InstallerCounters.CacheHitAvgPct.Set(FMath::Clamp(FMath::RoundToInt64(AvgCacheHitPec), 0, 100))
1812 Объявляет — TUniqueLock Lock(InstallerAnalytics);
1814 Операция — InstallerAnalytics.InstallCount++
1815 Если (Result.HasError() && !UE::Core::IsCancellationError(Result.GetError()))
1817   Операция — InstallerAnalytics.InstallErrorCount++
1819 Если (CacheHitRatio != 1.0)
1821   Операция — InstallerAnalytics.InstallCacheMissCount++
1823 Обновляет InstallerAnalytics.DownloadedBytes операцией += с DownloadedBytes
1824 Обновляет InstallerAnalytics.TotalInstallDurationMs операцией += с uint64(FPlatformTime::ToMilliseconds64(DurationCycles))
1825 Обновляет InstallerAnalytics.TotalCacheHitRatio операцией += с CacheHitRatio
```

<a id="sym-1425672"></a>

## UE::IoStore::LogOrReportContentInstallerAnalytics

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1829 · function

```
void UE::IoStore::LogOrReportContentInstallerAnalytics(bool bReport,bool bLog,TArray<FAnalyticsEventAttribute> & OutAnalyticsArray)
```

AST с фрагментами · строки 1829–1983

```
1831 Если (GIadReportAnalyticsEnabled == false)
1833   Записывает в bReport значение false
1836 Если (bReport == false && bLog == false)
1838   Завершает вызов без значения
1841 Объявляет — FInstallerAnalytics CurrentInstallerAnalytics;
1843 Объявляет — TUniqueLock Lock(InstallerAnalytics);
1844 Записывает в CurrentInstallerAnalytics значение InstallerAnalytics
1845 Записывает в InstallerAnalytics значение FInstallerAnalytics()
1848 Объявляет — FInstallCacheAnalytics::FShared CurrentSharedInstallCacheAnalytics;
1849 Объявляет — TArray<FInstallCacheAnalytics, TInlineAllocator<EOnDemandInstallCasType::Count>> CurrentInstallCacheAnalytics;
1851 Объявляет — TUniqueLock Lock(FInstallCacheAnalytics::Mutex);
1853 Записывает в CurrentSharedInstallCacheAnalytics значение FInstallCacheAnalytics::Shared
1854 Записывает в FInstallCacheAnalytics::Shared значение FInstallCacheAnalytics::FShared()
1856 Перебор — for (EOnDemandInstallCasType CasType : TEnumRange<EOnDemandInstallCasType>())
1858   Объявляет — FInstallCacheAnalytics& InstallCacheAnalytics = FInstallCacheAnalytics::Get(CasType);
1859   Если (InstallCacheAnalytics.CasType == CasType)
1861     Вызывает CurrentInstallCacheAnalytics.Add(InstallCacheAnalytics)
1862     Записывает в InstallCacheAnalytics значение FInstallCacheAnalytics{ .CasType = CasType }
1867 Объявляет — const double AvgInstallDurationMs = CurrentInstallerAnalytics.InstallCount > 0 ? (double)CurrentInstallerAnalytics.TotalInstallDurationMs / (double)CurrentInstallerAnalytics.InstallCount : 0.0;
1868 Объявляет — const double AvgCacheHitRatio = CurrentInstallerAnalytics.InstallCount > 0 ? CurrentInstallerAnalytics.TotalCacheHitRatio / (double)CurrentInstallerAnalytics.InstallCount : 1.0;
1870 Операция — #define INSTALLER_ANALYTICS_LIST(XANALYTIC) \ XANALYTIC(IadTotalInstallCount, CurrentInstallerAnalytics.InstallCount) \ XANALYTIC(IadTotalInstallErrorCount, CurrentInstallerAnalytics.InstallErrorCount) \ XANALYTIC(IadTotalInstallCacheMissCount, CurrentInstallerAnalytics.InstallCacheMissCount) \ XANALYTIC(IadTotalDownloadedBytes, CurrentInstallerAnalytics.DownloadedBytes) \ XANALYTIC(IadTotalInstallDurationMs, CurrentInstallerAnalytics.TotalInstallDurationMs) \ XANALYTIC(IadAvgInstallDurationMs, AvgInstallDurationMs) \ XANALYTIC(IadAvgCacheHitRatio, AvgCacheHitRatio)
1879 Операция — #define SHARED_INSTALL_CACHE_ANALYTICS_LIST(XANALYTIC) \ XANALYTIC(IadInstallCacheResolveErrorCount, CurrentSharedInstallCacheAnalytics.ResolveErrorCount)
1882 Объявляет — TArray<double, TInlineAllocator<EOnDemandInstallCasType::Count>> AvgTotalFragmentationRatio;
1883 Объявляет — TArray<double, TInlineAllocator<EOnDemandInstallCasType::Count>> AvgDefraggedBlockFragmentationRatio;
1884 Перебор — for (FInstallCacheAnalytics& InstallCacheAnalytics : CurrentInstallCacheAnalytics)
1886   Записывает в AvgTotalFragmentationRatio.Emplace_GetRef() значение InstallCacheAnalytics.DefragCount > 0 ? InstallCacheAnalytics.TotalFragmentionRatio / (double)InstallCacheAnalytics.DefragCount : 0.0
1887   Записывает в AvgDefraggedBlockFragmentationRatio.Emplace_GetRef() значение InstallCacheAnalytics.DefragCount > 0 ? InstallCacheAnalytics.DefraggedBlockFragmentionRatio / (double)InstallCacheAnalytics.DefragCount : 0.0
1890 Операция — #define INSTALL_CACHE_ANALYTICS_LIST(XANALYTIC) \ XANALYTIC(IadAvgTotalFragmentationRatio, AvgTotalFragmentationRatio[Index]) \ XANALYTIC(IadAvgDefraggedBlockFragmentationRatio, AvgDefraggedBlockFragmentationRatio[Index]) \ XANALYTIC(IadInstallCacheStartupErrorCode, CurrentInstallCacheAnalytics[Index].StartupErrorCode) \ XANALYTIC(IadInstallCacheVerificationRemovedBlockCount, CurrentInstallCacheAnalytics[Index].VerificationRemovedBlockCount) \ XANALYTIC(IadInstallCacheFlushCount, CurrentInstallCacheAnalytics[Index].FlushCount) \ XANALYTIC(IadInstallCacheFlushErrorCount, CurrentInstallCacheAnalytics[Index].FlushErrorCount) \ XANALYTIC(IadInstallCacheFlushedBytes, CurrentInstallCacheAnalytics[Index].FlushedBytes) \ XANALYTIC(IadInstallCacheDefragFlushCount, CurrentInstallCacheAnalytics[Index].DefragFlushCount) \ XANALYTIC(IadInstallCacheDefragFlushErrorCount, CurrentInstallCacheAnalytics[Index].DefragFlushErrorCount) \ XANALYTIC(IadInstallCacheDefragFlushedBytes, CurrentInstallCacheAnalytics[Index].DefragFlushedBytes) \ XANALYTIC(IadInstallCachePurgeCount, CurrentInstallCacheAnalytics[Index].PurgeCount) \ XANALYTIC(IadInstallCachePurgeErrorCount, CurrentInstallCacheAnalytics[Index].PurgeErrorCount) \ XANALYTIC(IadInstallCacheDefragCount, CurrentInstallCacheAnalytics[Index].DefragCount) \ XANALYTIC(IadInstallCacheDefragErrorCount, CurrentInstallCacheAnalytics[Index].DefragErrorCount) \ XANALYTIC(IadInstallCacheJournalCommitCount, CurrentInstallCacheAnalytics[Index].JournalCommitCount) \ XANALYTIC(IadInstallCacheJournalCommitErrorCount, CurrentInstallCacheAnalytics[Index].JournalCommitErrorCount) \ XANALYTIC(IadInstallCacheMaxSize, CurrentInstallCacheAnalytics[Index].MaxCacheSize) \ XANALYTIC(IadInstallCacheMaxUsageSize, CurrentInstallCacheAnalytics[Index].MaxCacheUsageSize) \ XANALYTIC(IadInstallCacheMaxReferencedBlockSize, CurrentInstallCacheAnalytics[Index].MaxReferencedBlockSize) \ XANALYTIC(IadInstallCacheMaxReferencedSize, CurrentInstallCacheAnalytics[Index].MaxReferencedSize) \ XANALYTIC(IadInstallCacheMaxFragmentedSize, CurrentInstallCacheAnalytics[Index].MaxFragmentedSize) \ XANALYTIC(IadInstallCacheReadCount, CurrentInstallCacheAnalytics[Index].ReadCount) \ XANALYTIC(IadInstallCacheReadErrorCount, CurrentInstallCacheAnalytics[Index].ReadErrorCount)
1915 Если (bReport)
1917   Операция — #define COUNT_ANALYTIC(inName, inValue) ++AnalyticCount;
1918   Объявляет — int32 AnalyticCount = 0;
1919   Вызывает INSTALLER_ANALYTICS_LIST(COUNT_ANALYTIC)
1920   Вызывает SHARED_INSTALL_CACHE_ANALYTICS_LIST(COUNT_ANALYTIC)
1921   Перебор — for (FInstallCacheAnalytics& InstallCacheAnalytics : CurrentInstallCacheAnalytics)
1923     Вызывает INSTALL_CACHE_ANALYTICS_LIST(COUNT_ANALYTIC)
1925   Вызывает OutAnalyticsArray.Reserve(AnalyticCount)
1926   Операция — #undef COUNT_ANALYTIC
1929   Операция — #define REPORT_ANALYTIC(inName, inValue) , TEXT(#inName), inValue
1930   Фрагмент с неоднозначным синтаксисом — AppendAnalyticsEventAttributeArray(OutAnalyticsArray INSTALLER_ANALYTICS_LIST(REPORT_ANALYTIC) )
1932   Операция — ;
1933   Операция — #undef REPORT_ANALYTIC
1935   Операция — #define REPORT_ANALYTIC(inName, inValue) , FString::Printf(TEXT("%s%s%s"), PrefixStr, DotStr, TEXT(#inName)), inValue
1937   Объявляет — const TCHAR* PrefixStr = TEXT("Shared");
1938   Объявляет — const TCHAR* DotStr = TEXT(".");
1939   Фрагмент с неоднозначным синтаксисом — AppendAnalyticsEventAttributeArray(OutAnalyticsArray SHARED_INSTALL_CACHE_ANALYTICS_LIST(REPORT_ANALYTIC) )
1941   Операция — ;
1943   Цикл — for (int32 Index = 0; Index < CurrentInstallCacheAnalytics.Num(); ++Index)
1945     Объявляет — FInstallCacheAnalytics& InstallCacheAnalytics = CurrentInstallCacheAnalytics[Index];
1946     Объявляет — const TCHAR* PrefixStr = TEXT("");
1947     Объявляет — const TCHAR* DotStr = TEXT("");
1948     Если (InstallCacheAnalytics.CasType != EOnDemandInstallCasType::General)
1950       Записывает в PrefixStr значение LexToString(InstallCacheAnalytics.CasType)
1951       Записывает в DotStr значение TEXT(".")
1954     Фрагмент с неоднозначным синтаксисом — AppendAnalyticsEventAttributeArray(OutAnalyticsArray INSTALL_CACHE_ANALYTICS_LIST(REPORT_ANALYTIC) )
1956     Операция — ;
1958   Операция — #undef REPORT_ANALYTIC
1961 Если (bLog)
1963   Операция — #define ANALYTIC_LOG_FORMAT(inName, inValue) "stat:\t" #inName " {"#inName"}\n"
1964   Операция — #define ANALYTIC_LOG_VALUE(inName, inValue) , UE_LOGFMT_FIELD(#inName, inValue)
1966   Вызывает UE_LOGFMT_EX(LogIoStoreOnDemand, Log, "IAD Installer Stats:\n" INSTALLER_ANALYTICS_LIST(ANALYTIC_LOG_FORMAT) INSTALLER_ANALYTICS_LIST(ANALYTIC_LOG_VALUE))
1968   Вызывает UE_LOGFMT_EX(LogIoStoreOnDemand, Log, "IAD Shared Cache Stats:\n" SHARED_INSTALL_CACHE_ANALYTICS_LIST(ANALYTIC_LOG_FORMAT) SHARED_INSTALL_CACHE_ANALYTICS_LIST(ANALYTIC_LOG_VALUE))
1970   Цикл — for (int32 Index = 0; Index < CurrentInstallCacheAnalytics.Num(); ++Index)
1972     Объявляет — FInstallCacheAnalytics& InstallCacheAnalytics = CurrentInstallCacheAnalytics[Index];
1973     Вызывает UE_LOGFMT_EX(LogIoStoreOnDemand, Log, "IAD {CasType} Cache Stats:\n" INSTALL_CACHE_ANALYTICS_LIST(ANALYTIC_LOG_FORMAT), UE_LOGFMT_FIELD("CasType", LexToString(InstallCacheAnalytics.CasType)) INSTALL_CACHE_ANALYTICS_LIST(ANALYTIC_LOG_VALUE))
1976   Операция — #undef ANALYTIC_LOG_FORMAT
1977   Операция — #undef ANALYTIC_LOG_VALUE
1980 Операция — #undef INSTALLER_ANALYTICS_LIST
1981 Операция — #undef SHARED_INSTALL_CACHE_ANALYTICS_LIST
1982 Операция — #undef INSTALL_CACHE_ANALYTICS_LIST
```

<a id="sym-1425673"></a>

## UE::IoStore::FOnDemandContentInstallerStats::ReportAnalytics

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1985 · function

```
void UE::IoStore::FOnDemandContentInstallerStats::ReportAnalytics(TArray<FAnalyticsEventAttribute> & OutAnalyticsArray)
```

AST · строки 1985–1990

```
1987 Объявляет — const bool bReportTrue = true;
1988 Объявляет — const bool bLogFalse = false;
1989 Вызывает LogOrReportContentInstallerAnalytics(bReportTrue, bLogFalse, OutAnalyticsArray)
```

<a id="sym-1425674"></a>

## UE::IoStore::FOnDemandContentInstallerStats::LogAnalytics

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 1992 · function

```
void UE::IoStore::FOnDemandContentInstallerStats::LogAnalytics()
```

AST · строки 1992–1998

```
1994 Объявляет — const bool bReportFalse = false;
1995 Объявляет — const bool bLogTrue = true;
1996 Объявляет — TArray<FAnalyticsEventAttribute> UnusedAnalyticsArray;
1997 Вызывает LogOrReportContentInstallerAnalytics(bReportFalse, bLogTrue, UnusedAnalyticsArray)
```

<a id="sym-1425675"></a>

## UE::IoStore::FOnDemandInstallCacheStats::OnStartupError

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 2001 · function

```
void UE::IoStore::FOnDemandInstallCacheStats::OnStartupError(const FResult & Result)
```

AST · строки 2001–2008

```
2003 Если (Result.HasError())
2005   Объявляет — FOnDemandImmediateAnalytic Event = MakeAnalyticsEventFromResult(TEXT("IadStartupError"), Result);
2006   Вызывает SendImmediateAnalytic(MoveTemp(Event))
```

<a id="sym-1425676"></a>

## UE::IoStore::FOnDemandInstallCacheStats::OnPutChunk

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 2010 · function

```
void UE::IoStore::FOnDemandInstallCacheStats::OnPutChunk(EOnDemandInstallCasType CasType,uint64 ByteCount)
```

AST · строки 2010–2015

```
2012 Объявляет — FInstallCacheCounters& InstallCacheCounters = FInstallCacheCounters::Get(CasType);
2013 Вызывает InstallCacheCounters.InMemoryBytes.Add(ByteCount)
2014 Вызывает InstallCacheCounters.InMemoryCount.Increment()
```

<a id="sym-1425677"></a>

## UE::IoStore::FOnDemandInstallCacheStats::OnFlush

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 2017 · function

```
void UE::IoStore::FOnDemandInstallCacheStats::OnFlush(EOnDemandInstallCasType CasType,const FResult & Result,int64 ByteCount,bool bFromDefrag)
```

AST · строки 2017–2054

```
2019 Объявляет — FInstallCacheCounters& InstallCacheCounters = FInstallCacheCounters::Get(CasType);
2020 Вызывает InstallCacheCounters.InMemoryBytes.Set(0)
2021 Вызывает InstallCacheCounters.InMemoryCount.Set(0)
2023 Если (Result.HasError() && UE::Core::IsCancellationError(Result.GetError()))
2025   Завершает вызов без значения
2028 Вызывает InstallCacheCounters.FlushedBytes.Add(ByteCount)
2029 Вызывает InstallCacheCounters.FlushCount.Increment()
2031 Вызывает GWriteRate.SubmitWrite(ByteCount)
2033 Объявляет — UE::TUniqueLock Lock(FInstallCacheAnalytics::Mutex);
2034 Объявляет — FInstallCacheAnalytics& InstallCacheAnalytics = FInstallCacheAnalytics::Get(CasType);
2036 Если (bFromDefrag)
2038   Если (Result.HasError())
2040     Операция — InstallCacheAnalytics.DefragFlushErrorCount++
2042   Операция — InstallCacheAnalytics.DefragFlushCount++
2043   Обновляет InstallCacheAnalytics.DefragFlushedBytes операцией += с ByteCount
2045 Иначе
2047   Если (Result.HasError())
2049     Операция — InstallCacheAnalytics.FlushErrorCount++
2051   Операция — InstallCacheAnalytics.FlushCount++
2052   Обновляет InstallCacheAnalytics.FlushedBytes операцией += с ByteCount
```

<a id="sym-1425678"></a>

## UE::IoStore::FOnDemandInstallCacheStats::OnJournalCommit

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 2056 · function

```
void UE::IoStore::FOnDemandInstallCacheStats::OnJournalCommit(EOnDemandInstallCasType CasType,const FResult & Result,int64 ByteCount)
```

AST · строки 2056–2071

```
2058 Если (Result.HasError() && UE::Core::IsCancellationError(Result.GetError()))
2060   Завершает вызов без значения
2063 Объявляет — UE::TUniqueLock Lock(FInstallCacheAnalytics::Mutex);
2064 Объявляет — FInstallCacheAnalytics& InstallCacheAnalytics = FInstallCacheAnalytics::Get(CasType);
2066 Если (Result.HasError())
2068   Операция — InstallCacheAnalytics.JournalCommitErrorCount++
2070 Операция — InstallCacheAnalytics.JournalCommitCount++
```

<a id="sym-1425679"></a>

## UE::IoStore::FOnDemandInstallCacheStats::OnCasVerification

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 2073 · function

```
void UE::IoStore::FOnDemandInstallCacheStats::OnCasVerification(EOnDemandInstallCasType CasType,const FResult & Result,int32 RemovedChunkCount,uint64 BlockBytesOverBudget)
```

AST · строки 2073–2085

```
2075 Объявляет — FOnDemandImmediateAnalytic Event = MakeAnalyticsEventFromResult(TEXT("IadCasVerification"), Result);
2076 Вызывает AppendAnalyticsEventAttributeArray(Event.AnalyticsArray, TEXT("RemovedChunkCount"), RemovedChunkCount, TEXT("BlockBytesOverBudget"), BlockBytesOverBudget, TEXT("CasType"), LexToString(CasType))
2080 Вызывает SendImmediateAnalytic(MoveTemp(Event))
2082 Объявляет — UE::TUniqueLock Lock(FInstallCacheAnalytics::Mutex);
2083 Объявляет — FInstallCacheAnalytics& InstallCacheAnalytics = FInstallCacheAnalytics::Get(CasType);
2084 Обновляет InstallCacheAnalytics.VerificationRemovedBlockCount операцией += с RemovedChunkCount
```

<a id="sym-1425680"></a>

## UE::IoStore::FOnDemandInstallCacheStats::OnPurge

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 2087 · function

```
void UE::IoStore::FOnDemandInstallCacheStats::OnPurge(EOnDemandInstallCasType CasType,const FResult & Result,uint64 MaxCacheSize,uint64 NewCacheSize,uint64 BytesToPurge,uint64 PurgedBytes)
```

AST · строки 2087–2122

```
2095 Если (Result.HasError() && UE::Core::IsCancellationError(Result.GetError()))
2097   Завершает вызов без значения
2100 Объявляет — FInstallCacheCounters& InstallCacheCounters = FInstallCacheCounters::Get(CasType);
2101 Вызывает InstallCacheCounters.PurgeCount.Increment()
2104 Объявляет — UE::TUniqueLock Lock(FInstallCacheAnalytics::Mutex);
2105 Объявляет — FInstallCacheAnalytics& InstallCacheAnalytics = FInstallCacheAnalytics::Get(CasType);
2106 Если (Result.HasError())
2108   Операция — InstallCacheAnalytics.PurgeErrorCount++
2110 Операция — InstallCacheAnalytics.PurgeCount++
2111 Обновляет InstallCacheAnalytics.PurgedBytes операцией += с PurgedBytes
2114 Объявляет — const int32 LineNo = TryGetLineNo(Result);
2116 Объявляет — FOnDemandImmediateAnalytic Event = MakeAnalyticsEventFromResult(TEXT("IadCachePurge"), Result);
2117 Вызывает AppendAnalyticsEventAttributeArray(Event.AnalyticsArray, TEXT("PurgedBytes"), PurgedBytes, TEXT("LineNo"), LineNo, TEXT("CasType"), LexToString(CasType))
2121 Вызывает SendImmediateAnalytic(MoveTemp(Event))
```

<a id="sym-1425681"></a>

## UE::IoStore::FOnDemandInstallCacheStats::OnDefrag

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 2124 · function

```
void UE::IoStore::FOnDemandInstallCacheStats::OnDefrag(EOnDemandInstallCasType CasType,const FResult & Result,uint64 TotalFragmentedBytes,uint64 TotalCachedBytes,uint64 BlocksToDefragFragmentedSize,uint64 BlocksToDefragTotalSize)
```

AST · строки 2124–2174

```
2132 Если (Result.HasError() && UE::Core::IsCancellationError(Result.GetError()))
2134   Завершает вызов без значения
2137 Объявляет — FInstallCacheCounters& InstallCacheCounters = FInstallCacheCounters::Get(CasType);
2138 Вызывает InstallCacheCounters.DefragCount.Increment()
2140 Объявляет — const double TotalFragmentionRatio = TotalCachedBytes > 0 ? double(TotalFragmentedBytes) / double(TotalCachedBytes) : 0.0;
2144 Объявляет — const double BlocksToDefragFragmentionRatio = BlocksToDefragTotalSize > 0 ? double(BlocksToDefragFragmentedSize) / double(BlocksToDefragTotalSize) : 0.0;
2149 Объявляет — UE::TUniqueLock Lock(FInstallCacheAnalytics::Mutex);
2150 Объявляет — FInstallCacheAnalytics& InstallCacheAnalytics = FInstallCacheAnalytics::Get(CasType);
2151 Если (Result.HasError())
2153   Операция — InstallCacheAnalytics.DefragErrorCount++
2155 Операция — InstallCacheAnalytics.DefragCount++
2157 Обновляет InstallCacheAnalytics.TotalFragmentionRatio операцией += с TotalFragmentionRatio
2158 Обновляет InstallCacheAnalytics.DefraggedBlockFragmentionRatio операцией += с BlocksToDefragFragmentionRatio
2161 Объявляет — const int32 LineNo = TryGetLineNo(Result);
2163 Объявляет — FOnDemandImmediateAnalytic Event = MakeAnalyticsEventFromResult(TEXT("IadCacheDefrag"), Result);
2164 Вызывает AppendAnalyticsEventAttributeArray(Event.AnalyticsArray, TEXT("TotalFragmentedBytes"), TotalFragmentedBytes, TEXT("TotalCachedBytes"), TotalCachedBytes, TEXT("TotalFragmentionRatio"), TotalFragmentionRatio, TEXT("DefraggedBlocksFragmentedSize"), BlocksToDefragFragmentedSize, TEXT("DefraggedBlocksTotalSize"), BlocksToDefragTotalSize, TEXT("DefraggedBlocksFragmentionRatio"), BlocksToDefragFragmentionRatio, TEXT("LineNo"), LineNo, TEXT("CasType"), LexToString(CasType))
2173 Вызывает SendImmediateAnalytic(MoveTemp(Event))
```

<a id="sym-1425682"></a>

## UE::IoStore::FOnDemandInstallCacheStats::OnBlockDeleted

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 2176 · function

```
void UE::IoStore::FOnDemandInstallCacheStats::OnBlockDeleted(EOnDemandInstallCasType CasType,int64 LastAccessTicks,int64 LastModificationTicks,bool bFromDefrag)
```

AST · строки 2176–2210

```
2178 Объявляет — const FDateTime Now = FDateTime::UtcNow();
2179 Объявляет — const FDateTime BlockAccess(LastAccessTicks);
2180 Объявляет — const FDateTime BlockModification(LastModificationTicks);
2184 Объявляет — FTimespan BlockAccessAge = FTimespan::MaxValue();
2185 Если (ensure(BlockAccess.GetTicks() >= 0) && ensure(Now.GetTicks() >= 0) && ensure(Now >= BlockAccess))
2189   Записывает в BlockAccessAge значение Now - BlockAccess
2192 Объявляет — FTimespan BlockModAge = FTimespan::MaxValue();
2193 Если (ensure(BlockModification.GetTicks() >= 0) && ensure(Now.GetTicks() >= 0) && ensure(Now >= BlockModification))
2197   Записывает в BlockModAge значение Now - BlockModification
2200 Вызывает SendImmediateAnalytic(FOnDemandImmediateAnalytic { TEXT("IadCacheBlockDeleted"), MakeAnalyticsEventAttributeArray( TEXT("BlockAgeMinutes"), BlockAccessAge.GetTotalMinutes(), TEXT("BlockModAgeMinutes"), BlockModAge.GetTotalMinutes(), TEXT("FromDefrag"), bFromDefrag, TEXT("CasType"), LexToString(CasType) ) })
```

<a id="sym-1425683"></a>

## UE::IoStore::FOnDemandInstallCacheStats::OnCacheUsage

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 2212 · function

```
void UE::IoStore::FOnDemandInstallCacheStats::OnCacheUsage(EOnDemandInstallCasType CasType,uint64 MaxCacheSize,uint64 CacheSize,uint64 ReferencedBlockSize,uint64 ReferencedSize,uint64 FragmentedSize)
```

AST · строки 2212–2232

```
2220 Объявляет — FInstallCacheCounters& InstallCacheCounters = FInstallCacheCounters::Get(CasType);
2221 Вызывает InstallCacheCounters.MaxCacheSize.Set(MaxCacheSize)
2222 Вызывает InstallCacheCounters.CacheSize.Set(CacheSize)
2224 Объявляет — UE::TUniqueLock Lock(FInstallCacheAnalytics::Mutex);
2225 Объявляет — FInstallCacheAnalytics& InstallCacheAnalytics = FInstallCacheAnalytics::Get(CasType);
2227 Записывает в InstallCacheAnalytics.MaxCacheSize значение MaxCacheSize
2228 Записывает в InstallCacheAnalytics.MaxCacheUsageSize значение FMath::Max(InstallCacheAnalytics.MaxCacheUsageSize, CacheSize)
2229 Записывает в InstallCacheAnalytics.MaxReferencedBlockSize значение FMath::Max(InstallCacheAnalytics.MaxReferencedBlockSize, ReferencedBlockSize)
2230 Записывает в InstallCacheAnalytics.MaxReferencedSize значение FMath::Max(InstallCacheAnalytics.MaxReferencedSize, ReferencedSize)
2231 Записывает в InstallCacheAnalytics.MaxFragmentedSize значение FMath::Max(InstallCacheAnalytics.MaxFragmentedSize, FragmentedSize)
```

<a id="sym-1425684"></a>

## UE::IoStore::FOnDemandInstallCacheStats::OnReadCompleted

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.cpp, строка 2234 · function

```
void UE::IoStore::FOnDemandInstallCacheStats::OnReadCompleted(EOnDemandInstallCasType CasType,EIoErrorCode ErrorCode,uint64 EncodedSize)
```

AST · строки 2234–2283

```
2236 Если (ErrorCode == EIoErrorCode::Cancelled)
2238   Завершает вызов без значения
2241 Если (CasType == EOnDemandInstallCasType::None)
2243   Вызывает FInstallCacheCounters::Shared.ResolveErrorCount.Increment()
2245 Иначе
2247   Объявляет — FInstallCacheCounters& InstallCacheCounters = FInstallCacheCounters::Get(CasType);
2249   Если (ErrorCode != EIoErrorCode::Ok)
2251     Вызывает InstallCacheCounters.ReadErrorCount.Increment()
2252     Если (ErrorCode == EIoErrorCode::CompressionError)
2254       Вызывает InstallCacheCounters.ReadDecodeErrorCount.Increment()
2257   Иначе
2259     Вызывает InstallCacheCounters.ReadBytes.Add(EncodedSize)
2261   Вызывает InstallCacheCounters.ReadCount.Increment()
2264 Объявляет — UE::TUniqueLock Lock(FInstallCacheAnalytics::Mutex);
2266 Если (CasType == EOnDemandInstallCasType::None)
2268   Если (ErrorCode != EIoErrorCode::Ok)
2270     Операция — ++FInstallCacheAnalytics::Shared.ResolveErrorCount
2273 Иначе
2275   Объявляет — FInstallCacheAnalytics& InstallCacheAnalytics = FInstallCacheAnalytics::Get(CasType);
2277   Если (ErrorCode != EIoErrorCode::Ok)
2279     Операция — ++InstallCacheAnalytics.ReadErrorCount
2281   Операция — ++InstallCacheAnalytics.ReadCount
```

<a id="sym-1425685"></a>

## LLM_DECLARE_TAG

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.h, строка 34 · prototype

```
LLM_DECLARE_TAG(Ias)
```

[Одноимённые определения макроса](macros.md#macro-1523)

<a id="sym-1425686"></a>

## UE::IoStore::OnDemandSetImmediateAnalyticHandler

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.h, строка 60 · prototype

```
void UE::IoStore::OnDemandSetImmediateAnalyticHandler(FOnDemandImmediateAnalyticHandler && EventHandler)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425533)

<a id="sym-1425687"></a>

## UE::IoStore::OnDemandSetImmediateAnalyticHandler

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.h, строка 62 · function

```
void UE::IoStore::OnDemandSetImmediateAnalyticHandler(FOnDemandImmediateAnalyticHandler && EventHandler)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1425688"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnApplicationResume

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.h, строка 114 · prototype

```
void UE::IoStore::FOnDemandIoBackendStats::OnApplicationResume()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425668)

<a id="sym-1425689"></a>

## UE::IoStore::FOnDemandIoBackendStats::OnCSVProfileEndRequested

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.h, строка 115 · prototype

```
void UE::IoStore::FOnDemandIoBackendStats::OnCSVProfileEndRequested()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425669)

<a id="sym-1425690"></a>

## UE::IoStore::FOnDemandIoBackendStats::UpdateCSVValues

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.h, строка 117 · prototype

```
void UE::IoStore::FOnDemandIoBackendStats::UpdateCSVValues()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425623)

<a id="sym-1425691"></a>

## UE::IoStore::FOnDemandIoBackendStats::PrintPeriodicLogging

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.h, строка 118 · prototype

```
void UE::IoStore::FOnDemandIoBackendStats::PrintPeriodicLogging()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425624)

<a id="sym-1425692"></a>

## UE::IoStore::FOnDemandIoBackendStats::ResetOnScreenStatistics

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.h, строка 120 · prototype

```
void UE::IoStore::FOnDemandIoBackendStats::ResetOnScreenStatistics()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425626)

<a id="sym-1425693"></a>

## UE::IoStore::FOnDemandIoBackendStats::PrintOnScreenStatistics

Source/Runtime/Experimental/IoStore/OnDemand/Private/Statistics.h, строка 121 · prototype

```
void UE::IoStore::FOnDemandIoBackendStats::PrintOnScreenStatistics(FCoreDelegates::FSeverityMessageMap & OutMessages)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425627)

<a id="sym-1425694"></a>

## UE::IoStore::TThreadSafeIntrusiveQueue::Enqueue

Source/Runtime/Experimental/IoStore/OnDemand/Private/ThreadSafeIntrusiveQueue.h, строка 21 · function

```
void UE::IoStore::TThreadSafeIntrusiveQueue::Enqueue(T * Request)
```

AST · строки 21–39

```
23 Вызывает check(Request->NextRequest == nullptr)
24 Объявляет — FScopeLock _(&CriticalSection);
26 Если (Tail)
28   Записывает в Tail->NextRequest значение Request
30 Иначе
32   Вызывает check(Head == nullptr)
33   Записывает в Head значение Request
36 Записывает в Tail значение Request
38 Операция — ++ListNum
```

<a id="sym-1425695"></a>

## UE::IoStore::TThreadSafeIntrusiveQueue::EnqueueByPriority

Source/Runtime/Experimental/IoStore/OnDemand/Private/ThreadSafeIntrusiveQueue.h, строка 41 · function

```
void UE::IoStore::TThreadSafeIntrusiveQueue::EnqueueByPriority(T * Request)
```

AST · строки 41–47

```
43 Объявляет — FScopeLock _(&CriticalSection);
44 Вызывает EnqueueByPriorityInternal(Request)
46 Операция — ++ListNum
```

<a id="sym-1425696"></a>

## UE::IoStore::TThreadSafeIntrusiveQueue::Dequeue

Source/Runtime/Experimental/IoStore/OnDemand/Private/ThreadSafeIntrusiveQueue.h, строка 49 · function

```
T * UE::IoStore::TThreadSafeIntrusiveQueue::Dequeue(int32 NumToRemove=MAX_int32)
```

AST · строки 49–95

```
51 Объявляет — FScopeLock _(&CriticalSection);
53 Если (NumToRemove <= 0 || ListNum == 0)
55   Возвращает nullptr
57 Иначе
57   Если (NumToRemove == MAX_int32)
59     Объявляет — T* Requests = Head;
60     Записывает в Head значение Tail = nullptr
62     Записывает в ListNum значение 0
64     Возвращает Requests
66   Иначе
68     Объявляет — int32 NumRemoved = 1;
69     Объявляет — T* Requests = Head;
70     Цикл с условием — while(NumRemoved < NumToRemove && Requests->NextRequest != nullptr)
72       Записывает в Requests значение Requests->NextRequest
73       Операция — NumRemoved++
77     Объявляет — T* NewHead = Requests->NextRequest;
80     Записывает в Requests->NextRequest значение nullptr
83     Если (Tail == Requests)
85       Записывает в Tail значение nullptr
88     Вызывает Swap(Head, NewHead)
89     Обновляет ListNum операцией -= с NumRemoved
91     Возвращает NewHead
```

<a id="sym-1425697"></a>

## UE::IoStore::TThreadSafeIntrusiveQueue::Reprioritize

Source/Runtime/Experimental/IoStore/OnDemand/Private/ThreadSafeIntrusiveQueue.h, строка 97 · function

```
void UE::IoStore::TThreadSafeIntrusiveQueue::Reprioritize(T * Request,int32 NewPriority)
```

AST · строки 97–109

```
99 Вызывает check(Request != nullptr)
102 Объявляет — FScopeLock _(&CriticalSection);
104 Записывает в Request->Priority значение NewPriority
105 Если (RemoveInternal(Request))
107   Вызывает EnqueueByPriorityInternal(Request)
```

<a id="sym-1425698"></a>

## UE::IoStore::TThreadSafeIntrusiveQueue::Num

Source/Runtime/Experimental/IoStore/OnDemand/Private/ThreadSafeIntrusiveQueue.h, строка 111 · function

```
int32 UE::IoStore::TThreadSafeIntrusiveQueue::Num() const
```

AST · строки 111–115

```
113 Объявляет — FScopeLock _(&CriticalSection);
114 Возвращает ListNum
```

<a id="sym-1425699"></a>

## UE::IoStore::TThreadSafeIntrusiveQueue::EnqueueByPriorityInternal

Source/Runtime/Experimental/IoStore/OnDemand/Private/ThreadSafeIntrusiveQueue.h, строка 118 · function

```
void UE::IoStore::TThreadSafeIntrusiveQueue::EnqueueByPriorityInternal(T * Request)
```

AST · строки 118–152

```
120 Вызывает check(Request->NextRequest == nullptr)
122 Если (Head == nullptr || Request->Priority > Head->Priority)
124   Если (Head == nullptr)
126     Вызывает check(Tail == nullptr)
127     Записывает в Tail значение Request
130   Записывает в Request->NextRequest значение Head
131   Записывает в Head значение Request
133 Иначе
133   Если (Request->Priority <= Tail->Priority)
135     Вызывает check(Tail != nullptr)
136     Записывает в Tail->NextRequest значение Request
137     Записывает в Tail значение Request
139   Иначе
142     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasBackend::EnqueueByPriority)
143     Объявляет — T* It = Head;
144     Цикл с условием — while (It->NextRequest != nullptr && Request->Priority <= It->NextRequest->Priority)
146       Записывает в It значение It->NextRequest
149     Записывает в Request->NextRequest значение It->NextRequest
150     Записывает в It->NextRequest значение Request
```

<a id="sym-1425700"></a>

## UE::IoStore::TThreadSafeIntrusiveQueue::RemoveInternal

Source/Runtime/Experimental/IoStore/OnDemand/Private/ThreadSafeIntrusiveQueue.h, строка 154 · function

```
bool UE::IoStore::TThreadSafeIntrusiveQueue::RemoveInternal(T * Request)
```

AST · строки 154–196

```
156 Вызывает check(Request != nullptr)
157 Если (Head == nullptr)
159   Вызывает check(Tail == nullptr)
160   Возвращает false
163 Если (Head == Request)
165   Записывает в Head значение Request->NextRequest
166   Если (Tail == Request)
168     Вызывает check(Head == nullptr)
169     Записывает в Tail значение nullptr
172   Записывает в Request->NextRequest значение nullptr
173   Возвращает true
175 Иначе
177   Объявляет — T* It = Head;
178   Цикл с условием — while (It->NextRequest && It->NextRequest != Request)
180     Записывает в It значение It->NextRequest
183   Если (It->NextRequest == Request)
185     Записывает в It->NextRequest значение It->NextRequest->NextRequest
186     Записывает в Request->NextRequest значение nullptr
187     Если (Tail == Request)
189       Записывает в Tail значение It
191     Возвращает true
195 Возвращает false
```

<a id="sym-1425701"></a>

## UE::GenericHash::ToHex

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.cpp, строка 16 · function

```
FStringBuilderBase & UE::GenericHash::ToHex(FMemoryView Memory,FStringBuilderBase & Out)
```

Границы Ctags · строки 16–25

```
18 Вызывает UE::String::BytesToHexLower( MakeArrayView<const uint8>( reinterpret_cast<const uint8*>(Memory.GetData()), IntCastChecked<int32>(Memory.GetSize())), Out)
24 Возвращает Out
```

<a id="sym-1425702"></a>

## UE::GenericHash::ToHex

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.cpp, строка 27 · function

```
FString UE::GenericHash::ToHex(FMemoryView Memory)
```

AST · строки 27–32

```
29 Объявляет — TStringBuilder<256> Sb;
30 Вызывает ToHex(Memory, Sb)
31 Возвращает FString(Sb)
```

<a id="sym-1425703"></a>

## UE::GenericHash::HashBuffer

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.cpp, строка 34 · function

```
void UE::GenericHash::HashBuffer(FMutableMemoryView Dst,FMemoryView Src)
```

AST · строки 34–42

```
36 Вызывает check(Dst.GetSize() > 0)
37 Вызывает check(Src.GetSize() > 0)
38 Объявляет — FBlake3Hash Blake = FBlake3::HashBuffer(Src);
39 Объявляет — const uint64 BlakeSize = uint64(sizeof(FBlake3Hash::ByteArray));
41 Вызывает Dst.CopyFrom(FMemoryView(Blake.GetBytes(), FMath::Min(Dst.GetSize(), BlakeSize)))
```

<a id="sym-1425704"></a>

## UE::GenericHash::ToHex

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 23 · prototype

```
UE_API FString UE::GenericHash::ToHex(FMemoryView Memory)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425702)

<a id="sym-1425705"></a>

## UE::GenericHash::ToHex

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 24 · prototype

```
UE_API FStringBuilderBase & UE::GenericHash::ToHex(FMemoryView Memory,FStringBuilderBase & Out)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425701)

<a id="sym-1425706"></a>

## UE::GenericHash::HashBuffer

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 25 · prototype

```
UE_API void UE::GenericHash::HashBuffer(FMutableMemoryView Dst,FMemoryView Src)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425703)

<a id="sym-1425707"></a>

## UE::THash::THash

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 35 · prototype

```
UE::THash::THash()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1425708"></a>

## UE::THash::GetData

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 36 · function

```
const uint8 * UE::THash::GetData() const
```

AST · строки 36–36

```
36 Возвращает Hash
```

<a id="sym-1425709"></a>

## UE::THash::GetSize

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 37 · function

```
SIZE_T UE::THash::GetSize() const
```

AST · строки 37–37

```
37 Возвращает Size
```

<a id="sym-1425710"></a>

## UE::THash::GetView

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 38 · function

```
FMemoryView UE::THash::GetView() const
```

Возвращает результат FMemoryView с аргументами Hash, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает FMemoryView(Hash, Size)
```

<a id="sym-1425711"></a>

## UE::THash::HashBuffer

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 40 · prototype

```
THash UE::THash::HashBuffer(FMemoryView Memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425712"></a>

## UE::THash::HashBuffer

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 41 · prototype

```
void UE::THash::HashBuffer(FMemoryView Memory,THash & Out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425713"></a>

## UE::THash::From

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 43 · prototype

```
THash UE::THash::From(FMemoryView Memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425714"></a>

## UE::THash::From

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 44 · prototype

```
THash UE::THash::From(const uint8 * Data,SIZE_T DataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425715"></a>

## UE::THash::From

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 45 · prototype

```
THash UE::THash::From(const FIoHash & IoHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1425716"></a>

## UE::operator ==

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 48 · function

```
bool UE::operator ==(const THash & A,const THash & B)
```

AST · строки 48–51

```
50 Возвращает FMemory::Memcmp(A.Hash, B.Hash, Size) == 0
```

<a id="sym-1425717"></a>

## UE::operator !=

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 53 · function

```
bool UE::operator !=(const THash & A,const THash & B)
```

AST · строки 53–56

```
55 Возвращает FMemory::Memcmp(A.Hash, B.Hash, Size) != 0
```

<a id="sym-1425718"></a>

## UE::operator <

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 58 · function

```
bool UE::operator <(const THash & A,const THash & B)
```

AST · строки 58–61

```
60 Возвращает FMemory::Memcmp(A.Hash, B.Hash, Size) < 0
```

<a id="sym-1425719"></a>

## UE::GetTypeHash

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 63 · function

```
uint32 UE::GetTypeHash(const THash & H)
```

AST · строки 63–66

```
65 Возвращает *reinterpret_cast<const uint32*>(H.Hash)
```

<a id="sym-1425720"></a>

## UE::LexToString

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 68 · function

```
FString UE::LexToString(const THash & H)
```

AST · строки 68–71

```
70 Возвращает GenericHash::ToHex(H.GetView())
```

<a id="sym-1425721"></a>

## UE::LexToString

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 73 · function

```
FStringBuilderBase & UE::LexToString(const THash & H,FStringBuilderBase & Out)
```

Границы Ctags · строки 73–76

```
75 Возвращает GenericHash::ToHex(H.GetView(), Out)
```

<a id="sym-1425722"></a>

## UE::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 78 · function

```
FArchive & UE::operator <<(FArchive & Ar,THash & H)
```

Границы Ctags · строки 78–82

```
80 Вызывает Ar.Serialize(const_cast<uint8*>(H.GetData()), H.GetSize())
81 Возвращает Ar
```

<a id="sym-1425723"></a>

## UE::THash::GetMutableView

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 85 · function

```
FMutableMemoryView UE::THash::GetMutableView()
```

Возвращает результат FMutableMemoryView с аргументами Hash, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает FMutableMemoryView(Hash, Size)
```

<a id="sym-1425724"></a>

## UE::THash::From

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 94 · function

```
THash<BitCount> UE::THash::From(FMemoryView Memory)
```

AST · строки 94–99

```
96 Объявляет — THash<BitCount> Hash;
97 Вызывает Hash.GetMutableView().CopyFrom(Memory.Left(THash<BitCount>::Size))
98 Возвращает Hash
```

<a id="sym-1425725"></a>

## UE::THash::From

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 102 · function

```
THash<BitCount> UE::THash::From(const uint8 * Data,SIZE_T DataSize)
```

AST · строки 102–105

```
104 Возвращает From(MakeMemoryView(Data, DataSize))
```

<a id="sym-1425726"></a>

## UE::THash::From

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 108 · function

```
THash<BitCount> UE::THash::From(const FIoHash & IoHash)
```

AST · строки 108–113

```
110 Объявляет — THash<BitCount> Hash;
111 Вызывает FMemory::Memcpy(&Hash, &IoHash, FMath::Min(THash<BitCount>::Size, SIZE_T(20)))
112 Возвращает Hash
```

<a id="sym-1425727"></a>

## UE::THash::HashBuffer

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 116 · function

```
void UE::THash::HashBuffer(FMemoryView Memory,THash<BitCount> & Out)
```

AST · строки 116–119

```
118 Вызывает GenericHash::HashBuffer(MakeMemoryView(Out.Hash, Out.GetSize()), Memory)
```

<a id="sym-1425728"></a>

## UE::THash::HashBuffer

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/GenericHash.h, строка 122 · function

```
THash<BitCount> UE::THash::HashBuffer(FMemoryView Memory)
```

AST · строки 122–127

```
124 Объявляет — THash<BitCount> Hash;
125 Вызывает GenericHash::HashBuffer(MakeMemoryView(Hash.Hash, Hash.GetSize()), Memory)
126 Возвращает Hash
```

<a id="sym-1425729"></a>

## UE::IoStore::FOnDemandWeakContentHandle::IsValid

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 21 · function

```
bool UE::IoStore::FOnDemandWeakContentHandle::IsValid() const
```

Результат определяет оператор != для левого операнда HandleId и правого операнда 0.

AST · строки 21–21

```
21 Возвращает HandleId != 0
```

<a id="sym-1425730"></a>

## UE::IoStore::FOnDemandWeakContentHandle::operator ==

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 23 · function

```
bool UE::IoStore::FOnDemandWeakContentHandle::operator ==(const FOnDemandWeakContentHandle & Other) const
```

Результат определяет оператор == для левого операнда HandleId и правого операнда Other.HandleId.

AST · строки 23–26

```
25 Возвращает HandleId == Other.HandleId
```

<a id="sym-1425731"></a>

## UE::IoStore::FOnDemandWeakContentHandle::operator !=

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 28 · function

```
bool UE::IoStore::FOnDemandWeakContentHandle::operator !=(const FOnDemandWeakContentHandle & Other) const
```

Результат определяет оператор != для левого операнда HandleId и правого операнда Other.HandleId.

AST · строки 28–31

```
30 Возвращает HandleId != Other.HandleId
```

<a id="sym-1425732"></a>

## UE::IoStore::FOnDemandWeakContentHandle::operator bool

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 33 · function

```
UE::IoStore::FOnDemandWeakContentHandle::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 33–33

```
33 Возвращает IsValid()
```

<a id="sym-1425733"></a>

## UE::IoStore::GetTypeHash

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 35 · function

```
uint32 UE::IoStore::GetTypeHash(const FOnDemandWeakContentHandle & Handle)
```

Возвращает результат GetTypeHash с аргументами Handle.HandleId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает GetTypeHash(Handle.HandleId)
```

<a id="sym-1425734"></a>

## UE::IoStore::FOnDemandWeakContentHandle::FromUnsafeHandle

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 40 · prototype

```
UE_API FOnDemandWeakContentHandle UE::IoStore::FOnDemandWeakContentHandle::FromUnsafeHandle(UPTRINT HandleId)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425913)

<a id="sym-1425735"></a>

## UE::IoStore::FOnDemandInternalContentHandle::FOnDemandInternalContentHandle

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 50 · prototype

```
UE::IoStore::FOnDemandInternalContentHandle::FOnDemandInternalContentHandle()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425914)

<a id="sym-1425736"></a>

## UE::IoStore::FOnDemandInternalContentHandle::FOnDemandInternalContentHandle

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 52 · prototype

```
UE::IoStore::FOnDemandInternalContentHandle::FOnDemandInternalContentHandle(FSharedString InDebugName)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425915)

<a id="sym-1425737"></a>

## UE::IoStore::FOnDemandInternalContentHandle::~FOnDemandInternalContentHandle

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 54 · prototype

```
UE_API UE::IoStore::FOnDemandInternalContentHandle::~FOnDemandInternalContentHandle()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425916)

<a id="sym-1425738"></a>

## UE::IoStore::FOnDemandInternalContentHandle::FOnDemandInternalContentHandle

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 56 · prototype

```
UE::IoStore::FOnDemandInternalContentHandle::FOnDemandInternalContentHandle(const FOnDemandInternalContentHandle & Other)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1425739"></a>

## UE::IoStore::FOnDemandInternalContentHandle::FOnDemandInternalContentHandle

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 57 · prototype

```
UE::IoStore::FOnDemandInternalContentHandle::FOnDemandInternalContentHandle(FOnDemandInternalContentHandle && Other)
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1425740"></a>

## UE::IoStore::FOnDemandInternalContentHandle::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 59 · prototype

```
FOnDemandInternalContentHandle & UE::IoStore::FOnDemandInternalContentHandle::operator =(const FOnDemandInternalContentHandle & Other)
```

Явное объявление · строки 59–59

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1425741"></a>

## UE::IoStore::FOnDemandInternalContentHandle::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 60 · prototype

```
FOnDemandInternalContentHandle & UE::IoStore::FOnDemandInternalContentHandle::operator =(FOnDemandInternalContentHandle && Other)
```

Явное объявление · строки 60–60

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1425742"></a>

## UE::IoStore::FOnDemandInternalContentHandle::HandleId

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 62 · function

```
UPTRINT UE::IoStore::FOnDemandInternalContentHandle::HandleId() const
```

Возвращает результат UPTRINT с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает UPTRINT(this)
```

<a id="sym-1425743"></a>

## UE::IoStore::FOnDemandInternalInstallRequest::FOnDemandInternalInstallRequest

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 77 · function

```
UE::IoStore::FOnDemandInternalInstallRequest::FOnDemandInternalInstallRequest(UPTRINT InInstallerRequest)
```

AST · строки 77–78

```
78 Инициализирует — : InstallerRequest(InInstallerRequest)
78 Пустое тело функции.
```

<a id="sym-1425744"></a>

## UE::IoStore::IOnDemandInternalHttpStats::~IOnDemandInternalHttpStats

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 90 · prototype

```
UE::IoStore::IOnDemandInternalHttpStats::~IOnDemandInternalHttpStats()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1425745"></a>

## UE::IoStore::IOnDemandInternalHttpStats::GetRecvKiBps

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 91 · prototype

```
uint32 UE::IoStore::IOnDemandInternalHttpStats::GetRecvKiBps() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425746"></a>

## UE::IoStore::IOnDemandInternalHttpStats::GetRecvKiBps

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 92 · prototype

```
void UE::IoStore::IOnDemandInternalHttpStats::GetRecvKiBps(uint32 (& Out)[SAMPLE_COUNT]) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425747"></a>

## UE::IoStore::IOnDemandInternalHttpStats::GetTotalRecvKiB

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 93 · prototype

```
uint32 UE::IoStore::IOnDemandInternalHttpStats::GetTotalRecvKiB() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425748"></a>

## UE::IoStore::IOnDemandInternalHttpStats::GetTimeToFirstByteMs

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 94 · prototype

```
uint32 UE::IoStore::IOnDemandInternalHttpStats::GetTimeToFirstByteMs() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1425749"></a>

## LexToString

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/IoStoreOnDemandInternals.h, строка 100 · prototype

```
UE_API FString LexToString(const UE::IoStore::FOnDemandInternalContentHandle & Handle)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425924)

<a id="sym-1425750"></a>

## UE::IoStore::Serialization::FOnDemandTocSignature::FOnDemandTocSignature

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 47 · function

```
UE::IoStore::Serialization::FOnDemandTocSignature::FOnDemandTocSignature()
```

AST · строки 47–50

```
49 Вызывает FMemory::Memcpy(Signature, ExpectedSignature, sizeof(Signature))
```

<a id="sym-1425751"></a>

## UE::IoStore::Serialization::FOnDemandTocSignature::IsValid

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 52 · function

```
bool UE::IoStore::Serialization::FOnDemandTocSignature::IsValid() const
```

AST · строки 52–55

```
54 Возвращает FMemory::Memcmp(Signature, ExpectedSignature, sizeof(Signature)) == 0
```

<a id="sym-1425752"></a>

## UE::IoStore::Serialization::FOnDemandTocVersion::IsValid

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 85 · function

```
bool UE::IoStore::Serialization::FOnDemandTocVersion::IsValid() const
```

AST · строки 85–85

```
85 Возвращает Major > 0 && Major != ~uint16(0) && Minor > 0 && Minor != ~uint16(0)
```

<a id="sym-1425753"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::FOnDemandTocStorage

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 124 · prototype

```
UE_API UE::IoStore::Serialization::FOnDemandTocStorage::FOnDemandTocStorage()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426004)

<a id="sym-1425754"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::FOnDemandTocStorage

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 125 · prototype

```
UE_API UE::IoStore::Serialization::FOnDemandTocStorage::FOnDemandTocStorage(FIoBuffer HeaderData,FIoBuffer ContainerData)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426005)

<a id="sym-1425755"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::FOnDemandTocStorage

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 126 · prototype

```
UE_API UE::IoStore::Serialization::FOnDemandTocStorage::FOnDemandTocStorage(FIoBuffer HeaderData,TUniquePtr<IMappedFileHandle> && File,TUniquePtr<IMappedFileRegion> && Region)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426006)

<a id="sym-1425756"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::FOnDemandTocStorage

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 127 · prototype

```
UE_API UE::IoStore::Serialization::FOnDemandTocStorage::FOnDemandTocStorage(FOnDemandTocStorage && Other)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426007)

<a id="sym-1425757"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::~FOnDemandTocStorage

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 128 · prototype

```
UE_API UE::IoStore::Serialization::FOnDemandTocStorage::~FOnDemandTocStorage()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426008)

<a id="sym-1425758"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 130 · prototype

```
UE_API FOnDemandTocStorage & UE::IoStore::Serialization::FOnDemandTocStorage::operator =(FOnDemandTocStorage &&)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426009)

<a id="sym-1425759"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::GetView

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 132 · prototype

```
UE_API FMemoryView UE::IoStore::Serialization::FOnDemandTocStorage::GetView() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426010)

<a id="sym-1425760"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::StorageType

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 133 · prototype

```
UE_API FOnDemandTocStorageType UE::IoStore::Serialization::FOnDemandTocStorage::StorageType() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426011)

<a id="sym-1425761"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::IsEmpty

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 134 · function

```
bool UE::IoStore::Serialization::FOnDemandTocStorage::IsEmpty() const
```

AST · строки 134–134

```
134 Возвращает HeaderData.GetSize() == 0
```

<a id="sym-1425762"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::FOnDemandTocStorage

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 137 · prototype

```
UE::IoStore::Serialization::FOnDemandTocStorage::FOnDemandTocStorage(const FOnDemandTocStorage &)
```

Явное объявление · строки 137–137

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1425763"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 138 · prototype

```
FOnDemandTocStorage & UE::IoStore::Serialization::FOnDemandTocStorage::operator =(const FOnDemandTocStorage &)
```

Явное объявление · строки 138–138

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1425764"></a>

## UE::IoStore::Serialization::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 153 · prototype

```
UE::IoStore::Serialization::ENUM_CLASS_FLAGS(EOnDemandContainerEntryFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1425765"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::FOnDemandTocWriter

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 159 · prototype

```
UE_API UE::IoStore::Serialization::FOnDemandTocWriter::FOnDemandTocWriter()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426025)

<a id="sym-1425766"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::FOnDemandTocWriter

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 160 · prototype

```
UE_API UE::IoStore::Serialization::FOnDemandTocWriter::FOnDemandTocWriter(FOnDemandTocWriter &&)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426026)

<a id="sym-1425767"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::~FOnDemandTocWriter

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 161 · prototype

```
UE_API UE::IoStore::Serialization::FOnDemandTocWriter::~FOnDemandTocWriter()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426027)

<a id="sym-1425768"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 163 · prototype

```
UE_API FOnDemandTocWriter & UE::IoStore::Serialization::FOnDemandTocWriter::operator =(FOnDemandTocWriter &&)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426028)

<a id="sym-1425769"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::IsEmpty

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 165 · prototype

```
UE_API bool UE::IoStore::Serialization::FOnDemandTocWriter::IsEmpty() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426029)

<a id="sym-1425770"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::SetMetadata

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 166 · prototype

```
UE_API void UE::IoStore::Serialization::FOnDemandTocWriter::SetMetadata(const FString & BuildVersion,const FString & TargetPlatform)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426030)

<a id="sym-1425771"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::SetHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 169 · prototype

```
UE_API void UE::IoStore::Serialization::FOnDemandTocWriter::SetHostGroup(const FString & HostGroupName)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426031)

<a id="sym-1425772"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::SetChunksDirectory

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 170 · prototype

```
UE_API void UE::IoStore::Serialization::FOnDemandTocWriter::SetChunksDirectory(const FString & ChunksDirectory)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426032)

<a id="sym-1425773"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::BeginContainer

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 171 · prototype

```
UE_API void UE::IoStore::Serialization::FOnDemandTocWriter::BeginContainer(const FString & ContainerName,const FIoContainerId & ContainerId,const FIoHash & UTocHash,const FGuid & EncryptionKeyGuid,uint32 CompressionBlockSize,uint32 FileContainerFlags,EOnDemandContainerEntryFlags ContainerFlags,FIoBuffer ContainerHeader)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426033)

<a id="sym-1425774"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::BeginPartition

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 180 · prototype

```
UE_API int32 UE::IoStore::Serialization::FOnDemandTocWriter::BeginPartition()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426034)

<a id="sym-1425775"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::AddChunk

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 181 · prototype

```
UE_API uint64 UE::IoStore::Serialization::FOnDemandTocWriter::AddChunk(int32 Partition,const FIoChunkId & ChunkId,FIoBuffer EncodedChunk,TConstArrayView<uint32> BlockSizes,TConstArrayView<FIoBlockHash> BlockHashes,uint64 RawChunkSize)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426035)

<a id="sym-1425776"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::AddTagSet

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 188 · prototype

```
UE_API void UE::IoStore::Serialization::FOnDemandTocWriter::AddTagSet(FStringView Tag,TConstArrayView<uint32> PackageIndices)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426036)

<a id="sym-1425777"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::EndPartition

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 189 · prototype

```
UE_API FIoBuffer UE::IoStore::Serialization::FOnDemandTocWriter::EndPartition(int32 Partition,FIoHash & OutHash)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426037)

<a id="sym-1425778"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::EndContainer

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 190 · prototype

```
UE_API void UE::IoStore::Serialization::FOnDemandTocWriter::EndContainer(FName CompressionFormat)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426038)

<a id="sym-1425779"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::Write

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 192 · prototype

```
UE_API TIoStatusOr<uint64> UE::IoStore::Serialization::FOnDemandTocWriter::Write(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426039)

<a id="sym-1425780"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::Write

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 193 · prototype

```
UE_API TIoStatusOr<uint64> UE::IoStore::Serialization::FOnDemandTocWriter::Write(const FString & Filename)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426040)

<a id="sym-1425781"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::FOnDemandTocWriter

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 196 · prototype

```
UE::IoStore::Serialization::FOnDemandTocWriter::FOnDemandTocWriter(const FOnDemandTocWriter &)
```

Явное объявление · строки 196–196

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1425782"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 197 · prototype

```
FOnDemandTocWriter & UE::IoStore::Serialization::FOnDemandTocWriter::operator =(const FOnDemandTocWriter &)
```

Явное объявление · строки 197–197

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1425783"></a>

## UE::IoStore::Serialization::V1::FOnDemandChunkBlockInfo::FOnDemandChunkBlockInfo

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 254 · function

```
UE::IoStore::Serialization::V1::FOnDemandChunkBlockInfo::FOnDemandChunkBlockInfo()
```

AST · строки 254–257

```
256 Вызывает FMemory::Memzero(this, sizeof(FOnDemandChunkBlockInfo))
```

<a id="sym-1425784"></a>

## UE::IoStore::Serialization::V1::FOnDemandChunkBlockInfo::Offset

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 259 · function

```
uint32 UE::IoStore::Serialization::V1::FOnDemandChunkBlockInfo::Offset() const
```

AST · строки 259–259

```
259 Возвращает bHasOffset ? OffsetOrSize : ~uint32(0)
```

<a id="sym-1425785"></a>

## UE::IoStore::Serialization::V1::FOnDemandChunkBlockInfo::Count

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 260 · function

```
uint32 UE::IoStore::Serialization::V1::FOnDemandChunkBlockInfo::Count() const
```

AST · строки 260–260

```
260 Возвращает bHasOffset ? CountOrHash : OffsetOrSize > 0 ? 1 : 0
```

<a id="sym-1425786"></a>

## UE::IoStore::Serialization::V1::FOnDemandChunkBlockInfo::Size

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 261 · function

```
uint32 UE::IoStore::Serialization::V1::FOnDemandChunkBlockInfo::Size() const
```

Выбирает возвращаемое выражение по условию bHasOffset. При истинном условии вычисляется 0, при ложном — OffsetOrSize.

AST · строки 261–261

```
261 Возвращает bHasOffset ? 0 : OffsetOrSize
```

<a id="sym-1425787"></a>

## UE::IoStore::Serialization::V1::FOnDemandChunkBlockInfo::Hash

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 262 · function

```
uint32 UE::IoStore::Serialization::V1::FOnDemandChunkBlockInfo::Hash() const
```

Выбирает возвращаемое выражение по условию bHasOffset. При истинном условии вычисляется 0, при ложном — CountOrHash.

AST · строки 262–262

```
262 Возвращает bHasOffset ? 0 : CountOrHash
```

<a id="sym-1425788"></a>

## UE::IoStore::Serialization::V1::FOnDemandChunkBlockInfo::Data

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 263 · function

```
const uint32 * UE::IoStore::Serialization::V1::FOnDemandChunkBlockInfo::Data() const
```

AST · строки 263–263

```
263 Возвращает reinterpret_cast<const uint32*>(this)
```

<a id="sym-1425789"></a>

## UE::IoStore::Serialization::V1::FOnDemandChunkBlockInfo::FromOffsetAndCount

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 265 · function

```
FOnDemandChunkBlockInfo UE::IoStore::Serialization::V1::FOnDemandChunkBlockInfo::FromOffsetAndCount(uint32 BlockOffset,uint32 BlockCount)
```

AST · строки 265–272

```
267 Объявляет — FOnDemandChunkBlockInfo Nfo;
268 Записывает в Nfo.OffsetOrSize значение BlockOffset
269 Записывает в Nfo.bHasOffset значение 1
270 Записывает в Nfo.CountOrHash значение BlockCount
271 Возвращает Nfo
```

<a id="sym-1425790"></a>

## UE::IoStore::Serialization::V1::FOnDemandChunkBlockInfo::FromSizeAndHash

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 274 · function

```
FOnDemandChunkBlockInfo UE::IoStore::Serialization::V1::FOnDemandChunkBlockInfo::FromSizeAndHash(uint32 BlockSize,uint32 BlockHash)
```

AST · строки 274–281

```
276 Объявляет — FOnDemandChunkBlockInfo Nfo;
277 Записывает в Nfo.OffsetOrSize значение BlockSize
278 Записывает в Nfo.bHasOffset значение 0
279 Записывает в Nfo.CountOrHash значение BlockHash
280 Возвращает Nfo
```

<a id="sym-1425791"></a>

## UE::IoStore::Serialization::V1::FOnDemandChunkEntry::GetDiskSize

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 292 · function

```
uint32 UE::IoStore::Serialization::V1::FOnDemandChunkEntry::GetDiskSize() const
```

Возвращает результат Align с аргументами EncodedSize, FAES::AESBlockSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–292

```
292 Возвращает Align(EncodedSize, FAES::AESBlockSize)
```

<a id="sym-1425792"></a>

## UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::FOnDemandContainerTocHeaderView

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 314 · prototype

```
UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::FOnDemandContainerTocHeaderView()
```

Явное объявление · строки 314–314

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1425793"></a>

## UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::FOnDemandContainerTocHeaderView

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 315 · function

```
UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::FOnDemandContainerTocHeaderView(const FOnDemandTocHeader * InHeader,const UTF8CHAR * InStringTable,const FOnDemandContainerEntry * InContainerEntry)
```

AST · строки 315–322

```
319 Инициализирует — : Header(InHeader) , StringTable(InStringTable) , ContainerEntry(InContainerEntry)
322 Пустое тело функции.
```

<a id="sym-1425794"></a>

## UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::ContainerName

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 324 · function

```
FUtf8StringView UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::ContainerName() const
```

Возвращает результат GetString с аргументами ContainerEntry->ContainerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–324

```
324 Возвращает GetString(ContainerEntry->ContainerName)
```

<a id="sym-1425795"></a>

## UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::ContainerId

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 325 · function

```
FIoContainerId UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::ContainerId() const
```

AST · строки 325–325

```
325 Возвращает ContainerEntry->ContainerId
```

<a id="sym-1425796"></a>

## UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::ContainerFlags

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 326 · function

```
EContainerFlags UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::ContainerFlags() const
```

AST · строки 326–326

```
326 Возвращает static_cast<EContainerFlags>(ContainerEntry->ContainerFlags)
```

<a id="sym-1425797"></a>

## UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::FileContainerFlags

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 327 · prototype

```
UE_API EIoContainerFlags UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::FileContainerFlags() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426041)

<a id="sym-1425798"></a>

## UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::EncryptionKeyGuid

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 328 · function

```
const FGuid & UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::EncryptionKeyGuid() const
```

Границы Ctags · строки 328–328

```
328 Возвращает ContainerEntry->EncryptionKeyGuid
```

<a id="sym-1425799"></a>

## UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::BlockSize

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 329 · function

```
uint32 UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::BlockSize() const
```

AST · строки 329–329

```
329 Возвращает ContainerEntry->BlockSize
```

<a id="sym-1425800"></a>

## UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::GetString

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 330 · prototype

```
UE_API FUtf8StringView UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::GetString(FOnDemandStringEntry StringEntry) const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426042)

<a id="sym-1425801"></a>

## UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::IsValid

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 332 · function

```
bool UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::IsValid() const
```

AST · строки 332–332

```
332 Возвращает Header != nullptr && StringTable != nullptr && ContainerEntry != nullptr
```

<a id="sym-1425802"></a>

## UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::operator bool

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 333 · function

```
UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 333–333

```
333 Возвращает IsValid()
```

<a id="sym-1425803"></a>

## UE::IoStore::Serialization::V1::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 360 · prototype

```
UE::IoStore::Serialization::V1::ENUM_CLASS_FLAGS(EOnDemandTocReaderOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1425804"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::FOnDemandTocReader

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 366 · prototype

```
UE::IoStore::Serialization::V1::FOnDemandTocReader::FOnDemandTocReader()
```

Явное объявление · строки 366–366

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1425805"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::FOnDemandTocReader

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 367 · prototype

```
UE::IoStore::Serialization::V1::FOnDemandTocReader::FOnDemandTocReader(FOnDemandTocReader &&)
```

Явное объявление · строки 367–367

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1425806"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 368 · prototype

```
FOnDemandTocReader & UE::IoStore::Serialization::V1::FOnDemandTocReader::operator =(FOnDemandTocReader &&)
```

Явное объявление · строки 368–368

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1425807"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::CreationTime

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 370 · function

```
FDateTime UE::IoStore::Serialization::V1::FOnDemandTocReader::CreationTime() const
```

Возвращает результат FDateTime::FromUnixTimestamp с аргументами Header->EpochTimestamp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–370

```
370 Возвращает FDateTime::FromUnixTimestamp(Header->EpochTimestamp)
```

<a id="sym-1425808"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::BuildVersion

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 371 · function

```
FUtf8StringView UE::IoStore::Serialization::V1::FOnDemandTocReader::BuildVersion() const
```

Возвращает результат GetString с аргументами Header->BuildVersion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–371

```
371 Возвращает GetString(Header->BuildVersion)
```

<a id="sym-1425809"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::TargetPlatform

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 372 · function

```
FUtf8StringView UE::IoStore::Serialization::V1::FOnDemandTocReader::TargetPlatform() const
```

Возвращает результат GetString с аргументами Header->TargetPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–372

```
372 Возвращает GetString(Header->TargetPlatform)
```

<a id="sym-1425810"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::ChunksDirectory

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 373 · function

```
FUtf8StringView UE::IoStore::Serialization::V1::FOnDemandTocReader::ChunksDirectory() const
```

Возвращает результат GetString с аргументами Header->ChunksDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–373

```
373 Возвращает GetString(Header->ChunksDirectory)
```

<a id="sym-1425811"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::HostGroupName

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 374 · function

```
FUtf8StringView UE::IoStore::Serialization::V1::FOnDemandTocReader::HostGroupName() const
```

Возвращает результат GetString с аргументами Header->HostGroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–374

```
374 Возвращает GetString(Header->HostGroupName)
```

<a id="sym-1425812"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::CompressionFormat

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 375 · function

```
FUtf8StringView UE::IoStore::Serialization::V1::FOnDemandTocReader::CompressionFormat() const
```

Возвращает результат GetString с аргументами Header->CompressionFormat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–375

```
375 Возвращает GetString(Header->CompressionFormat)
```

<a id="sym-1425813"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::GetString

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 376 · prototype

```
UE_API FUtf8StringView UE::IoStore::Serialization::V1::FOnDemandTocReader::GetString(FOnDemandStringEntry StringEntry) const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426044)

<a id="sym-1425814"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::Containers

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 378 · function

```
TConstArrayView<FOnDemandContainerEntry> UE::IoStore::Serialization::V1::FOnDemandTocReader::Containers() const
```

AST · строки 378–378

```
378 Возвращает ContainerEntries
```

<a id="sym-1425815"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::ReadContainer

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 380 · prototype

```
UE_API TIoStatusOr<FOnDemandContainerTocView> UE::IoStore::Serialization::V1::FOnDemandTocReader::ReadContainer(const FOnDemandContainerEntry & Container,FOnDemandTocStorage & Storage,EOnDemandTocReaderOptions Options) const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426045)

<a id="sym-1425816"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::Read

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 384 · prototype

```
UE_API TIoStatusOr<FOnDemandTocReader> UE::IoStore::Serialization::V1::FOnDemandTocReader::Read(const FString & Filename)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426047)

<a id="sym-1425817"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::FOnDemandTocReader

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 387 · prototype

```
UE::IoStore::Serialization::V1::FOnDemandTocReader::FOnDemandTocReader(const FString & Filename,FIoBuffer Buffer)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426043)

<a id="sym-1425818"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::FOnDemandTocReader

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 388 · prototype

```
UE::IoStore::Serialization::V1::FOnDemandTocReader::FOnDemandTocReader(const FOnDemandTocReader &)
```

Явное объявление · строки 388–388

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1425819"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 389 · prototype

```
FOnDemandTocReader & UE::IoStore::Serialization::V1::FOnDemandTocReader::operator =(const FOnDemandTocReader &)
```

Явное объявление · строки 389–389

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1425820"></a>

## UE::IoStore::Serialization::V2::FOnDemandChunkEntry::GetDiskSize

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 426 · function

```
uint32 UE::IoStore::Serialization::V2::FOnDemandChunkEntry::GetDiskSize() const
```

Возвращает результат Align с аргументами EncodedSize, FAES::AESBlockSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–426

```
426 Возвращает Align(EncodedSize, FAES::AESBlockSize)
```

<a id="sym-1425821"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::FOnDemandTocReader

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 455 · prototype

```
UE::IoStore::Serialization::V2::FOnDemandTocReader::FOnDemandTocReader()
```

Явное объявление · строки 455–455

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1425822"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::FOnDemandTocReader

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 456 · prototype

```
UE::IoStore::Serialization::V2::FOnDemandTocReader::FOnDemandTocReader(FOnDemandTocReader &&)
```

Явное объявление · строки 456–456

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1425823"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 457 · prototype

```
FOnDemandTocReader & UE::IoStore::Serialization::V2::FOnDemandTocReader::operator =(FOnDemandTocReader &&)
```

Явное объявление · строки 457–457

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1425824"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::CreationTime

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 459 · function

```
FDateTime UE::IoStore::Serialization::V2::FOnDemandTocReader::CreationTime() const
```

Возвращает результат FDateTime::FromUnixTimestamp с аргументами Header->EpochTimestamp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–459

```
459 Возвращает FDateTime::FromUnixTimestamp(Header->EpochTimestamp)
```

<a id="sym-1425825"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::BuildVersion

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 460 · function

```
FUtf8StringView UE::IoStore::Serialization::V2::FOnDemandTocReader::BuildVersion() const
```

Возвращает результат GetString с аргументами Header->BuildVersion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–460

```
460 Возвращает GetString(Header->BuildVersion)
```

<a id="sym-1425826"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::TargetPlatform

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 461 · function

```
FUtf8StringView UE::IoStore::Serialization::V2::FOnDemandTocReader::TargetPlatform() const
```

Возвращает результат GetString с аргументами Header->TargetPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–461

```
461 Возвращает GetString(Header->TargetPlatform)
```

<a id="sym-1425827"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::ChunksDirectory

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 462 · function

```
FUtf8StringView UE::IoStore::Serialization::V2::FOnDemandTocReader::ChunksDirectory() const
```

Возвращает результат GetString с аргументами Header->ChunksDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–462

```
462 Возвращает GetString(Header->ChunksDirectory)
```

<a id="sym-1425828"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::HostGroupName

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 463 · function

```
FUtf8StringView UE::IoStore::Serialization::V2::FOnDemandTocReader::HostGroupName() const
```

Возвращает результат GetString с аргументами Header->HostGroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–463

```
463 Возвращает GetString(Header->HostGroupName)
```

<a id="sym-1425829"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::CompressionFormat

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 464 · function

```
FUtf8StringView UE::IoStore::Serialization::V2::FOnDemandTocReader::CompressionFormat() const
```

Возвращает результат GetString с аргументами Header->CompressionFormat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–464

```
464 Возвращает GetString(Header->CompressionFormat)
```

<a id="sym-1425830"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::GetString

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 465 · prototype

```
UE_API FUtf8StringView UE::IoStore::Serialization::V2::FOnDemandTocReader::GetString(FOnDemandStringEntry StringEntry) const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426049)

<a id="sym-1425831"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::Containers

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 467 · function

```
TConstArrayView<FOnDemandContainerEntry> UE::IoStore::Serialization::V2::FOnDemandTocReader::Containers() const
```

AST · строки 467–467

```
467 Возвращает ContainerEntries
```

<a id="sym-1425832"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::ReadContainer

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 469 · prototype

```
UE_API TIoStatusOr<FOnDemandContainerTocView> UE::IoStore::Serialization::V2::FOnDemandTocReader::ReadContainer(const FOnDemandContainerEntry & Container,FOnDemandTocStorage & Storage,EOnDemandTocReaderOptions Options) const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426050)

<a id="sym-1425833"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::Read

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 473 · prototype

```
UE_API TIoStatusOr<FOnDemandTocReader> UE::IoStore::Serialization::V2::FOnDemandTocReader::Read(const FString & Filename)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426052)

<a id="sym-1425834"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::FOnDemandTocReader

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 476 · prototype

```
UE::IoStore::Serialization::V2::FOnDemandTocReader::FOnDemandTocReader(const FString & Filename,FIoBuffer Buffer)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426048)

<a id="sym-1425835"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::FOnDemandTocReader

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 477 · prototype

```
UE::IoStore::Serialization::V2::FOnDemandTocReader::FOnDemandTocReader(const FOnDemandTocReader &)
```

Явное объявление · строки 477–477

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1425836"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 478 · prototype

```
FOnDemandTocReader & UE::IoStore::Serialization::V2::FOnDemandTocReader::operator =(const FOnDemandTocReader &)
```

Явное объявление · строки 478–478

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1425837"></a>

## operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 492 · prototype

```
UE_API FStringBuilderBase & operator <<(FStringBuilderBase & Sb,UE::IoStore::Serialization::EOnDemandContainerEntryFlags Flags)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426053)

<a id="sym-1425838"></a>

## LexToString

Source/Runtime/Experimental/IoStore/OnDemandCore/Internal/IO/Serialization/OnDemandContainerToc.h, строка 493 · prototype

```
UE_API FString LexToString(UE::IoStore::Serialization::EOnDemandContainerEntryFlags Flags)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426054)

<a id="sym-1425839"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogHttpIoDispatcher)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1425840"></a>

## UE::FIoHttpMetadata::FIoHttpMetadata

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 27 · function

```
UE::FIoHttpMetadata::FIoHttpMetadata()
```

Границы Ctags · строки 27–32

```
31 Пустое тело функции.
```

<a id="sym-1425841"></a>

## UE::FIoHttpMetadata::FIoHttpMetadata

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 34 · function

```
UE::FIoHttpMetadata::FIoHttpMetadata(const FIoChunkId & ChunkId)
```

AST · строки 34–38

```
35 Инициализирует — : FIoHttpMetadata()
37 Вызывает SetChunkId(ChunkId)
```

<a id="sym-1425842"></a>

## UE::FIoHttpMetadata::~FIoHttpMetadata

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 40 · function

```
UE::FIoHttpMetadata::~FIoHttpMetadata()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1425843"></a>

## UE::FIoHttpMetadata::GetChunkId

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 44 · function

```
const FIoChunkId & UE::FIoHttpMetadata::GetChunkId() const
```

Границы Ctags · строки 44–51

```
46 Ветка препроцессора — #if UE_HTTP_METADATA_ENABLED
47   Возвращает Metadata->ChunkId
48   Ветка препроцессора — #else
49     Возвращает FIoChunkId::InvalidChunkId
```

<a id="sym-1425844"></a>

## UE::FIoHttpMetadata::SetChunkId

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 53 · function

```
void UE::FIoHttpMetadata::SetChunkId(const FIoChunkId & ChunkId)
```

AST · строки 53–58

```
55 Ветка препроцессора — #if UE_HTTP_METADATA_ENABLED
56   Записывает в Metadata->ChunkId значение ChunkId
```

<a id="sym-1425845"></a>

## UE::FIoHttpHeaders::Add

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 61 · function

```
FIoHttpHeaders & UE::FIoHttpHeaders::Add(FAnsiString && HeaderName,FAnsiString && HeaderValue)
```

Границы Ctags · строки 61–66

```
63 Вызывает Headers.Add(MoveTemp(HeaderName))
64 Вызывает Headers.Add(MoveTemp(HeaderValue))
65 Возвращает *this
```

<a id="sym-1425846"></a>

## UE::FIoHttpHeaders::Add

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 68 · function

```
FIoHttpHeaders & UE::FIoHttpHeaders::Add(FAnsiStringView HeaderName,FAnsiStringView HeaderValue)
```

Границы Ctags · строки 68–73

```
70 Вызывает Headers.Emplace(HeaderName)
71 Вызывает Headers.Emplace(HeaderValue)
72 Возвращает *this
```

<a id="sym-1425847"></a>

## UE::FIoHttpHeaders::Get

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 75 · function

```
FAnsiStringView UE::FIoHttpHeaders::Get(FAnsiStringView Key) const
```

AST · строки 75–87

```
77 Цикл — for (int32 Idx = 0, Count = Headers.Num(); Idx < Count; Idx += 2)
79   Объявляет — FAnsiStringView Header = Headers[Idx];
80   Если (Header.Equals(Key, ESearchCase::IgnoreCase))
82     Возвращает Headers[Idx + 1]
86 Возвращает FAnsiStringView()
```

<a id="sym-1425848"></a>

## UE::FIoHttpHeaders::Get

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 89 · function

```
FAnsiStringView UE::FIoHttpHeaders::Get(const FAnsiString & Key) const
```

AST · строки 89–93

```
91 Объявляет — FAnsiStringView KeyView = Key;
92 Возвращает Get(KeyView)
```

<a id="sym-1425849"></a>

## UE::FIoHttpHeaders::ToArray

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 95 · function

```
TArray<FAnsiString> UE::FIoHttpHeaders::ToArray()
```

Возвращает результат MoveTemp с аргументами Headers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает MoveTemp(Headers)
```

<a id="sym-1425850"></a>

## UE::FIoHttpHeaders::Create

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 100 · function

```
FIoHttpHeaders UE::FIoHttpHeaders::Create(FAnsiString && HeaderName,FAnsiString && HeaderValue)
```

AST · строки 100–105

```
102 Объявляет — FIoHttpHeaders Headers;
103 Вызывает Headers.Add(MoveTemp(HeaderName), MoveTemp(HeaderValue))
104 Возвращает Headers
```

<a id="sym-1425851"></a>

## UE::FIoHttpHeaders::Create

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 107 · function

```
FIoHttpHeaders UE::FIoHttpHeaders::Create(FAnsiStringView HeaderName,FAnsiStringView HeaderValue)
```

AST · строки 107–112

```
109 Объявляет — FIoHttpHeaders Headers;
110 Вызывает Headers.Add(HeaderName, HeaderValue)
111 Возвращает Headers
```

<a id="sym-1425852"></a>

## UE::FIoHttpHeaders::Create

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 114 · function

```
FIoHttpHeaders UE::FIoHttpHeaders::Create(TArray<FAnsiString> && Headers)
```

AST · строки 114–118

```
116 Вызывает check(Headers.IsEmpty() || ((Headers.Num() % 2) == 0))
117 Возвращает FIoHttpHeaders(MoveTemp(Headers))
```

<a id="sym-1425853"></a>

## UE::FIoRelativeUrl::From

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 121 · function

```
FIoRelativeUrl UE::FIoRelativeUrl::From(FAnsiStringView Url)
```

AST · строки 121–136

```
123 Если (Url.IsEmpty())
125   Возвращает FIoRelativeUrl()
128 Если (Url[0] != ANSICHAR('/'))
130   Объявляет — TAnsiStringBuilder<128> Sb;
131   Операция — Sb << "/" << Url
132   Возвращает FIoRelativeUrl(Sb.ToString())
135 Возвращает FIoRelativeUrl(Url)
```

<a id="sym-1425854"></a>

## UE::FIoHttpRequest::Cancel

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 139 · function

```
void UE::FIoHttpRequest::Cancel()
```

AST · строки 139–143

```
141 Объявляет — FIoHttpRequest ToCancel(*this);
142 Вызывает GHttpIoDispatcher->CancelRequest(ToCancel)
```

<a id="sym-1425855"></a>

## UE::FIoHttpRequest::UpdatePriorty

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 145 · function

```
void UE::FIoHttpRequest::UpdatePriorty(int32 NewPriority)
```

AST · строки 145–149

```
147 Объявляет — FIoHttpRequest ToUpdate(*this);
148 Вызывает GHttpIoDispatcher->UpdateRequestPriority(ToUpdate, NewPriority)
```

<a id="sym-1425856"></a>

## UE::FIoHttpRequest::Status

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 151 · function

```
EIoErrorCode UE::FIoHttpRequest::Status() const
```

AST · строки 151–154

```
153 Возвращает Handle.IsValid() ? Handle->GetStatus() : EIoErrorCode::InvalidCode
```

<a id="sym-1425857"></a>

## UE::FIoHttpRequest::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 156 · function

```
FIoHttpRequest & UE::FIoHttpRequest::operator =(FIoHttpRequest && Other)
```

Границы Ctags · строки 156–160

```
158 Записывает в Handle значение MoveTemp(Other.Handle)
159 Возвращает *this
```

<a id="sym-1425858"></a>

## UE::FIoHttpBatch::Get

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 163 · function

```
FIoHttpRequest UE::FIoHttpBatch::Get(const FName & HostGroup,const FIoRelativeUrl & RelativeUrl,FIoHttpHeaders && Headers,const FIoHttpOptions & Options,const FIoHash & ChunkHash,FIoHttpRequestCompleted && OnCompleted)
```

AST · строки 163–180

```
171 Возвращает GHttpIoDispatcher->CreateRequest( First, Last, HostGroup, RelativeUrl, Options, MoveTemp(Headers), MoveTemp(OnCompleted), &ChunkHash)
```

<a id="sym-1425859"></a>

## UE::FIoHttpBatch::Get

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 182 · function

```
FIoHttpRequest UE::FIoHttpBatch::Get(const FName & HostGroup,const FIoRelativeUrl & RelativeUrl,FIoHttpHeaders && Headers,const FIoHttpOptions & Options,FIoHttpRequestCompleted && OnCompleted)
```

AST · строки 182–197

```
189 Возвращает GHttpIoDispatcher->CreateRequest( First, Last, HostGroup, RelativeUrl, Options, MoveTemp(Headers), MoveTemp(OnCompleted))
```

<a id="sym-1425860"></a>

## UE::FIoHttpBatch::Get

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 199 · function

```
FIoHttpRequest UE::FIoHttpBatch::Get(const FName & HostGroup,const FIoRelativeUrl & RelativeUrl,FIoHttpHeaders && Headers,FIoHttpRequestCompleted && OnCompleted)
```

AST · строки 199–206

```
205 Возвращает Get(HostGroup, RelativeUrl, MoveTemp(Headers), FIoHttpOptions::Default, MoveTemp(OnCompleted))
```

<a id="sym-1425861"></a>

## UE::FIoHttpBatch::Get

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 208 · function

```
FIoHttpRequest UE::FIoHttpBatch::Get(const FName & HostGroup,const FIoRelativeUrl & RelativeUrl,FIoHttpRequestCompleted && OnCompleted)
```

AST · строки 208–214

```
213 Возвращает Get(HostGroup, RelativeUrl, FIoHttpHeaders(), FIoHttpOptions::Default, MoveTemp(OnCompleted))
```

<a id="sym-1425862"></a>

## UE::FIoHttpBatch::Issue

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 216 · function

```
void UE::FIoHttpBatch::Issue()
```

AST · строки 216–223

```
218 Если (IIoHttpRequestHandle* ToIssue = First)
220   Записывает в First значение Last = nullptr
221   Вызывает GHttpIoDispatcher->IssueRequest(*ToIssue)
```

<a id="sym-1425863"></a>

## UE::FHttpIoDispatcher::IsInitialized

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 226 · function

```
bool UE::FHttpIoDispatcher::IsInitialized()
```

Возвращает результат GHttpIoDispatcher.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает GHttpIoDispatcher.IsValid()
```

<a id="sym-1425864"></a>

## UE::FHttpIoDispatcher::Initialize

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 231 · function

```
FIoStatus UE::FHttpIoDispatcher::Initialize(TSharedPtr<IHttpIoDispatcher> Dispatcher)
```

AST · строки 231–242

```
233 Если (GHttpIoDispatcher.IsValid())
235   Возвращает FIoStatus(EIoErrorCode::InvalidCode)
238 Вызывает UE_LOGF(LogHttpIoDispatcher, Log, "Initializing HTTP I/O dispatcher")
239 Записывает в GHttpIoDispatcher значение Dispatcher
241 Возвращает FIoStatus::Ok
```

<a id="sym-1425865"></a>

## UE::FHttpIoDispatcher::Shutdown

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 244 · function

```
FIoStatus UE::FHttpIoDispatcher::Shutdown()
```

AST · строки 244–256

```
246 Если (GHttpIoDispatcher.IsValid() == false)
248   Возвращает FIoStatus::Invalid
251 Вызывает UE_LOGF(LogHttpIoDispatcher, Log, "Shutting down HTTP I/O dispatcher")
252 Вызывает GHttpIoDispatcher->Shutdown()
253 Вызывает GHttpIoDispatcher.Reset()
255 Возвращает FIoStatus::Ok
```

<a id="sym-1425866"></a>

## UE::FHttpIoDispatcher::GetHttpStats

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 258 · function

```
void UE::FHttpIoDispatcher::GetHttpStats(FOnDemandHttpStats & Out)
```

Возвращает результат GHttpIoDispatcher->GetHttpStats с аргументами Out. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает GHttpIoDispatcher->GetHttpStats(Out)
```

<a id="sym-1425867"></a>

## UE::FHttpIoDispatcher::RegisterHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 263 · function

```
FIoStatus UE::FHttpIoDispatcher::RegisterHostGroup(const FName & HostGroup,TConstArrayView<FAnsiString> HostNames,FAnsiStringView TestUrl)
```

AST · строки 263–271

```
265 Если (GHttpIoDispatcher.IsValid())
267   Возвращает GHttpIoDispatcher->RegisterHostGroup(HostGroup, HostNames, TestUrl)
270 Возвращает FIoStatus(EIoErrorCode::InvalidCode)
```

<a id="sym-1425868"></a>

## UE::FHttpIoDispatcher::RegisterHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 273 · function

```
FIoStatus UE::FHttpIoDispatcher::RegisterHostGroup(const FName & HostGroup,TConstArrayView<FAnsiString> HostNames)
```

AST · строки 273–276

```
275 Возвращает RegisterHostGroup(HostGroup, HostNames, FAnsiStringView())
```

<a id="sym-1425869"></a>

## UE::FHttpIoDispatcher::RegisterHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 278 · function

```
FIoStatus UE::FHttpIoDispatcher::RegisterHostGroup(const FName & HostGroup,FAnsiStringView HostName,FAnsiStringView TestUrl)
```

AST · строки 278–283

```
280 Объявляет — FAnsiString HostNameString(HostName);
281 Объявляет — TConstArrayView<FAnsiString> HostNames(&HostNameString, 1);
282 Возвращает RegisterHostGroup(HostGroup, HostNames, TestUrl)
```

<a id="sym-1425870"></a>

## UE::FHttpIoDispatcher::RegisterHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 285 · function

```
FIoStatus UE::FHttpIoDispatcher::RegisterHostGroup(const FName & HostGroup,FAnsiStringView HostName)
```

AST · строки 285–288

```
287 Возвращает RegisterHostGroup(HostGroup, HostName, FAnsiStringView())
```

<a id="sym-1425871"></a>

## UE::FHttpIoDispatcher::IsHostGroupRegistered

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 290 · function

```
bool UE::FHttpIoDispatcher::IsHostGroupRegistered(const FName & HostGroup)
```

AST · строки 290–293

```
292 Возвращает GHttpIoDispatcher.IsValid() ? GHttpIoDispatcher->IsHostGroupRegistered(HostGroup) : false
```

<a id="sym-1425872"></a>

## UE::FHttpIoDispatcher::IsHostGroupOk

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 295 · function

```
bool UE::FHttpIoDispatcher::IsHostGroupOk(const FName & HostGroup)
```

AST · строки 295–298

```
297 Возвращает GHttpIoDispatcher.IsValid() ? GHttpIoDispatcher->IsHostGroupOk(HostGroup) : false
```

<a id="sym-1425873"></a>

## UE::FHttpIoDispatcher::NewBatch

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 300 · function

```
FIoHttpBatch UE::FHttpIoDispatcher::NewBatch()
```

AST · строки 300–304

```
302 Вызывает check(GHttpIoDispatcher.IsValid())
303 Возвращает FIoHttpBatch()
```

<a id="sym-1425874"></a>

## UE::FHttpIoDispatcher::Get

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 306 · function

```
FIoHttpRequest UE::FHttpIoDispatcher::Get(const FName & HostGroup,const FIoRelativeUrl & RelativeUrl,FIoHttpHeaders && Headers,const FIoHttpOptions & Options,FIoHttpRequestCompleted && OnCompleted)
```

AST · строки 306–333

```
313 Вызывает ensure(GHttpIoDispatcher.IsValid())
315 Объявляет — IIoHttpRequestHandle* First = nullptr;
316 Объявляет — IIoHttpRequestHandle* Last = nullptr;
318 Объявляет — FIoHttpRequest Request = GHttpIoDispatcher->CreateRequest( First, Last, HostGroup, RelativeUrl, Options, MoveTemp(Headers), MoveTemp(OnCompleted));
327 Если (ensure(First != nullptr))
329   Вызывает GHttpIoDispatcher->IssueRequest(*First)
332 Возвращает Request
```

<a id="sym-1425875"></a>

## UE::FHttpIoDispatcher::Get

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 335 · function

```
FIoHttpRequest UE::FHttpIoDispatcher::Get(const FName & HostGroup,const FIoRelativeUrl & RelativeUrl,FIoHttpHeaders && Headers,FIoHttpRequestCompleted && OnCompleted)
```

AST · строки 335–342

```
341 Возвращает Get(HostGroup, RelativeUrl, MoveTemp(Headers), FIoHttpOptions::Default, MoveTemp(OnCompleted))
```

<a id="sym-1425876"></a>

## UE::FHttpIoDispatcher::Get

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 344 · function

```
FIoHttpRequest UE::FHttpIoDispatcher::Get(const FName & HostGroup,const FIoRelativeUrl & RelativeUrl,FIoHttpRequestCompleted && OnCompleted)
```

AST · строки 344–350

```
349 Возвращает Get(HostGroup, RelativeUrl, FIoHttpHeaders(), FIoHttpOptions::Default, MoveTemp(OnCompleted))
```

<a id="sym-1425877"></a>

## UE::FHttpIoDispatcher::CacheResponse

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 352 · function

```
FIoStatus UE::FHttpIoDispatcher::CacheResponse(const FIoHttpResponse & Response)
```

AST · строки 352–356

```
354 Вызывает check(GHttpIoDispatcher.IsValid())
355 Возвращает GHttpIoDispatcher->CacheResponse(Response)
```

<a id="sym-1425878"></a>

## UE::FHttpIoDispatcher::EvictFromCache

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 358 · function

```
FIoStatus UE::FHttpIoDispatcher::EvictFromCache(const FIoHttpResponse & Response)
```

AST · строки 358–362

```
360 Вызывает check(GHttpIoDispatcher.IsValid())
361 Возвращает GHttpIoDispatcher->EvictFromCache(Response)
```

<a id="sym-1425879"></a>

## UE::FHttpIoDispatcher::OnHostGroupRegistered

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/HttpIoDispatcher.cpp, строка 364 · function

```
FHttpIoDispatcher::FHostGroupRegistered & UE::FHttpIoDispatcher::OnHostGroupRegistered()
```

Границы Ctags · строки 364–368

```
366 Вызывает check(GHttpIoDispatcher.IsValid())
367 Возвращает GHttpIoDispatcher->OnHostGroupRegistered()
```

<a id="sym-1425880"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogIoStoreOnDemand)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1425881"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogIas)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1425882"></a>

## LexToString

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 24 · function

```
const TCHAR * LexToString(UE::IoStore::EOnDemandInstallCasType CacheType)
```

AST · строки 24–38

```
26 Объявляет — using namespace UE::IoStore;
28 Выбор ветви — switch (CacheType)
30   Ветка EOnDemandInstallCasType::General
31     Возвращает TEXT("General")
32   Ветка EOnDemandInstallCasType::MMap
33     Возвращает TEXT("MMap")
36 Возвращает TEXT("None")
37 Операция — static_assert(EOnDemandInstallCasType::Count == 2);
```

<a id="sym-1425883"></a>

## LexFromString

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 40 · function

```
void LexFromString(UE::IoStore::EOnDemandInstallCasType & CacheType,FStringView String)
```

AST · строки 40–53

```
42 Объявляет — using namespace UE::IoStore;
44 Записывает в CacheType значение EOnDemandInstallCasType::None
45 Перебор — for (EOnDemandInstallCasType Val : TEnumRange<EOnDemandInstallCasType>())
47   Если (String == LexToString(Val))
49     Записывает в CacheType значение Val
50     Завершает вызов без значения
```

<a id="sym-1425884"></a>

## UE::IoStore::Commands::SplitHostAndTocUrl

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 66 · function

```
TIoStatusOr<FOnDemandHostGroup> UE::IoStore::Commands::SplitHostAndTocUrl(FStringView Url,FStringView & OutTocRelativUrl)
```

AST · строки 66–89

```
68 Если (Url.StartsWith(TEXTVIEW("http")) == false)
70   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid URL protocol"))
73 Объявляет — int32 Delim = INDEX_NONE;
74 Если (Url.FindChar(':', Delim) == false)
76   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid URL"))
79 Объявляет — const int32 ProtocolDelim = Delim + 3;
80 Если (Url.RightChop(ProtocolDelim).FindChar('/', Delim) == false)
82   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Failed to find host and TOC path delimiter"))
85 Объявляет — const FStringView Host = Url.Left(ProtocolDelim + Delim);
86 Записывает в OutTocRelativUrl значение Url.RightChop(Host.Len())
88 Возвращает FOnDemandHostGroup::Create(Host)
```

<a id="sym-1425885"></a>

## UE::IoStore::Commands::PurgeInstallCache

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 92 · function

```
void UE::IoStore::Commands::PurgeInstallCache(const TArray<FString> & Args)
```

AST · строки 92–136

```
94 Если (UE::IoStore::IOnDemandIoStore* IoStore = UE::IoStore::TryGetOnDemandIoStore())
96   Объявляет — FOnDemandPurgeArgs PurgeArgs;
97   Перебор — for (const FString& Arg : Args)
99     Объявляет — EOnDemandInstallCasType CasType = EOnDemandInstallCasType::None;
101     Если (Arg == TEXTVIEW("defrag"))
103       Обновляет PurgeArgs.Options операцией |= с EOnDemandPurgeOptions::Defrag
105     Иначе
105       Если (LexFromString(CasType, Arg); CasType != EOnDemandInstallCasType::None)
107         Записывает в PurgeArgs.CasType значение CasType
109       Иначе
109         Если (!PurgeArgs.BytesToPurge && UE::String::IsNumericOnlyDigits(Arg))
111           Объявляет — uint64 BytesToPurge = 0;
112           Если (LexTryParseString(BytesToPurge, *Arg))
114             Записывает в PurgeArgs.BytesToPurge значение BytesToPurge
119   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Purging on demand install cache %ls", LexToString(PurgeArgs.CasType))
120   Вызывает IoStore->Purge(MoveTemp(PurgeArgs), [](const FOnDemandPurgeResult& Result) { if (Result.IsOk()) { UE_LOGF(LogIoStoreOnDemand, Display, "Purged on demand install cache"); } else { UE_LOGF(LogIoStoreOnDemand, Error, "Failed Purged on demand install cache: %ls", *LexToString(Result.Error.GetValue())); } })
132 Иначе
134   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Purge install cache failed, reason 'I/O store on-demand module not initialized'")
```

<a id="sym-1425886"></a>

## UE::IoStore::Commands::PurgeInstallCache::__anona32d508d0102

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 121 · function

```
UE::IoStore::Commands::PurgeInstallCache::__anona32d508d0102(const FOnDemandPurgeResult& Result)
```

Лямбда AST · строки 121–130

```
120 Захват лямбды — []
122 Если (Result.IsOk())
124   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Purged on demand install cache")
126 Иначе
128   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed Purged on demand install cache: %ls", *LexToString(Result.Error.GetValue()))
```

<a id="sym-1425887"></a>

## UE::IoStore::Commands::DefragInstallCache

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 139 · function

```
void UE::IoStore::Commands::DefragInstallCache(const TArray<FString> & Args)
```

AST · строки 139–179

```
141 Если (UE::IoStore::IOnDemandIoStore* IoStore = UE::IoStore::TryGetOnDemandIoStore())
143   Объявляет — FOnDemandDefragArgs DefragArgs;
144   Перебор — for (const FString& Arg : Args)
146     Объявляет — EOnDemandInstallCasType CasType = EOnDemandInstallCasType::None;
147     Если (LexFromString(CasType, Arg); CasType != EOnDemandInstallCasType::None)
149       Записывает в DefragArgs.CasType значение CasType
151     Иначе
151       Если (UE::String::IsNumericOnlyDigits(Arg))
153         Объявляет — uint64 BytesToFree = 0;
154         Если (LexTryParseString(BytesToFree, *Arg))
156           Записывает в DefragArgs.BytesToFree значение BytesToFree
157           Выходит из ближайшего цикла или switch — break;
162   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Defragging on demand install cache %ls", LexToString(DefragArgs.CasType))
163   Вызывает IoStore->Defrag(MoveTemp(DefragArgs), [](const FOnDemandDefragResult& Result) { if (Result.IsOk()) { UE_LOGF(LogIoStoreOnDemand, Display, "Defragmented on demand install cache"); } else { UE_LOGF(LogIoStoreOnDemand, Error, "Failed to defragment on demand install cache: %ls", *LexToString(Result.Error.GetValue())); } })
175 Иначе
177   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Defrag install cache failed, reason 'I/O store on-demand module not initialized'")
```

<a id="sym-1425888"></a>

## UE::IoStore::Commands::DefragInstallCache::__anona32d508d0202

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 164 · function

```
UE::IoStore::Commands::DefragInstallCache::__anona32d508d0202(const FOnDemandDefragResult& Result)
```

Лямбда AST · строки 164–173

```
163 Захват лямбды — []
165 Если (Result.IsOk())
167   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Defragmented on demand install cache")
169 Иначе
171   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to defragment on demand install cache: %ls", *LexToString(Result.Error.GetValue()))
```

<a id="sym-1425889"></a>

## UE::IoStore::Commands::PrintCacheUsage

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 182 · function

```
void UE::IoStore::Commands::PrintCacheUsage(const TArray<FString> & InArgs)
```

AST · строки 182–214

```
184 Если (UE::IoStore::IOnDemandIoStore* IoStore = UE::IoStore::TryGetOnDemandIoStore())
186   Объявляет — FOnDemandGetCacheUsageArgs UsageArgs;
187   Записывает в UsageArgs.Options значение EOnDemandGetCacheUsageOptions::DumpHandlesToLog
189   Объявляет — TIoStatusOr<FOnDemandCacheUsage> MaybeUsage = IoStore->GetCacheUsage(UsageArgs);
190   Если (!MaybeUsage.IsOk())
192     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "iostore.CacheUsage failed: %ls", *MaybeUsage.Status().ToString())
193     Завершает вызов без значения
196   Объявляет — const FOnDemandCacheUsage CacheUsage = MaybeUsage.ConsumeValueOrDie();
198   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "iostore.CacheUsage")
200   Объявляет — TUtf8StringBuilder<256> Sb;
201   Операция — Sb << UTF8TEXTVIEW("InstallCache: ") << CacheUsage.InstallCache
202   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%s", Sb.ToString())
204   Вызывает Sb.Reset()
205   Операция — Sb << UTF8TEXTVIEW("StreamingCache: ") << CacheUsage.StreamingCache
206   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%s", Sb.ToString())
208   Вызывает IoStore->DumpMountedContainersToLog()
210 Иначе
212   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Print cache usage failed, reason 'I/O store on-demand module not initialized'")
```

<a id="sym-1425890"></a>

## UE::IoStore::Commands::MountUrl

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 217 · function

```
void UE::IoStore::Commands::MountUrl(const TArray<FString> & Args)
```

AST · строки 217–256

```
219 Объявляет — UE::IoStore::IOnDemandIoStore* IoStore = UE::IoStore::TryGetOnDemandIoStore();
220 Если (IoStore == nullptr)
222   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to load I/O store on-demand module.")
223   Завершает вызов без значения
226 Если (Args.Num() < 1)
228   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Not enough arguments.")
229   Завершает вызов без значения
232 Объявляет — FString Url = Args[0];
233 Вызывает Url.TrimQuotesInline()
235 Объявляет — FStringView TocRelativeUrl;
236 Объявляет — TIoStatusOr<FOnDemandHostGroup> HostGroup = SplitHostAndTocUrl(Url, TocRelativeUrl);
237 Если (HostGroup.IsOk() == false)
239   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "%ls", *HostGroup.Status().ToString())
240   Завершает вызов без значения
243 Объявляет — const FString& MountId = Args.Num() > 1 ? Args[1] : Url;
245 Вызывает IoStore->Mount( FOnDemandMountArgs { .MountId = MountId, .TocRelativeUrl = FString(TocRelativeUrl), .HostGroup = HostGroup.ConsumeValueOrDie() }, [](FOnDemandMountResult MountResult) { MountResult.LogResult(); })
```

<a id="sym-1425891"></a>

## UE::IoStore::Commands::MountUrl::__anona32d508d0302

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 253 · function

```
UE::IoStore::Commands::MountUrl::__anona32d508d0302(FOnDemandMountResult MountResult)
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — []
254 Вызывает MountResult.LogResult()
```

<a id="sym-1425892"></a>

## UE::IoStore::Commands::MountFile

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 259 · function

```
void UE::IoStore::Commands::MountFile(const TArray<FString> & Args)
```

AST · строки 259–343

```
261 Объявляет — UE::IoStore::IOnDemandIoStore* IoStore = UE::IoStore::TryGetOnDemandIoStore();
262 Если (IoStore == nullptr)
264   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to load I/O store on-demand module.")
265   Завершает вызов без значения
268 Если (Args.Num() < 2)
270   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Not enough arguments.")
271   Завершает вызов без значения
274 Объявляет — TArray<FOnDemandMountArgs> AllMountArgs;
275 Объявляет — FString FilenameOrWildcard = Args[0];
276 Вызывает FilenameOrWildcard.TrimQuotesInline()
277 Объявляет — TArray<FString> FilePaths;
279 Объявляет — const FString ContentDir = FString::Printf(TEXT("%sPaks/"), *FPaths::ProjectContentDir());
280 Объявляет — IFileManager& Ifm = IFileManager::Get();
281 Вызывает Ifm.IterateDirectoryRecursively( *ContentDir, [&FilenameOrWildcard, &FilePaths, &ContentDir](const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (bIsDirectory == false) { FString FilePath(FilenameOrDirectory); if (FPathViews::GetExtension(FilePath) == TEXT("uondemandtoc")) { FStringView Filename = FPathViews::GetBaseFilename(FilePath); if (Filename == FilenameOrWildcard || FString(Filename).MatchesWildcard(FilenameOrWildcard)) { FilePaths.Add(FilenameOrDirectory); } } } return true; })
300 Если (FilePaths.IsEmpty())
302   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to find any on-demand TOC file(s) matching '%ls'", *FilenameOrWildcard)
303   Завершает вызов без значения
306 Объявляет — FString HostPath = Args[1];
307 Вызывает HostPath.TrimQuotesInline()
308 Объявляет — FStringView TocRelativeUrl;
309 Объявляет — TIoStatusOr<FOnDemandHostGroup> HostResult = SplitHostAndTocUrl(HostPath, TocRelativeUrl);
310 Если (HostResult.IsOk() == false)
312   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "%ls", *HostResult.Status().ToString())
313   Завершает вызов без значения
316 Объявляет — FOnDemandHostGroup HostGroup = HostResult.ConsumeValueOrDie();
318 Объявляет — const FString& MountId = Args.Num() > 2 ? Args[2] : FilePaths[0];
319 Перебор — for (const FString& FilePath : FilePaths)
321   Объявляет — FOnDemandMountArgs& MountArgs = AllMountArgs.AddDefaulted_GetRef();
322   Записывает в MountArgs.FilePath значение FilePath
323   Записывает в MountArgs.HostGroup значение HostGroup
324   Записывает в MountArgs.TocRelativeUrl значение TocRelativeUrl
325   Записывает в MountArgs.MountId значение MountId
328 Если (AllMountArgs.IsEmpty())
330   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to parse mount arguments")
331   Завершает вызов без значения
334 Перебор — for (FOnDemandMountArgs& MountArgs : AllMountArgs)
336   Вызывает IoStore->Mount( MoveTemp(MountArgs), [](FOnDemandMountResult MountResult) { MountResult.LogResult(); })
```

<a id="sym-1425893"></a>

## UE::IoStore::Commands::MountFile::__anona32d508d0402

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 284 · function

```
UE::IoStore::Commands::MountFile::__anona32d508d0402(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 284–298

```
283 Захват лямбды — [&FilenameOrWildcard, &FilePaths, &ContentDir]
285 Если (bIsDirectory == false)
287   Объявляет — FString FilePath(FilenameOrDirectory);
288   Если (FPathViews::GetExtension(FilePath) == TEXT("uondemandtoc"))
290     Объявляет — FStringView Filename = FPathViews::GetBaseFilename(FilePath);
291     Если (Filename == FilenameOrWildcard || FString(Filename).MatchesWildcard(FilenameOrWildcard))
293       Вызывает FilePaths.Add(FilenameOrDirectory)
297 Возвращает true
```

<a id="sym-1425894"></a>

## UE::IoStore::Commands::MountFile::__anona32d508d0502

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 339 · function

```
UE::IoStore::Commands::MountFile::__anona32d508d0502(FOnDemandMountResult MountResult)
```

Лямбда AST · строки 339–341

```
338 Захват лямбды — []
340 Вызывает MountResult.LogResult()
```

<a id="sym-1425895"></a>

## UE::IoStore::Commands::InstallPackage

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 346 · function

```
void UE::IoStore::Commands::InstallPackage(const TArray<FString> & Args)
```

AST · строки 346–396

```
348 Объявляет — UE::IoStore::IOnDemandIoStore* IoStore = UE::IoStore::TryGetOnDemandIoStore();
349 Если (IoStore == nullptr)
351   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to load I/O store on-demand module.")
352   Завершает вызов без значения
355 Если (Args.Num() < 1)
357   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Not enough arguments.")
358   Завершает вызов без значения
361 Объявляет — FString PackageName = Args[0];
362 Вызывает PackageName.TrimQuotesInline()
363 Объявляет — FPackageId PackageId;
364 Если (FPackageName::IsValidLongPackageName(PackageName))
366   Записывает в PackageId значение FPackageId::FromName(FName(*PackageName))
369 Если (PackageId.IsValid() == false)
371   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Invalid package name '%ls'", *PackageName)
372   Завершает вызов без значения
375 Объявляет — static FOnDemandContentHandle DefaultContentHandle = FOnDemandContentHandle::Create(UE::FSharedString(TEXT("ConsoleCommand")));
377 Объявляет — FOnDemandInstallArgs InstallArgs;
378 Вызывает InstallArgs.PackageIds.Add(PackageId)
379 Записывает в InstallArgs.ContentHandle значение DefaultContentHandle
380 Записывает в InstallArgs.Options значение EOnDemandInstallOptions::InstallSoftReferences
382 Вызывает IoStore->Install( MoveTemp(InstallArgs), [PackageName = MoveTemp(PackageName)](FOnDemandInstallResult InstallResult) { if (InstallResult.IsOk()) { UE_LOGF(LogIoStoreOnDemand, Log, "Successfully installed package '%ls'", *PackageName); } else { UE_LOGF(LogIoStoreOnDemand, Error, "Failed to install package '%ls', reason '%ls'", *PackageName, *LexToString(InstallResult.Error.GetValue())); } })
```

<a id="sym-1425896"></a>

## UE::IoStore::Commands::InstallPackage::__anona32d508d0602

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 385 · function

```
UE::IoStore::Commands::InstallPackage::__anona32d508d0602(FOnDemandInstallResult InstallResult)
```

Лямбда AST · строки 385–395

```
384 Захват лямбды — [PackageName = MoveTemp(PackageName)]
386 Если (InstallResult.IsOk())
388   Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Successfully installed package '%ls'", *PackageName)
390 Иначе
392   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to install package '%ls', reason '%ls'", *PackageName, *LexToString(InstallResult.Error.GetValue()))
```

<a id="sym-1425897"></a>

## UE::IoStore::Commands::VerifyCache

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 399 · function

```
void UE::IoStore::Commands::VerifyCache()
```

AST · строки 399–420

```
401 Объявляет — UE::IoStore::IOnDemandIoStore* IoStore = UE::IoStore::TryGetOnDemandIoStore();
402 Если (IoStore == nullptr)
404   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to load I/O store on-demand module.")
405   Завершает вызов без значения
408 Вызывает IoStore->Verify([](FOnDemandVerifyCacheResult&& VerifyResult) { if (VerifyResult.IsOk()) { UE_LOGF(LogIoStoreOnDemand, Log, "Install cache verified OK!"); } else { UE_LOGF(LogIoStoreOnDemand, Error, "Verify install cache failed, reason '%ls'", *LexToString(VerifyResult.Error.GetValue())); } })
```

<a id="sym-1425898"></a>

## UE::IoStore::Commands::VerifyCache::__anona32d508d0702

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 409 · function

```
UE::IoStore::Commands::VerifyCache::__anona32d508d0702(FOnDemandVerifyCacheResult&& VerifyResult)
```

Лямбда AST · строки 409–419

```
408 Захват лямбды — []
410 Если (VerifyResult.IsOk())
412   Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Install cache verified OK!")
414 Иначе
416   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Verify install cache failed, reason '%ls'", *LexToString(VerifyResult.Error.GetValue()))
```

<a id="sym-1425899"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 468 · function

```
FUtf8StringBuilderBase & UE::IoStore::operator <<(FUtf8StringBuilderBase & Sb,const FOnDemandInstallCacheUsage::FCasUsage & CasUsage)
```

Границы Ctags · строки 468–484

```
470 Если (!CasUsage.IsValid())
472   Возвращает Sb
475 Вызывает Sb.Appendf("CAS=%ls, MaxSize=%.2lf MiB, TotalSize=%.2lf MiB, ReferencedBlockSize=%.2lf MiB, ReferencedSize=%.2lf MiB, FragmentedChunksSize=%.2lf MiB", LexToString(CasUsage.CasType), double(CasUsage.MaxSize) / 1024.0 / 1024.0, double(CasUsage.TotalSize) / 1024.0 / 1024.0, double(CasUsage.ReferencedBlockSize) / 1024.0 / 1024.0, double(CasUsage.ReferencedSize) / 1024.0 / 1024.0, double(CasUsage.FragmentedChunksSize) / 1024.0 / 1024.0)
483 Возвращает Sb
```

<a id="sym-1425900"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 486 · function

```
FUtf8StringBuilderBase & UE::IoStore::operator <<(FUtf8StringBuilderBase & Sb,const FOnDemandInstallCacheUsage & CacheUsage)
```

Границы Ctags · строки 486–494

```
488 Перебор — for (const FOnDemandInstallCacheUsage::FCasUsage& CasUsage : CacheUsage.CasUsage)
490   Операция — Sb << CasUsage << TEXTVIEW("\n")
493 Возвращает Sb
```

<a id="sym-1425901"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 497 · function

```
FUtf8StringBuilderBase & UE::IoStore::operator <<(FUtf8StringBuilderBase & Sb,const FOnDemandStreamingCacheUsage & CacheUsage)
```

Границы Ctags · строки 497–502

```
499 Вызывает Sb.Appendf("MaxSize=%.2lf MiB, TotalSize=%.2lf MiB", double(CacheUsage.MaxSize) / 1024.0 / 1024.0, double(CacheUsage.TotalSize) / 1024.0 / 1024.0)
501 Возвращает Sb
```

<a id="sym-1425902"></a>

## UE::IoStore::FIoStoreOnDemandCoreModule::StartupModule

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 509 · prototype

```
void UE::IoStore::FIoStoreOnDemandCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425907)

<a id="sym-1425903"></a>

## UE::IoStore::FIoStoreOnDemandCoreModule::ShutdownModule

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 510 · prototype

```
void UE::IoStore::FIoStoreOnDemandCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425908)

<a id="sym-1425904"></a>

## UE::IoStore::FIoStoreOnDemandCoreModule::HandleModularFeatureRegistered

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 513 · prototype

```
void UE::IoStore::FIoStoreOnDemandCoreModule::HandleModularFeatureRegistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425906)

<a id="sym-1425905"></a>

## UE::IoStore::IMPLEMENT_MODULE

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 515 · prototype

```
UE::IoStore::IMPLEMENT_MODULE(UE::IoStore::FIoStoreOnDemandCoreModule,IoStoreOnDemandCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1425906"></a>

## UE::IoStore::FIoStoreOnDemandCoreModule::HandleModularFeatureRegistered

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 518 · function

```
void UE::IoStore::FIoStoreOnDemandCoreModule::HandleModularFeatureRegistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 518–563

```
520 Если (Type != IOnDemandIoStoreFactory::FeatureName || GOnDemandIoStore != nullptr)
522   Завершает вызов без значения
525 Объявляет — IOnDemandIoStoreFactory* Factory = static_cast<IOnDemandIoStoreFactory*>(ModularFeature);
526 Объявляет — IOnDemandIoStore* IoStore = Factory->CreateInstance();
528 Если (IoStore == nullptr)
530   Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "I/O store on-demand disabled, reason '%ls'", TEXT("Failed to create I/O store"))
531   Завершает вызов без значения
534 Если (FIoStatus Status = IoStore->Initialize(); !Status.IsOk())
536   Вызывает Factory->DestroyInstance(IoStore)
538   Если (Status.GetErrorCode() == EIoErrorCode::Disabled || Status.GetErrorCode() == EIoErrorCode::NotFound)
540     Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "I/O store on-demand disabled, reason '%ls'", *Status.ToString())
542   Иначе
544     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "I/O store on-demand disabled, reason '%ls'", *Status.ToString())
546   Завершает вызов без значения
548 Ветка препроцессора — #if !UE_IAS_CUSTOM_INITIALIZATION
549   Если (FIoStatus Status = IoStore->InitializePostHotfix(); !Status.IsOk())
551     Если (Status.GetErrorCode() == EIoErrorCode::Disabled || Status.GetErrorCode() == EIoErrorCode::NotFound)
553       Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "I/O store post hotfix initialization failed, reason '%ls'", *Status.ToString())
555     Иначе
557       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "I/O store post hotfix initialization failed, reason '%ls'", *Status.ToString())
561 Записывает в GOnDemandIoStore значение IoStore
562 Вызывает IModularFeatures::Get().OnModularFeatureRegistered().RemoveAll(this)
```

<a id="sym-1425907"></a>

## UE::IoStore::FIoStoreOnDemandCoreModule::StartupModule

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 565 · function

```
void UE::IoStore::FIoStoreOnDemandCoreModule::StartupModule()
```

AST · строки 565–577

```
567 Объявляет — IModularFeatures& Features = IModularFeatures::Get();
568 Если (Features.GetModularFeatureImplementationCount(IOnDemandIoStoreFactory::FeatureName) > 0)
570   Объявляет — IModularFeature* Feature = Features.GetModularFeatureImplementation(IOnDemandIoStoreFactory::FeatureName, 0);
571   Вызывает HandleModularFeatureRegistered(IOnDemandIoStoreFactory::FeatureName, Feature)
573 Иначе
575   Вызывает Features.OnModularFeatureRegistered().AddRaw(this, &FIoStoreOnDemandCoreModule::HandleModularFeatureRegistered)
```

<a id="sym-1425908"></a>

## UE::IoStore::FIoStoreOnDemandCoreModule::ShutdownModule

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 579 · function

```
void UE::IoStore::FIoStoreOnDemandCoreModule::ShutdownModule()
```

AST · строки 579–598

```
581 Объявляет — IOnDemandIoStore* ToDestroy = nullptr;
582 Вызывает Swap(ToDestroy, GOnDemandIoStore)
584 Если (ToDestroy == nullptr)
586   Завершает вызов без значения
589 Объявляет — IModularFeatures& Features = IModularFeatures::Get();
590 Если (Features.GetModularFeatureImplementationCount(IOnDemandIoStoreFactory::FeatureName) > 0)
592   Объявляет — IModularFeature* Feature = Features.GetModularFeatureImplementation(IOnDemandIoStoreFactory::FeatureName, 0);
593   Объявляет — IOnDemandIoStoreFactory* Factory = static_cast<IOnDemandIoStoreFactory*>(Feature);
595   Вызывает Factory->DestroyInstance(ToDestroy)
597 Вызывает IModularFeatures::Get().OnModularFeatureRegistered().RemoveAll(this)
```

<a id="sym-1425909"></a>

## UE::IoStore::TryGetOnDemandIoStore

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 601 · function

```
IOnDemandIoStore * UE::IoStore::TryGetOnDemandIoStore()
```

AST · строки 601–604

```
603 Возвращает GOnDemandIoStore
```

<a id="sym-1425910"></a>

## UE::IoStore::GetOnDemandIoStore

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 607 · function

```
IOnDemandIoStore & UE::IoStore::GetOnDemandIoStore()
```

Границы Ctags · строки 607–611

```
609 Вызывает check(GOnDemandIoStore != nullptr)
610 Возвращает *GOnDemandIoStore
```

<a id="sym-1425911"></a>

## UE::IoStore::IOnDemandIoStore::GetIsOnDemand

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemand.cpp, строка 616 · function

```
TIoStatusOr<FOnDemandIsOnDemandResult> UE::IoStore::IOnDemandIoStore::GetIsOnDemand(const FOnDemandIsOnDemandArgs & Args) const
```

AST · строки 616–626

```
618 Объявляет — FOnDemandIsOnDemandResult Result;
619 Объявляет — FIoStatus Status = GetIsOnDemand(MakeConstArrayView(&Args, 1), MakeArrayView(&Result, 1));
620 Если (Status.IsOk())
622   Возвращает TIoStatusOr<FOnDemandIsOnDemandResult>(MoveTemp(Result))
625 Возвращает Status
```

<a id="sym-1425912"></a>

## UE::IoStore::FOnDemandMountResult::LogResult

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemandInternals.cpp, строка 11 · function

```
void UE::IoStore::FOnDemandMountResult::LogResult()
```

AST · строки 11–18

```
13 Если (!Status.IsOk())
15   Вызывает UE_CLOGFMT(Status.GetErrorCode() != EIoErrorCode::PendingHostGroup, LogIas, Error, "Failed to mount TOC for '{0}', reason '{1}'", MountId, Status)
16   Вызывает UE_CLOGFMT(Status.GetErrorCode() == EIoErrorCode::PendingHostGroup, LogIas, Log, "Failed to mount TOC for '{0}', reason '{1}'", MountId, Status)
```

<a id="sym-1425913"></a>

## UE::IoStore::FOnDemandWeakContentHandle::FromUnsafeHandle

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemandInternals.cpp, строка 21 · function

```
FOnDemandWeakContentHandle UE::IoStore::FOnDemandWeakContentHandle::FromUnsafeHandle(UPTRINT HandleId)
```

AST · строки 21–34

```
23 Если (HandleId == 0)
25   Возвращает FOnDemandWeakContentHandle{}
28 Объявляет — FOnDemandInternalContentHandle& ContentHandle = *reinterpret_cast<FOnDemandInternalContentHandle*>(HandleId);
29 Возвращает FOnDemandWeakContentHandle { .HandleId = HandleId, .DebugName = ContentHandle.DebugName }
```

<a id="sym-1425914"></a>

## UE::IoStore::FOnDemandInternalContentHandle::FOnDemandInternalContentHandle

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemandInternals.cpp, строка 37 · function

```
UE::IoStore::FOnDemandInternalContentHandle::FOnDemandInternalContentHandle()
```

AST · строки 37–40

```
38 Инициализирует — : FOnDemandInternalContentHandle(FSharedString(TEXT("NoName")))
39 Пустое тело функции.
```

<a id="sym-1425915"></a>

## UE::IoStore::FOnDemandInternalContentHandle::FOnDemandInternalContentHandle

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemandInternals.cpp, строка 42 · function

```
UE::IoStore::FOnDemandInternalContentHandle::FOnDemandInternalContentHandle(FSharedString InDebugName)
```

AST · строки 42–45

```
43 Инициализирует — : DebugName(MoveTemp(InDebugName))
44 Пустое тело функции.
```

<a id="sym-1425916"></a>

## UE::IoStore::FOnDemandInternalContentHandle::~FOnDemandInternalContentHandle

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemandInternals.cpp, строка 47 · function

```
UE::IoStore::FOnDemandInternalContentHandle::~FOnDemandInternalContentHandle()
```

AST · строки 47–53

```
49 Если (TSharedPtr<IOnDemandIoStore, ESPMode::ThreadSafe> Pinned = IoStore.Pin(); Pinned.IsValid())
51   Вызывает Pinned->ReleaseContent(*this)
```

<a id="sym-1425917"></a>

## UE::IoStore::FOnDemandContentHandle::Create

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemandInternals.cpp, строка 56 · function

```
FOnDemandContentHandle UE::IoStore::FOnDemandContentHandle::Create()
```

AST · строки 56–61

```
58 Объявляет — FOnDemandContentHandle NewHandle;
59 Записывает в NewHandle.Handle значение MakeShared<FOnDemandInternalContentHandle, ESPMode::ThreadSafe>()
60 Возвращает NewHandle
```

<a id="sym-1425918"></a>

## UE::IoStore::FOnDemandContentHandle::Create

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemandInternals.cpp, строка 63 · function

```
FOnDemandContentHandle UE::IoStore::FOnDemandContentHandle::Create(FSharedString DebugName)
```

AST · строки 63–68

```
65 Объявляет — FOnDemandContentHandle NewHandle;
66 Записывает в NewHandle.Handle значение MakeShared<FOnDemandInternalContentHandle, ESPMode::ThreadSafe>(DebugName)
67 Возвращает NewHandle
```

<a id="sym-1425919"></a>

## UE::IoStore::FOnDemandContentHandle::Create

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemandInternals.cpp, строка 70 · function

```
FOnDemandContentHandle UE::IoStore::FOnDemandContentHandle::Create(FStringView DebugName)
```

AST · строки 70–73

```
72 Возвращает Create(FSharedString(DebugName))
```

<a id="sym-1425920"></a>

## UE::IoStore::LexToString

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemandInternals.cpp, строка 75 · function

```
FString UE::IoStore::LexToString(const FOnDemandContentHandle & Handle)
```

AST · строки 75–78

```
77 Возвращает Handle.IsValid() ? ::LexToString(*Handle.Handle) : TEXT("Invalid")
```

<a id="sym-1425921"></a>

## UE::IoStore::FOnDemandInstallRequest::GetStatus

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemandInternals.cpp, строка 81 · function

```
FOnDemandInstallRequest::EStatus UE::IoStore::FOnDemandInstallRequest::GetStatus() const
```

AST · строки 81–84

```
83 Возвращает Request.IsValid() ? Request->Status.load(std::memory_order_relaxed) : EStatus::None
```

<a id="sym-1425922"></a>

## UE::IoStore::FOnDemandInstallRequest::Cancel

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemandInternals.cpp, строка 86 · function

```
void UE::IoStore::FOnDemandInstallRequest::Cancel()
```

AST · строки 86–95

```
88 Если (IsPending())
90   Если (TSharedPtr<IOnDemandIoStore, ESPMode::ThreadSafe> Pinned = Request->IoStore.Pin(); Pinned.IsValid())
92     Вызывает Pinned->CancelInstallRequest(Request)
```

<a id="sym-1425923"></a>

## UE::IoStore::FOnDemandInstallRequest::UpdatePriority

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemandInternals.cpp, строка 97 · function

```
void UE::IoStore::FOnDemandInstallRequest::UpdatePriority(int32 NewPriority)
```

AST · строки 97–106

```
99 Если (IsPending())
101   Если (TSharedPtr<IOnDemandIoStore, ESPMode::ThreadSafe> Pinned = Request->IoStore.Pin(); Pinned.IsValid())
103     Вызывает Pinned->UpdateInstallRequestPriority(Request, NewPriority)
```

<a id="sym-1425924"></a>

## LexToString

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/IoStoreOnDemandInternals.cpp, строка 111 · function

```
FString LexToString(const UE::IoStore::FOnDemandInternalContentHandle & Handle)
```

AST с фрагментами · строки 111–114

```
113 Возвращает FString::Printf(TEXT("Id=0x%" UPTRINT_X_FMT " DebugName='%s'"), Handle.HandleId(), *Handle.DebugName)
```

<a id="sym-1425925"></a>

## UE_DEFINE_ERROR_MODULE

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 6 · prototype

```
UE_DEFINE_ERROR_MODULE(UE::IoStore::OnDemand)
```

[Одноимённые определения макроса](macros.md#macro-1932)

<a id="sym-1425926"></a>

## UE_DEFINE_ERROR_CONTEXT

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 7 · prototype

```
UE_DEFINE_ERROR_CONTEXT(UE::IoStore::OnDemand,InstallCacheErrorContext)
```

[Одноимённые определения макроса](macros.md#macro-1931)

<a id="sym-1425927"></a>

## UE_DEFINE_ERROR

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 8 · prototype

```
UE_DEFINE_ERROR(UE::IoStore::OnDemand,HttpError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1425928"></a>

## UE_DEFINE_ERROR

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 9 · prototype

```
UE_DEFINE_ERROR(UE::IoStore::OnDemand,ChunkMissingError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1425929"></a>

## UE_DEFINE_ERROR

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 10 · prototype

```
UE_DEFINE_ERROR(UE::IoStore::OnDemand,ChunkHashError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1425930"></a>

## UE_DEFINE_ERROR

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 11 · prototype

```
UE_DEFINE_ERROR(UE::IoStore::OnDemand,InstallCacheFlushError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1425931"></a>

## UE_DEFINE_ERROR

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 12 · prototype

```
UE_DEFINE_ERROR(UE::IoStore::OnDemand,InstallCacheFlushLastAccessError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1425932"></a>

## UE_DEFINE_ERROR

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 13 · prototype

```
UE_DEFINE_ERROR(UE::IoStore::OnDemand,InstallCachePurgeError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1425933"></a>

## UE_DEFINE_ERROR

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 14 · prototype

```
UE_DEFINE_ERROR(UE::IoStore::OnDemand,InstallCacheDefragError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1425934"></a>

## UE_DEFINE_ERROR

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 15 · prototype

```
UE_DEFINE_ERROR(UE::IoStore::OnDemand,InstallCacheVerificationError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1425935"></a>

## UE_DEFINE_ERROR

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 16 · prototype

```
UE_DEFINE_ERROR(UE::IoStore::OnDemand,CasError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1425936"></a>

## UE_DEFINE_ERROR

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 17 · prototype

```
UE_DEFINE_ERROR(UE::IoStore::OnDemand,CasJournalError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1425937"></a>

## UE_DEFINE_ERROR

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 18 · prototype

```
UE_DEFINE_ERROR(UE::IoStore::OnDemand,CasSnapshotError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1425938"></a>

## UE_DEFINE_ERROR

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 19 · prototype

```
UE_DEFINE_ERROR(UE::IoStore::OnDemand,InstallerCacheFullError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1425939"></a>

## UE_DEFINE_ERROR

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 20 · prototype

```
UE_DEFINE_ERROR(UE::IoStore::OnDemand,InstallReplayLoadError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1425940"></a>

## UE_DEFINE_ERROR

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 21 · prototype

```
UE_DEFINE_ERROR(UE::IoStore::OnDemand,InstallReplaySaveError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1425941"></a>

## UE_DEFINE_ERROR

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 22 · prototype

```
UE_DEFINE_ERROR(UE::IoStore::OnDemand,DownloadRequired)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1425942"></a>

## UE_DEFINE_ERROR

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 23 · prototype

```
UE_DEFINE_ERROR(UE::IoStore::OnDemand,InstallCacheDefragHashMismatchError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1425943"></a>

## SerializeForLog

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 30 · function

```
void SerializeForLog(FCbWriter & Writer,const FIoChunkId & ChunkId)
```

AST · строки 30–50

```
32 Объявляет — TUtf8StringBuilder<256> Sb;
33 Объявляет — FUtf8StringView ContainerName;
34 Объявляет — FUtf8StringView Filename = FIoDispatcherInternal::GetFilename(ChunkId, Sb, ContainerName);
36 Вызывает Writer.BeginObject()
37 Вызывает Writer.AddString(ANSITEXTVIEW("$type"), ANSITEXTVIEW("FIoChunkId"))
38 Если (Filename.IsEmpty())
40   Вызывает Writer.AddString(ANSITEXTVIEW("$format"), TEXT("{ChunkId}"))
42 Иначе
44   Вызывает Writer.AddString(ANSITEXTVIEW("$format"), TEXT("({Filename}:{ContainerName}:{ChunkId})"))
45   Вызывает Writer.AddString(ANSITEXTVIEW("Filename"), Filename)
46   Вызывает Writer.AddString(ANSITEXTVIEW("ContainerName"), ContainerName)
48 Вызывает Writer.AddString(ANSITEXTVIEW("ChunkId"), LexToString(ChunkId))
49 Вызывает Writer.EndObject()
```

<a id="sym-1425944"></a>

## SerializeForLog

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 52 · function

```
void SerializeForLog(FCbWriter & Writer,EIoErrorCode ErrorCode)
```

AST · строки 52–55

```
54 Вызывает Writer.AddString(GetIoErrorText(ErrorCode))
```

<a id="sym-1425945"></a>

## SerializeForLog

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 57 · function

```
void SerializeForLog(FCbWriter & Writer,const FFileSystemError & Error)
```

AST · строки 57–62

```
59 Объявляет — TUtf8StringBuilder<512> Sb;
60 Операция — Sb << Error
61 Вызывает Writer.AddString(FUtf8StringView(Sb))
```

<a id="sym-1425946"></a>

## UE::IoStore::SerializeForLog

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 66 · function

```
void UE::IoStore::SerializeForLog(FCbWriter & Writer,EOnDemandInstallCasType CasType)
```

AST · строки 66–69

```
68 Вызывает Writer.AddString(::LexToString(CasType))
```

<a id="sym-1425947"></a>

## UE::IoStore::OnDemand::SerializeForLog

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandError.cpp, строка 78 · function

```
void UE::IoStore::OnDemand::SerializeForLog(FCbWriter & Writer,const FInstallCacheErrorState & State)
```

AST · строки 78–96

```
80 Вызывает Writer.BeginObject()
81 Вызывает Writer.AddString(UTF8TEXTVIEW("$format"), TEXT("({ErrorMessage})"))
82 Если (State.CasType != nullptr)
84   Вызывает Writer.AddString(UTF8TEXTVIEW("CasType"), State.CasType)
86 Вызывает Writer.AddInteger(UTF8TEXTVIEW("ErrorCode"), int32(State.IoError.GetErrorCode()))
87 Вызывает Writer.AddString(UTF8TEXTVIEW("ErrorMessage"), State.IoError.ToString())
88 Вызывает Writer.AddInteger(UTF8TEXTVIEW("SystemErrorCode"), int32(State.IoError.GetSystemErrorCode()))
89 Вызывает Writer.AddInteger(UTF8TEXTVIEW("MaxCacheSize"), State.MaxCacheSize)
90 Вызывает Writer.AddInteger(UTF8TEXTVIEW("CacheSize"), State.CacheSize)
91 Вызывает Writer.AddInteger(UTF8TEXTVIEW("RequestedSize"), State.RequestedSize)
92 Вызывает Writer.AddInteger(UTF8TEXTVIEW("DiskTotalBytes"), State.DiskTotalBytes)
93 Вызывает Writer.AddInteger(UTF8TEXTVIEW("DiskFreeBytes"), State.DiskFreeBytes)
94 Вызывает Writer.AddInteger(UTF8TEXTVIEW("LineNo"), uint32(State.LineNo))
95 Вызывает Writer.EndObject()
```

<a id="sym-1425948"></a>

## UE::IoStore::Private::ValidateUrl

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 25 · function

```
bool UE::IoStore::Private::ValidateUrl(FAnsiStringView Url,FString & Reason)
```

AST · строки 25–29

```
28 Возвращает Url.StartsWith("http") || Url.StartsWith("https")
```

<a id="sym-1425949"></a>

## UE::IoStore::Private::ShouldSkipUrl

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 33 · function

```
bool UE::IoStore::Private::ShouldSkipUrl(const FString & Url)
```

AST · строки 33–71

```
35 Объявляет — struct FDevCDNCheck { FDevCDNCheck() { if (FParse::Param(FCommandLine::Get(), TEXT("Iax.EnableDevCDNs"))) { return; } FString ConfigRegex; GConfig->GetString(TEXT("Ias"), TEXT("DevelopmentCDNPattern"), ConfigRegex, GEngineIni); if (!ConfigRegex.IsEmpty()) { Pattern = MakeUnique<FRegexPattern>(MoveTemp(ConfigRegex)); } } bool IsDevCNDUrl(const FString& Url) const { if (Pattern == nullptr) { return false; } else { FRegexMatcher Regex = FRegexMatcher(*Pattern, Url); return Regex.FindNext(); } } private: TUniquePtr<FRegexPattern> Pattern; } static DevCDNCheck;
70 Возвращает DevCDNCheck.IsDevCNDUrl(Url)
```

<a id="sym-1425950"></a>

## UE::IoStore::Private::ShouldSkipUrl::FDevCDNCheck::FDevCDNCheck

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 37 · function

```
UE::IoStore::Private::ShouldSkipUrl::FDevCDNCheck::FDevCDNCheck()
```

AST · строки 37–51

```
39 Если (FParse::Param(FCommandLine::Get(), TEXT("Iax.EnableDevCDNs")))
41   Завершает вызов без значения
44 Объявляет — FString ConfigRegex;
45 Вызывает GConfig->GetString(TEXT("Ias"), TEXT("DevelopmentCDNPattern"), ConfigRegex, GEngineIni)
47 Если (!ConfigRegex.IsEmpty())
49   Записывает в Pattern значение MakeUnique<FRegexPattern>(MoveTemp(ConfigRegex))
```

<a id="sym-1425951"></a>

## UE::IoStore::Private::ShouldSkipUrl::FDevCDNCheck::IsDevCNDUrl

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 53 · function

```
bool UE::IoStore::Private::ShouldSkipUrl::FDevCDNCheck::IsDevCNDUrl(const FString & Url) const
```

AST · строки 53–64

```
55 Если (Pattern == nullptr)
57   Возвращает false
59 Иначе
61   Объявляет — FRegexMatcher Regex = FRegexMatcher(*Pattern, Url);
62   Возвращает Regex.FindNext()
```

<a id="sym-1425952"></a>

## UE::IoStore::Private::ShouldSkipUrl

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 73 · function

```
bool UE::IoStore::Private::ShouldSkipUrl(const FStringView & Url)
```

AST · строки 73–76

```
75 Возвращает ShouldSkipUrl(FString(Url))
```

<a id="sym-1425953"></a>

## UE::IoStore::Private::ShouldSkipUrl

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 78 · function

```
bool UE::IoStore::Private::ShouldSkipUrl(FAnsiStringView Url)
```

AST · строки 78–81

```
80 Возвращает ShouldSkipUrl(FString(Url))
```

<a id="sym-1425954"></a>

## UE::IoStore::FOnDemandHostGroup::FOnDemandHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 93 · function

```
UE::IoStore::FOnDemandHostGroup::FOnDemandHostGroup()
```

AST · строки 93–96

```
94 Инициализирует — : Impl(MakeShared<FImpl>())
95 Пустое тело функции.
```

<a id="sym-1425955"></a>

## UE::IoStore::FOnDemandHostGroup::FOnDemandHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 98 · function

```
UE::IoStore::FOnDemandHostGroup::FOnDemandHostGroup(FOnDemandHostGroup::FSharedImpl && InImpl)
```

AST · строки 98–101

```
99 Инициализирует — : Impl(MoveTemp(InImpl))
100 Пустое тело функции.
```

<a id="sym-1425956"></a>

## UE::IoStore::FOnDemandHostGroup::~FOnDemandHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 103 · function

```
UE::IoStore::FOnDemandHostGroup::~FOnDemandHostGroup()
```

AST · строки 103–105

```
104 Пустое тело функции.
```

<a id="sym-1425957"></a>

## UE::IoStore::FOnDemandHostGroup::Hosts

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 107 · function

```
TConstArrayView<FAnsiString> UE::IoStore::FOnDemandHostGroup::Hosts() const
```

AST · строки 107–110

```
109 Возвращает Impl->HostUrls
```

<a id="sym-1425958"></a>

## UE::IoStore::FOnDemandHostGroup::Host

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 112 · function

```
FAnsiStringView UE::IoStore::FOnDemandHostGroup::Host(int32 Index) const
```

AST · строки 112–122

```
114 Если (Index < 0 || Index >= Impl->HostUrls.Num())
116   Возвращает FAnsiStringView()
118 Иначе
120   Возвращает Impl->HostUrls[Index]
```

<a id="sym-1425959"></a>

## UE::IoStore::FOnDemandHostGroup::CycleHost

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 124 · function

```
FAnsiStringView UE::IoStore::FOnDemandHostGroup::CycleHost(int32 & InOutIndex) const
```

AST · строки 124–136

```
126 Если (!Impl->HostUrls.IsEmpty())
128   Записывает в InOutIndex значение (InOutIndex + 1) % Impl->HostUrls.Num()
129   Возвращает Host(InOutIndex)
131 Иначе
133   Записывает в InOutIndex значение INDEX_NONE
134   Возвращает FAnsiStringView()
```

<a id="sym-1425960"></a>

## UE::IoStore::FOnDemandHostGroup::SetPrimaryHost

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 138 · function

```
void UE::IoStore::FOnDemandHostGroup::SetPrimaryHost(int32 Index)
```

AST · строки 138–142

```
140 Вызывает check(Index >= 0 && Index < Impl->HostUrls.Num() || Index == INDEX_NONE)
141 Записывает в Impl->PrimaryIndex значение Index
```

<a id="sym-1425961"></a>

## UE::IoStore::FOnDemandHostGroup::PrimaryHost

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 144 · function

```
FAnsiStringView UE::IoStore::FOnDemandHostGroup::PrimaryHost() const
```

AST · строки 144–153

```
146 Если (Impl->PrimaryIndex != INDEX_NONE)
148   Вызывает check(Impl->PrimaryIndex >= 0 && Impl->PrimaryIndex < Impl->HostUrls.Num())
149   Возвращает Impl->HostUrls[Impl->PrimaryIndex]
152 Возвращает FAnsiStringView()
```

<a id="sym-1425962"></a>

## UE::IoStore::FOnDemandHostGroup::PrimaryHostIndex

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 155 · function

```
int32 UE::IoStore::FOnDemandHostGroup::PrimaryHostIndex() const
```

AST · строки 155–158

```
157 Возвращает Impl->PrimaryIndex
```

<a id="sym-1425963"></a>

## UE::IoStore::FOnDemandHostGroup::IsEmpty

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 160 · function

```
bool UE::IoStore::FOnDemandHostGroup::IsEmpty() const
```

Возвращает результат Impl->HostUrls.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает Impl->HostUrls.IsEmpty()
```

<a id="sym-1425964"></a>

## UE::IoStore::FOnDemandHostGroup::Create

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 165 · function

```
TIoStatusOr<FOnDemandHostGroup> UE::IoStore::FOnDemandHostGroup::Create(FStringView Url)
```

AST · строки 165–169

```
167 Объявляет — FAnsiString AnsiUrl(StringCast<ANSICHAR>(Url.GetData(), Url.Len()));
168 Возвращает Create(MakeConstArrayView(&AnsiUrl, 1))
```

<a id="sym-1425965"></a>

## UE::IoStore::FOnDemandHostGroup::Create

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 171 · function

```
TIoStatusOr<FOnDemandHostGroup> UE::IoStore::FOnDemandHostGroup::Create(TConstArrayView<FAnsiString> Urls)
```

AST · строки 171–222

```
173 Если (Urls.IsEmpty())
175   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("No URLs specified"))
178 Объявляет — FSharedImpl Impl = MakeShared<FImpl>();
179 Объявляет — FString Reason;
181 Цикл — for( int32 Index = 0; Index < Urls.Num(); ++Index)
183   Объявляет — FAnsiStringView Url = Urls[Index];
185   Если (Url.EndsWith('/'))
187     Вызывает Url.RemoveSuffix(1)
190   Если (Private::ValidateUrl(Url, Reason) == false)
192     Возвращает FIoStatus(EIoErrorCode::InvalidParameter, Reason)
195   Ветка препроцессора — #if !UE_BUILD_SHIPPING
196     Если (Private::ShouldSkipUrl(Url))
198       Если (!Impl->HostUrls.IsEmpty() || Urls.Num() - Index > 1)
200         Вызывает UE_LOGFMT(LogIas, Log, "Skipping development CDN '{Url}' when creating HostGroup", Url)
201         Переходит к следующей итерации — continue;
203       Иначе
205         Вызывает UE_LOGFMT(LogIas, Warning, "Cannot skip development CDN '{Url}' as it is the last possible url to create the HostGroup", Url)
210   Вызывает Impl->HostUrls.Emplace(Url)
213 Если (Impl->HostUrls.IsEmpty())
216   Записывает в Impl->PrimaryIndex значение -1
217   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Alls URLs were filtered out"))
220 Записывает в Impl->PrimaryIndex значение 0
221 Возвращает FOnDemandHostGroup(MoveTemp(Impl))
```

<a id="sym-1425966"></a>

## UE::IoStore::FOnDemandHostGroup::Create

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHostGroup.cpp, строка 224 · function

```
TIoStatusOr<FOnDemandHostGroup> UE::IoStore::FOnDemandHostGroup::Create(TConstArrayView<FString> Urls)
```

AST · строки 224–233

```
226 Объявляет — TArray<FAnsiString> ConvertedUrls;
227 Перебор — for (const FString& Url : Urls)
229   Вызывает ConvertedUrls.Emplace(FAnsiString(Url))
232 Возвращает Create(ConvertedUrls)
```

<a id="sym-1425967"></a>

## UE::IoStore::FOnDemandHttpStats::FOnDemandHttpStats

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHttpStats.cpp, строка 12 · prototype

```
UE::IoStore::FOnDemandHttpStats::FOnDemandHttpStats()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1425968"></a>

## UE::IoStore::FOnDemandHttpStats::~FOnDemandHttpStats

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHttpStats.cpp, строка 13 · prototype

```
UE::IoStore::FOnDemandHttpStats::~FOnDemandHttpStats()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1425969"></a>

## UE::IoStore::FOnDemandHttpStats::GetRecvKiBps

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHttpStats.cpp, строка 15 · function

```
uint32 UE::IoStore::FOnDemandHttpStats::GetRecvKiBps() const
```

AST · строки 15–18

```
17 Возвращает Internal.IsValid() ? Internal->GetRecvKiBps() : 0
```

<a id="sym-1425970"></a>

## UE::IoStore::FOnDemandHttpStats::GetRecvKiBps

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHttpStats.cpp, строка 20 · function

```
void UE::IoStore::FOnDemandHttpStats::GetRecvKiBps(uint32 (& Out)[SAMPLE_COUNT]) const
```

AST · строки 20–26

```
22 Если (Internal.IsValid())
24   Вызывает Internal->GetRecvKiBps(Out)
```

<a id="sym-1425971"></a>

## UE::IoStore::FOnDemandHttpStats::GetTotalRecvKiB

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHttpStats.cpp, строка 28 · function

```
uint32 UE::IoStore::FOnDemandHttpStats::GetTotalRecvKiB() const
```

AST · строки 28–31

```
30 Возвращает Internal.IsValid() ? Internal->GetTotalRecvKiB() : 0
```

<a id="sym-1425972"></a>

## UE::IoStore::FOnDemandHttpStats::GetTimeToFirstByteMs

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandHttpStats.cpp, строка 33 · function

```
uint32 UE::IoStore::FOnDemandHttpStats::GetTimeToFirstByteMs() const
```

AST · строки 33–36

```
35 Возвращает Internal.IsValid() ? Internal->GetTimeToFirstByteMs() : 0
```

<a id="sym-1425973"></a>

## UE::IoStore::CreateReaderFromPlatformPackage

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 26 · function

```
TUniquePtr<FArchive> UE::IoStore::CreateReaderFromPlatformPackage(const FString & RelPath)
```

AST · строки 26–47

```
28 Ветка препроцессора — #if PLATFORM_IOS
30   Объявляет — const FString AbsPath = FPaths::Combine(TEXT("~"), RelPath);
31   Ветка препроцессора — #else
32     Объявляет — const FString AbsPath = FPaths::Combine(FGenericPlatformMisc::RootDir(), RelPath);
34 Если (TUniquePtr<IFileHandle> File(IPlatformFile::GetPlatformPhysical().OpenRead(*AbsPath)); File.IsValid())
36   Ветка препроцессора — #if PLATFORM_ANDROID
39     Вызывает File->Seek(0)
41   Объявляет — const uint32 ReadBufferSize = 256 * 1024;
42   Объявляет — const int64 FileSize = File->Size();
43   Возвращает MakeUnique<FArchiveFileReaderGeneric>(File.Release(), *AbsPath, FileSize, ReadBufferSize)
46 Возвращает TUniquePtr<FArchive>()
```

<a id="sym-1425974"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 50 · function

```
FArchive & UE::IoStore::operator <<(FArchive & Ar,FTocMeta & Meta)
```

Границы Ctags · строки 50–56

```
52 Операция — Ar << Meta.EpochTimestamp
53 Операция — Ar << Meta.BuildVersion
54 Операция — Ar << Meta.TargetPlatform
55 Возвращает Ar
```

<a id="sym-1425975"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 58 · function

```
FCbWriter & UE::IoStore::operator <<(FCbWriter & Writer,const FTocMeta & Meta)
```

Границы Ctags · строки 58–67

```
60 Вызывает Writer.BeginObject()
61 Вызывает Writer.AddInteger(UTF8TEXTVIEW("EpochTimestamp"), Meta.EpochTimestamp)
62 Вызывает Writer.AddString(UTF8TEXTVIEW("BuildVersion"), Meta.BuildVersion)
63 Вызывает Writer.AddString(UTF8TEXTVIEW("TargetPlatform"), Meta.TargetPlatform)
64 Вызывает Writer.EndObject()
66 Возвращает Writer
```

<a id="sym-1425976"></a>

## UE::IoStore::LoadFromCompactBinary

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 69 · function

```
bool UE::IoStore::LoadFromCompactBinary(FCbFieldView Field,FTocMeta & OutMeta)
```

AST · строки 69–80

```
71 Если (FCbObjectView Obj = Field.AsObjectView())
73   Записывает в OutMeta.EpochTimestamp значение Obj["EpochTimestamp"].AsInt64()
74   Записывает в OutMeta.BuildVersion значение FString(Obj["BuildVersion"].AsString())
75   Записывает в OutMeta.TargetPlatform значение FString(Obj["TargetPlatform"].AsString())
76   Возвращает true
79 Возвращает false
```

<a id="sym-1425977"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 83 · function

```
FArchive & UE::IoStore::operator <<(FArchive & Ar,FOnDemandTocHeader & Header)
```

Границы Ctags · строки 83–127

```
85 Если (Ar.IsLoading() && Ar.TotalSize() < sizeof(FOnDemandTocHeader))
87   Вызывает Ar.SetError()
88   Возвращает Ar
91 Операция — Ar << Header.Magic
92 Если (Header.Magic != FOnDemandTocHeader::ExpectedMagic)
94   Вызывает Ar.SetError()
95   Возвращает Ar
98 Операция — Ar << Header.Version
99 Если (static_cast<EOnDemandTocVersion>(Header.Version) == EOnDemandTocVersion::Invalid)
101   Вызывает Ar.SetError()
102   Возвращает Ar
105 Если (uint32(Header.Version) > uint32(EOnDemandTocVersion::Latest))
107   Вызывает Ar.SetError()
108   Возвращает Ar
111 Операция — Ar << Header.Flags
112 Операция — Ar << Header.BlockSize
113 Операция — Ar << Header.CompressionFormat
114 Операция — Ar << Header.ChunksDirectory
116 Если (Ar.IsSaving() || (Header.Version >= static_cast<uint32>(EOnDemandTocVersion::HostGroupName)))
118   Операция — Ar << Header.HostGroupName
121 Если (Ar.IsLoading() && (Header.Version < static_cast<uint32>(EOnDemandTocVersion::TocFlags)))
123   Записывает в Header.Flags значение 0
126 Возвращает Ar
```

<a id="sym-1425978"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 129 · function

```
FCbWriter & UE::IoStore::operator <<(FCbWriter & Writer,const FOnDemandTocHeader & Header)
```

Границы Ctags · строки 129–142

```
131 Вызывает Writer.BeginObject()
132 Вызывает Writer.AddInteger(UTF8TEXTVIEW("Magic"), Header.Magic)
133 Вызывает Writer.AddInteger(UTF8TEXTVIEW("Version"), Header.Version)
134 Вызывает Writer.AddInteger(UTF8TEXTVIEW("Flags"), Header.Flags)
135 Вызывает Writer.AddInteger(UTF8TEXTVIEW("BlockSize"), Header.BlockSize)
136 Вызывает Writer.AddString(UTF8TEXTVIEW("CompressionFormat"), Header.CompressionFormat)
137 Вызывает Writer.AddString(UTF8TEXTVIEW("ChunksDirectory"), Header.ChunksDirectory)
138 Вызывает Writer.AddString(UTF8TEXTVIEW("HostGroupName"), Header.HostGroupName)
139 Вызывает Writer.EndObject()
141 Возвращает Writer
```

<a id="sym-1425979"></a>

## UE::IoStore::LoadFromCompactBinary

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 144 · function

```
bool UE::IoStore::LoadFromCompactBinary(FCbFieldView Field,FOnDemandTocHeader & OutTocHeader)
```

AST · строки 144–161

```
146 Если (FCbObjectView Obj = Field.AsObjectView())
148   Записывает в OutTocHeader.Magic значение Obj["Magic"].AsUInt64()
149   Записывает в OutTocHeader.Version значение Obj["Version"].AsUInt32()
150   Записывает в OutTocHeader.Flags значение Obj["Flags"].AsUInt32()
151   Записывает в OutTocHeader.BlockSize значение Obj["BlockSize"].AsUInt32()
152   Записывает в OutTocHeader.CompressionFormat значение FString(Obj["CompressionFormat"].AsString())
153   Записывает в OutTocHeader.ChunksDirectory значение FString(Obj["ChunksDirectory"].AsString())
154   Записывает в OutTocHeader.HostGroupName значение FString(Obj["HostGroupName"].AsString())
156   Возвращает OutTocHeader.Magic == FOnDemandTocHeader::ExpectedMagic && static_cast<EOnDemandTocVersion>(OutTocHeader.Version) != EOnDemandTocVersion::Invalid
160 Возвращает false
```

<a id="sym-1425980"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 164 · function

```
FArchive & UE::IoStore::operator <<(FArchive & Ar,FOnDemandTocEntry & Entry)
```

Границы Ctags · строки 164–174

```
166 Операция — Ar << Entry.Hash
167 Операция — Ar << Entry.ChunkId
168 Операция — Ar << Entry.RawSize
169 Операция — Ar << Entry.EncodedSize
170 Операция — Ar << Entry.BlockOffset
171 Операция — Ar << Entry.BlockCount
173 Возвращает Ar
```

<a id="sym-1425981"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 176 · function

```
FCbWriter & UE::IoStore::operator <<(FCbWriter & Writer,const FOnDemandTocEntry & Entry)
```

Границы Ctags · строки 176–188

```
178 Вызывает Writer.BeginObject()
179 Вызывает Writer.AddHash(UTF8TEXTVIEW("Hash"), Entry.Hash)
180 Операция — Writer << UTF8TEXTVIEW("ChunkId") << Entry.ChunkId
181 Вызывает Writer.AddInteger(UTF8TEXTVIEW("RawSize"), Entry.RawSize)
182 Вызывает Writer.AddInteger(UTF8TEXTVIEW("EncodedSize"), Entry.EncodedSize)
183 Вызывает Writer.AddInteger(UTF8TEXTVIEW("BlockOffset"), Entry.BlockOffset)
184 Вызывает Writer.AddInteger(UTF8TEXTVIEW("BlockCount"), Entry.BlockCount)
185 Вызывает Writer.EndObject()
187 Возвращает Writer
```

<a id="sym-1425982"></a>

## UE::IoStore::LoadFromCompactBinary

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 190 · function

```
bool UE::IoStore::LoadFromCompactBinary(FCbFieldView Field,FOnDemandTocEntry & OutTocEntry)
```

AST · строки 190–212

```
192 Если (FCbObjectView Obj = Field.AsObjectView())
194   Если (!LoadFromCompactBinary(Obj["ChunkId"], OutTocEntry.ChunkId))
196     Возвращает false
199   Записывает в OutTocEntry.Hash значение Obj["Hash"].AsHash()
200   Записывает в OutTocEntry.RawSize значение Obj["RawSize"].AsUInt64(~uint64(0))
201   Записывает в OutTocEntry.EncodedSize значение Obj["EncodedSize"].AsUInt64(~uint64(0))
202   Записывает в OutTocEntry.BlockOffset значение Obj["BlockOffset"].AsUInt32(~uint32(0))
203   Записывает в OutTocEntry.BlockCount значение Obj["BlockCount"].AsUInt32()
205   Возвращает OutTocEntry.Hash != FIoHash::Zero && OutTocEntry.RawSize != ~uint64(0) && OutTocEntry.EncodedSize != ~uint64(0) && OutTocEntry.BlockOffset != ~uint32(0)
211 Возвращает false
```

<a id="sym-1425983"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 215 · function

```
FArchive & UE::IoStore::operator <<(FArchive & Ar,FOnDemandTocContainerEntry & ContainerEntry)
```

Границы Ctags · строки 215–253

```
217 Объявляет — EOnDemandTocVersion TocVersion = EOnDemandTocVersion::Latest;
219 Если (Ar.IsLoading())
221   Объявляет — const FCustomVersion* CustomVersion = Ar.GetCustomVersions().GetVersion(FOnDemandToc::VersionGuid);
222   Вызывает check(CustomVersion)
223   Записывает в TocVersion значение static_cast<EOnDemandTocVersion>(CustomVersion->Version)
225   Если (TocVersion >= EOnDemandTocVersion::ContainerId)
227     Операция — Ar << ContainerEntry.ContainerId
230 Иначе
232   Операция — Ar << ContainerEntry.ContainerId
235 Операция — Ar << ContainerEntry.ContainerName
236 Операция — Ar << ContainerEntry.EncryptionKeyGuid
237 Операция — Ar << ContainerEntry.Entries
238 Операция — Ar << ContainerEntry.BlockSizes
239 Операция — Ar << ContainerEntry.BlockHashes
240 Операция — Ar << ContainerEntry.UTocHash
242 Если (!Ar.IsLoading() || (TocVersion >= EOnDemandTocVersion::ContainerFlags))
244   Операция — Ar << ContainerEntry.ContainerFlags
247 Если (!Ar.IsLoading() || (TocVersion >= EOnDemandTocVersion::ContainerHeader))
249   Операция — Ar << ContainerEntry.Header
252 Возвращает Ar
```

<a id="sym-1425984"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 255 · function

```
FCbWriter & UE::IoStore::operator <<(FCbWriter & Writer,const FOnDemandTocContainerEntry & ContainerEntry)
```

Границы Ctags · строки 255–294

```
257 Вызывает Writer.BeginObject()
258 Операция — Writer << UTF8TEXTVIEW("Id") << ContainerEntry.ContainerId
259 Вызывает Writer.AddString(UTF8TEXTVIEW("Name"), ContainerEntry.ContainerName)
260 Вызывает Writer.AddString(UTF8TEXTVIEW("EncryptionKeyGuid"), ContainerEntry.EncryptionKeyGuid)
262 Вызывает Writer.BeginArray(UTF8TEXTVIEW("Entries"))
263 Перебор — for (const FOnDemandTocEntry& Entry : ContainerEntry.Entries)
265   Операция — Writer << Entry
267 Вызывает Writer.EndArray()
269 Вызывает Writer.BeginArray(UTF8TEXTVIEW("BlockSizes"))
270 Перебор — for (uint32 BlockSize : ContainerEntry.BlockSizes)
272   Операция — Writer << BlockSize
274 Вызывает Writer.EndArray()
276 Вызывает Writer.BeginArray(UTF8TEXTVIEW("BlockHashes"))
277 Перебор — for (uint32 BlockHash : ContainerEntry.BlockHashes)
279   Операция — Writer << BlockHash
281 Вызывает Writer.EndArray()
283 Если (!ContainerEntry.Header.IsEmpty())
285   Вызывает Writer.AddBinary(UTF8TEXTVIEW("Header"), ContainerEntry.Header.GetData(), ContainerEntry.Header.Num())
288 Вызывает Writer.AddHash(UTF8TEXTVIEW("UTocHash"), ContainerEntry.UTocHash)
289 Вызывает Writer.AddInteger(UTF8TEXTVIEW("ContainerFlags"), ContainerEntry.ContainerFlags)
291 Вызывает Writer.EndObject()
293 Возвращает Writer
```

<a id="sym-1425985"></a>

## UE::IoStore::LoadFromCompactBinary

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 296 · function

```
bool UE::IoStore::LoadFromCompactBinary(FCbFieldView Field,FOnDemandTocContainerEntry & OutContainer)
```

AST · строки 296–359

```
298 Если (FCbObjectView Obj = Field.AsObjectView())
300   Если (FCbFieldView Id = Obj[UTF8TEXTVIEW("Id")]; Id)
302     Вызывает LoadFromCompactBinary(Id, OutContainer.ContainerId)
305   Записывает в OutContainer.ContainerName значение FString(Obj[UTF8TEXTVIEW("Name")].AsString())
306   Записывает в OutContainer.EncryptionKeyGuid значение FString(Obj[UTF8TEXTVIEW("EncryptionKeyGuid")].AsString())
308   Объявляет — FCbArrayView Entries = Obj[UTF8TEXTVIEW("Entries")].AsArrayView();
309   Вызывает OutContainer.Entries.Reserve(int32(Entries.Num()))
310   Перебор — for (FCbFieldView ArrayField : Entries)
312     Если (!LoadFromCompactBinary(ArrayField, OutContainer.Entries.AddDefaulted_GetRef()))
314       Возвращает false
318   Объявляет — FCbArrayView BlockSizes = Obj[UTF8TEXTVIEW("BlockSizes")].AsArrayView();
319   Вызывает OutContainer.BlockSizes.Reserve(int32(BlockSizes.Num()))
320   Перебор — for (FCbFieldView ArrayField : BlockSizes)
322     Вызывает OutContainer.BlockSizes.Add(ArrayField.AsUInt32())
325   Объявляет — FCbArrayView BlockHashes = Obj[UTF8TEXTVIEW("BlockHashes")].AsArrayView();
326   Вызывает OutContainer.BlockHashes.Reserve(int32(BlockHashes.Num()))
327   Перебор — for (FCbFieldView ArrayField : BlockHashes)
329     Если (ArrayField.IsHash())
331       Объявляет — const FIoHash BlockHash = ArrayField.AsHash();
332       Вызывает OutContainer.BlockHashes.Add(*reinterpret_cast<const uint32*>(&BlockHash))
334     Иначе
336       Вызывает OutContainer.BlockHashes.Add(ArrayField.AsUInt32())
340   Объявляет — FMemoryView Header = Obj[UTF8TEXTVIEW("Header")].AsBinaryView();
341   Если (!Header.IsEmpty())
343     Записывает в OutContainer.Header значение MakeArrayView<const uint8>( reinterpret_cast<const uint8*>(Header.GetData()), IntCastChecked<int32>(Header.GetSize()))
348   Записывает в OutContainer.UTocHash значение Obj[UTF8TEXTVIEW("UTocHash")].AsHash()
350   Если (FCbFieldView Flags = Obj[UTF8TEXTVIEW("ContainerFlags")]; Flags)
352     Записывает в OutContainer.ContainerFlags значение Flags.AsInt8()
355   Возвращает true
358 Возвращает false
```

<a id="sym-1425986"></a>

## UE::IoStore::FOnDemandTocSentinel::IsValid

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 362 · function

```
bool UE::IoStore::FOnDemandTocSentinel::IsValid()
```

AST · строки 362–365

```
364 Возвращает FMemory::Memcmp(&Data, FOnDemandTocSentinel::SentinelImg, FOnDemandTocSentinel::SentinelSize) == 0
```

<a id="sym-1425987"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 367 · function

```
FArchive & UE::IoStore::operator <<(FArchive & Ar,FOnDemandTocSentinel & Sentinel)
```

Границы Ctags · строки 367–385

```
369 Если (Ar.IsSaving())
374   Объявляет — uint8 Output[FOnDemandTocSentinel::SentinelSize];
375   Вызывает FMemory::Memcpy(Output, FOnDemandTocSentinel::SentinelImg, FOnDemandTocSentinel::SentinelSize)
377   Вызывает Ar.Serialize(&Output, FOnDemandTocSentinel::SentinelSize)
379 Иначе
381   Вызывает Ar.Serialize(&Sentinel.Data, FOnDemandTocSentinel::SentinelSize)
384 Возвращает Ar
```

<a id="sym-1425988"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 388 · function

```
FArchive & UE::IoStore::operator <<(FArchive & Ar,FOnDemandTocAdditionalFile & AdditionalFile)
```

Границы Ctags · строки 388–394

```
390 Операция — Ar << AdditionalFile.Hash
391 Операция — Ar << AdditionalFile.Filename
392 Операция — Ar << AdditionalFile.FileSize
393 Возвращает Ar
```

<a id="sym-1425989"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 396 · function

```
FCbWriter & UE::IoStore::operator <<(FCbWriter & Writer,const FOnDemandTocAdditionalFile & AdditionalFile)
```

Границы Ctags · строки 396–405

```
398 Вызывает Writer.BeginObject()
399 Вызывает Writer.AddHash(UTF8TEXTVIEW("Hash"), AdditionalFile.Hash)
400 Вызывает Writer.AddString(UTF8TEXTVIEW("Filename"), AdditionalFile.Filename)
401 Вызывает Writer.AddInteger(UTF8TEXTVIEW("FileSize"), AdditionalFile.FileSize)
402 Вызывает Writer.EndObject()
404 Возвращает Writer
```

<a id="sym-1425990"></a>

## UE::IoStore::LoadFromCompactBinary

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 407 · function

```
bool UE::IoStore::LoadFromCompactBinary(FCbFieldView Field,FOnDemandTocAdditionalFile & AdditionalFile)
```

AST · строки 407–418

```
409 Если (FCbObjectView Obj = Field.AsObjectView())
411   Записывает в AdditionalFile.Hash значение Obj["Hash"].AsHash()
412   Записывает в AdditionalFile.Filename значение FString(Obj["Filename"].AsString())
413   Записывает в AdditionalFile.FileSize значение Obj["FileSize"].AsUInt64()
414   Возвращает true
417 Возвращает false
```

<a id="sym-1425991"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 421 · function

```
FArchive & UE::IoStore::operator <<(FArchive & Ar,FOnDemandTocTagSetPackageList & TagSet)
```

Границы Ctags · строки 421–426

```
423 Операция — Ar << TagSet.ContainerIndex
424 Операция — Ar << TagSet.PackageIndicies
425 Возвращает Ar
```

<a id="sym-1425992"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 428 · function

```
FCbWriter & UE::IoStore::operator <<(FCbWriter & Writer,const FOnDemandTocTagSetPackageList & TagSet)
```

Границы Ctags · строки 428–440

```
430 Вызывает Writer.BeginObject()
431 Вызывает Writer.AddInteger(UTF8TEXTVIEW("ContainerIndex"), TagSet.ContainerIndex)
432 Вызывает Writer.BeginArray(UTF8TEXTVIEW("PackageIndicies"))
433 Перебор — for (const uint32 Index : TagSet.PackageIndicies)
435   Операция — Writer << Index
437 Вызывает Writer.EndArray()
438 Вызывает Writer.EndObject()
439 Возвращает Writer
```

<a id="sym-1425993"></a>

## UE::IoStore::LoadFromCompactBinary

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 442 · function

```
bool UE::IoStore::LoadFromCompactBinary(FCbFieldView Field,FOnDemandTocTagSetPackageList & TagSet)
```

AST · строки 442–475

```
444 Если (FCbObjectView Obj = Field.AsObjectView())
446   Объявляет — FCbFieldView ContainerIndex = Obj["ContainerIndex"];
447   Записывает в TagSet.ContainerIndex значение ContainerIndex.AsUInt32()
448   Если (ContainerIndex.HasError())
450     Возвращает false
453   Объявляет — FCbFieldView PackageIndicies = Obj["PackageIndicies"];
454   Объявляет — FCbArrayView PackageIndiciesArray = PackageIndicies.AsArrayView();
455   Если (PackageIndicies.HasError())
457     Возвращает false
460   Вызывает TagSet.PackageIndicies.Reserve(int32(PackageIndiciesArray.Num()))
461   Перебор — for (FCbFieldView ArrayField : PackageIndiciesArray)
463     Объявляет — uint32 Index = ArrayField.AsUInt32();
464     Если (ArrayField.HasError())
466       Возвращает false
468     Вызывает TagSet.PackageIndicies.Emplace(Index)
471   Возвращает true
474 Возвращает false
```

<a id="sym-1425994"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 478 · function

```
FArchive & UE::IoStore::operator <<(FArchive & Ar,FOnDemandTocTagSet & TagSet)
```

Границы Ctags · строки 478–483

```
480 Операция — Ar << TagSet.Tag
481 Операция — Ar << TagSet.Packages
482 Возвращает Ar
```

<a id="sym-1425995"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 485 · function

```
FCbWriter & UE::IoStore::operator <<(FCbWriter & Writer,const FOnDemandTocTagSet & TagSet)
```

Границы Ctags · строки 485–497

```
487 Вызывает Writer.BeginObject()
488 Вызывает Writer.AddString(UTF8TEXTVIEW("Tag"), TagSet.Tag)
489 Вызывает Writer.BeginArray(UTF8TEXTVIEW("Packages"))
490 Перебор — for (const FOnDemandTocTagSetPackageList& PackageList : TagSet.Packages)
492   Операция — Writer << PackageList
494 Вызывает Writer.EndArray()
495 Вызывает Writer.EndObject()
496 Возвращает Writer
```

<a id="sym-1425996"></a>

## UE::IoStore::LoadFromCompactBinary

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 499 · function

```
bool UE::IoStore::LoadFromCompactBinary(FCbFieldView Field,FOnDemandTocTagSet & TagSet)
```

AST · строки 499–517

```
501 Если (FCbObjectView Obj = Field.AsObjectView())
503   Записывает в TagSet.Tag значение FString(Obj["Tag"].AsString())
504   Объявляет — FCbArrayView Packages = Obj["Packages"].AsArrayView();
505   Вызывает TagSet.Packages.Reserve(int32(Packages.Num()))
506   Перебор — for (FCbFieldView ArrayField : Packages)
508     Если (!LoadFromCompactBinary(ArrayField, TagSet.Packages.Emplace_GetRef()))
510       Возвращает false
513   Возвращает true
516 Возвращает false
```

<a id="sym-1425997"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 520 · function

```
FArchive & UE::IoStore::operator <<(FArchive & Ar,FOnDemandToc & Toc)
```

Границы Ctags · строки 520–547

```
522 Операция — Ar << Toc.Header
523 Если (Ar.IsError())
525   Возвращает Ar
528 Вызывает Ar.SetCustomVersion(Toc.VersionGuid, int32(Toc.Header.Version), TEXT("OnDemandToc"))
530 Если (uint32(Toc.Header.Version) >= uint32(EOnDemandTocVersion::Meta))
532   Операция — Ar << Toc.Meta
534 Операция — Ar << Toc.Containers
536 Если (uint32(Toc.Header.Version) >= uint32(EOnDemandTocVersion::AdditionalFiles))
538   Операция — Ar << Toc.AdditionalFiles
541 Если (uint32(Toc.Header.Version) >= uint32(EOnDemandTocVersion::TagSets))
543   Операция — Ar << Toc.TagSets
546 Возвращает Ar
```

<a id="sym-1425998"></a>

## UE::IoStore::operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 549 · function

```
FCbWriter & UE::IoStore::operator <<(FCbWriter & Writer,const FOnDemandToc & Toc)
```

Границы Ctags · строки 549–586

```
551 Вызывает Writer.BeginObject()
552 Операция — Writer << UTF8TEXTVIEW("Header") << Toc.Header
554 Операция — Writer << UTF8TEXTVIEW("Meta") << Toc.Meta
556 Вызывает Writer.BeginArray(UTF8TEXTVIEW("Containers"))
557 Перебор — for (const FOnDemandTocContainerEntry& Container : Toc.Containers)
559   Операция — Writer << Container
561 Вызывает Writer.EndArray()
563 Если (Toc.AdditionalFiles.Num() > 0)
565   Вызывает Writer.BeginArray(UTF8TEXTVIEW("Files"))
566   Перебор — for (const FOnDemandTocAdditionalFile& File : Toc.AdditionalFiles)
568     Операция — Writer << File
570   Вызывает Writer.EndArray()
573 Если (Toc.TagSets.Num() > 0)
575   Вызывает Writer.BeginArray(UTF8TEXTVIEW("TagSets"))
576   Перебор — for (const FOnDemandTocTagSet& TagSet : Toc.TagSets)
578     Операция — Writer << TagSet
580   Вызывает Writer.EndArray()
583 Вызывает Writer.EndObject()
585 Возвращает Writer
```

<a id="sym-1425999"></a>

## UE::IoStore::LoadFromCompactBinary

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 591 · function

```
bool UE::IoStore::LoadFromCompactBinary(FCbFieldView Field,FOnDemandToc & OutToc)
```

AST · строки 591–648

```
593 Если (FCbObjectView Obj = Field.AsObjectView())
595   Если (!LoadFromCompactBinary(Obj[UTF8TEXTVIEW("Header")], OutToc.Header))
597     Возвращает false
600   Если (uint32(OutToc.Header.Version) >= uint32(EOnDemandTocVersion::Meta))
602     Если (!LoadFromCompactBinary(Obj[UTF8TEXTVIEW("Meta")], OutToc.Meta))
604       Возвращает false
608   Объявляет — FCbArrayView Containers = Obj[UTF8TEXTVIEW("Containers")].AsArrayView();
609   Вызывает OutToc.Containers.Reserve(int32(Containers.Num()))
610   Перебор — for (FCbFieldView ArrayField : Containers)
612     Если (!LoadFromCompactBinary(ArrayField, OutToc.Containers.AddDefaulted_GetRef()))
614       Возвращает false
618   Если (uint32(OutToc.Header.Version) >= uint32(EOnDemandTocVersion::AdditionalFiles))
620     Объявляет — FCbArrayView Files = Obj["Files"].AsArrayView();
621     Вызывает OutToc.AdditionalFiles.Reserve(int32(Files.Num()))
622     Перебор — for (FCbFieldView ArrayField : Files)
624       Если (!LoadFromCompactBinary(ArrayField, OutToc.AdditionalFiles.AddDefaulted_GetRef()))
626         Возвращает false
631   Если (uint32(OutToc.Header.Version) >= uint32(EOnDemandTocVersion::TagSets))
633     Объявляет — FCbArrayView TagSets = Obj[UTF8TEXTVIEW("TagSets")].AsArrayView();
634     Вызывает OutToc.TagSets.Reserve(int32(TagSets.Num()))
635     Перебор — for (FCbFieldView ArrayField : TagSets)
637       Если (!LoadFromCompactBinary(ArrayField, OutToc.TagSets.AddDefaulted_GetRef()))
639         Возвращает false
644   Возвращает true
647 Возвращает false
```

<a id="sym-1426000"></a>

## UE::IoStore::FOnDemandToc::LoadFromFile

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 650 · function

```
TIoStatusOr<FOnDemandToc> UE::IoStore::FOnDemandToc::LoadFromFile(const FString & FilePath,bool bValidate)
```

AST · строки 650–702

```
652 Объявляет — TUniquePtr<FArchive> Ar;
653 Если (FPathViews::IsRelativePath(FilePath) && FPlatformMisc::FileExistsInPlatformPackage(FilePath))
655   Записывает в Ar значение CreateReaderFromPlatformPackage(FilePath)
658 Если (Ar.IsValid() == false)
660   Вызывает Ar.Reset(IFileManager::Get().CreateFileReader(*FilePath))
663 Если (Ar.IsValid() == false)
665   Объявляет — FIoStatus Status = FIoStatusBuilder(EIoErrorCode::FileNotOpen) << TEXT("Failed to open '") << FilePath << TEXT("'");
666   Возвращает Status
669 Если (bValidate)
671   Объявляет — const int64 SentinelPos = Ar->TotalSize() - FOnDemandTocSentinel::SentinelSize;
673   Если (SentinelPos < 0)
675     Объявляет — FIoStatus Status = FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("Unexpected file size");
676     Возвращает Status
679   Вызывает Ar->Seek(SentinelPos)
681   Объявляет — FOnDemandTocSentinel Sentinel;
682   Операция — *Ar << Sentinel
684   Если (!Sentinel.IsValid())
686     Возвращает FIoStatus(EIoErrorCode::CorruptToc)
689   Вызывает Ar->Seek(0)
692 Объявляет — FOnDemandToc Toc;
693 Операция — *Ar << Toc
695 Если (Ar->IsError() || Ar->IsCriticalError())
697   Объявляет — FIoStatus Status = FIoStatusBuilder(EIoErrorCode::FileNotOpen) << TEXT("Failed to serialize TOC file");
698   Возвращает Status
701 Возвращает Toc
```

