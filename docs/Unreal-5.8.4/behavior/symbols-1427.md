# Записи 1426001–1427000

[По модулям](README.md) · [Предыдущий том](symbols-1426.md) · [Следующий том](symbols-1428.md)

<a id="sym-1426001"></a>

## operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 707 · function

```
FStringBuilderBase & operator <<(FStringBuilderBase & Sb,UE::IoStore::EOnDemandTocFlags TocFlags)
```

Границы Ctags · строки 707–742

```
709 Объявляет — using namespace UE::IoStore;
711 Объявляет — static const TCHAR* FlagText[] { TEXT("None"), TEXT("InstallOnDemand"), TEXT("StreamOnDemand"), };
718 Если (TocFlags == EOnDemandTocFlags::None)
720   Операция — Sb << FlagText[0]
721   Возвращает Sb
724 Объявляет — constexpr uint32 BitCount = 1 + FMath::CountTrailingZeros( static_cast<std::underlying_type_t<EOnDemandTocFlags>>(EOnDemandTocFlags::Last));
726 Операция — static_assert(UE_ARRAY_COUNT(FlagText) == BitCount + 1, "Please update flag text list");
728 Цикл — for (int32 Idx = 0; Idx < BitCount; ++Idx)
730   Объявляет — const EOnDemandTocFlags FlagToTest = static_cast<EOnDemandTocFlags>(1 << Idx);
731   Если (EnumHasAnyFlags(TocFlags, FlagToTest))
733     Если (Sb.Len())
735       Операция — Sb << TEXT("|")
737     Операция — Sb << FlagText[Idx + 1]
741 Возвращает Sb
```

<a id="sym-1426002"></a>

## LexToString

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/OnDemandToc.cpp, строка 744 · function

```
FString LexToString(UE::IoStore::EOnDemandTocFlags TocFlags)
```

AST · строки 744–749

```
746 Объявляет — TStringBuilder<128> Sb;
747 Операция — Sb << TocFlags
748 Возвращает FString::ConstructFromPtrSize(Sb.ToString(), Sb.Len())
```

<a id="sym-1426003"></a>

## UE::IoStore::Serialization::SerializeArrayData

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 28 · function

```
FArchive & UE::IoStore::Serialization::SerializeArrayData(FArchive & Ar,const TArray<T> & Array)
```

Границы Ctags · строки 28–32

```
30 Вызывает Ar.Serialize((void*)Array.GetData(), Array.GetTypeSize() * Array.Num())
31 Возвращает Ar
```

<a id="sym-1426004"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::FOnDemandTocStorage

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 35 · function

```
UE::IoStore::Serialization::FOnDemandTocStorage::FOnDemandTocStorage()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1426005"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::FOnDemandTocStorage

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 39 · function

```
UE::IoStore::Serialization::FOnDemandTocStorage::FOnDemandTocStorage(FIoBuffer InHeaderData,FIoBuffer InContainerData)
```

AST · строки 39–45

```
42 Инициализирует — : HeaderData(InHeaderData)
44 Вызывает ContainerData.Emplace<FMemoryStorage>(FMemoryStorage{ .Buffer = InContainerData })
```

<a id="sym-1426006"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::FOnDemandTocStorage

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 47 · function

```
UE::IoStore::Serialization::FOnDemandTocStorage::FOnDemandTocStorage(FIoBuffer InHeaderData,TUniquePtr<IMappedFileHandle> && File,TUniquePtr<IMappedFileRegion> && Region)
```

AST · строки 47–58

```
51 Инициализирует — : HeaderData(InHeaderData)
53 Вызывает ContainerData.Emplace<FMappedFileStorage>(FMappedFileStorage { .MappedFile = MoveTemp(File), .MappedRegion = MoveTemp(Region) })
```

<a id="sym-1426007"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::FOnDemandTocStorage

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 60 · function

```
UE::IoStore::Serialization::FOnDemandTocStorage::FOnDemandTocStorage(FOnDemandTocStorage && Other)
```

AST · строки 60–64

```
61 Инициализирует — : HeaderData(MoveTemp(Other.HeaderData)) , ContainerData(MoveTemp(Other.ContainerData))
63 Пустое тело функции.
```

<a id="sym-1426008"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::~FOnDemandTocStorage

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 66 · function

```
UE::IoStore::Serialization::FOnDemandTocStorage::~FOnDemandTocStorage()
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-1426009"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 70 · function

```
FOnDemandTocStorage & UE::IoStore::Serialization::FOnDemandTocStorage::operator =(FOnDemandTocStorage && Other)
```

Границы Ctags · строки 70–75

```
72 Записывает в HeaderData значение MoveTemp(Other.HeaderData)
73 Записывает в ContainerData значение MoveTemp(Other.ContainerData)
74 Возвращает *this
```

<a id="sym-1426010"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::GetView

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 77 · function

```
FMemoryView UE::IoStore::Serialization::FOnDemandTocStorage::GetView() const
```

AST · строки 77–89

```
79 Если (const FMemoryStorage* MemoryStorage = ContainerData.TryGet<FMemoryStorage>())
81   Возвращает MemoryStorage->Buffer.GetView()
83 Иначе
83   Если (const FMappedFileStorage* FileStorage = ContainerData.TryGet<FMappedFileStorage>())
85     Возвращает MakeMemoryView(FileStorage->MappedRegion->GetMappedPtr(), FileStorage->MappedRegion->GetMappedSize())
88 Возвращает FMemoryView()
```

<a id="sym-1426011"></a>

## UE::IoStore::Serialization::FOnDemandTocStorage::StorageType

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 91 · function

```
FOnDemandTocStorageType UE::IoStore::Serialization::FOnDemandTocStorage::StorageType() const
```

AST · строки 91–103

```
93 Если (ContainerData.IsType<FMappedFileStorage>())
95   Возвращает FOnDemandTocStorageType::MemoryMapped
97 Иначе
97   Если (ContainerData.IsType<FMemoryStorage>())
99     Возвращает FOnDemandTocStorageType::Memory
102 Возвращает FOnDemandTocStorageType::Invalid
```

<a id="sym-1426012"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::IsEmpty

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 144 · function

```
bool UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::IsEmpty() const
```

Возвращает результат Containers.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает Containers.IsEmpty()
```

<a id="sym-1426013"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::SetMetadata

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 149 · function

```
void UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::SetMetadata(const FString & BuildVersion,const FString & TargetPlatform)
```

AST · строки 149–153

```
151 Записывает в Metadata.BuildVersion значение BuildVersion
152 Записывает в Metadata.TargetPlatform значение TargetPlatform
```

<a id="sym-1426014"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::SetHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 155 · function

```
void UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::SetHostGroup(const FString & HostGroupName)
```

Выполняет присваивание Metadata.HostGroupName из HostGroupName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–158

```
157 Записывает в Metadata.HostGroupName значение HostGroupName
```

<a id="sym-1426015"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::SetChunksDirectory

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 160 · function

```
void UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::SetChunksDirectory(const FString & ChunksDirectory)
```

Выполняет присваивание Metadata.ChunksDirectory из ChunksDirectory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–163

```
162 Записывает в Metadata.ChunksDirectory значение ChunksDirectory
```

<a id="sym-1426016"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::BeginContainer

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 165 · function

```
void UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::BeginContainer(const FString & ContainerName,const FIoContainerId & ContainerId,const FIoHash & UTocHash,const FGuid & EncryptionKeyGuid,uint32 CompressionBlockSize,uint32 FileContainerFlags,EOnDemandContainerEntryFlags ContainerFlags,FIoBuffer ContainerHeader)
```

AST · строки 165–187

```
175 Вызывает check(CurrentContainer == nullptr)
176 Объявляет — const int32 Idx = Containers.Add();
177 Записывает в CurrentContainer значение &Containers[Idx]
179 Записывает в CurrentContainer->UTocHash значение UTocHash
180 Записывает в CurrentContainer->EncryptionKeyGuid значение EncryptionKeyGuid
181 Записывает в CurrentContainer->Header значение ContainerHeader
182 Записывает в CurrentContainer->Name значение ContainerName
183 Записывает в CurrentContainer->Id значение ContainerId
184 Записывает в CurrentContainer->CompressionBlockSize значение CompressionBlockSize
185 Записывает в CurrentContainer->FileContainerFlags значение FileContainerFlags
186 Записывает в CurrentContainer->ContainerFlags значение ContainerFlags
```

<a id="sym-1426017"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::BeginPartition

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 189 · function

```
int32 UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::BeginPartition()
```

AST · строки 189–199

```
191 Вызывает check(CurrentContainer != nullptr)
192 Вызывает check(CurrentContainer->PartitionAr.IsValid() == false)
193 Вызывает check(CurrentContainer->CurrentPartition == INDEX_NONE)
194 Записывает в CurrentContainer->CurrentPartition значение CurrentContainer->Partitions.Num()
195 Вызывает CurrentContainer->Partitions.AddDefaulted()
196 Записывает в CurrentContainer->PartitionAr значение MakeUnique<FLargeMemoryWriter>()
198 Возвращает CurrentContainer->CurrentPartition
```

<a id="sym-1426018"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::AddChunk

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 201 · function

```
uint64 UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::AddChunk(int32 Partition,const FIoChunkId & ChunkId,FIoBuffer EncodedChunk,TConstArrayView<uint32> BlockSizes,TConstArrayView<FIoBlockHash> BlockHashes,uint64 RawChunkSize)
```

AST · строки 201–242

```
209 Объявляет — using namespace V2;
210 Вызывает check(CurrentContainer != nullptr)
211 Вызывает check(CurrentContainer->PartitionAr.IsValid())
212 Вызывает check(BlockSizes.Num() == BlockHashes.Num())
213 Вызывает check(ChunkId.IsValid())
215 Объявляет — FArchive& Ar = *CurrentContainer->PartitionAr;
217 Вызывает CurrentContainer->ChunkIds.Add(ChunkId)
219 Объявляет — FOnDemandChunkEntry& ChunkEntry = CurrentContainer->ChunkEntries.AddDefaulted_GetRef();
220 Записывает в ChunkEntry.Hash значение FOnDemandChunkHash::HashBuffer(EncodedChunk.GetView())
221 Записывает в ChunkEntry.PartitionIndex значение uint32(CurrentContainer->CurrentPartition)
222 Записывает в ChunkEntry.PartitionOffset значение uint32(Ar.Tell())
223 Записывает в ChunkEntry.RawSize значение uint32(RawChunkSize)
224 Записывает в ChunkEntry.EncodedSize значение uint32(EncodedChunk.GetSize())
227 Объявляет — const int32 BlockCount = BlockSizes.Num();
228 Если (BlockCount == 1)
230   Записывает в ChunkEntry.BlockInfo значение FOnDemandChunkBlockInfo::FromSizeAndHash(BlockSizes[0], BlockHashes[0])
232 Иначе
234   Объявляет — const int32 BlocksOffset = CurrentContainer->BlockSizes.Num();
235   Записывает в ChunkEntry.BlockInfo значение FOnDemandChunkBlockInfo::FromOffsetAndCount(BlocksOffset, BlockCount)
236   Вызывает CurrentContainer->BlockSizes.Append(BlockSizes)
237   Вызывает CurrentContainer->BlockHashes.Append(BlockHashes)
240 Вызывает Ar.Serialize(EncodedChunk.GetData(), EncodedChunk.GetSize())
241 Возвращает uint64(Ar.TotalSize())
```

<a id="sym-1426019"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::AddTagSet

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 244 · function

```
void UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::AddTagSet(FStringView Tag,TConstArrayView<uint32> PackageIndices)
```

AST · строки 244–256

```
246 Вызывает check(CurrentContainer != nullptr)
247 Вызывает check(!Tag.IsEmpty())
248 Вызывает check(!PackageIndices.IsEmpty())
250 Объявляет — FOnDemandTagSetEntry& Entry = CurrentContainer->TagSets.AddDefaulted_GetRef();
251 Записывает в Entry.Tag значение WriteString(Tag)
252 Записывает в Entry.Count значение uint32(PackageIndices.Num())
253 Записывает в Entry.Offset значение uint32(CurrentContainer->TagSetIndices.Num())
255 Вызывает CurrentContainer->TagSetIndices.Append(PackageIndices)
```

<a id="sym-1426020"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::EndPartition

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 258 · function

```
FIoBuffer UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::EndPartition(int32 Partition,FIoHash & OutHash)
```

AST · строки 258–277

```
260 Вызывает check(CurrentContainer != nullptr)
261 Вызывает check(CurrentContainer->PartitionAr.IsValid())
263 Объявляет — FLargeMemoryWriter& Ar = *CurrentContainer->PartitionAr;
264 Объявляет — const uint64 PartitionSize = Ar.TotalSize();
266 Объявляет — FOnDemandPartitionEntry& PartitionEntry = CurrentContainer->Partitions[Partition];
267 Объявляет — FIoBuffer OutPartition(FIoBuffer::AssumeOwnership, Ar.ReleaseOwnership(), PartitionSize);
269 Записывает в PartitionEntry.Hash значение FIoHash::HashBuffer(OutPartition.GetView())
270 Записывает в PartitionEntry.Size значение uint32(OutPartition.GetSize())
271 Записывает в OutHash значение PartitionEntry.Hash
273 Вызывает CurrentContainer->PartitionAr.Reset()
274 Записывает в CurrentContainer->CurrentPartition значение INDEX_NONE
276 Возвращает OutPartition
```

<a id="sym-1426021"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::EndContainer

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 279 · function

```
void UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::EndContainer(FName CompressionFormat)
```

AST · строки 279–284

```
281 Вызывает check(CurrentContainer != nullptr)
282 Записывает в CurrentContainer->CompressionFormat значение CompressionFormat
283 Записывает в CurrentContainer значение nullptr
```

<a id="sym-1426022"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::Write

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 286 · function

```
TIoStatusOr<uint64> UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::Write(FArchive & Ar)
```

AST · строки 286–400

```
288 Объявляет — using namespace UE::IoStore::Serialization::V2;
290 Если (Containers.IsEmpty())
292   Возвращает FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("No container(s) to serialize")
296 Объявляет — FName CompressionFormat = NAME_None;
297 Объявляет — TArray<FOnDemandContainerEntry> ContainerEntries;
298 Объявляет — FLargeMemoryWriter ContainerDataAr;
299 Объявляет — const int64 ArStart = Ar.Tell();
301 Перебор — for (int32 ContainerIndex = 0; const FContainer& Container : Containers)
303   Вызывает check(Container.ChunkIds.Num() == Container.ChunkEntries.Num())
305   Объявляет — TArray<int32> EntryIndices;
306   Вызывает EntryIndices.Reserve(Container.ChunkIds.Num())
307   Цикл — for (int32 Idx = 0; Idx < Container.ChunkIds.Num(); ++Idx)
309     Вызывает EntryIndices.Add(Idx)
312   Вызывает EntryIndices.Sort([&Container](int32 LHS, int32 RHS) { return Container.ChunkIds[LHS] < Container.ChunkIds[RHS]; })
317   Объявляет — TArray<FIoChunkId> SortedChunkIds;
318   Объявляет — TArray<FOnDemandChunkEntry> SortedChunkEntries;
319   Объявляет — const TArray<uint32>& BlockSizes = Container.BlockSizes;
320   Объявляет — const TArray<FIoBlockHash>& BlockHashes = Container.BlockHashes;
322   Вызывает SortedChunkIds.Reserve(Container.ChunkIds.Num())
323   Вызывает SortedChunkEntries.Reserve(Container.ChunkIds.Num())
324   Перебор — for (int32 Idx : EntryIndices)
326     Вызывает check(Container.ChunkIds[Idx].IsValid())
327     Вызывает SortedChunkIds.Add(Container.ChunkIds[Idx])
328     Вызывает SortedChunkEntries.Add(Container.ChunkEntries[Idx])
331   Объявляет — FOnDemandContainerEntry& ContainerEntry = ContainerEntries.AddDefaulted_GetRef();
332   Записывает в ContainerEntry.ContainerId значение Container.Id
333   Записывает в ContainerEntry.ContainerName значение WriteString(Container.Name)
334   Записывает в ContainerEntry.ContainerHeaderSize значение uint32(Container.Header.GetSize())
335   Записывает в ContainerEntry.EncryptionKeyGuid значение Container.EncryptionKeyGuid
336   Записывает в ContainerEntry.ChunkCount значение Container.ChunkIds.Num()
337   Записывает в ContainerEntry.BlockCount значение Container.BlockSizes.Num()
338   Записывает в ContainerEntry.BlockSize значение Container.CompressionBlockSize
339   Записывает в ContainerEntry.TagSetCount значение Container.TagSets.Num()
340   Записывает в ContainerEntry.TagSetIndicesCount значение Container.TagSetIndices.Num()
341   Записывает в ContainerEntry.UTocHash значение Container.UTocHash
342   Записывает в ContainerEntry.ContainerFlags значение uint32(Container.ContainerFlags)
343   Записывает в ContainerEntry.FileContainerFlags значение Container.FileContainerFlags
344   Записывает в ContainerEntry.PartitionCount значение uint32(Container.Partitions.Num())
346   Записывает в ContainerEntry.DataOffset значение IntCastChecked<uint32>(ContainerDataAr.Tell())
348   Вызывает SerializeArrayData(ContainerDataAr, Container.Partitions)
349   Вызывает SerializeArrayData(ContainerDataAr, SortedChunkIds)
350   Вызывает SerializeArrayData(ContainerDataAr, SortedChunkEntries)
351   Вызывает SerializeArrayData(ContainerDataAr, BlockSizes)
352   Вызывает SerializeArrayData(ContainerDataAr, BlockHashes)
353   Вызывает SerializeArrayData(ContainerDataAr, Container.TagSets)
354   Вызывает SerializeArrayData(ContainerDataAr, Container.TagSetIndices)
355   Вызывает ContainerDataAr.Serialize((void*)Container.Header.GetData(), Container.Header.GetSize())
357   Записывает в ContainerEntry.DataSize значение IntCastChecked<uint32>(ContainerDataAr.Tell()) - ContainerEntry.DataOffset
359   Если (Container.CompressionFormat != NAME_None)
361     Вызывает check(CompressionFormat == NAME_None || CompressionFormat == Container.CompressionFormat)
362     Если (CompressionFormat == NAME_None)
364       Записывает в CompressionFormat значение Container.CompressionFormat
369 Объявляет — V2::FOnDemandTocHeader Header;
370 Записывает в Header.EpochTimestamp значение FDateTime::Now().ToUnixTimestamp()
371 Записывает в Header.BuildVersion значение WriteString(Metadata.BuildVersion)
372 Записывает в Header.TargetPlatform значение WriteString(Metadata.TargetPlatform)
373 Записывает в Header.ChunksDirectory значение WriteString(Metadata.ChunksDirectory)
374 Записывает в Header.HostGroupName значение WriteString(Metadata.HostGroupName)
375 Записывает в Header.CompressionFormat значение WriteString(CompressionFormat.ToString())
376 Записывает в Header.ContainerCount значение Containers.Num()
377 Записывает в Header.StringTableLen значение StringTableLen
379 Вызывает Ar.Serialize(&Header, sizeof(FOnDemandTocHeader))
381 Объявляет — const int64 StringTableOffset = Ar.Tell();
382 Перебор — for (const FUtf8String& String : StringTable)
384   Вызывает Ar.Serialize((void*)*String, sizeof(UTF8CHAR) * String.Len())
386 Объявляет — const int64 StringTableSize = Ar.Tell() - StringTableOffset;
388 Если (sizeof(UTF8CHAR) * Header.StringTableLen != StringTableSize)
390   Возвращает FIoStatus(EIoErrorCode::WriteError, TEXT("Unexpected string table size"))
393 Вызывает Ar.Serialize((void*)ContainerEntries.GetData(), ContainerEntries.GetTypeSize() * ContainerEntries.Num())
394 Вызывает Ar.Serialize(ContainerDataAr.GetData(), ContainerDataAr.TotalSize())
396 Объявляет — FOnDemandTocFooter Footer;
397 Вызывает Ar.Serialize(&Footer, sizeof(FOnDemandTocFooter))
399 Возвращает uint64(Ar.Tell() - ArStart)
```

<a id="sym-1426023"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::Write::__anonf23b6fde0102

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 313 · function

```
UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::Write::__anonf23b6fde0102(int32 LHS, int32 RHS)
```

Лямбда AST · строки 313–315

```
312 Захват лямбды — [&Container]
314 Возвращает Container.ChunkIds[LHS] < Container.ChunkIds[RHS]
```

<a id="sym-1426024"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::WriteString

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 403 · function

```
FOnDemandStringEntry UE::IoStore::Serialization::FOnDemandTocWriter::FImpl::WriteString(const FStringView & String)
```

AST · строки 403–429

```
405 Если (String.IsEmpty())
407   Возвращает FOnDemandStringEntry{}
410 Объявляет — FUtf8String Utf8String(String);
411 Если (const FOnDemandStringEntry* ExistingEntry = StringToEntry.Find(Utf8String))
413   Возвращает *ExistingEntry
415 Иначе
417   Объявляет — const FOnDemandStringEntry NewEntry = FOnDemandStringEntry { .Offset = uint32(StringTableLen), .Len = uint32(Utf8String.Len()) };
423   Обновляет StringTableLen операцией += с Utf8String.Len()
424   Объявляет — const int32 Index = StringTable.AddElement(MoveTemp(Utf8String));
425   Вызывает StringToEntry.Add(StringTable[Index], NewEntry)
427   Возвращает NewEntry
```

<a id="sym-1426025"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::FOnDemandTocWriter

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 442 · function

```
UE::IoStore::Serialization::FOnDemandTocWriter::FOnDemandTocWriter()
```

AST · строки 442–445

```
443 Инициализирует — : Impl(MakeUnique<FImpl>())
444 Пустое тело функции.
```

<a id="sym-1426026"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::FOnDemandTocWriter

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 447 · function

```
UE::IoStore::Serialization::FOnDemandTocWriter::FOnDemandTocWriter(FOnDemandTocWriter && Other)
```

AST · строки 447–450

```
448 Инициализирует — : Impl(MoveTemp(Other.Impl))
449 Пустое тело функции.
```

<a id="sym-1426027"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::~FOnDemandTocWriter

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 452 · function

```
UE::IoStore::Serialization::FOnDemandTocWriter::~FOnDemandTocWriter()
```

AST · строки 452–454

```
453 Пустое тело функции.
```

<a id="sym-1426028"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 456 · function

```
FOnDemandTocWriter & UE::IoStore::Serialization::FOnDemandTocWriter::operator =(FOnDemandTocWriter && Other)
```

Границы Ctags · строки 456–460

```
458 Записывает в Impl значение MoveTemp(Other.Impl)
459 Возвращает *this
```

<a id="sym-1426029"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::IsEmpty

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 462 · function

```
bool UE::IoStore::Serialization::FOnDemandTocWriter::IsEmpty() const
```

AST · строки 462–465

```
464 Возвращает !Impl.IsValid() || Impl->IsEmpty()
```

<a id="sym-1426030"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::SetMetadata

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 467 · function

```
void UE::IoStore::Serialization::FOnDemandTocWriter::SetMetadata(const FString & BuildVersion,const FString & TargetPlatform)
```

AST · строки 467–471

```
469 Вызывает check(Impl.IsValid())
470 Вызывает Impl->SetMetadata(BuildVersion, TargetPlatform)
```

<a id="sym-1426031"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::SetHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 473 · function

```
void UE::IoStore::Serialization::FOnDemandTocWriter::SetHostGroup(const FString & HostGroupName)
```

AST · строки 473–477

```
475 Вызывает check(Impl.IsValid())
476 Вызывает Impl->SetHostGroup(HostGroupName)
```

<a id="sym-1426032"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::SetChunksDirectory

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 479 · function

```
void UE::IoStore::Serialization::FOnDemandTocWriter::SetChunksDirectory(const FString & ChunksDirectory)
```

AST · строки 479–483

```
481 Вызывает check(Impl.IsValid())
482 Вызывает Impl->SetChunksDirectory(ChunksDirectory)
```

<a id="sym-1426033"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::BeginContainer

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 485 · function

```
void UE::IoStore::Serialization::FOnDemandTocWriter::BeginContainer(const FString & ContainerName,const FIoContainerId & ContainerId,const FIoHash & UTocHash,const FGuid & EncryptionKeyGuid,uint32 CompressionBlockSize,uint32 FileContainerFlags,EOnDemandContainerEntryFlags ContainerFlags,FIoBuffer ContainerHeader)
```

AST · строки 485–505

```
495 Вызывает check(Impl.IsValid())
496 Вызывает Impl->BeginContainer( ContainerName, ContainerId, UTocHash, EncryptionKeyGuid, CompressionBlockSize, FileContainerFlags, ContainerFlags, ContainerHeader)
```

<a id="sym-1426034"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::BeginPartition

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 507 · function

```
int32 UE::IoStore::Serialization::FOnDemandTocWriter::BeginPartition()
```

AST · строки 507–511

```
509 Вызывает check(Impl.IsValid())
510 Возвращает Impl->BeginPartition()
```

<a id="sym-1426035"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::AddChunk

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 513 · function

```
uint64 UE::IoStore::Serialization::FOnDemandTocWriter::AddChunk(int32 Partition,const FIoChunkId & ChunkId,FIoBuffer EncodedChunk,TConstArrayView<uint32> BlockSizes,TConstArrayView<FIoBlockHash> BlockHashes,uint64 RawChunkSize)
```

AST · строки 513–524

```
521 Вызывает check(Partition >= 0)
522 Вызывает check(Impl.IsValid())
523 Возвращает Impl->AddChunk(Partition, ChunkId, EncodedChunk, BlockSizes, BlockHashes, RawChunkSize)
```

<a id="sym-1426036"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::AddTagSet

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 526 · function

```
void UE::IoStore::Serialization::FOnDemandTocWriter::AddTagSet(FStringView Tag,TConstArrayView<uint32> PackageIndices)
```

AST · строки 526–530

```
528 Вызывает check(Impl.IsValid())
529 Вызывает Impl->AddTagSet(Tag, PackageIndices)
```

<a id="sym-1426037"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::EndPartition

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 532 · function

```
FIoBuffer UE::IoStore::Serialization::FOnDemandTocWriter::EndPartition(int32 Partition,FIoHash & OutHash)
```

AST · строки 532–537

```
534 Вызывает check(Partition >= 0)
535 Вызывает check(Impl.IsValid())
536 Возвращает Impl->EndPartition(Partition, OutHash)
```

<a id="sym-1426038"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::EndContainer

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 539 · function

```
void UE::IoStore::Serialization::FOnDemandTocWriter::EndContainer(FName CompressionFormat)
```

AST · строки 539–543

```
541 Вызывает check(Impl.IsValid())
542 Вызывает Impl->EndContainer(CompressionFormat)
```

<a id="sym-1426039"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::Write

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 545 · function

```
TIoStatusOr<uint64> UE::IoStore::Serialization::FOnDemandTocWriter::Write(FArchive & Ar)
```

Возвращает результат Impl->Write с аргументами Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–548

```
547 Возвращает Impl->Write(Ar)
```

<a id="sym-1426040"></a>

## UE::IoStore::Serialization::FOnDemandTocWriter::Write

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 550 · function

```
TIoStatusOr<uint64> UE::IoStore::Serialization::FOnDemandTocWriter::Write(const FString & Filename)
```

AST · строки 550–560

```
552 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(*Filename));
553 Если (Ar.IsValid() == false)
555   Возвращает FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Failed to open '") << Filename << TEXT("'")
559 Возвращает Impl->Write(*Ar)
```

<a id="sym-1426041"></a>

## UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::FileContainerFlags

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 567 · function

```
EIoContainerFlags UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::FileContainerFlags() const
```

AST · строки 567–570

```
569 Возвращает static_cast<EIoContainerFlags>(ContainerEntry->FileContainerFlags)
```

<a id="sym-1426042"></a>

## UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::GetString

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 572 · function

```
FUtf8StringView UE::IoStore::Serialization::V1::FOnDemandContainerTocHeaderView::GetString(FOnDemandStringEntry StringEntry) const
```

Возвращает результат FUtf8StringView с аргументами StringTable + StringEntry.Offset, StringEntry.Len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–575

```
574 Возвращает FUtf8StringView(StringTable + StringEntry.Offset, StringEntry.Len)
```

<a id="sym-1426043"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::FOnDemandTocReader

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 578 · function

```
UE::IoStore::Serialization::V1::FOnDemandTocReader::FOnDemandTocReader(const FString & InFilename,FIoBuffer InBuffer)
```

AST · строки 578–586

```
579 Инициализирует — : Filename(InFilename) , Buffer(InBuffer)
582 Записывает в Header значение reinterpret_cast<const FOnDemandTocHeader*>(Buffer.GetData())
583 Записывает в StringTable значение reinterpret_cast<const UTF8CHAR*>(Header + 1)
584 Записывает в ContainerEntries значение MakeArrayView( reinterpret_cast<const FOnDemandContainerEntry*>(StringTable + Header->StringTableLen), Header->ContainerCount)
```

<a id="sym-1426044"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::GetString

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 588 · function

```
FUtf8StringView UE::IoStore::Serialization::V1::FOnDemandTocReader::GetString(FOnDemandStringEntry StringEntry) const
```

Возвращает результат FUtf8StringView с аргументами StringTable + StringEntry.Offset, StringEntry.Len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–591

```
590 Возвращает FUtf8StringView(StringTable + StringEntry.Offset, StringEntry.Len)
```

<a id="sym-1426045"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::ReadContainer

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 593 · function

```
TIoStatusOr<FOnDemandContainerTocView> UE::IoStore::Serialization::V1::FOnDemandTocReader::ReadContainer(const FOnDemandContainerEntry & Container,FOnDemandTocStorage & Storage,EOnDemandTocReaderOptions Options) const
```

AST · строки 593–713

```
598 Объявляет — const FOnDemandContainerEntry* Existing = Algo::FindByPredicate( ContainerEntries, [&Container](const FOnDemandContainerEntry& Entry) { return &Entry == &Container; });
601 Если (Existing == nullptr)
603   Возвращает FIoStatus(EIoErrorCode::NotFound)
606 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
608 Объявляет — const int64 ContainerDataOffset = sizeof(FOnDemandTocHeader) + (Header->StringTableLen * sizeof(UTF8CHAR)) + (Header->ContainerCount * sizeof(FOnDemandContainerEntry)) + Container.DataOffset;
613 Объявляет — const int64 ContainerDataSize = Container.DataSize - Container.ContainerHeaderSize;
614 Если (ContainerDataSize <= 0)
616   Возвращает FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("Unexpected container data size in '") << Filename << TEXT("'")
621 Объявляет — const bool bMemoryMap = FPlatformProperties::SupportsMemoryMappedFiles() && EnumHasAnyFlags(Options, EOnDemandTocReaderOptions::MemoryMap);
624 Если (bMemoryMap)
626   Объявляет — FOpenMappedResult OpenResult = Ipf.OpenMappedEx(*Filename);
627   Если (OpenResult.HasError() == false)
629     Объявляет — TUniquePtr<IMappedFileHandle> MappedFile = OpenResult.StealValue();
630     Объявляет — TUniquePtr<IMappedFileRegion> Region(MappedFile->MapRegion(ContainerDataOffset, ContainerDataSize));
632     Если (Region.IsValid())
634       Записывает в Storage значение FOnDemandTocStorage(Buffer, MoveTemp(MappedFile), MoveTemp(Region))
639 Объявляет — FFileOpenResult OpenResult = Ipf.OpenRead(*Filename, IPlatformFile::EOpenReadFlags::None);
640 Если (OpenResult.HasError())
642   Объявляет — FFileSystemError& Error = OpenResult.GetError();
643   Возвращает FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Failed to open '") << Filename << TEXT("' reason: ") << Error.GetMessage()
648 Объявляет — TUniquePtr<IFileHandle> FileHandle = OpenResult.StealValue();
649 Если (Storage.IsEmpty())
651   Если (FileHandle->Seek(ContainerDataOffset) == false)
653     Возвращает FIoStatusBuilder(EIoErrorCode::FileSeekFailed) << TEXT("Failed to seek to container data in '") << Filename << TEXT("'")
657   Объявляет — FIoBuffer ContainerData(ContainerDataSize);
658   Если (FileHandle->Read(ContainerData.GetData(), ContainerData.GetSize()) == false)
660     Возвращает FIoStatusBuilder(EIoErrorCode::ReadError) << TEXT("Failed to read container data in '") << Filename << TEXT("'")
664   Записывает в Storage значение FOnDemandTocStorage(Buffer, ContainerData)
667 Объявляет — const int64 ContainerHeaderOffset = ContainerDataOffset + ContainerDataSize;
668 Если (FileHandle->Seek(ContainerHeaderOffset) == false)
670   Возвращает FIoStatusBuilder(EIoErrorCode::FileSeekFailed) << TEXT("Failed to seek to container header in '") << Filename << TEXT("'")
675 Объявляет — FIoBuffer ContainerHeaderChunk(Container.ContainerHeaderSize);
676 Если (FileHandle->Read(ContainerHeaderChunk.GetData(), ContainerHeaderChunk.GetSize()) == false)
678   Возвращает FIoStatusBuilder(EIoErrorCode::ReadError) << TEXT("Failed to read container header in '") << Filename << TEXT("'")
682 Объявляет — FMemoryView ContainerData = Storage.GetView();
683 Объявляет — FOnDemandContainerTocView View;
684 Записывает в View.Header значение FOnDemandContainerTocHeaderView(Header, StringTable, &Container)
686 Записывает в View.ChunkIds значение MakeArrayView(reinterpret_cast<const FIoChunkId*>(ContainerData.GetData()), Container.ChunkCount)
687 Обновляет ContainerData операцией += с View.ChunkIds.NumBytes()
689 Записывает в View.ChunkEntries значение MakeArrayView(reinterpret_cast<const FOnDemandChunkEntry*>(ContainerData.GetData()), Container.ChunkCount)
690 Обновляет ContainerData операцией += с View.ChunkEntries.NumBytes()
692 Записывает в View.BlockSizes значение MakeArrayView(reinterpret_cast<const uint32*>(ContainerData.GetData()), Container.BlockCount)
693 Обновляет ContainerData операцией += с View.BlockSizes.NumBytes()
695 Записывает в View.BlockHashes значение MakeArrayView(reinterpret_cast<const FIoBlockHash*>(ContainerData.GetData()), Container.BlockCount)
696 Обновляет ContainerData операцией += с View.BlockHashes.NumBytes()
698 Записывает в View.TagSets значение MakeArrayView(reinterpret_cast<const FOnDemandTagSetEntry*>(ContainerData.GetData()), Container.TagSetCount)
699 Обновляет ContainerData операцией += с View.TagSets.NumBytes()
701 Записывает в View.TagSetIndices значение MakeArrayView(reinterpret_cast<const uint32*>(ContainerData.GetData()), Container.TagSetIndicesCount)
702 Обновляет ContainerData операцией += с View.TagSetIndices.NumBytes()
704 Если (ContainerData.IsEmpty() == false)
706   Возвращает FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("Unexpected container data size in '") << Filename << TEXT("'")
710 Записывает в View.ContainerHeaderChunk значение MoveTemp(ContainerHeaderChunk)
712 Возвращает View
```

<a id="sym-1426046"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::ReadContainer::__anonf23b6fde0202

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 599 · function

```
UE::IoStore::Serialization::V1::FOnDemandTocReader::ReadContainer::__anonf23b6fde0202(const FOnDemandContainerEntry& Entry)
```

Лямбда AST · строки 599–599

```
599 Захват лямбды — [&Container]
599 Возвращает &Entry == &Container
```

<a id="sym-1426047"></a>

## UE::IoStore::Serialization::V1::FOnDemandTocReader::Read

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 715 · function

```
TIoStatusOr<FOnDemandTocReader> UE::IoStore::Serialization::V1::FOnDemandTocReader::Read(const FString & Filename)
```

AST · строки 715–791

```
717 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
719 Объявляет — FFileOpenResult OpenResult = Ipf.OpenRead(*Filename, IPlatformFile::EOpenReadFlags::None);
720 Если (OpenResult.HasError())
722   Объявляет — FFileSystemError& Error = OpenResult.GetError();
723   Возвращает FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Failed to open '") << Filename << TEXT("' reason: ") << Error.GetMessage()
728 Объявляет — TUniquePtr<IFileHandle> FileHandle = OpenResult.StealValue();
730 Объявляет — FOnDemandTocHeader Header;
731 Если (FileHandle->Read(reinterpret_cast<uint8*>(&Header), sizeof(FOnDemandTocHeader)) == false)
733   Возвращает FIoStatusBuilder(EIoErrorCode::ReadError) << TEXT("Failed to read container TOC header from '") << Filename << TEXT("'")
737 Если (Header.Signature.IsValid() == false)
739   Возвращает FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("Invalid TOC signature found in '") << Filename << TEXT("'")
743 Если (Header.Version.IsValid() == false)
745   Возвращает FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("Invalid TOC version found in '") << Filename << TEXT("'")
749 Объявляет — const int64 TotalHeaderSize = int64(sizeof(FOnDemandTocHeader)) + int64((sizeof(UTF8CHAR) * Header.StringTableLen)) + int64((sizeof(FOnDemandContainerEntry) * Header.ContainerCount));
754 Если ((TotalHeaderSize < int64(sizeof(FOnDemandTocHeader))) || (TotalHeaderSize >= FileHandle->Size()))
756   Возвращает FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("TOC header size greater than file size in '") << Filename << TEXT("'")
760 Объявляет — FIoBuffer Buffer(TotalHeaderSize);
761 Объявляет — FMutableMemoryView BufferView = Buffer.GetMutableView();
762 Вызывает FMemory::Memcpy(BufferView.GetData(), &Header, sizeof(FOnDemandTocHeader))
763 Обновляет BufferView операцией += с sizeof(FOnDemandTocHeader)
765 Если (FileHandle->Read(reinterpret_cast<uint8*>(BufferView.GetData()), BufferView.GetSize()) == false)
767   Возвращает FIoStatusBuilder(EIoErrorCode::ReadError) << TEXT("Failed to read container TOC header from '") << Filename << TEXT("'")
771 Если (FileHandle->Seek(FileHandle->Size() - int64(sizeof(FOnDemandTocFooter))) == false)
773   Возвращает FIoStatusBuilder(EIoErrorCode::FileSeekFailed) << TEXT("Failed to seek to container TOC footer in '") << Filename << TEXT("'")
777 Объявляет — FOnDemandTocFooter Footer;
778 Если (FileHandle->Read(reinterpret_cast<uint8*>(&Footer), sizeof(FOnDemandTocFooter)) == false)
780   Возвращает FIoStatusBuilder(EIoErrorCode::ReadError) << TEXT("Failed to read container TOC footer from '") << Filename << TEXT("'")
784 Если (Footer.Signature.IsValid() == false)
786   Возвращает FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("Invalid TOC footer signature found in '") << Filename << TEXT("'")
790 Возвращает FOnDemandTocReader(Filename, Buffer)
```

<a id="sym-1426048"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::FOnDemandTocReader

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 799 · function

```
UE::IoStore::Serialization::V2::FOnDemandTocReader::FOnDemandTocReader(const FString & InFilename,FIoBuffer InBuffer)
```

AST · строки 799–807

```
800 Инициализирует — : Filename(InFilename) , Buffer(InBuffer)
803 Записывает в Header значение reinterpret_cast<const FOnDemandTocHeader*>(Buffer.GetData())
804 Записывает в StringTable значение reinterpret_cast<const UTF8CHAR*>(Header + 1)
805 Записывает в ContainerEntries значение MakeArrayView( reinterpret_cast<const FOnDemandContainerEntry*>(StringTable + Header->StringTableLen), Header->ContainerCount)
```

<a id="sym-1426049"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::GetString

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 809 · function

```
FUtf8StringView UE::IoStore::Serialization::V2::FOnDemandTocReader::GetString(FOnDemandStringEntry StringEntry) const
```

Возвращает результат FUtf8StringView с аргументами StringTable + StringEntry.Offset, StringEntry.Len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 809–812

```
811 Возвращает FUtf8StringView(StringTable + StringEntry.Offset, StringEntry.Len)
```

<a id="sym-1426050"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::ReadContainer

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 814 · function

```
TIoStatusOr<FOnDemandContainerTocView> UE::IoStore::Serialization::V2::FOnDemandTocReader::ReadContainer(const FOnDemandContainerEntry & Container,FOnDemandTocStorage & Storage,EOnDemandTocReaderOptions Options) const
```

AST · строки 814–937

```
819 Объявляет — const FOnDemandContainerEntry* Existing = Algo::FindByPredicate( ContainerEntries, [&Container](const FOnDemandContainerEntry& Entry) { return &Entry == &Container; });
822 Если (Existing == nullptr)
824   Возвращает FIoStatus(EIoErrorCode::NotFound)
827 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
829 Объявляет — const int64 ContainerDataOffset = sizeof(FOnDemandTocHeader) + (Header->StringTableLen * sizeof(UTF8CHAR)) + (Header->ContainerCount * sizeof(FOnDemandContainerEntry)) + Container.DataOffset;
834 Объявляет — const int64 ContainerDataSize = int64(Container.DataSize) - int64(Container.ContainerHeaderSize);
835 Если (ContainerDataSize <= 0)
837   Возвращает FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("Unexpected container data size in '") << Filename << TEXT("'")
842 Объявляет — const bool bMemoryMap = FPlatformProperties::SupportsMemoryMappedFiles() && EnumHasAnyFlags(Options, EOnDemandTocReaderOptions::MemoryMap);
845 Если (bMemoryMap)
847   Объявляет — FOpenMappedResult OpenResult = Ipf.OpenMappedEx(*Filename);
848   Если (OpenResult.HasError() == false)
850     Объявляет — TUniquePtr<IMappedFileHandle> MappedFile = OpenResult.StealValue();
851     Объявляет — TUniquePtr<IMappedFileRegion> Region(MappedFile->MapRegion(ContainerDataOffset, ContainerDataSize));
853     Если (Region.IsValid())
855       Записывает в Storage значение FOnDemandTocStorage(Buffer, MoveTemp(MappedFile), MoveTemp(Region))
860 Объявляет — FFileOpenResult OpenResult = Ipf.OpenRead(*Filename, IPlatformFile::EOpenReadFlags::None);
861 Если (OpenResult.HasError())
863   Объявляет — FFileSystemError& Error = OpenResult.GetError();
864   Возвращает FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Failed to open '") << Filename << TEXT("' reason: ") << Error.GetMessage()
869 Объявляет — TUniquePtr<IFileHandle> FileHandle = OpenResult.StealValue();
870 Если (Storage.IsEmpty())
872   Если (FileHandle->Seek(ContainerDataOffset) == false)
874     Возвращает FIoStatusBuilder(EIoErrorCode::FileSeekFailed) << TEXT("Failed to seek to container data in '") << Filename << TEXT("'")
878   Объявляет — FIoBuffer ContainerData(ContainerDataSize);
879   Если (FileHandle->Read(ContainerData.GetData(), ContainerData.GetSize()) == false)
881     Возвращает FIoStatusBuilder(EIoErrorCode::ReadError) << TEXT("Failed to read container data in '") << Filename << TEXT("'")
885   Записывает в Storage значение FOnDemandTocStorage(Buffer, ContainerData)
888 Объявляет — const int64 ContainerHeaderOffset = ContainerDataOffset + ContainerDataSize;
889 Если (FileHandle->Seek(ContainerHeaderOffset) == false)
891   Возвращает FIoStatusBuilder(EIoErrorCode::FileSeekFailed) << TEXT("Failed to seek to container header in '") << Filename << TEXT("'")
896 Объявляет — FIoBuffer ContainerHeaderChunk(Container.ContainerHeaderSize);
897 Если (FileHandle->Read(ContainerHeaderChunk.GetData(), ContainerHeaderChunk.GetSize()) == false)
899   Возвращает FIoStatusBuilder(EIoErrorCode::ReadError) << TEXT("Failed to read container header in '") << Filename << TEXT("'")
903 Объявляет — FMemoryView ContainerData = Storage.GetView();
904 Объявляет — FOnDemandContainerTocView View;
905 Записывает в View.Header значение FOnDemandContainerTocHeaderView(Header, StringTable, &Container)
907 Записывает в View.PartitionEntries значение MakeArrayView(reinterpret_cast<const FOnDemandPartitionEntry*>(ContainerData.GetData()), Container.PartitionCount)
908 Обновляет ContainerData операцией += с View.PartitionEntries.NumBytes()
910 Записывает в View.ChunkIds значение MakeArrayView(reinterpret_cast<const FIoChunkId*>(ContainerData.GetData()), Container.ChunkCount)
911 Обновляет ContainerData операцией += с View.ChunkIds.NumBytes()
913 Записывает в View.ChunkEntries значение MakeArrayView(reinterpret_cast<const FOnDemandChunkEntry*>(ContainerData.GetData()), Container.ChunkCount)
914 Обновляет ContainerData операцией += с View.ChunkEntries.NumBytes()
916 Записывает в View.BlockSizes значение MakeArrayView(reinterpret_cast<const uint32*>(ContainerData.GetData()), Container.BlockCount)
917 Обновляет ContainerData операцией += с View.BlockSizes.NumBytes()
919 Записывает в View.BlockHashes значение MakeArrayView(reinterpret_cast<const FIoBlockHash*>(ContainerData.GetData()), Container.BlockCount)
920 Обновляет ContainerData операцией += с View.BlockHashes.NumBytes()
922 Записывает в View.TagSets значение MakeArrayView(reinterpret_cast<const FOnDemandTagSetEntry*>(ContainerData.GetData()), Container.TagSetCount)
923 Обновляет ContainerData операцией += с View.TagSets.NumBytes()
925 Записывает в View.TagSetIndices значение MakeArrayView(reinterpret_cast<const uint32*>(ContainerData.GetData()), Container.TagSetIndicesCount)
926 Обновляет ContainerData операцией += с View.TagSetIndices.NumBytes()
928 Если (ContainerData.IsEmpty() == false)
930   Возвращает FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("Unexpected container data size in '") << Filename << TEXT("'")
934 Записывает в View.ContainerHeaderChunk значение MoveTemp(ContainerHeaderChunk)
936 Возвращает View
```

<a id="sym-1426051"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::ReadContainer::__anonf23b6fde0302

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 820 · function

```
UE::IoStore::Serialization::V2::FOnDemandTocReader::ReadContainer::__anonf23b6fde0302(const FOnDemandContainerEntry& Entry)
```

Лямбда AST · строки 820–820

```
820 Захват лямбды — [&Container]
820 Возвращает &Entry == &Container
```

<a id="sym-1426052"></a>

## UE::IoStore::Serialization::V2::FOnDemandTocReader::Read

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 939 · function

```
TIoStatusOr<FOnDemandTocReader> UE::IoStore::Serialization::V2::FOnDemandTocReader::Read(const FString & Filename)
```

AST · строки 939–1021

```
941 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
943 Объявляет — FFileOpenResult OpenResult = Ipf.OpenRead(*Filename, IPlatformFile::EOpenReadFlags::None);
944 Если (OpenResult.HasError())
946   Объявляет — FFileSystemError& Error = OpenResult.GetError();
947   Возвращает FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Failed to open '") << Filename << TEXT("' reason: ") << Error.GetMessage()
952 Объявляет — TUniquePtr<IFileHandle> FileHandle = OpenResult.StealValue();
954 Объявляет — FOnDemandTocHeader Header;
955 Если (FileHandle->Read(reinterpret_cast<uint8*>(&Header), sizeof(FOnDemandTocHeader)) == false)
957   Возвращает FIoStatusBuilder(EIoErrorCode::ReadError) << TEXT("Failed to read container TOC header from '") << Filename << TEXT("'")
961 Если (Header.Signature.IsValid() == false)
963   Возвращает FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("Invalid TOC signature found in '") << Filename << TEXT("'")
967 Если (Header.Version.IsValid() == false)
969   Возвращает FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("Invalid TOC version found in '") << Filename << TEXT("'")
973 Если (Header.Version.Major != uint16(EOnDemandTocMajorVersion::Latest) || Header.Version.Minor != uint16(EOnDemandTocMinorVersion::Latest))
975   Возвращает FIoStatusBuilder(EIoErrorCode::InvalidParameter) << TEXT("Unsupported TOC version found in '") << Filename << TEXT("'")
979 Объявляет — const int64 TotalHeaderSize = int64(sizeof(FOnDemandTocHeader)) + int64((sizeof(UTF8CHAR) * Header.StringTableLen)) + int64((sizeof(FOnDemandContainerEntry) * Header.ContainerCount));
984 Если ((TotalHeaderSize < int64(sizeof(FOnDemandTocHeader))) || (TotalHeaderSize >= FileHandle->Size()))
986   Возвращает FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("TOC header size greater than file size in '") << Filename << TEXT("'")
990 Объявляет — FIoBuffer Buffer(TotalHeaderSize);
991 Объявляет — FMutableMemoryView BufferView = Buffer.GetMutableView();
992 Вызывает FMemory::Memcpy(BufferView.GetData(), &Header, sizeof(FOnDemandTocHeader))
993 Обновляет BufferView операцией += с sizeof(FOnDemandTocHeader)
995 Если (FileHandle->Read(reinterpret_cast<uint8*>(BufferView.GetData()), BufferView.GetSize()) == false)
997   Возвращает FIoStatusBuilder(EIoErrorCode::ReadError) << TEXT("Failed to read container TOC header from '") << Filename << TEXT("'")
1001 Если (FileHandle->Seek(FileHandle->Size() - int64(sizeof(FOnDemandTocFooter))) == false)
1003   Возвращает FIoStatusBuilder(EIoErrorCode::FileSeekFailed) << TEXT("Failed to seek to container TOC footer in '") << Filename << TEXT("'")
1007 Объявляет — FOnDemandTocFooter Footer;
1008 Если (FileHandle->Read(reinterpret_cast<uint8*>(&Footer), sizeof(FOnDemandTocFooter)) == false)
1010   Возвращает FIoStatusBuilder(EIoErrorCode::ReadError) << TEXT("Failed to read container TOC footer from '") << Filename << TEXT("'")
1014 Если (Footer.Signature.IsValid() == false)
1016   Возвращает FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("Invalid TOC footer signature found in '") << Filename << TEXT("'")
1020 Возвращает FOnDemandTocReader(Filename, Buffer)
```

<a id="sym-1426053"></a>

## operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 1028 · function

```
FStringBuilderBase & operator <<(FStringBuilderBase & Sb,UE::IoStore::Serialization::EOnDemandContainerEntryFlags Flags)
```

Границы Ctags · строки 1028–1063

```
1030 Объявляет — using namespace UE::IoStore::Serialization;
1032 Объявляет — static const TCHAR* FlagText[] { TEXT("None"), TEXT("InstallOnDemand"), TEXT("StreamOnDemand"), };
1039 Если (Flags == EOnDemandContainerEntryFlags::None)
1041   Операция — Sb << FlagText[0]
1042   Возвращает Sb
1045 Объявляет — constexpr uint32 BitCount = 1 + FMath::CountTrailingZeros( static_cast<std::underlying_type_t<EOnDemandContainerEntryFlags>>(EOnDemandContainerEntryFlags::Last));
1047 Операция — static_assert(UE_ARRAY_COUNT(FlagText) == BitCount + 1, "Please update flag text list");
1049 Цикл — for (int32 Idx = 0; Idx < BitCount; ++Idx)
1051   Объявляет — const EOnDemandContainerEntryFlags FlagToTest = static_cast<EOnDemandContainerEntryFlags>(1 << Idx);
1052   Если (EnumHasAnyFlags(Flags, FlagToTest))
1054     Если (Sb.Len())
1056       Операция — Sb << TEXT("|")
1058     Операция — Sb << FlagText[Idx + 1]
1062 Возвращает Sb
```

<a id="sym-1426054"></a>

## LexToString

Source/Runtime/Experimental/IoStore/OnDemandCore/Private/Serialization/OnDemandContainerToc.cpp, строка 1066 · function

```
FString LexToString(UE::IoStore::Serialization::EOnDemandContainerEntryFlags Flags)
```

AST · строки 1066–1071

```
1068 Объявляет — TStringBuilder<128> Sb;
1069 Операция — Sb << Flags
1070 Возвращает FString::ConstructFromPtrSize(Sb.ToString(), Sb.Len())
```

<a id="sym-1426055"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 19 · prototype

```
UE_API DECLARE_LOG_CATEGORY_EXTERN(LogHttpIoDispatcher,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1426056"></a>

## UE::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 52 · prototype

```
UE::ENUM_CLASS_FLAGS(EIoHttpFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1426057"></a>

## UE::FIoHttpRange::FIoHttpRange

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 57 · prototype

```
UE::FIoHttpRange::FIoHttpRange()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426058"></a>

## UE::FIoHttpRange::FIoHttpRange

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 58 · prototype

```
UE::FIoHttpRange::FIoHttpRange(uint32 InMin,uint32 InMax)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426071)

<a id="sym-1426059"></a>

## UE::FIoHttpRange::IsValid

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 60 · function

```
bool UE::FIoHttpRange::IsValid() const
```

Результат определяет оператор <= для левого операнда Min и правого операнда Max.

AST · строки 60–60

```
60 Возвращает Min <= Max
```

<a id="sym-1426060"></a>

## UE::FIoHttpRange::GetMin

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 61 · function

```
uint32 UE::FIoHttpRange::GetMin() const
```

AST · строки 61–61

```
61 Возвращает Min
```

<a id="sym-1426061"></a>

## UE::FIoHttpRange::GetMax

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 62 · function

```
uint32 UE::FIoHttpRange::GetMax() const
```

AST · строки 62–62

```
62 Возвращает Max
```

<a id="sym-1426062"></a>

## UE::FIoHttpRange::GetSize

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 63 · function

```
uint32 UE::FIoHttpRange::GetSize() const
```

AST · строки 63–63

```
63 Возвращает (Max - Min)
```

<a id="sym-1426063"></a>

## UE::FIoHttpRange::Expand

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 64 · prototype

```
FIoHttpRange UE::FIoHttpRange::Expand(const FIoHttpRange & Other) const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426073)

<a id="sym-1426064"></a>

## UE::FIoHttpRange::ExpandInline

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 65 · prototype

```
FIoHttpRange & UE::FIoHttpRange::ExpandInline(const FIoHttpRange & Other)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426072)

<a id="sym-1426065"></a>

## UE::FIoHttpRange::ToOffsetAndLength

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 67 · prototype

```
FIoOffsetAndLength UE::FIoHttpRange::ToOffsetAndLength() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426074)

<a id="sym-1426066"></a>

## UE::FIoHttpRange::FromOffsetAndLength

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 68 · prototype

```
FIoHttpRange UE::FIoHttpRange::FromOffsetAndLength(const FIoOffsetAndLength & OffsetAndLength)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426075)

<a id="sym-1426067"></a>

## UE::FIoHttpRange::operator ==

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 70 · function

```
bool UE::FIoHttpRange::operator ==(const FIoHttpRange & Other) const
```

AST · строки 70–70

```
70 Возвращает Min == Other.Min && Max == Other.Max
```

<a id="sym-1426068"></a>

## UE::FIoHttpRange::operator !=

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 71 · function

```
bool UE::FIoHttpRange::operator !=(const FIoHttpRange & Other) const
```

AST · строки 71–71

```
71 Возвращает Min != Other.Min || Max != Other.Max
```

<a id="sym-1426069"></a>

## UE::FIoHttpRange::operator +

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 72 · function

```
FIoHttpRange UE::FIoHttpRange::operator +(const FIoHttpRange & Other) const
```

Возвращает результат Expand с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает Expand(Other)
```

<a id="sym-1426070"></a>

## UE::FIoHttpRange::operator +=

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 73 · function

```
FIoHttpRange & UE::FIoHttpRange::operator +=(const FIoHttpRange & Other)
```

Возвращает результат ExpandInline с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 73–73

```
73 Возвращает ExpandInline(Other)
```

<a id="sym-1426071"></a>

## UE::FIoHttpRange::FIoHttpRange

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 80 · function

```
UE::FIoHttpRange::FIoHttpRange(uint32 InMin,uint32 InMax)
```

AST · строки 80–84

```
81 Инициализирует — : Min(InMin) , Max(InMax)
83 Пустое тело функции.
```

<a id="sym-1426072"></a>

## UE::FIoHttpRange::ExpandInline

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 86 · function

```
FIoHttpRange & UE::FIoHttpRange::ExpandInline(const FIoHttpRange & Other)
```

Границы Ctags · строки 86–100

```
88 Если (IsValid())
90   Записывает в Min значение FMath::Min(Min, Other.Min)
91   Записывает в Max значение FMath::Max(Max, Other.Max)
93 Иначе
95   Записывает в Min значение Other.Min
96   Записывает в Max значение Other.Max
99 Возвращает *this
```

<a id="sym-1426073"></a>

## UE::FIoHttpRange::Expand

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 102 · function

```
FIoHttpRange UE::FIoHttpRange::Expand(const FIoHttpRange & Other) const
```

AST · строки 102–107

```
104 Объявляет — FIoHttpRange Expanded(*this);
105 Вызывает Expanded.ExpandInline(Other)
106 Возвращает Expanded
```

<a id="sym-1426074"></a>

## UE::FIoHttpRange::ToOffsetAndLength

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 109 · function

```
FIoOffsetAndLength UE::FIoHttpRange::ToOffsetAndLength() const
```

AST · строки 109–112

```
111 Возвращает IsValid() ? FIoOffsetAndLength(Min, Max - Min) : FIoOffsetAndLength(0, 0)
```

<a id="sym-1426075"></a>

## UE::FIoHttpRange::FromOffsetAndLength

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 114 · function

```
FIoHttpRange UE::FIoHttpRange::FromOffsetAndLength(const FIoOffsetAndLength & OffsetAndLength)
```

AST · строки 114–124

```
116 Объявляет — const uint64 End = OffsetAndLength.GetOffset() + OffsetAndLength.GetLength();
118 Если (OffsetAndLength.GetOffset() > MAX_uint32 || End > MAX_uint32)
120   Возвращает FIoHttpRange()
123 Возвращает FIoHttpRange(IntCastChecked<uint32>(OffsetAndLength.GetOffset()), IntCastChecked<uint32>(End))
```

<a id="sym-1426076"></a>

## UE::FIoHttpMetadata::FIoHttpMetadata

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 130 · prototype

```
UE_API UE::FIoHttpMetadata::FIoHttpMetadata()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425840)

<a id="sym-1426077"></a>

## UE::FIoHttpMetadata::FIoHttpMetadata

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 131 · prototype

```
UE_API UE::FIoHttpMetadata::FIoHttpMetadata(const FIoChunkId & ChunkId)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425841)

<a id="sym-1426078"></a>

## UE::FIoHttpMetadata::~FIoHttpMetadata

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 132 · prototype

```
UE_API UE::FIoHttpMetadata::~FIoHttpMetadata()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425842)

<a id="sym-1426079"></a>

## UE::FIoHttpMetadata::SetChunkId

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 133 · prototype

```
UE_API void UE::FIoHttpMetadata::SetChunkId(const FIoChunkId & ChunkId)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425844)

<a id="sym-1426080"></a>

## UE::FIoHttpMetadata::GetChunkId

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 134 · prototype

```
UE_API const FIoChunkId & UE::FIoHttpMetadata::GetChunkId() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425843)

<a id="sym-1426081"></a>

## UE::FIoHttpOptions::FIoHttpOptions

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 147 · prototype

```
UE::FIoHttpOptions::FIoHttpOptions(int32 InPriority,int32 InRetryCount,EIoHttpFlags InFlags,const FIoHttpRange & InRange,const FIoHash & CacheKey,FIoHttpMetadata Metadata)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426101)

<a id="sym-1426082"></a>

## UE::FIoHttpOptions::FIoHttpOptions

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 148 · prototype

```
UE::FIoHttpOptions::FIoHttpOptions(int32 InPriority,int32 InRetryCount,EIoHttpFlags InFlags,const FIoHttpRange & InRange,const FIoHash & CacheKey)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426102)

<a id="sym-1426083"></a>

## UE::FIoHttpOptions::FIoHttpOptions

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 149 · prototype

```
UE::FIoHttpOptions::FIoHttpOptions(int32 InPriority,int32 InRetryCount,EIoHttpFlags InFlags,const FIoHttpRange & InRange)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426103)

<a id="sym-1426084"></a>

## UE::FIoHttpOptions::FIoHttpOptions

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 150 · prototype

```
UE::FIoHttpOptions::FIoHttpOptions(int32 InPriority,int32 InRetryCount,EIoHttpFlags InFlags)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426104)

<a id="sym-1426085"></a>

## UE::FIoHttpOptions::FIoHttpOptions

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 151 · prototype

```
UE::FIoHttpOptions::FIoHttpOptions(int32 InPriority,int32 InRetryCount)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426105)

<a id="sym-1426086"></a>

## UE::FIoHttpOptions::FIoHttpOptions

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 152 · prototype

```
UE::FIoHttpOptions::FIoHttpOptions(int32 InPriority)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426106)

<a id="sym-1426087"></a>

## UE::FIoHttpOptions::FIoHttpOptions

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 153 · prototype

```
UE::FIoHttpOptions::FIoHttpOptions()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426088"></a>

## UE::FIoHttpOptions::GetCacheKey

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 155 · function

```
const FIoHash UE::FIoHttpOptions::GetCacheKey() const
```

AST · строки 155–155

```
155 Возвращает CacheKey
```

<a id="sym-1426089"></a>

## UE::FIoHttpOptions::GetRange

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 156 · function

```
const FIoHttpRange & UE::FIoHttpOptions::GetRange() const
```

Границы Ctags · строки 156–156

```
156 Возвращает Range
```

<a id="sym-1426090"></a>

## UE::FIoHttpOptions::GetPriority

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 157 · function

```
int32 UE::FIoHttpOptions::GetPriority() const
```

AST · строки 157–157

```
157 Возвращает Priority
```

<a id="sym-1426091"></a>

## UE::FIoHttpOptions::GetRetryCount

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 158 · function

```
int32 UE::FIoHttpOptions::GetRetryCount() const
```

AST · строки 158–158

```
158 Возвращает RetryCount
```

<a id="sym-1426092"></a>

## UE::FIoHttpOptions::GetFlags

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 159 · function

```
EIoHttpFlags UE::FIoHttpOptions::GetFlags() const
```

AST · строки 159–159

```
159 Возвращает Flags
```

<a id="sym-1426093"></a>

## UE::FIoHttpOptions::GetCategory

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 160 · function

```
uint8 UE::FIoHttpOptions::GetCategory() const
```

AST · строки 160–160

```
160 Возвращает Category
```

<a id="sym-1426094"></a>

## UE::FIoHttpOptions::GetMetadata

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 161 · function

```
const FIoHttpMetadata & UE::FIoHttpOptions::GetMetadata() const
```

Границы Ctags · строки 161–161

```
161 Возвращает Metadata
```

<a id="sym-1426095"></a>

## UE::FIoHttpOptions::SetCacheKey

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 163 · function

```
void UE::FIoHttpOptions::SetCacheKey(const FIoHash & InCacheKey)
```

Выполняет присваивание CacheKey из InCacheKey. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–163

```
163 Записывает в CacheKey значение InCacheKey
```

<a id="sym-1426096"></a>

## UE::FIoHttpOptions::SetRange

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 164 · function

```
void UE::FIoHttpOptions::SetRange(const FIoHttpRange InRange)
```

Выполняет присваивание Range из InRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–164

```
164 Записывает в Range значение InRange
```

<a id="sym-1426097"></a>

## UE::FIoHttpOptions::SetPriority

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 165 · function

```
void UE::FIoHttpOptions::SetPriority(int32 InPriority)
```

Выполняет присваивание Priority из InPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–165

```
165 Записывает в Priority значение InPriority
```

<a id="sym-1426098"></a>

## UE::FIoHttpOptions::SetRetryCount

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 166 · function

```
void UE::FIoHttpOptions::SetRetryCount(int32 InRetryCount)
```

Выполняет присваивание RetryCount из InRetryCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–166

```
166 Записывает в RetryCount значение InRetryCount
```

<a id="sym-1426099"></a>

## UE::FIoHttpOptions::SetCategory

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 167 · function

```
void UE::FIoHttpOptions::SetCategory(uint8 InCategory)
```

Выполняет присваивание Category из InCategory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–167

```
167 Записывает в Category значение InCategory
```

<a id="sym-1426100"></a>

## UE::FIoHttpOptions::SetMetadata

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 168 · function

```
void UE::FIoHttpOptions::SetMetadata(FIoHttpMetadata && InMeta)
```

AST · строки 168–168

```
168 Записывает в Metadata значение MoveTemp(InMeta)
```

<a id="sym-1426101"></a>

## UE::FIoHttpOptions::FIoHttpOptions

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 182 · function

```
UE::FIoHttpOptions::FIoHttpOptions(int32 InPriority,int32 InRetryCount,EIoHttpFlags InFlags,const FIoHttpRange & InRange,const FIoHash & InCacheKey,FIoHttpMetadata InMetadata)
```

AST · строки 182–190

```
183 Инициализирует — : CacheKey(InCacheKey) , Range(InRange) , Priority(InPriority) , RetryCount(InRetryCount) , Flags(InFlags) , Metadata(InMetadata)
189 Пустое тело функции.
```

<a id="sym-1426102"></a>

## UE::FIoHttpOptions::FIoHttpOptions

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 192 · function

```
UE::FIoHttpOptions::FIoHttpOptions(int32 InPriority,int32 InRetryCount,EIoHttpFlags InFlags,const FIoHttpRange & InRange,const FIoHash & InCacheKey)
```

AST · строки 192–199

```
193 Инициализирует — : CacheKey(InCacheKey) , Range(InRange) , Priority(InPriority) , RetryCount(InRetryCount) , Flags(InFlags)
198 Пустое тело функции.
```

<a id="sym-1426103"></a>

## UE::FIoHttpOptions::FIoHttpOptions

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 201 · function

```
UE::FIoHttpOptions::FIoHttpOptions(int32 InPriority,int32 InRetryCount,EIoHttpFlags InFlags,const FIoHttpRange & InRange)
```

AST · строки 201–207

```
202 Инициализирует — : Range(InRange) , Priority(InPriority) , RetryCount(InRetryCount) , Flags(InFlags)
206 Пустое тело функции.
```

<a id="sym-1426104"></a>

## UE::FIoHttpOptions::FIoHttpOptions

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 209 · function

```
UE::FIoHttpOptions::FIoHttpOptions(int32 InPriority,int32 InRetryCount,EIoHttpFlags InFlags)
```

AST · строки 209–214

```
210 Инициализирует — : Priority(InPriority) , RetryCount(InRetryCount) , Flags(InFlags)
213 Пустое тело функции.
```

<a id="sym-1426105"></a>

## UE::FIoHttpOptions::FIoHttpOptions

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 216 · function

```
UE::FIoHttpOptions::FIoHttpOptions(int32 InPriority,int32 InRetryCount)
```

AST · строки 216–220

```
217 Инициализирует — : Priority(InPriority) , RetryCount(InRetryCount)
219 Пустое тело функции.
```

<a id="sym-1426106"></a>

## UE::FIoHttpOptions::FIoHttpOptions

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 222 · function

```
UE::FIoHttpOptions::FIoHttpOptions(int32 InPriority)
```

AST · строки 222–225

```
223 Инициализирует — : Priority(InPriority)
224 Пустое тело функции.
```

<a id="sym-1426107"></a>

## UE::FIoHttpHeaders::FIoHttpHeaders

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 231 · prototype

```
UE::FIoHttpHeaders::FIoHttpHeaders()
```

Явное объявление · строки 231–231

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426108"></a>

## UE::FIoHttpHeaders::FIoHttpHeaders

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 232 · prototype

```
UE::FIoHttpHeaders::FIoHttpHeaders(const FIoHttpHeaders &)
```

Явное объявление · строки 232–232

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426109"></a>

## UE::FIoHttpHeaders::FIoHttpHeaders

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 233 · prototype

```
UE::FIoHttpHeaders::FIoHttpHeaders(FIoHttpHeaders &&)
```

Явное объявление · строки 233–233

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426110"></a>

## UE::FIoHttpHeaders::Add

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 234 · prototype

```
UE_API FIoHttpHeaders & UE::FIoHttpHeaders::Add(FAnsiString && HeaderName,FAnsiString && HeaderValue)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425845)

<a id="sym-1426111"></a>

## UE::FIoHttpHeaders::Add

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 235 · prototype

```
UE_API FIoHttpHeaders & UE::FIoHttpHeaders::Add(FAnsiStringView HeaderName,FAnsiStringView HeaderValue)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425846)

<a id="sym-1426112"></a>

## UE::FIoHttpHeaders::Get

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 236 · prototype

```
UE_API FAnsiStringView UE::FIoHttpHeaders::Get(FAnsiStringView Key) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425847)

<a id="sym-1426113"></a>

## UE::FIoHttpHeaders::Get

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 237 · prototype

```
UE_API FAnsiStringView UE::FIoHttpHeaders::Get(const FAnsiString & Key) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425848)

<a id="sym-1426114"></a>

## UE::FIoHttpHeaders::ToArray

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 238 · prototype

```
UE_API TArray<FAnsiString> UE::FIoHttpHeaders::ToArray()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425849)

<a id="sym-1426115"></a>

## UE::FIoHttpHeaders::ToArrayView

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 239 · function

```
TConstArrayView<FAnsiString> UE::FIoHttpHeaders::ToArrayView() const
```

AST · строки 239–239

```
239 Возвращает Headers
```

<a id="sym-1426116"></a>

## UE::FIoHttpHeaders::Create

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 241 · prototype

```
UE_API FIoHttpHeaders UE::FIoHttpHeaders::Create(FAnsiString && HeaderName,FAnsiString && HeaderValue)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425850)

<a id="sym-1426117"></a>

## UE::FIoHttpHeaders::Create

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 242 · prototype

```
UE_API FIoHttpHeaders UE::FIoHttpHeaders::Create(FAnsiStringView HeaderName,FAnsiStringView HeaderValue)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425851)

<a id="sym-1426118"></a>

## UE::FIoHttpHeaders::Create

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 243 · prototype

```
UE_API FIoHttpHeaders UE::FIoHttpHeaders::Create(TArray<FAnsiString> && Headers)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425852)

<a id="sym-1426119"></a>

## UE::FIoHttpHeaders::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 245 · function

```
FIoHttpHeaders & UE::FIoHttpHeaders::operator =(const FIoHttpHeaders & Other)
```

Границы Ctags · строки 245–245

```
245 Записывает в Headers значение Other.Headers
245 Возвращает *this
```

<a id="sym-1426120"></a>

## UE::FIoHttpHeaders::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 246 · function

```
FIoHttpHeaders & UE::FIoHttpHeaders::operator =(FIoHttpHeaders && Other)
```

Границы Ctags · строки 246–246

```
246 Записывает в Headers значение MoveTemp(Other.Headers)
246 Возвращает *this
```

<a id="sym-1426121"></a>

## UE::FIoHttpHeaders::FIoHttpHeaders

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 249 · function

```
UE::FIoHttpHeaders::FIoHttpHeaders(TArray<FAnsiString> && InHeaders)
```

AST · строки 249–251

```
250 Инициализирует — : Headers(MoveTemp(InHeaders))
251 Пустое тело функции.
```

<a id="sym-1426122"></a>

## UE::FIoRelativeUrl::FIoRelativeUrl

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 262 · prototype

```
UE::FIoRelativeUrl::FIoRelativeUrl()
```

Явное объявление · строки 262–262

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426123"></a>

## UE::FIoRelativeUrl::IsEmpty

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 263 · function

```
bool UE::FIoRelativeUrl::IsEmpty() const
```

Возвращает результат Url.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает Url.IsEmpty()
```

<a id="sym-1426124"></a>

## UE::FIoRelativeUrl::Len

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 264 · function

```
int32 UE::FIoRelativeUrl::Len() const
```

Возвращает результат Url.Len без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает Url.Len()
```

<a id="sym-1426125"></a>

## UE::FIoRelativeUrl::ToString

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 265 · function

```
const ANSICHAR * UE::FIoRelativeUrl::ToString() const
```

AST · строки 265–265

```
265 Возвращает *Url
```

<a id="sym-1426126"></a>

## UE::FIoRelativeUrl::GetView

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 266 · function

```
FAnsiStringView UE::FIoRelativeUrl::GetView() const
```

AST · строки 266–266

```
266 Возвращает FAnsiStringView(*Url, Url.Len())
```

<a id="sym-1426127"></a>

## UE::FIoRelativeUrl::operator *

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 268 · function

```
const ANSICHAR * UE::FIoRelativeUrl::operator *() const
```

AST · строки 268–268

```
268 Возвращает *Url
```

<a id="sym-1426128"></a>

## UE::operator ==

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 269 · function

```
bool UE::operator ==(const FIoRelativeUrl & Lhs,const FIoRelativeUrl & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.Url и правого операнда Rhs.Url.

AST · строки 269–269

```
269 Возвращает Lhs.Url == Rhs.Url
```

<a id="sym-1426129"></a>

## UE::operator !=

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 270 · function

```
bool UE::operator !=(const FIoRelativeUrl & Lhs,const FIoRelativeUrl & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.Url и правого операнда Rhs.Url.

AST · строки 270–270

```
270 Возвращает Lhs.Url != Rhs.Url
```

<a id="sym-1426130"></a>

## UE::operator <

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 271 · function

```
bool UE::operator <(const FIoRelativeUrl & Lhs,const FIoRelativeUrl & Rhs)
```

Результат определяет оператор < для левого операнда Lhs.Url и правого операнда Rhs.Url.

AST · строки 271–271

```
271 Возвращает Lhs.Url < Rhs.Url
```

<a id="sym-1426131"></a>

## UE::GetTypeHash

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 273 · function

```
uint32 UE::GetTypeHash(const FIoRelativeUrl & RelativeUrl)
```

Возвращает результат GetTypeHash с аргументами RelativeUrl.Url. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–273

```
273 Возвращает GetTypeHash(RelativeUrl.Url)
```

<a id="sym-1426132"></a>

## UE::FIoRelativeUrl::From

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 274 · prototype

```
UE_API FIoRelativeUrl UE::FIoRelativeUrl::From(FAnsiStringView Url)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425853)

<a id="sym-1426133"></a>

## UE::FIoRelativeUrl::FIoRelativeUrl

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 277 · function

```
UE::FIoRelativeUrl::FIoRelativeUrl(FAnsiStringView InUrl)
```

AST · строки 277–278

```
278 Инициализирует — : Url(InUrl)
278 Пустое тело функции.
```

<a id="sym-1426134"></a>

## UE::FIoHttpRequest::FIoHttpRequest

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 291 · prototype

```
UE::FIoHttpRequest::FIoHttpRequest()
```

Явное объявление · строки 291–291

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426135"></a>

## UE::FIoHttpRequest::FIoHttpRequest

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 292 · function

```
UE::FIoHttpRequest::FIoHttpRequest(IIoHttpRequestHandle * InHandle)
```

AST · строки 292–293

```
293 Инициализирует — : Handle(InHandle)
293 Пустое тело функции.
```

<a id="sym-1426136"></a>

## UE::FIoHttpRequest::FIoHttpRequest

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 294 · function

```
UE::FIoHttpRequest::FIoHttpRequest(FIoHttpRequest && Other)
```

AST · строки 294–295

```
295 Инициализирует — : Handle(MoveTemp(Other.Handle))
295 Пустое тело функции.
```

<a id="sym-1426137"></a>

## UE::FIoHttpRequest::IsValid

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 297 · function

```
bool UE::FIoHttpRequest::IsValid() const
```

Возвращает результат Handle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–297

```
297 Возвращает Handle.IsValid()
```

<a id="sym-1426138"></a>

## UE::FIoHttpRequest::Cancel

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 298 · prototype

```
UE_API void UE::FIoHttpRequest::Cancel()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425854)

<a id="sym-1426139"></a>

## UE::FIoHttpRequest::UpdatePriorty

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 299 · prototype

```
UE_API void UE::FIoHttpRequest::UpdatePriorty(int32 NewPriority)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425855)

<a id="sym-1426140"></a>

## UE::FIoHttpRequest::Status

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 300 · prototype

```
UE_API EIoErrorCode UE::FIoHttpRequest::Status() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425856)

<a id="sym-1426141"></a>

## UE::FIoHttpRequest::GetHandle

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 301 · function

```
IIoHttpRequestHandle * UE::FIoHttpRequest::GetHandle()
```

Возвращает результат Handle.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–301

```
301 Возвращает Handle.GetReference()
```

<a id="sym-1426142"></a>

## UE::FIoHttpRequest::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 303 · prototype

```
FIoHttpRequest & UE::FIoHttpRequest::operator =(const FIoHttpRequest &)
```

Явное объявление · строки 303–303

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1426143"></a>

## UE::FIoHttpRequest::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 304 · prototype

```
UE_API FIoHttpRequest & UE::FIoHttpRequest::operator =(FIoHttpRequest && Other)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425857)

<a id="sym-1426144"></a>

## UE::FIoHttpRequest::FIoHttpRequest

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 307 · function

```
UE::FIoHttpRequest::FIoHttpRequest(const FIoHttpRequest & Other)
```

AST · строки 307–308

```
308 Инициализирует — : Handle(Other.Handle)
308 Пустое тело функции.
```

<a id="sym-1426145"></a>

## UE::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 321 · prototype

```
UE::ENUM_CLASS_FLAGS(EIoHttpResponseFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1426146"></a>

## UE::FIoHttpResponse::FIoHttpResponse

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 327 · prototype

```
UE::FIoHttpResponse::FIoHttpResponse()
```

Явное объявление · строки 327–327

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1426147"></a>

## UE::FIoHttpResponse::~FIoHttpResponse

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 328 · prototype

```
UE::FIoHttpResponse::~FIoHttpResponse()
```

Явное объявление · строки 328–328

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426148"></a>

## UE::FIoHttpResponse::FIoHttpResponse

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 330 · prototype

```
UE::FIoHttpResponse::FIoHttpResponse(const FIoHash & InCacheKey,const FIoBuffer & InBody,EIoErrorCode InErrorCode,uint32 InStatusCode,EIoHttpResponseFlags InFlags)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426160)

<a id="sym-1426149"></a>

## UE::FIoHttpResponse::FIoHttpResponse

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 331 · prototype

```
UE::FIoHttpResponse::FIoHttpResponse(const FIoHash & InCacheKey,FIoHttpHeaders && InHeaders,FIoBuffer && InBody,EIoErrorCode InErrorCode,uint32 InStatusCode,EIoHttpResponseFlags InFlags)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426161)

<a id="sym-1426150"></a>

## UE::FIoHttpResponse::FIoHttpResponse

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 332 · function

```
UE::FIoHttpResponse::FIoHttpResponse(EIoErrorCode InErrorCode,uint32 InStatusCode)
```

AST · строки 332–334

```
333 Инициализирует — : ErrorCode(InErrorCode) , StatusCode(InStatusCode)
334 Пустое тело функции.
```

<a id="sym-1426151"></a>

## UE::FIoHttpResponse::GetHeaders

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 336 · function

```
const FIoHttpHeaders & UE::FIoHttpResponse::GetHeaders() const
```

Границы Ctags · строки 336–336

```
336 Возвращает Headers
```

<a id="sym-1426152"></a>

## UE::FIoHttpResponse::GetBody

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 337 · function

```
const FIoBuffer & UE::FIoHttpResponse::GetBody() const
```

Границы Ctags · строки 337–337

```
337 Возвращает Body
```

<a id="sym-1426153"></a>

## UE::FIoHttpResponse::GetCacheKey

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 338 · function

```
const FIoHash & UE::FIoHttpResponse::GetCacheKey() const
```

Границы Ctags · строки 338–338

```
338 Возвращает CacheKey
```

<a id="sym-1426154"></a>

## UE::FIoHttpResponse::GetErrorCode

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 339 · function

```
EIoErrorCode UE::FIoHttpResponse::GetErrorCode() const
```

AST · строки 339–339

```
339 Возвращает ErrorCode
```

<a id="sym-1426155"></a>

## UE::FIoHttpResponse::GetStatusCode

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 340 · function

```
uint32 UE::FIoHttpResponse::GetStatusCode() const
```

AST · строки 340–340

```
340 Возвращает StatusCode
```

<a id="sym-1426156"></a>

## UE::FIoHttpResponse::GetFlags

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 341 · function

```
EIoHttpResponseFlags UE::FIoHttpResponse::GetFlags() const
```

AST · строки 341–341

```
341 Возвращает Flags
```

<a id="sym-1426157"></a>

## UE::FIoHttpResponse::IsOk

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 342 · function

```
bool UE::FIoHttpResponse::IsOk() const
```

AST · строки 342–342

```
342 Возвращает ErrorCode == EIoErrorCode::Ok && StatusCode > 199 && StatusCode < 300
```

<a id="sym-1426158"></a>

## UE::FIoHttpResponse::IsCancelled

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 343 · function

```
bool UE::FIoHttpResponse::IsCancelled() const
```

Результат определяет оператор == для левого операнда ErrorCode и правого операнда EIoErrorCode::Cancelled.

AST · строки 343–343

```
343 Возвращает ErrorCode == EIoErrorCode::Cancelled
```

<a id="sym-1426159"></a>

## UE::FIoHttpResponse::IsCached

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 344 · function

```
bool UE::FIoHttpResponse::IsCached() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EIoHttpResponseFlags::Cached. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–344

```
344 Возвращает EnumHasAnyFlags(Flags, EIoHttpResponseFlags::Cached)
```

<a id="sym-1426160"></a>

## UE::FIoHttpResponse::FIoHttpResponse

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 355 · function

```
UE::FIoHttpResponse::FIoHttpResponse(const FIoHash & InCacheKey,const FIoBuffer & InBody,EIoErrorCode InErrorCode,uint32 InStatusCode,EIoHttpResponseFlags InFlags)
```

AST · строки 355–362

```
356 Инициализирует — : CacheKey(InCacheKey) , Body(InBody) , ErrorCode(InErrorCode) , StatusCode(InStatusCode) , Flags(InFlags)
361 Пустое тело функции.
```

<a id="sym-1426161"></a>

## UE::FIoHttpResponse::FIoHttpResponse

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 364 · function

```
UE::FIoHttpResponse::FIoHttpResponse(const FIoHash & InCacheKey,FIoHttpHeaders && InHeaders,FIoBuffer && InBody,EIoErrorCode InErrorCode,uint32 InStatusCode,EIoHttpResponseFlags InFlags)
```

AST · строки 364–372

```
365 Инициализирует — : CacheKey(InCacheKey) , Headers(MoveTemp(InHeaders)) , Body(MoveTemp(InBody)) , ErrorCode(InErrorCode) , StatusCode(InStatusCode) , Flags(InFlags)
371 Пустое тело функции.
```

<a id="sym-1426162"></a>

## UE::FIoHttpBatch::FIoHttpBatch

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 381 · prototype

```
UE::FIoHttpBatch::FIoHttpBatch(const FIoHttpRequest &)
```

Явное объявление · строки 381–381

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1426163"></a>

## UE::FIoHttpBatch::FIoHttpBatch

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 382 · function

```
UE::FIoHttpBatch::FIoHttpBatch(FIoHttpBatch && Other)
```

AST · строки 382–387

```
383 Инициализирует — : First(Other.First), Last(Other.Last)
385 Записывает в Other.First значение 0
386 Записывает в Other.Last значение 0
```

<a id="sym-1426164"></a>

## UE::FIoHttpBatch::Get

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 389 · prototype

```
UE_API FIoHttpRequest UE::FIoHttpBatch::Get(const FName & HostGroup,const FIoRelativeUrl & RelativeUrl,FIoHttpHeaders && Headers,const FIoHttpOptions & Options,const FIoHash & ChunkHash,FIoHttpRequestCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425858)

<a id="sym-1426165"></a>

## UE::FIoHttpBatch::Get

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 395 · prototype

```
UE_API FIoHttpRequest UE::FIoHttpBatch::Get(const FName & HostGroup,const FIoRelativeUrl & RelativeUrl,FIoHttpHeaders && Headers,const FIoHttpOptions & Options,FIoHttpRequestCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425859)

<a id="sym-1426166"></a>

## UE::FIoHttpBatch::Get

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 400 · prototype

```
UE_API FIoHttpRequest UE::FIoHttpBatch::Get(const FName & HostGroup,const FIoRelativeUrl & RelativeUrl,FIoHttpHeaders && Headers,FIoHttpRequestCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425860)

<a id="sym-1426167"></a>

## UE::FIoHttpBatch::Get

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 404 · prototype

```
UE_API FIoHttpRequest UE::FIoHttpBatch::Get(const FName & HostGroup,const FIoRelativeUrl & RelativeUrl,FIoHttpRequestCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425861)

<a id="sym-1426168"></a>

## UE::FIoHttpBatch::Issue

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 407 · prototype

```
UE_API void UE::FIoHttpBatch::Issue()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425862)

<a id="sym-1426169"></a>

## UE::FIoHttpBatch::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 409 · prototype

```
FIoHttpBatch & UE::FIoHttpBatch::operator =(const FIoHttpBatch &)
```

Явное объявление · строки 409–409

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1426170"></a>

## UE::FIoHttpBatch::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 410 · prototype

```
FIoHttpBatch & UE::FIoHttpBatch::operator =(FIoHttpBatch && Other)
```

Явное объявление · строки 410–410

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1426171"></a>

## UE::FIoHttpBatch::FIoHttpBatch

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 414 · prototype

```
UE::FIoHttpBatch::FIoHttpBatch()
```

Явное объявление · строки 414–414

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426172"></a>

## UE::FHttpIoDispatcher::IsInitialized

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 425 · prototype

```
UE_API bool UE::FHttpIoDispatcher::IsInitialized()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425863)

<a id="sym-1426173"></a>

## UE::FHttpIoDispatcher::Initialize

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 426 · prototype

```
UE_API FIoStatus UE::FHttpIoDispatcher::Initialize(TSharedPtr<class IHttpIoDispatcher> Dispatcher)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425864)

<a id="sym-1426174"></a>

## UE::FHttpIoDispatcher::Shutdown

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 427 · prototype

```
UE_API FIoStatus UE::FHttpIoDispatcher::Shutdown()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425865)

<a id="sym-1426175"></a>

## UE::FHttpIoDispatcher::GetHttpStats

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 429 · prototype

```
UE_API void UE::FHttpIoDispatcher::GetHttpStats(FOnDemandHttpStats & Out)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425866)

<a id="sym-1426176"></a>

## UE::FHttpIoDispatcher::RegisterHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 430 · prototype

```
UE_API FIoStatus UE::FHttpIoDispatcher::RegisterHostGroup(const FName & HostGroup,TConstArrayView<FAnsiString> HostNames,FAnsiStringView TestUrl)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425867)

<a id="sym-1426177"></a>

## UE::FHttpIoDispatcher::RegisterHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 431 · prototype

```
UE_API FIoStatus UE::FHttpIoDispatcher::RegisterHostGroup(const FName & HostGroup,TConstArrayView<FAnsiString> HostNames)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425868)

<a id="sym-1426178"></a>

## UE::FHttpIoDispatcher::RegisterHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 432 · prototype

```
UE_API FIoStatus UE::FHttpIoDispatcher::RegisterHostGroup(const FName & HostGroup,FAnsiStringView HostName,FAnsiStringView TestUrl)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425869)

<a id="sym-1426179"></a>

## UE::FHttpIoDispatcher::RegisterHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 433 · prototype

```
UE_API FIoStatus UE::FHttpIoDispatcher::RegisterHostGroup(const FName & HostGroup,FAnsiStringView HostName)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425870)

<a id="sym-1426180"></a>

## UE::FHttpIoDispatcher::IsHostGroupRegistered

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 434 · prototype

```
UE_API bool UE::FHttpIoDispatcher::IsHostGroupRegistered(const FName & HostGroup)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425871)

<a id="sym-1426181"></a>

## UE::FHttpIoDispatcher::IsHostGroupOk

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 435 · prototype

```
UE_API bool UE::FHttpIoDispatcher::IsHostGroupOk(const FName & HostGroup)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425872)

<a id="sym-1426182"></a>

## UE::FHttpIoDispatcher::NewBatch

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 437 · prototype

```
UE_API FIoHttpBatch UE::FHttpIoDispatcher::NewBatch()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425873)

<a id="sym-1426183"></a>

## UE::FHttpIoDispatcher::Get

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 438 · prototype

```
UE_API FIoHttpRequest UE::FHttpIoDispatcher::Get(const FName & HostGroup,const FIoRelativeUrl & RelativeUrl,FIoHttpHeaders && Headers,const FIoHttpOptions & Options,FIoHttpRequestCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425874)

<a id="sym-1426184"></a>

## UE::FHttpIoDispatcher::Get

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 443 · prototype

```
UE_API FIoHttpRequest UE::FHttpIoDispatcher::Get(const FName & HostGroup,const FIoRelativeUrl & RelativeUrl,FIoHttpHeaders && Headers,FIoHttpRequestCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425875)

<a id="sym-1426185"></a>

## UE::FHttpIoDispatcher::Get

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 447 · prototype

```
UE_API FIoHttpRequest UE::FHttpIoDispatcher::Get(const FName & HostGroup,const FIoRelativeUrl & RelativeUrl,FIoHttpRequestCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425876)

<a id="sym-1426186"></a>

## UE::FHttpIoDispatcher::CacheResponse

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 451 · prototype

```
UE_API FIoStatus UE::FHttpIoDispatcher::CacheResponse(const FIoHttpResponse & Response)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425877)

<a id="sym-1426187"></a>

## UE::FHttpIoDispatcher::EvictFromCache

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 452 · prototype

```
UE_API FIoStatus UE::FHttpIoDispatcher::EvictFromCache(const FIoHttpResponse & Response)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425878)

<a id="sym-1426188"></a>

## UE::FHttpIoDispatcher::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 454 · prototype

```
UE::FHttpIoDispatcher::DECLARE_MULTICAST_DELEGATE_OneParam(FHostGroupRegistered,const FName &)
```

Явное объявление · строки 454–454

```
Объявляет многоадресный делегат. Аргументы объявления — (FHostGroupRegistered,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1426189"></a>

## UE::FHttpIoDispatcher::OnHostGroupRegistered

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 455 · prototype

```
UE_API FHostGroupRegistered & UE::FHttpIoDispatcher::OnHostGroupRegistered()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425879)

<a id="sym-1426190"></a>

## UE::IIoHttpRequestHandle::GetStatus

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 463 · prototype

```
EIoErrorCode UE::IIoHttpRequestHandle::GetStatus() const
```

Явное объявление · строки 463–463

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426191"></a>

## UE::IHttpIoDispatcher::~IHttpIoDispatcher

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 472 · prototype

```
UE::IHttpIoDispatcher::~IHttpIoDispatcher()
```

Явное объявление · строки 472–472

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426192"></a>

## UE::IHttpIoDispatcher::Shutdown

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 473 · prototype

```
void UE::IHttpIoDispatcher::Shutdown()
```

Явное объявление · строки 473–473

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426193"></a>

## UE::IHttpIoDispatcher::GetHttpStats

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 475 · prototype

```
void UE::IHttpIoDispatcher::GetHttpStats(FOnDemandHttpStats & Out) const
```

Явное объявление · строки 475–475

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426194"></a>

## UE::IHttpIoDispatcher::RegisterHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 476 · prototype

```
FIoStatus UE::IHttpIoDispatcher::RegisterHostGroup(const FName & HostGroup,TConstArrayView<FAnsiString> HostNames,FAnsiStringView TestUrl)
```

Явное объявление · строки 476–476

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426195"></a>

## UE::IHttpIoDispatcher::IsHostGroupRegistered

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 477 · prototype

```
bool UE::IHttpIoDispatcher::IsHostGroupRegistered(const FName & HostGroup)
```

Явное объявление · строки 477–477

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426196"></a>

## UE::IHttpIoDispatcher::IsHostGroupOk

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 478 · prototype

```
bool UE::IHttpIoDispatcher::IsHostGroupOk(const FName & HostGroup)
```

Явное объявление · строки 478–478

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426197"></a>

## UE::IHttpIoDispatcher::OnHostGroupRegistered

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 479 · prototype

```
FHostGroupRegistered & UE::IHttpIoDispatcher::OnHostGroupRegistered()
```

Явное объявление · строки 479–479

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426198"></a>

## UE::IHttpIoDispatcher::CreateRequest

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 481 · prototype

```
FIoHttpRequest UE::IHttpIoDispatcher::CreateRequest(IIoHttpRequestHandle * & First,IIoHttpRequestHandle * & Last,const FName & HostGroup,const FIoRelativeUrl & RelativeUrl,const FIoHttpOptions & Options,FIoHttpHeaders && Headers,FIoHttpRequestCompleted && OnCompleted,const FIoHash * ChunkHash=nullptr)
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426199"></a>

## UE::IHttpIoDispatcher::IssueRequest

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 490 · prototype

```
void UE::IHttpIoDispatcher::IssueRequest(IIoHttpRequestHandle & Handle)
```

Явное объявление · строки 490–490

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426200"></a>

## UE::IHttpIoDispatcher::CancelRequest

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 491 · prototype

```
void UE::IHttpIoDispatcher::CancelRequest(FIoHttpRequest Handle)
```

Явное объявление · строки 491–491

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426201"></a>

## UE::IHttpIoDispatcher::UpdateRequestPriority

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 492 · prototype

```
void UE::IHttpIoDispatcher::UpdateRequestPriority(FIoHttpRequest Handle,int32 NewPriority)
```

Явное объявление · строки 492–492

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426202"></a>

## UE::IHttpIoDispatcher::CacheResponse

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 494 · prototype

```
FIoStatus UE::IHttpIoDispatcher::CacheResponse(const FIoHttpResponse & Response)
```

Явное объявление · строки 494–494

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426203"></a>

## UE::IHttpIoDispatcher::EvictFromCache

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/HttpIoDispatcher.h, строка 495 · prototype

```
FIoStatus UE::IHttpIoDispatcher::EvictFromCache(const FIoHttpResponse & Response)
```

Явное объявление · строки 495–495

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426204"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 32 · prototype

```
UE_API DECLARE_LOG_CATEGORY_EXTERN(LogIoStoreOnDemand,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1426205"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 33 · prototype

```
UE_API DECLARE_LOG_CATEGORY_EXTERN(LogIas,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1426206"></a>

## UE::IoStore::FOnDemandRequest::~FOnDemandRequest

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 66 · prototype

```
UE::IoStore::FOnDemandRequest::~FOnDemandRequest()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426207"></a>

## UE::IoStore::FOnDemandRequest::GetStatus

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 68 · prototype

```
EStatus UE::IoStore::FOnDemandRequest::GetStatus() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426208"></a>

## UE::IoStore::FOnDemandRequest::IsNone

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 70 · function

```
bool UE::IoStore::FOnDemandRequest::IsNone() const
```

AST · строки 70–70

```
70 Возвращает EStatus::None == GetStatus()
```

<a id="sym-1426209"></a>

## UE::IoStore::FOnDemandRequest::IsPending

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 72 · function

```
bool UE::IoStore::FOnDemandRequest::IsPending() const
```

AST · строки 72–72

```
72 Возвращает EStatus::Pending == GetStatus()
```

<a id="sym-1426210"></a>

## UE::IoStore::FOnDemandRequest::IsPendingCallbacks

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 74 · function

```
bool UE::IoStore::FOnDemandRequest::IsPendingCallbacks() const
```

AST · строки 74–74

```
74 Возвращает EStatus::PendingCallbacks == GetStatus()
```

<a id="sym-1426211"></a>

## UE::IoStore::FOnDemandRequest::IsOk

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 76 · function

```
bool UE::IoStore::FOnDemandRequest::IsOk() const
```

AST · строки 76–76

```
76 Возвращает EStatus::Ok == GetStatus()
```

<a id="sym-1426212"></a>

## UE::IoStore::FOnDemandRequest::IsCancelled

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 78 · function

```
bool UE::IoStore::FOnDemandRequest::IsCancelled() const
```

AST · строки 78–78

```
78 Возвращает EStatus::Cancelled == GetStatus()
```

<a id="sym-1426213"></a>

## UE::IoStore::FOnDemandRequest::IsError

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 80 · function

```
bool UE::IoStore::FOnDemandRequest::IsError() const
```

AST · строки 80–80

```
80 Возвращает EStatus::Error == GetStatus()
```

<a id="sym-1426214"></a>

## UE::IoStore::FOnDemandRequest::IsCompleted

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 82 · function

```
bool UE::IoStore::FOnDemandRequest::IsCompleted() const
```

AST · строки 82–82

```
82 Возвращает static_cast<uint8>(EStatus::Pending) < static_cast<uint8>(GetStatus())
```

<a id="sym-1426215"></a>

## UE::IoStore::FOnDemandRequest::FOnDemandRequest

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 85 · prototype

```
UE::IoStore::FOnDemandRequest::FOnDemandRequest()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426216"></a>

## UE::IoStore::FOnDemandContentHandle::FOnDemandContentHandle

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 95 · prototype

```
UE::IoStore::FOnDemandContentHandle::FOnDemandContentHandle()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426217"></a>

## UE::IoStore::FOnDemandContentHandle::~FOnDemandContentHandle

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 97 · prototype

```
UE::IoStore::FOnDemandContentHandle::~FOnDemandContentHandle()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426218"></a>

## UE::IoStore::FOnDemandContentHandle::FOnDemandContentHandle

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 99 · prototype

```
UE::IoStore::FOnDemandContentHandle::FOnDemandContentHandle(const FOnDemandContentHandle & Other)
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426219"></a>

## UE::IoStore::FOnDemandContentHandle::FOnDemandContentHandle

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 100 · prototype

```
UE::IoStore::FOnDemandContentHandle::FOnDemandContentHandle(FOnDemandContentHandle && Other)
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426220"></a>

## UE::IoStore::FOnDemandContentHandle::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 102 · prototype

```
FOnDemandContentHandle & UE::IoStore::FOnDemandContentHandle::operator =(const FOnDemandContentHandle & Other)
```

Явное объявление · строки 102–102

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426221"></a>

## UE::IoStore::FOnDemandContentHandle::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 103 · prototype

```
FOnDemandContentHandle & UE::IoStore::FOnDemandContentHandle::operator =(FOnDemandContentHandle && Other)
```

Явное объявление · строки 103–103

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426222"></a>

## UE::IoStore::FOnDemandContentHandle::Reset

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 106 · function

```
void UE::IoStore::FOnDemandContentHandle::Reset()
```

Передаёт управление Handle.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 106–106

```
106 Вызывает Handle.Reset()
```

<a id="sym-1426223"></a>

## UE::IoStore::FOnDemandContentHandle::IsValid

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 108 · function

```
bool UE::IoStore::FOnDemandContentHandle::IsValid() const
```

Возвращает результат Handle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает Handle.IsValid()
```

<a id="sym-1426224"></a>

## UE::IoStore::FOnDemandContentHandle::Create

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 110 · prototype

```
UE_API FOnDemandContentHandle UE::IoStore::FOnDemandContentHandle::Create()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425917)

Комментарий исходника

```
Create a new content handle .
```

<a id="sym-1426225"></a>

## UE::IoStore::FOnDemandContentHandle::Create

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 112 · prototype

```
UE_API FOnDemandContentHandle UE::IoStore::FOnDemandContentHandle::Create(FSharedString DebugName)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425918)

Комментарий исходника

```
Create a new content handle with a debug name.
```

<a id="sym-1426226"></a>

## UE::IoStore::FOnDemandContentHandle::Create

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 114 · prototype

```
UE_API FOnDemandContentHandle UE::IoStore::FOnDemandContentHandle::Create(FStringView DebugName)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425919)

Комментарий исходника

```
Create a new content handle with a debug name.
```

<a id="sym-1426227"></a>

## UE::IoStore::FOnDemandContentHandle::operator ==

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 118 · function

```
bool UE::IoStore::FOnDemandContentHandle::operator ==(FOnDemandContentHandle & Other) const
```

Результат определяет оператор == для левого операнда Handle и правого операнда Other.Handle.

AST · строки 118–121

```
120 Возвращает Handle == Other.Handle
```

<a id="sym-1426228"></a>

## UE::IoStore::FOnDemandRegisterHostGroupResult::IsOk

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 146 · function

```
bool UE::IoStore::FOnDemandRegisterHostGroupResult::IsOk() const
```

AST · строки 146–146

```
146 Возвращает Error.IsSet() == false
```

<a id="sym-1426229"></a>

## UE::IoStore::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 163 · prototype

```
UE::IoStore::ENUM_CLASS_FLAGS(EOnDemandMountOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1426230"></a>

## UE::IoStore::FOnDemandMountResult::LogResult

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 215 · prototype

```
UE_API void UE::IoStore::FOnDemandMountResult::LogResult()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425912)

Комментарий исходника

```
Prints the result to the log.
If the result was a success then nothing will be logged.
If the mount failed on EIoErrorCode::PendingHostGroup then the result will be printed with 'log' verbosity.
All other results will be printed with 'error' verbosity.
```

<a id="sym-1426231"></a>

## UE::IoStore::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 257 · prototype

```
UE::IoStore::ENUM_CLASS_FLAGS(EOnDemandInstallOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1426232"></a>

## UE::IoStore::FOnDemandInstallProgress::Combine

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 288 · function

```
FOnDemandInstallProgress & UE::IoStore::FOnDemandInstallProgress::Combine(const FOnDemandInstallProgress & Other)
```

Границы Ctags · строки 288–294

```
290 Обновляет TotalContentSize операцией += с Other.TotalContentSize
291 Обновляет TotalInstallSize операцией += с Other.TotalInstallSize
292 Обновляет CurrentInstallSize операцией += с Other.CurrentInstallSize
293 Возвращает *this
```

<a id="sym-1426233"></a>

## UE::IoStore::FOnDemandInstallProgress::GetTotalDownloadSize

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 296 · function

```
uint64 UE::IoStore::FOnDemandInstallProgress::GetTotalDownloadSize() const
```

AST · строки 296–299

```
298 Возвращает TotalInstallSize
```

<a id="sym-1426234"></a>

## UE::IoStore::FOnDemandInstallProgress::GetAlreadyDownloadedSize

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 301 · function

```
uint64 UE::IoStore::FOnDemandInstallProgress::GetAlreadyDownloadedSize() const
```

AST · строки 301–304

```
303 Возвращает CurrentInstallSize
```

<a id="sym-1426235"></a>

## UE::IoStore::FOnDemandInstallProgress::GetRelativeProgress

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 306 · function

```
float UE::IoStore::FOnDemandInstallProgress::GetRelativeProgress() const
```

AST · строки 306–313

```
308 Объявляет — const double Progress = (TotalInstallSize > 0) ? FMath::Clamp(double(CurrentInstallSize) / double(TotalInstallSize), 0.0, 1.0) : 0;
312 Возвращает float(Progress)
```

<a id="sym-1426236"></a>

## UE::IoStore::FOnDemandInstallProgress::GetAbsoluteProgress

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 315 · function

```
float UE::IoStore::FOnDemandInstallProgress::GetAbsoluteProgress() const
```

AST · строки 315–322

```
317 Объявляет — const double Progress = (TotalContentSize > 0) ? FMath::Clamp(double(GetCachedSize()) / double(TotalContentSize), 0.0, 1.0) : 0;
321 Возвращает float(Progress)
```

<a id="sym-1426237"></a>

## UE::IoStore::FOnDemandInstallProgress::GetCachedSize

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 324 · function

```
uint64 UE::IoStore::FOnDemandInstallProgress::GetCachedSize() const
```

AST · строки 324–327

```
326 Возвращает TotalContentSize - TotalInstallSize + CurrentInstallSize
```

<a id="sym-1426238"></a>

## UE::IoStore::FOnDemandInstallProgress::GetTotalSize

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 329 · function

```
uint64 UE::IoStore::FOnDemandInstallProgress::GetTotalSize() const
```

AST · строки 329–332

```
331 Возвращает TotalContentSize
```

<a id="sym-1426239"></a>

## UE::IoStore::FOnDemandInstallResult::IsOk

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 342 · function

```
bool UE::IoStore::FOnDemandInstallResult::IsOk() const
```

AST · строки 342–342

```
342 Возвращает Error.IsSet() == false
```

<a id="sym-1426240"></a>

## UE::IoStore::FOnDemandInstallRequest::FOnDemandInstallRequest

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 361 · prototype

```
UE::IoStore::FOnDemandInstallRequest::FOnDemandInstallRequest()
```

Явное объявление · строки 361–361

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426241"></a>

## UE::IoStore::FOnDemandInstallRequest::FOnDemandInstallRequest

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 363 · prototype

```
UE::IoStore::FOnDemandInstallRequest::FOnDemandInstallRequest(FOnDemandInstallRequest &&)
```

Явное объявление · строки 363–363

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426242"></a>

## UE::IoStore::FOnDemandInstallRequest::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 365 · prototype

```
FOnDemandInstallRequest & UE::IoStore::FOnDemandInstallRequest::operator =(FOnDemandInstallRequest &&)
```

Явное объявление · строки 365–365

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426243"></a>

## UE::IoStore::FOnDemandInstallRequest::~FOnDemandInstallRequest

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 367 · prototype

```
UE::IoStore::FOnDemandInstallRequest::~FOnDemandInstallRequest()
```

Явное объявление · строки 367–367

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426244"></a>

## UE::IoStore::FOnDemandInstallRequest::GetStatus

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 369 · prototype

```
UE_API EStatus UE::IoStore::FOnDemandInstallRequest::GetStatus() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425921)

Комментарий исходника

```
Returns the current request status.
```

<a id="sym-1426245"></a>

## UE::IoStore::FOnDemandInstallRequest::Cancel

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 371 · prototype

```
UE_API void UE::IoStore::FOnDemandInstallRequest::Cancel()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425922)

Комментарий исходника

```
Cancel the install request.
```

<a id="sym-1426246"></a>

## UE::IoStore::FOnDemandInstallRequest::UpdatePriority

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 373 · prototype

```
UE_API void UE::IoStore::FOnDemandInstallRequest::UpdatePriority(int32 NewPriority)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425923)

Комментарий исходника

```
Update priority of the install request.
```

<a id="sym-1426247"></a>

## UE::IoStore::FOnDemandInstallRequest::FOnDemandInstallRequest

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 376 · function

```
UE::IoStore::FOnDemandInstallRequest::FOnDemandInstallRequest(FSharedInternalInstallRequest InternalRequest)
```

AST · строки 376–378

```
377 Инициализирует — : Request(InternalRequest)
378 Пустое тело функции.
```

<a id="sym-1426248"></a>

## UE::IoStore::FOnDemandInstallRequest::FOnDemandInstallRequest

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 379 · prototype

```
UE::IoStore::FOnDemandInstallRequest::FOnDemandInstallRequest(const FOnDemandInstallRequest &)
```

Явное объявление · строки 379–379

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1426249"></a>

## UE::IoStore::FOnDemandInstallRequest::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 380 · prototype

```
FOnDemandInstallRequest & UE::IoStore::FOnDemandInstallRequest::operator =(const FOnDemandInstallRequest &)
```

Явное объявление · строки 380–380

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1426250"></a>

## UE::IoStore::FOnDemandPurgeResult::IsOk

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 412 · function

```
bool UE::IoStore::FOnDemandPurgeResult::IsOk() const
```

AST · строки 412–412

```
412 Возвращает Error.IsSet() == false
```

<a id="sym-1426251"></a>

## UE::IoStore::FOnDemandDefragResult::IsOk

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 447 · function

```
bool UE::IoStore::FOnDemandDefragResult::IsOk() const
```

AST · строки 447–447

```
447 Возвращает Error.IsSet() == false
```

<a id="sym-1426252"></a>

## UE::IoStore::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 467 · prototype

```
UE::IoStore::ENUM_CLASS_FLAGS(EOnDemandGetInstallSizeOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1426253"></a>

## UE::IoStore::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 497 · prototype

```
UE::IoStore::ENUM_CLASS_FLAGS(EOnDemandIsOnDemandOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1426254"></a>

## UE::IoStore::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 524 · prototype

```
UE::IoStore::ENUM_CLASS_FLAGS(EOnDemandGetCacheUsageOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1426255"></a>

## UE::IoStore::FOnDemandInstallCacheUsage::FCasUsage::IsValid

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 551 · function

```
bool UE::IoStore::FOnDemandInstallCacheUsage::FCasUsage::IsValid() const
```

AST · строки 551–551

```
551 Возвращает CasType != EOnDemandInstallCasType::None && MaxSize != 0
```

<a id="sym-1426256"></a>

## UE::IoStore::FOnDemandVerifyCacheResult::IsOk

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 584 · function

```
bool UE::IoStore::FOnDemandVerifyCacheResult::IsOk() const
```

AST · строки 584–584

```
584 Возвращает Error.IsSet() == false
```

<a id="sym-1426257"></a>

## UE::IoStore::FOnDemandHttpStats::FOnDemandHttpStats

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 599 · prototype

```
UE_API UE::IoStore::FOnDemandHttpStats::FOnDemandHttpStats()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425967)

<a id="sym-1426258"></a>

## UE::IoStore::FOnDemandHttpStats::~FOnDemandHttpStats

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 600 · prototype

```
UE_API UE::IoStore::FOnDemandHttpStats::~FOnDemandHttpStats()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425968)

<a id="sym-1426259"></a>

## UE::IoStore::FOnDemandHttpStats::GetRecvKiBps

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 601 · prototype

```
UE_API uint32 UE::IoStore::FOnDemandHttpStats::GetRecvKiBps() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425969)

<a id="sym-1426260"></a>

## UE::IoStore::FOnDemandHttpStats::GetRecvKiBps

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 602 · prototype

```
UE_API void UE::IoStore::FOnDemandHttpStats::GetRecvKiBps(uint32 (& Out)[SAMPLE_COUNT]) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425970)

<a id="sym-1426261"></a>

## UE::IoStore::FOnDemandHttpStats::GetTotalRecvKiB

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 603 · prototype

```
UE_API uint32 UE::IoStore::FOnDemandHttpStats::GetTotalRecvKiB() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425971)

<a id="sym-1426262"></a>

## UE::IoStore::FOnDemandHttpStats::GetTimeToFirstByteMs

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 604 · prototype

```
UE_API uint32 UE::IoStore::FOnDemandHttpStats::GetTimeToFirstByteMs() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425972)

<a id="sym-1426263"></a>

## UE::IoStore::IAnalyticsRecording::IAnalyticsRecording

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 615 · prototype

```
UE::IoStore::IAnalyticsRecording::IAnalyticsRecording()
```

Явное объявление · строки 615–615

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426264"></a>

## UE::IoStore::IAnalyticsRecording::~IAnalyticsRecording

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 616 · prototype

```
UE::IoStore::IAnalyticsRecording::~IAnalyticsRecording()
```

Явное объявление · строки 616–616

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426265"></a>

## UE::IoStore::IAnalyticsRecording::Report

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 619 · prototype

```
void UE::IoStore::IAnalyticsRecording::Report(TArray<FAnalyticsEventAttribute> & OutAnalyticsArray) const
```

Явное объявление · строки 619–619

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426266"></a>

## UE::IoStore::IAnalyticsRecording::StopRecording

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 622 · prototype

```
void UE::IoStore::IAnalyticsRecording::StopRecording()
```

Явное объявление · строки 622–622

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426267"></a>

## UE::IoStore::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 644 · prototype

```
UE::IoStore::ENUM_CLASS_FLAGS(EOnDemandStreamingOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1426268"></a>

## UE::IoStore::IOnDemandIoStore::~IOnDemandIoStore

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 651 · prototype

```
UE::IoStore::IOnDemandIoStore::~IOnDemandIoStore()
```

Явное объявление · строки 651–651

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426269"></a>

## UE::IoStore::IOnDemandIoStore::InitializePostHotfix

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 653 · prototype

```
FIoStatus UE::IoStore::IOnDemandIoStore::InitializePostHotfix()
```

Явное объявление · строки 653–653

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426270"></a>

## UE::IoStore::IOnDemandIoStore::RegisterHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 659 · prototype

```
FOnDemandRegisterHostGroupResult UE::IoStore::IOnDemandIoStore::RegisterHostGroup(FOnDemandRegisterHostGroupArgs && Args)
```

Явное объявление · строки 659–659

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426271"></a>

## UE::IoStore::IOnDemandIoStore::Mount

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 665 · prototype

```
void UE::IoStore::IOnDemandIoStore::Mount(FOnDemandMountArgs && Args,FOnDemandMountCompleted && OnCompleted)
```

Явное объявление · строки 665–665

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426272"></a>

## UE::IoStore::IOnDemandIoStore::Unmount

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 670 · prototype

```
FIoStatus UE::IoStore::IOnDemandIoStore::Unmount(FStringView MountId)
```

Явное объявление · строки 670–670

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426273"></a>

## UE::IoStore::IOnDemandIoStore::Install

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 679 · prototype

```
FOnDemandInstallRequest UE::IoStore::IOnDemandIoStore::Install(FOnDemandInstallArgs && Args,FOnDemandInstallCompleted && OnCompleted,FOnDemandInstallProgressed && OnProgress=nullptr)
```

Явное объявление · строки 679–679

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426274"></a>

## UE::IoStore::IOnDemandIoStore::Purge

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 688 · prototype

```
void UE::IoStore::IOnDemandIoStore::Purge(FOnDemandPurgeArgs && Args,FOnDemandPurgeCompleted && OnCompleted)
```

Явное объявление · строки 688–688

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426275"></a>

## UE::IoStore::IOnDemandIoStore::Defrag

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 694 · prototype

```
void UE::IoStore::IOnDemandIoStore::Defrag(FOnDemandDefragArgs && Args,FOnDemandDefragCompleted && OnCompleted)
```

Явное объявление · строки 694–694

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426276"></a>

## UE::IoStore::IOnDemandIoStore::Verify

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 699 · prototype

```
void UE::IoStore::IOnDemandIoStore::Verify(FOnDemandVerifyCacheCompleted && OnCompleted)
```

Явное объявление · строки 699–699

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426277"></a>

## UE::IoStore::IOnDemandIoStore::GetInstallSize

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 704 · prototype

```
TIoStatusOr<FOnDemandInstallSizeResult> UE::IoStore::IOnDemandIoStore::GetInstallSize(const FOnDemandGetInstallSizeArgs & Args) const
```

Явное объявление · строки 704–704

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426278"></a>

## UE::IoStore::IOnDemandIoStore::GetInstallSizesByMountId

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 710 · prototype

```
FIoStatus UE::IoStore::IOnDemandIoStore::GetInstallSizesByMountId(const FOnDemandGetInstallSizeArgs & Args,TMap<FString,uint64> & OutSizesByMountId) const
```

Явное объявление · строки 710–710

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426279"></a>

## UE::IoStore::IOnDemandIoStore::GetIsOnDemand

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 716 · prototype

```
FIoStatus UE::IoStore::IOnDemandIoStore::GetIsOnDemand(TConstArrayView<FOnDemandIsOnDemandArgs> Args,TArrayView<FOnDemandIsOnDemandResult> OutResults) const
```

Явное объявление · строки 716–716

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426280"></a>

## UE::IoStore::IOnDemandIoStore::GetIsOnDemand

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 722 · prototype

```
UE_API TIoStatusOr<FOnDemandIsOnDemandResult> UE::IoStore::IOnDemandIoStore::GetIsOnDemand(const FOnDemandIsOnDemandArgs & Args) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425911)

Комментарий исходника

```
Query whether any of the specified packages have on-demand dependencies.
@param Args	Package set to query.
@return		Results indicating whether on-demand dependencies exist.
```

<a id="sym-1426281"></a>

## UE::IoStore::IOnDemandIoStore::GetCacheUsage

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 724 · prototype

```
FOnDemandCacheUsage UE::IoStore::IOnDemandIoStore::GetCacheUsage(const FOnDemandGetCacheUsageArgs & Args) const
```

Явное объявление · строки 724–724

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426282"></a>

## UE::IoStore::IOnDemandIoStore::DumpMountedContainersToLog

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 726 · prototype

```
void UE::IoStore::IOnDemandIoStore::DumpMountedContainersToLog() const
```

Явное объявление · строки 726–726

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426283"></a>

## UE::IoStore::IOnDemandIoStore::IsOnDemandStreamingEnabled

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 728 · prototype

```
bool UE::IoStore::IOnDemandIoStore::IsOnDemandStreamingEnabled() const
```

Явное объявление · строки 728–728

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426284"></a>

## UE::IoStore::IOnDemandIoStore::SetStreamingOptions

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 730 · prototype

```
void UE::IoStore::IOnDemandIoStore::SetStreamingOptions(EOnDemandStreamingOptions Options)
```

Явное объявление · строки 730–730

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426285"></a>

## UE::IoStore::IOnDemandIoStore::GetHttpStats

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 732 · prototype

```
void UE::IoStore::IOnDemandIoStore::GetHttpStats(FOnDemandHttpStats & Out) const
```

Явное объявление · строки 732–732

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426286"></a>

## UE::IoStore::IOnDemandIoStore::ReportAnalytics

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 737 · prototype

```
void UE::IoStore::IOnDemandIoStore::ReportAnalytics(TArray<FAnalyticsEventAttribute> & OutAnalyticsArray) const
```

Явное объявление · строки 737–737

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426287"></a>

## UE::IoStore::IOnDemandIoStore::StartAnalyticsRecording

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 742 · prototype

```
TUniquePtr<IAnalyticsRecording> UE::IoStore::IOnDemandIoStore::StartAnalyticsRecording() const
```

Явное объявление · строки 742–742

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426288"></a>

## UE::IoStore::IOnDemandIoStore::OnImmediateAnalytic

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 747 · prototype

```
void UE::IoStore::IOnDemandIoStore::OnImmediateAnalytic(FOnDemandImmediateAnalyticHandler EventHandler)
```

Явное объявление · строки 747–747

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426289"></a>

## UE::IoStore::IOnDemandIoStore::SetDevelopmentExtension

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 749 · function

```
void UE::IoStore::IOnDemandIoStore::SetDevelopmentExtension(FSharedOnDemandDevelopmentExtension Ctx)
```

AST · строки 749–749

```
749 Пустое тело функции.
```

<a id="sym-1426290"></a>

## UE::IoStore::IOnDemandIoStore::IsDevelopmentModeEnabled

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 751 · function

```
bool UE::IoStore::IOnDemandIoStore::IsDevelopmentModeEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 751–751

```
751 Возвращает false
```

<a id="sym-1426291"></a>

## UE::IoStore::IOnDemandIoStore::Initialize

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 755 · prototype

```
FIoStatus UE::IoStore::IOnDemandIoStore::Initialize()
```

Явное объявление · строки 755–755

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426292"></a>

## UE::IoStore::IOnDemandIoStore::CancelInstallRequest

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 757 · prototype

```
void UE::IoStore::IOnDemandIoStore::CancelInstallRequest(FSharedInternalInstallRequest InstallRequest)
```

Явное объявление · строки 757–757

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426293"></a>

## UE::IoStore::IOnDemandIoStore::UpdateInstallRequestPriority

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 759 · prototype

```
void UE::IoStore::IOnDemandIoStore::UpdateInstallRequestPriority(FSharedInternalInstallRequest InstallRequest,int32 NewPriority)
```

Явное объявление · строки 759–759

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426294"></a>

## UE::IoStore::IOnDemandIoStore::ReleaseContent

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 761 · prototype

```
void UE::IoStore::IOnDemandIoStore::ReleaseContent(class FOnDemandInternalContentHandle & ContentHandle)
```

Явное объявление · строки 761–761

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426295"></a>

## UE::IoStore::IOnDemandIoStoreFactory::CreateInstance

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 776 · prototype

```
IOnDemandIoStore * UE::IoStore::IOnDemandIoStoreFactory::CreateInstance()
```

Явное объявление · строки 776–776

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426296"></a>

## UE::IoStore::IOnDemandIoStoreFactory::DestroyInstance

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 778 · prototype

```
void UE::IoStore::IOnDemandIoStoreFactory::DestroyInstance(IOnDemandIoStore * Instance)
```

Явное объявление · строки 778–778

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426297"></a>

## UE::IoStore::TryGetOnDemandIoStore

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 782 · prototype

```
UE_API IOnDemandIoStore * UE::IoStore::TryGetOnDemandIoStore()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425909)

Комментарий исходника

```
Returns the on-demand I/O store if available.
```

<a id="sym-1426298"></a>

## UE::IoStore::GetOnDemandIoStore

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 784 · prototype

```
UE_API IOnDemandIoStore & UE::IoStore::GetOnDemandIoStore()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425910)

Комментарий исходника

```
Returns the on-demand I/O store.
```

<a id="sym-1426299"></a>

## LexToString

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 788 · prototype

```
UE_API const TCHAR * LexToString(UE::IoStore::EOnDemandInstallCasType CacheType)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425882)

<a id="sym-1426300"></a>

## LexFromString

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 789 · prototype

```
UE_API void LexFromString(UE::IoStore::EOnDemandInstallCasType & CacheType,FStringView String)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425883)

<a id="sym-1426301"></a>

## ENUM_RANGE_BY_COUNT

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/IoStoreOnDemand.h, строка 790 · prototype

```
ENUM_RANGE_BY_COUNT(UE::IoStore::EOnDemandInstallCasType,UE::IoStore::EOnDemandInstallCasType::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-1426302"></a>

## UE::IoStore::IOnDemandDevelopmentExtension::~IOnDemandDevelopmentExtension

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandDevelopmentExtension.h, строка 30 · prototype

```
UE::IoStore::IOnDemandDevelopmentExtension::~IOnDemandDevelopmentExtension()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426303"></a>

## UE::IoStore::IOnDemandDevelopmentExtension::GetUnreferencedPackageStoreEntryStatus

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandDevelopmentExtension.h, строка 41 · prototype

```
EPackageStoreEntryStatus UE::IoStore::IOnDemandDevelopmentExtension::GetUnreferencedPackageStoreEntryStatus(FName PackageName,const FPackageId & PackageId,const FPackageStoreEntry & Entry,bool bDevMode)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426304"></a>

## UE::IoStore::IOnDemandDevelopmentExtension::GetUnreferencedIoChunkStatus

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandDevelopmentExtension.h, строка 56 · prototype

```
EIoErrorCode UE::IoStore::IOnDemandDevelopmentExtension::GetUnreferencedIoChunkStatus(const FIoChunkId & ChunkId,FUtf8StringView Filename,FStringView PackageName,bool bDevMode)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1426305"></a>

## SerializeForLog

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandError.h, строка 16 · prototype

```
UE_API void SerializeForLog(FCbWriter & Writer,const FIoChunkId & ChunkId)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425943)

<a id="sym-1426306"></a>

## SerializeForLog

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandError.h, строка 17 · prototype

```
UE_API void SerializeForLog(FCbWriter & Writer,EIoErrorCode ErrorCode)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425944)

<a id="sym-1426307"></a>

## SerializeForLog

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandError.h, строка 18 · prototype

```
UE_API void SerializeForLog(FCbWriter & Writer,const FFileSystemError & Error)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425945)

<a id="sym-1426308"></a>

## UE::IoStore::SerializeForLog

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandError.h, строка 22 · prototype

```
UE_API void UE::IoStore::SerializeForLog(FCbWriter & Writer,EOnDemandInstallCasType CasType)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425946)

<a id="sym-1426309"></a>

## UE::IoStore::OnDemand::ToString

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandError.h, строка 46 · function

```
const TCHAR * UE::IoStore::OnDemand::ToString(ECasErrorCode Code)
```

AST · строки 46–79

```
48 Выбор ветви — switch (Code)
50   Ветка ECasErrorCode::None
51     Возвращает TEXT("None")
52   Ветка ECasErrorCode::InitializeFailed
53     Возвращает TEXT("InitializeFailed")
54   Ветка ECasErrorCode::VerifyFailed
55     Возвращает TEXT("VerifyFailed")
56   Ветка ECasErrorCode::ReadBlockFailed
57     Возвращает TEXT("ReadBlockFailed")
58   Ветка ECasErrorCode::WriteBlockFailed
59     Возвращает TEXT("WriteBlockFailed")
60   Ветка ECasErrorCode::DeleteBlockFailed
61     Возвращает TEXT("DeleteBlockFailed")
62   Ветка ECasErrorCode::CreateJournalFailed
63     Возвращает TEXT("CreateJournalFailed")
64   Ветка ECasErrorCode::ReplayJournalFailed
65     Возвращает TEXT("ReplayJournalFailed")
66   Ветка ECasErrorCode::CommitJournalFailed
67     Возвращает TEXT("CommitJournalFailed")
68   Ветка ECasErrorCode::CreateSnapshotFailed
69     Возвращает TEXT("CreateSnapshotFailed")
70   Ветка ECasErrorCode::LoadSnapshotFailed
71     Возвращает TEXT("LoadSnapshotFailed")
72   Ветка ECasErrorCode::SaveSnapshotFailed
73     Возвращает TEXT("SaveSnapshotFailed")
74   Ветка ECasErrorCode::OpenMappedFailed
75     Возвращает TEXT("OpenMappedFailed")
76   Ветка default
77     Возвращает TEXT("<InvalidErrorCode>")
78 Операция — ;
```

<a id="sym-1426310"></a>

## UE::IoStore::OnDemand::SerializeForLog

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandError.h, строка 81 · function

```
void UE::IoStore::OnDemand::SerializeForLog(FCbWriter & Writer,ECasErrorCode Code)
```

AST · строки 81–84

```
83 Вызывает Writer.AddString(ToString(Code))
```

<a id="sym-1426311"></a>

## UE::IoStore::OnDemand::SerializeForLog

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandError.h, строка 104 · prototype

```
UE_API void UE::IoStore::OnDemand::SerializeForLog(FCbWriter & Writer,const FInstallCacheErrorState & State)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425947)

<a id="sym-1426312"></a>

## UE_DECLARE_ERROR_MODULE

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandError.h, строка 109 · prototype

```
UE_DECLARE_ERROR_MODULE(UE_API,UE::IoStore::OnDemand)
```

[Одноимённые определения макроса](macros.md#macro-1921)

<a id="sym-1426313"></a>

## UE::IoStore::OnDemand::MakeCasError

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandError.h, строка 220 · function

```
UE::IoStore::TResult<ResultType> UE::IoStore::OnDemand::MakeCasError(UE::IoStore::EOnDemandInstallCasType CasType,ECasErrorCode ErrorCode,EIoErrorCode IoErrorCode,FString && ErrorMessage,FFileSystemError && FileSystemError=FFileSystemError (FString ()),uint32 SystemErrorCode=FPlatformMisc::GetLastError ())
```

AST · строки 220–237

```
228 Возвращает MakeError(CasError(FCasError { .CasErrorCode = ErrorCode, .IoErrorCode = IoErrorCode, .ErrorMessage = MoveTemp(ErrorMessage), .FileSystemError = MoveTemp(FileSystemError), .SystemErrorCode = SystemErrorCode, .CasType = CasType }))
```

<a id="sym-1426314"></a>

## UE::IoStore::OnDemand::MakeJournalError

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandError.h, строка 239 · function

```
UE::IoStore::FResult UE::IoStore::OnDemand::MakeJournalError(ECasErrorCode ErrorCode,EIoErrorCode IoErrorCode,FString && ErrorMessage,FFileSystemError && FileSystemError=FFileSystemError (FString ()),uint32 SystemErrorCode=FPlatformMisc::GetLastError ())
```

AST · строки 239–254

```
246 Возвращает MakeError(CasJournalError(FCasJournalError { .CasErrorCode = ErrorCode, .IoErrorCode = IoErrorCode, .ErrorMessage = MoveTemp(ErrorMessage), .FileSystemError = MoveTemp(FileSystemError), .SystemErrorCode = SystemErrorCode }))
```

<a id="sym-1426315"></a>

## UE::IoStore::OnDemand::MakeSnapshotError

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandError.h, строка 257 · function

```
UE::IoStore::TResult<ResultType> UE::IoStore::OnDemand::MakeSnapshotError(ECasErrorCode ErrorCode,EIoErrorCode IoErrorCode,FString && ErrorMessage,FFileSystemError && FileSystemError=FFileSystemError (FString ()),uint32 SystemErrorCode=FPlatformMisc::GetLastError ())
```

AST · строки 257–272

```
264 Возвращает MakeError(CasSnapshotError(FCasSnapshotError { .CasErrorCode = ErrorCode, .IoErrorCode = IoErrorCode, .ErrorMessage = MoveTemp(ErrorMessage), .FileSystemError = MoveTemp(FileSystemError), .SystemErrorCode = SystemErrorCode }))
```

<a id="sym-1426316"></a>

## UE::IoStore::OnDemand::MakeSnapshotError

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandError.h, строка 275 · function

```
UE::IoStore::TResult<ResultType> UE::IoStore::OnDemand::MakeSnapshotError(ECasErrorCode ErrorCode,EIoErrorCode IoErrorCode,FString && ErrorMessage,uint32 SystemErrorCode)
```

AST · строки 275–289

```
281 Возвращает MakeError(CasSnapshotError(FCasSnapshotError { .CasErrorCode = ErrorCode, .IoErrorCode = IoErrorCode, .ErrorMessage = MoveTemp(ErrorMessage), .FileSystemError = FFileSystemError(FString()), .SystemErrorCode = SystemErrorCode }))
```

<a id="sym-1426317"></a>

## UE::IoStore::FOnDemandHostGroup::FOnDemandHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandHostGroup.h, строка 24 · prototype

```
UE_API UE::IoStore::FOnDemandHostGroup::FOnDemandHostGroup()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425954)

Комментарий исходника

```
Creates a new empty host group.
```

<a id="sym-1426318"></a>

## UE::IoStore::FOnDemandHostGroup::~FOnDemandHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandHostGroup.h, строка 26 · prototype

```
UE_API UE::IoStore::FOnDemandHostGroup::~FOnDemandHostGroup()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425956)

Комментарий исходника

```
Destructor.
```

<a id="sym-1426319"></a>

## UE::IoStore::FOnDemandHostGroup::Hosts

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandHostGroup.h, строка 28 · prototype

```
UE_API TConstArrayView<FAnsiString> UE::IoStore::FOnDemandHostGroup::Hosts() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425957)

Комментарий исходника

```
Returns the list of available host URLs.
```

<a id="sym-1426320"></a>

## UE::IoStore::FOnDemandHostGroup::Host

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandHostGroup.h, строка 30 · prototype

```
UE_API FAnsiStringView UE::IoStore::FOnDemandHostGroup::Host(int32 Index) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425958)

Комментарий исходника

```
Get the URL at the specified index.
```

<a id="sym-1426321"></a>

## UE::IoStore::FOnDemandHostGroup::CycleHost

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandHostGroup.h, строка 32 · prototype

```
UE_API FAnsiStringView UE::IoStore::FOnDemandHostGroup::CycleHost(int32 & InOutIndex) const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425959)

Комментарий исходника

```
Get the next available host starting from the specified index.
```

<a id="sym-1426322"></a>

## UE::IoStore::FOnDemandHostGroup::SetPrimaryHost

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandHostGroup.h, строка 34 · prototype

```
UE_API void UE::IoStore::FOnDemandHostGroup::SetPrimaryHost(int32 Index)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425960)

Комментарий исходника

```
Set the primary host URL.
```

<a id="sym-1426323"></a>

## UE::IoStore::FOnDemandHostGroup::PrimaryHost

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandHostGroup.h, строка 36 · prototype

```
UE_API FAnsiStringView UE::IoStore::FOnDemandHostGroup::PrimaryHost() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425961)

Комментарий исходника

```
Get the primary host URL.
```

<a id="sym-1426324"></a>

## UE::IoStore::FOnDemandHostGroup::PrimaryHostIndex

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandHostGroup.h, строка 38 · prototype

```
UE_API int32 UE::IoStore::FOnDemandHostGroup::PrimaryHostIndex() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425962)

Комментарий исходника

```
Get the primary host index.
```

<a id="sym-1426325"></a>

## UE::IoStore::FOnDemandHostGroup::IsEmpty

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandHostGroup.h, строка 40 · prototype

```
UE_API bool UE::IoStore::FOnDemandHostGroup::IsEmpty() const
```

[Разбор связанной реализации](symbols-1426.md#sym-1425963)

Комментарий исходника

```
Returns whether the group is empty or not.
```

<a id="sym-1426326"></a>

## UE::IoStore::FOnDemandHostGroup::Create

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandHostGroup.h, строка 42 · prototype

```
UE_API TIoStatusOr<FOnDemandHostGroup> UE::IoStore::FOnDemandHostGroup::Create(FStringView Url)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425964)

Комментарий исходника

```
Create a new host group with the specified URL.
```

<a id="sym-1426327"></a>

## UE::IoStore::FOnDemandHostGroup::Create

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandHostGroup.h, строка 44 · prototype

```
UE_API TIoStatusOr<FOnDemandHostGroup> UE::IoStore::FOnDemandHostGroup::Create(TConstArrayView<FAnsiString> Urls)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425965)

Комментарий исходника

```
Create a new host group with the specified URLs.
```

<a id="sym-1426328"></a>

## UE::IoStore::FOnDemandHostGroup::Create

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandHostGroup.h, строка 46 · prototype

```
UE_API TIoStatusOr<FOnDemandHostGroup> UE::IoStore::FOnDemandHostGroup::Create(TConstArrayView<FString> Urls)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425966)

Комментарий исходника

```
Create a new host group with the specified URLs.
```

<a id="sym-1426329"></a>

## UE::IoStore::operator ==

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandHostGroup.h, строка 51 · function

```
bool UE::IoStore::operator ==(const FOnDemandHostGroup & Lhs,const FOnDemandHostGroup & Rhs)
```

AST · строки 51–54

```
53 Возвращает Lhs.Impl.Get() == Rhs.Impl.Get()
```

<a id="sym-1426330"></a>

## UE::IoStore::GetTypeHash

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandHostGroup.h, строка 56 · function

```
uint32 UE::IoStore::GetTypeHash(const FOnDemandHostGroup & HostGroup)
```

AST · строки 56–59

```
58 Возвращает *reinterpret_cast<const uint32*>(HostGroup.Impl.Get())
```

<a id="sym-1426331"></a>

## UE::IoStore::FOnDemandHostGroup::FOnDemandHostGroup

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandHostGroup.h, строка 62 · prototype

```
UE::IoStore::FOnDemandHostGroup::FOnDemandHostGroup(FSharedImpl && Impl)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 221](symbols-1426.md#sym-1425965)

<a id="sym-1426332"></a>

## UE::IoStore::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 52 · prototype

```
UE::IoStore::ENUM_CLASS_FLAGS(EOnDemandTocFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1426333"></a>

## UE::IoStore::LoadFromCompactBinary

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 65 · prototype

```
UE_API bool UE::IoStore::LoadFromCompactBinary(FCbFieldView Field,FTocMeta & OutMeta)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425976)

<a id="sym-1426334"></a>

## UE::IoStore::LoadFromCompactBinary

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 84 · prototype

```
UE_API bool UE::IoStore::LoadFromCompactBinary(FCbFieldView Field,FOnDemandTocHeader & OutTocHeader)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425979)

<a id="sym-1426335"></a>

## UE::IoStore::LoadFromCompactBinary

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 100 · prototype

```
UE_API bool UE::IoStore::LoadFromCompactBinary(FCbFieldView Field,FOnDemandTocEntry & OutTocEntry)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425982)

<a id="sym-1426336"></a>

## UE::IoStore::LoadFromCompactBinary

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 121 · prototype

```
UE_API bool UE::IoStore::LoadFromCompactBinary(FCbFieldView Field,FOnDemandTocContainerEntry & OutContainer)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425985)

<a id="sym-1426337"></a>

## UE::IoStore::FOnDemandTocSentinel::IsValid

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 130 · prototype

```
bool UE::IoStore::FOnDemandTocSentinel::IsValid()
```

[Разбор связанной реализации](symbols-1426.md#sym-1425986)

<a id="sym-1426338"></a>

## UE::IoStore::LoadFromCompactBinary

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 148 · prototype

```
UE_API bool UE::IoStore::LoadFromCompactBinary(FCbFieldView Field,FOnDemandTocAdditionalFile & AdditionalFile)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425990)

<a id="sym-1426339"></a>

## UE::IoStore::LoadFromCompactBinary

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 160 · prototype

```
UE_API bool UE::IoStore::LoadFromCompactBinary(FCbFieldView Field,FOnDemandTocTagSetPackageList & TagSet)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425993)

<a id="sym-1426340"></a>

## UE::IoStore::LoadFromCompactBinary

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 174 · prototype

```
UE_API bool UE::IoStore::LoadFromCompactBinary(FCbFieldView Field,FOnDemandTocTagSet & TagSet)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425996)

<a id="sym-1426341"></a>

## UE::IoStore::FOnDemandToc::FOnDemandToc

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 179 · prototype

```
UE::IoStore::FOnDemandToc::FOnDemandToc()
```

Явное объявление · строки 179–179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426342"></a>

## UE::IoStore::FOnDemandToc::~FOnDemandToc

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 180 · prototype

```
UE::IoStore::FOnDemandToc::~FOnDemandToc()
```

Явное объявление · строки 180–180

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426343"></a>

## UE::IoStore::FOnDemandToc::FOnDemandToc

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 181 · prototype

```
UE::IoStore::FOnDemandToc::FOnDemandToc(FOnDemandToc &&)
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426344"></a>

## UE::IoStore::FOnDemandToc::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 182 · prototype

```
FOnDemandToc & UE::IoStore::FOnDemandToc::operator =(FOnDemandToc &&)
```

Явное объявление · строки 182–182

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426345"></a>

## UE::IoStore::FOnDemandToc::FOnDemandToc

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 183 · prototype

```
UE::IoStore::FOnDemandToc::FOnDemandToc(const FOnDemandToc &)
```

Явное объявление · строки 183–183

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1426346"></a>

## UE::IoStore::FOnDemandToc::operator =

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 184 · prototype

```
FOnDemandToc & UE::IoStore::FOnDemandToc::operator =(const FOnDemandToc &)
```

Явное объявление · строки 184–184

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1426347"></a>

## UE::IoStore::FOnDemandToc::LoadFromFile

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 198 · prototype

```
UE_API TIoStatusOr<FOnDemandToc> UE::IoStore::FOnDemandToc::LoadFromFile(const FString & FilePath,bool bValidate)
```

[Разбор связанной реализации](symbols-1426.md#sym-1426000)

<a id="sym-1426348"></a>

## UE::IoStore::LoadFromCompactBinary

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 201 · prototype

```
UE_API bool UE::IoStore::LoadFromCompactBinary(FCbFieldView Field,FOnDemandToc & OutToc)
```

[Разбор связанной реализации](symbols-1426.md#sym-1425999)

<a id="sym-1426349"></a>

## operator <<

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 206 · prototype

```
UE_API FStringBuilderBase & operator <<(FStringBuilderBase & Sb,UE::IoStore::EOnDemandTocFlags TocFlags)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426001)

<a id="sym-1426350"></a>

## LexToString

Source/Runtime/Experimental/IoStore/OnDemandCore/Public/IO/OnDemandToc.h, строка 207 · prototype

```
UE_API FString LexToString(UE::IoStore::EOnDemandTocFlags TocFlags)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426002)

<a id="sym-1426351"></a>

## UE::Private::JsonObjectGraph::StartupModule

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonObjectGraph.cpp, строка 13 · prototype

```
void UE::Private::JsonObjectGraph::StartupModule()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426353)

<a id="sym-1426352"></a>

## UE::Private::JsonObjectGraph::ShutdownModule

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonObjectGraph.cpp, строка 14 · prototype

```
void UE::Private::JsonObjectGraph::ShutdownModule()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426354)

<a id="sym-1426353"></a>

## UE::Private::JsonObjectGraph::StartupModule

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonObjectGraph.cpp, строка 17 · function

```
void UE::Private::JsonObjectGraph::StartupModule()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1426354"></a>

## UE::Private::JsonObjectGraph::ShutdownModule

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonObjectGraph.cpp, строка 21 · function

```
void UE::Private::JsonObjectGraph::ShutdownModule()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1426355"></a>

## UE::JsonObjectGraph::Stringify

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonObjectGraph/Stringify.cpp, строка 8 · function

```
FUtf8String UE::JsonObjectGraph::Stringify(TConstArrayView<const UObject * > RootObjects,const FJsonStringifyOptions & Options)
```

Границы Ctags · строки 8–12

```
10 Объявляет — UE::Private::FJsonStringifyImpl Impl(RootObjects, Options);
11 Возвращает Impl.ToJson()
```

<a id="sym-1426356"></a>

## UE::Private::FJsonStringifyArchive::FJsonStringifyArchive

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.cpp, строка 15 · function

```
UE::Private::FJsonStringifyArchive::FJsonStringifyArchive(const UObject * InObject,int32 InInitialIndentLevel,FJsonStringifyImpl * InRootImpl,TArray<FCustomVersion> & InVersionsToHarvest,bool bFilterEditorOnly)
```

AST · строки 15–37

```
21 Инициализирует — : ObjectBeingStreamSerialized(InObject) , RootImpl(InRootImpl) , MemoryWriter(Result) , Writer(UE::Private::FPrettyJsonWriter::Create(&MemoryWriter, InInitialIndentLevel)) , InitialIndentLevel(InInitialIndentLevel) , VersionsToHarvest(InVersionsToHarvest)
30 Записывает в ArUseCustomPropertyList значение true
31 Записывает в ArCustomPropertyList значение nullptr
32 Вызывает SetIsSaving(true)
33 Вызывает SetFilterEditorOnly(bFilterEditorOnly)
34 Вызывает SetWantBinaryPropertySerialization(true)
35 Вызывает MemoryWriter.SetIsPersistent(true)
36 Вызывает MemoryWriter.SetIsTextFormat(true)
```

<a id="sym-1426357"></a>

## UE::Private::FJsonStringifyArchive::ToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.cpp, строка 39 · function

```
TArray<uint8> UE::Private::FJsonStringifyArchive::ToJson()
```

AST · строки 39–64

```
41 Если (ObjectBeingStreamSerialized->HasAnyFlags(RF_ClassDefaultObject))
44   Возвращает TArray<uint8>()
47 Вызывает Writer->WriteArrayStartInline()
48 Вызывает Writer->WriteLineTerminator()
49 Вызывает const_cast<UObject*>(ObjectBeingStreamSerialized)->Serialize(*this)
50 Объявляет — const TArray<uint8> NullStream = GetNullStream();
52 Объявляет — const bool bDidWriteAnything = Result != NullStream;
53 Если (bDidWriteAnything)
55   Вызывает Writer->WriteNewlineAndArrayEnd()
61 Вызывает VersionsToHarvest.Append(GetCustomVersions().GetAllVersions())
63 Возвращает bDidWriteAnything ? MoveTemp(Result) : TArray<uint8>()
```

<a id="sym-1426358"></a>

## UE::Private::FJsonStringifyArchive::GetNullStream

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.cpp, строка 66 · function

```
TArray<uint8> UE::Private::FJsonStringifyArchive::GetNullStream() const
```

AST · строки 66–79

```
68 Объявляет — TArray<uint8> NullStream;
69 Вызывает NullStream.Add('[')
70 Вызывает NullStream.Add('\n')
71 Цикл — for (int32 I = 0; I < InitialIndentLevel + 1; ++I)
73   Вызывает NullStream.Add('\t')
75 Вызывает NullStream.Append("false")
76 Вызывает NullStream.Pop()
78 Возвращает NullStream
```

<a id="sym-1426359"></a>

## UE::Private::FJsonStringifyArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.cpp, строка 81 · function

```
void UE::Private::FJsonStringifyArchive::Serialize(void * V,int64 Length)
```

AST · строки 81–98

```
93 Объявляет — uint32 ExpectedLength = FBase64::GetEncodedDataSize(Length);
94 Объявляет — TArray<uint8> EncodedData;
95 Вызывает EncodedData.SetNum(ExpectedLength + 1)
96 Вызывает FBase64::Encode<ANSICHAR>(static_cast<uint8*>(V), Length, (ANSICHAR*)EncodedData.GetData())
97 Вызывает Writer->WriteValueInline(FAnsiStringView((const ANSICHAR*)EncodedData.GetData(), EncodedData.Num() - 1))
```

<a id="sym-1426360"></a>

## UE::Private::FJsonStringifyArchive::SerializeBool

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.cpp, строка 101 · function

```
void UE::Private::FJsonStringifyArchive::SerializeBool(bool & D)
```

AST · строки 101–105

```
103 Объявляет — bool bBool = D;
104 Вызывает Writer->WriteValueInline(bBool)
```

<a id="sym-1426361"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.cpp, строка 108 · function

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(UObject * & Value)
```

Границы Ctags · строки 108–112

```
110 Вызывает RootImpl->WriteObjectAsJsonToWriter(ObjectBeingStreamSerialized, Value, Writer)
111 Возвращает *this
```

<a id="sym-1426362"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.cpp, строка 114 · function

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(FField * & Value)
```

Границы Ctags · строки 114–118

```
116 Вызывает RootImpl->WriteFieldReferenceTo(ObjectBeingStreamSerialized, Value, Writer)
117 Возвращает *this
```

<a id="sym-1426363"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.cpp, строка 121 · function

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(Verse::VCell * & Value)
```

Границы Ctags · строки 121–126

```
124 Вызывает check(0)
125 Возвращает *this
```

<a id="sym-1426364"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.cpp, строка 129 · function

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(struct FLazyObjectPtr & Value)
```

Границы Ctags · строки 129–133

```
131 Объявляет — UObject* Resolved = Value.Get();
132 Возвращает *this << Resolved
```

<a id="sym-1426365"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.cpp, строка 135 · function

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(struct FObjectPtr & Value)
```

Границы Ctags · строки 135–139

```
137 Объявляет — UObject* Resolved = Value.Get();
138 Возвращает *this << Resolved
```

<a id="sym-1426366"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.cpp, строка 141 · function

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(struct FSoftObjectPtr & Value)
```

Границы Ctags · строки 141–145

```
143 Объявляет — FSoftObjectPath Path = Value.ToSoftObjectPath();
144 Возвращает *this << Path
```

<a id="sym-1426367"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.cpp, строка 147 · function

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(struct FSoftObjectPath & Value)
```

Границы Ctags · строки 147–151

```
149 Вызывает Writer->WriteValueInline(Value.ToString())
150 Возвращает *this
```

<a id="sym-1426368"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.cpp, строка 153 · function

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(struct FWeakObjectPtr & Value)
```

Границы Ctags · строки 153–157

```
155 Объявляет — UObject* Resolved = Value.Get();
156 Возвращает *this << Resolved
```

<a id="sym-1426369"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.cpp, строка 159 · function

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(FName & Value)
```

Границы Ctags · строки 159–163

```
161 Вызывает Writer->WriteValueInline(Value.ToString())
162 Возвращает *this
```

<a id="sym-1426370"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.cpp, строка 165 · function

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(FText & Value)
```

Границы Ctags · строки 165–169

```
167 Вызывает Writer->WriteValueInline(Value)
168 Возвращает *this
```

<a id="sym-1426371"></a>

## UE::Private::FJsonStringifyArchive::FJsonStringifyArchive

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.h, строка 20 · prototype

```
UE::Private::FJsonStringifyArchive::FJsonStringifyArchive(const UObject * InObject,int32 InitialIndentLevel,FJsonStringifyImpl * InRootImpl,TArray<FCustomVersion> & InVersionsToHarvest,bool bFilterEditorOnly)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426356)

<a id="sym-1426372"></a>

## UE::Private::FJsonStringifyArchive::ToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.h, строка 29 · prototype

```
TArray<uint8> UE::Private::FJsonStringifyArchive::ToJson()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426357)

Комментарий исходника

```
FMemoryWriter wants to work with TArray<uint8>
so that's what we're returning:
```

<a id="sym-1426373"></a>

## UE::Private::FJsonStringifyArchive::GetNullStream

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.h, строка 31 · prototype

```
TArray<uint8> UE::Private::FJsonStringifyArchive::GetNullStream() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426358)

<a id="sym-1426374"></a>

## UE::Private::FJsonStringifyArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.h, строка 33 · prototype

```
void UE::Private::FJsonStringifyArchive::Serialize(void * V,int64 Length)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426359)

<a id="sym-1426375"></a>

## UE::Private::FJsonStringifyArchive::SerializeBool

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.h, строка 35 · prototype

```
void UE::Private::FJsonStringifyArchive::SerializeBool(bool & D)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426360)

<a id="sym-1426376"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.h, строка 37 · prototype

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(UObject * & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426361)

<a id="sym-1426377"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.h, строка 38 · prototype

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(FField * & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426362)

<a id="sym-1426378"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.h, строка 40 · prototype

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(Verse::VCell * & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426363)

<a id="sym-1426379"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.h, строка 42 · prototype

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(struct FLazyObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426364)

<a id="sym-1426380"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.h, строка 43 · prototype

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(struct FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426365)

<a id="sym-1426381"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.h, строка 44 · prototype

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(struct FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426366)

<a id="sym-1426382"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.h, строка 45 · prototype

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(struct FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426367)

<a id="sym-1426383"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.h, строка 46 · prototype

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(struct FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426368)

<a id="sym-1426384"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.h, строка 48 · prototype

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(FName & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426369)

Комментарий исходника

```
overrides for strings:
```

<a id="sym-1426385"></a>

## UE::Private::FJsonStringifyArchive::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyArchive.h, строка 49 · prototype

```
FArchive & UE::Private::FJsonStringifyArchive::operator <<(FText & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426370)

<a id="sym-1426386"></a>

## UE::Private::FPackageReferenceFinder::FPackageReferenceFinder

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 40 · function

```
UE::Private::FPackageReferenceFinder::FPackageReferenceFinder(const UObject * Obj,TArray<const UObject * > & InReferences,bool bFilterEditorOnly)
```

AST · строки 40–68

```
41 Инициализирует — : FArchiveUObject() , References(InReferences)
45 Вызывает SetIsPersistent(true)
46 Вызывает SetIsSaving(true)
47 Вызывает SetFilterEditorOnly(bFilterEditorOnly)
48 Записывает в ArNoDelta значение true
49 Записывает в ArIsObjectReferenceCollector значение true
50 Записывает в ArShouldSkipBulkData значение true
51 Если (Obj->HasAnyFlags(RF_ClassDefaultObject))
53   Вызывает Obj->GetClass()->SerializeBin(*this, (UObject*)Obj)
55 Иначе
57   Вызывает ((UObject*)Obj)->Serialize(*this)
60 Ветка препроцессора — #if WITH_EDITORONLY_DATA
61   Объявляет — UE::FPropertyBagRepository& Repository = UE::FPropertyBagRepository::Get();
62   Объявляет — const UObject* InstanceDataObject = Repository.FindInstanceDataObject(Obj);
63   Если (InstanceDataObject)
65     Вызывает InstanceDataObject->GetClass()->SerializeBin(*this, (UObject*)InstanceDataObject)
```

<a id="sym-1426387"></a>

## UE::Private::FPackageReferenceFinder::operator <<

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 71 · function

```
FArchive & UE::Private::FPackageReferenceFinder::operator <<(UObject * & ObjRef)
```

Границы Ctags · строки 71–82

```
73 Если (ObjRef != nullptr && (!ObjRef->HasAnyFlags(RF_Transient) || ObjRef->IsNative()) && !ObjRef->IsA<UPackage>())
78   Вызывает References.Add(ObjRef)
81 Возвращает *this
```

<a id="sym-1426388"></a>

## UE::Private::GetFirstNativeClass

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 87 · function

```
const UClass * UE::Private::GetFirstNativeClass(const UClass * Class)
```

AST · строки 87–95

```
89 Объявляет — const UClass* Iter = Class;
90 Цикл с условием — while (Iter && !Iter->HasAnyClassFlags(CLASS_Native))
92   Записывает в Iter значение Iter->GetSuperClass()
94 Возвращает Iter
```

<a id="sym-1426389"></a>

## UE::Private::FilterEditorOnlyObjects

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 97 · function

```
void UE::Private::FilterEditorOnlyObjects(TArray<UObject * > & Objects)
```

AST · строки 97–107

```
101 Ветка препроцессора — #if WITH_EDITOR
102   Вызывает Objects.SetNum(Algo::StableRemoveIf(Objects, [](const UObject* Obj) { const UClass* NativeClass = GetFirstNativeClass(Obj->GetClass()); return IsEditorOnlyObject(NativeClass) || !(NativeClass->GetDefaultObject(false)->NeedsLoadForClient() || NativeClass->GetDefaultObject(false)->NeedsLoadForServer()); }))
```

<a id="sym-1426390"></a>

## UE::Private::FilterEditorOnlyObjects::__anonc802a1ed0102

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 102 · function

```
UE::Private::FilterEditorOnlyObjects::__anonc802a1ed0102(const UObject* Obj)
```

Лямбда AST · строки 102–105

```
102 Захват лямбды — []
103 Объявляет — const UClass* NativeClass = GetFirstNativeClass(Obj->GetClass());
104 Возвращает IsEditorOnlyObject(NativeClass) || !(NativeClass->GetDefaultObject(false)->NeedsLoadForClient() || NativeClass->GetDefaultObject(false)->NeedsLoadForServer())
```

<a id="sym-1426391"></a>

## UE::Private::GatherExports

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 109 · function

```
void UE::Private::GatherExports(TConstArrayView<const UObject * > Roots,TConstArrayView<const UObject * > DisallowList,bool bFilterEditorOnly,TArray<const UObject * > & OutRoots,TArray<const UObject * > & OutExports)
```

AST · строки 109–224

```
119 Объявляет — TSet<const UObject*> DisallowSet;
120 Вызывает DisallowSet.Append(DisallowList)
121 Перебор — for (const UObject* Obj : DisallowList)
124   Объявляет — TArray<UObject*> DisallowedSubObjects;
125   Вызывает GetObjectsWithOuter(Obj, DisallowedSubObjects, EGetObjectsFlags::IncludeNestedObjects, RF_Transient)
126   Перебор — for (UObject* DisallowedObj : DisallowedSubObjects)
128     Вызывает DisallowSet.Add(DisallowedObj)
131 Объявляет — TSet<const UObject*> AllowedRoots;
132 Вызывает AllowedRoots.Append(Roots)
133 Перебор — for (const UObject* Obj : Roots)
135   Если (Obj && !Obj->IsA<UPackage>())
137     Вызывает OutRoots.Add(Obj)
141 Объявляет — TArray<const UObject*> PendingRefs;
142 Вызывает Algo::CopyIf(Roots, PendingRefs, [](const UObject* Obj) { return IsValid(Obj); })
144 Объявляет — TSet<const UObject*> RefsProcessed;
145 Вызывает RefsProcessed.Append(PendingRefs)
147 Объявляет — TArray<const UObject*> ScratchRefs;
148 Цикл с условием — while (PendingRefs.Num())
150   Объявляет — const UObject* Iter = PendingRefs.Pop();
151   Если (AllowedRoots.Contains(Iter) && Iter->IsA<UPackage>())
155     Объявляет — TArray<UObject*> PackageInners;
156     Вызывает GetObjectsWithOuter(Iter, PackageInners, EGetObjectsFlags::None, RF_Transient)
157     Если (bFilterEditorOnly)
159       Вызывает FilterEditorOnlyObjects(PackageInners)
161     Вызывает PackageInners.Sort([](const UObject& A, const UObject& B) { return A.GetFName().LexicalLess(B.GetFName()); })
162     Вызывает OutRoots.Append(PackageInners)
163     Вызывает PendingRefs.Append(PackageInners)
164     Переходит к следующей итерации — continue;
167   Вызывает OutExports.Add(Iter)
171   Ветка препроцессора — #if !UE_INTERNAL_UNIVERSAL_PLACEHOLDERS
172     Вызывает ScratchRefs.Add(Iter->GetClass())
173     Объявляет — FPackageReferenceFinder ReferencedObjects(Iter, ScratchRefs, bFilterEditorOnly);
174     Перебор — for (const UObject* Obj : ScratchRefs)
176       Если (RefsProcessed.Contains(Obj))
178         Переходит к следующей итерации — continue;
180       Вызывает RefsProcessed.Add(Obj)
182       Если (DisallowSet.Contains(Obj))
184         Переходит к следующей итерации — continue;
187       Объявляет — const UObject* OuterIter = Obj->GetOuter();
188       Объявляет — bool bIsInRoot = false;
189       Цикл с условием — while (OuterIter)
191         Если (AllowedRoots.Contains(OuterIter))
193           Записывает в bIsInRoot значение true
194           Выходит из ближайшего цикла или switch — break;
196         Записывает в OuterIter значение OuterIter->GetOuter()
198       Если (!bIsInRoot)
200         Переходит к следующей итерации — continue;
203       Вызывает PendingRefs.Add(Obj)
205     Вызывает ScratchRefs.Reset()
215 Ветка препроцессора — #if UE_INTERNAL_UNIVERSAL_PLACEHOLDERS
216   Вызывает checkf(!bFilterEditorOnly, TEXT("Cannot reliably filter editor only objects in this configuration"))
217   Перебор — for(const UObject* Root : OutRoots)
219     Объявляет — TArray<UObject*> ObjectInners;
220     Вызывает GetObjectsWithOuter(Root, ObjectInners, EGetObjectsFlags::IncludeNestedObjects, RF_Transient)
221     Вызывает OutExports.Append(ObjectInners)
```

<a id="sym-1426392"></a>

## UE::Private::GatherExports::__anonc802a1ed0202

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 142 · function

```
UE::Private::GatherExports::__anonc802a1ed0202(const UObject* Obj)
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — []
142 Возвращает IsValid(Obj)
```

<a id="sym-1426393"></a>

## UE::Private::GatherExports::__anonc802a1ed0302

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 161 · function

```
UE::Private::GatherExports::__anonc802a1ed0302(const UObject& A, const UObject& B)
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — []
161 Возвращает A.GetFName().LexicalLess(B.GetFName())
```

<a id="sym-1426394"></a>

## UE::Private::WriteObjectPath

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 226 · function

```
void UE::Private::WriteObjectPath(FUtf8StringBuilderBase & OutPath,const UObject * ForObject,const UObject * OuterLimit)
```

AST · строки 226–248

```
228 Объявляет — const auto WriteObjectPathImpl = [&OutPath, OuterLimit](const UObject* ForObject, auto Self) { check(ForObject); // ofpa files still have an outer package, but the GetPackage() terminator // will not be reachable via the outer chain, replace any encoutered UPackage // w/ the OuterLimit (acquired via GetPackage) when serializing: if(Cast<UPackage>(ForObject) && ForObject != OuterLimit) { ForObject = OuterLimit; } if (ForObject == OuterLimit) { return; } Self(ForObject->GetOuter(), Self); OutPath << "/"; OutPath << ForObject->GetName(); };
247 Вызывает WriteObjectPathImpl(ForObject, WriteObjectPathImpl)
```

<a id="sym-1426395"></a>

## UE::Private::WriteObjectPath::__anonc802a1ed0402

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 229 · function

```
UE::Private::WriteObjectPath::__anonc802a1ed0402(const UObject* ForObject, auto Self)
```

Лямбда AST · строки 229–246

```
228 Захват лямбды — [&OutPath, OuterLimit]
230 Вызывает check(ForObject)
234 Если (Cast<UPackage>(ForObject) && ForObject != OuterLimit)
236   Записывает в ForObject значение OuterLimit
239 Если (ForObject == OuterLimit)
241   Завершает вызов без значения
243 Вызывает Self(ForObject->GetOuter(), Self)
244 Операция — OutPath << "/"
245 Операция — OutPath << ForObject->GetName()
```

<a id="sym-1426396"></a>

## UE::Private::WriteFieldPath

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 250 · function

```
void UE::Private::WriteFieldPath(FUtf8StringBuilderBase & OutPath,const FField * ForField,const UObject * OuterLimit)
```

AST · строки 250–279

```
252 Объявляет — const auto WriteWriteFieldPathImpl = [&OutPath, OuterLimit](const UObject* ForObject, const FField* ForField, auto Self) { if (ForObject == OuterLimit) { return; } if (ForField) { FFieldVariant Owner = ForField->GetOwnerVariant(); Self(Owner.ToUObject(), Owner.ToField(), Self); } else if (ForObject) { Self(ForObject->GetOuter(), nullptr, Self); } OutPath << "/"; if (ForObject) { OutPath << ForObject->GetName(); } else { check(ForField); OutPath << ForField->GetName(); } };
278 Вызывает WriteWriteFieldPathImpl(nullptr, ForField, WriteWriteFieldPathImpl)
```

<a id="sym-1426397"></a>

## UE::Private::WriteFieldPath::__anonc802a1ed0502

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 253 · function

```
UE::Private::WriteFieldPath::__anonc802a1ed0502(const UObject* ForObject, const FField* ForField, auto Self)
```

Лямбда AST · строки 253–277

```
252 Захват лямбды — [&OutPath, OuterLimit]
254 Если (ForObject == OuterLimit)
256   Завершает вызов без значения
258 Если (ForField)
260   Объявляет — FFieldVariant Owner = ForField->GetOwnerVariant();
261   Вызывает Self(Owner.ToUObject(), Owner.ToField(), Self)
263 Иначе
263   Если (ForObject)
265     Вызывает Self(ForObject->GetOuter(), nullptr, Self)
267 Операция — OutPath << "/"
268 Если (ForObject)
270   Операция — OutPath << ForObject->GetName()
272 Иначе
274   Вызывает check(ForField)
275   Операция — OutPath << ForField->GetName()
```

<a id="sym-1426398"></a>

## UE::Private::FJsonStringifyImpl::FJsonStringifyImpl

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 281 · function

```
UE::Private::FJsonStringifyImpl::FJsonStringifyImpl(TConstArrayView<const UObject * > Roots,const FJsonStringifyOptions & Options)
```

AST · строки 281–303

```
282 Инициализирует — : WriteOptions(Options) , MemoryWriter(Result) , Writer(FJsonWriter::Create(&MemoryWriter)) , CurrentObject(nullptr) , RootPackage(nullptr)
288 Объявляет — const bool bFilterEditorOnly = (Options.Flags & EJsonStringifyFlags::FilterEditorOnlyData) != EJsonStringifyFlags::Default;
289 Объявляет — TArray<const UObject*> Exports;
292 Если (Roots.Num() == 1 && Roots[0] && Roots[0]->IsA<UPackage>())
294   Записывает в RootPackage значение Cast<UPackage>(Roots[0])
296 Вызывает GatherExports(Roots, {}, bFilterEditorOnly, RootObjects, Exports)
298 Записывает в ObjectsToExport значение TSet<const UObject*>(Exports)
300 Вызывает MemoryWriter.SetIsPersistent(true)
301 Вызывает MemoryWriter.SetFilterEditorOnly(bFilterEditorOnly)
302 Вызывает MemoryWriter.SetIsTextFormat(true)
```

<a id="sym-1426399"></a>

## UE::Private::FJsonStringifyImpl::ToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 305 · function

```
FUtf8String UE::Private::FJsonStringifyImpl::ToJson()
```

AST · строки 305–313

```
307 Вызывает ToJsonBytes()
311 Объявляет — TArray<ANSICHAR>& ResultTyped = reinterpret_cast<TArray<ANSICHAR>&>(Result);
312 Возвращает FUtf8String(MoveTemp(ResultTyped))
```

<a id="sym-1426400"></a>

## UE::Private::FJsonStringifyImpl::WriteObjectAsJsonToWriter

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 315 · function

```
void UE::Private::FJsonStringifyImpl::WriteObjectAsJsonToWriter(const UObject * OwningObject,const UObject * InObject,TSharedRef<FJsonWriter> WriterToUse)
```

AST · строки 315–337

```
317 Если (CurrentScope)
319   Вызывает CurrentScope->Apply()
322 Если (InObject && InObject->IsIn(OwningObject) && ObjectsToExport.Contains(InObject) && !ObjectsExported.Contains(InObject))
326   Вызывает ObjectsExported.Add(InObject)
327   Объявляет — TSharedRef<FJsonWriter> RootWriter = Writer;
328   Записывает в Writer значение WriterToUse
329   Вызывает WriteObjectToJson(InObject)
330   Записывает в Writer значение RootWriter
332 Иначе
335   Вызывает WriterToUse->WriteValueInline(FUtf8StringView(WriteObjectReference(InObject)))
```

<a id="sym-1426401"></a>

## UE::Private::FJsonStringifyImpl::WriteFieldReferenceTo

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 339 · function

```
void UE::Private::FJsonStringifyImpl::WriteFieldReferenceTo(const UObject * OwningObject,const FField * Value,TSharedRef<FJsonWriter> WriterToUse)
```

AST · строки 339–342

```
341 Вызывает WriterToUse->WriteValueInline(FUtf8StringView(WriteFieldReference(Value)))
```

<a id="sym-1426402"></a>

## UE::Private::FJsonStringifyImpl::WriteObjectAsJsonToArchive

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 344 · function

```
void UE::Private::FJsonStringifyImpl::WriteObjectAsJsonToArchive(const UObject * OwningObject,const UObject * InObject,FArchive * ArchiveToUse,int32 InitialIndentLevel)
```

AST · строки 344–349

```
346 Объявляет — TSharedRef<FJsonWriter> JsonWriter = FJsonWriter::Create(ArchiveToUse, InitialIndentLevel);
347 Вызывает JsonWriter->HACK_SetPreviousTokenWritten()
348 Вызывает WriteObjectAsJsonToWriter(OwningObject, InObject, JsonWriter)
```

<a id="sym-1426403"></a>

## UE::Private::FJsonStringifyImpl::ToJsonBytes

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 351 · function

```
void UE::Private::FJsonStringifyImpl::ToJsonBytes()
```

AST · строки 351–374

```
353 Если (RootObjects.Num() == 0)
355   Завершает вызов без значения
359 Вызывает Writer->WriteObjectStart()
360 Вызывает Writer->WriteIdentifierPrefix(UE_JSON_ROOT_OBJECTS_KEY_TCHAR)
361 Вызывает Writer->WriteArrayStartInline()
362 Вызывает Writer->WriteLineTerminator()
363 Перебор — for (const UObject* Object : RootObjects)
365   Вызывает ObjectsExported.Add(Object)
366   Вызывает WriteObjectToJson(Object)
368 Вызывает Writer->WriteArrayEnd()
370 Вызывает WritePackageSummary()
372 Вызывает Writer->WriteObjectEnd()
```

<a id="sym-1426404"></a>

## UE::Private::FJsonStringifyImpl::WriteObjectToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 376 · function

```
void UE::Private::FJsonStringifyImpl::WriteObjectToJson(const UObject * Object)
```

AST с фрагментами · строки 376–412

```
378 Записывает в CurrentObject значение Object
381 Объявляет — const UObject* const Archetype = Object->GetArchetype();
382 Объявляет — const UClass* const ArchetypeClass = Archetype ? Archetype->GetClass() : nullptr;
383 Вызывает Writer->WriteObjectStartInline()
385 Вызывает WriteNativeObjectData()
387 Ветка препроцессора — #if WITH_EDITORONLY_DATA
389   Если (!TryWriteInstanceDataObjectProperties(Object))
389     Операция — 
392 Цикл — for (TFieldIterator<FProperty> FieldIt(Object->GetClass()); FieldIt; ++FieldIt)
394   Объявляет — FProperty* Property = *FieldIt;
395   Объявляет — const UObject* ValidatedArchtype = ArchetypeClass && ArchetypeClass->IsChildOf(Property->GetOwnerClass()) ? Archetype : nullptr;
398   Вызывает WriteIdentifierAndValueToJson(Object, ValidatedArchtype, Property)
407 Вызывает WriteIndirectlyReferencedContainedObjects(Object)
408 Вызывает Writer->WriteObjectEnd()
411 Записывает в CurrentObject значение CurrentObject->GetOuter()
```

<a id="sym-1426405"></a>

## UE::Private::FJsonStringifyImpl::WriteNativeObjectData

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 414 · function

```
void UE::Private::FJsonStringifyImpl::WriteNativeObjectData()
```

AST с фрагментами · строки 414–468

```
416 Объявляет — const UObject* Object = CurrentObject;
417 Вызывает check(Object)
420 Вызывает Writer->WriteIdentifierPrefix(UE_JSON_OBJECT_INSTANCE_KEY_TCHAR)
421 Вызывает Writer->WriteObjectStartInline()
422 Вызывает Writer->WriteValue(UE_JSON_OBJECT_NAME_KEY_TCHAR, Object->GetName())
423 Вызывает Writer->WriteUtf8Value(UE_JSON_OBJECT_CLASS_KEY_TCHAR, WriteObjectReference(Object->GetClass()))
424 Вызывает Writer->WriteValue(UE_JSON_OBJECT_FLAGS_KEY_TCHAR, Object->GetFlags() & RF_Load)
425 Вызывает Writer->WriteObjectEnd()
429 Если (!(WriteOptions.Flags & EJsonStringifyFlags::DisableNativeSerializers))
435   Ветка препроцессора — #if WITH_TEXT_ARCHIVE_SUPPORT
436     Объявляет — TArray<uint8> StructuredData = StructuredDataToJson(Object, Writer->GetIndentLevel());
437     Если (!StructuredData.IsEmpty())
439       Вызывает Writer->WriteIdentifierPrefix(UE_JSON_OBJECT_STRUCTURED_DATA_KEY_TCHAR)
440       Вызывает Writer->WriteJsonRaw(FAnsiStringView((ANSICHAR*)StructuredData.GetData(), StructuredData.Num()))
442     Фрагмент с неоднозначным синтаксисом — else
446   Объявляет — TArray<uint8> SerialData = SerialDataToJson(Object, Writer->GetIndentLevel());
447   Если (!SerialData.IsEmpty())
449     Вызывает Writer->WriteIdentifierPrefix(UE_JSON_OBJECT_SERIAL_DATA_KEY_TCHAR)
450     Вызывает Writer->WriteJsonRaw(FAnsiStringView((ANSICHAR*)SerialData.GetData(), SerialData.Num()))
458 Если (const UClass* AsClass = Cast<UClass>(Object))
460   Если (const void* SCD = const_cast<UClass*>(AsClass)->GetSparseClassData(EGetSparseClassDataMethod::ReturnIfNull))
462     Объявляет — const UScriptStruct* SCDStruct = AsClass->GetSparseClassDataStruct();
463     Объявляет — const void* DefaultSCD = AsClass->GetArchetypeForSparseClassData();
464     Объявляет — const UScriptStruct* DefaultSCDStruct = AsClass->GetSparseClassDataArchetypeStruct();
465     Вызывает WriteStructToJsonWithIdentifier(UE_JSON_OBJECT_SPARSE_CLASS_DATA_KEY_TCHAR, SCD, DefaultSCD, SCDStruct, DefaultSCDStruct)
```

<a id="sym-1426406"></a>

## UE::Private::FJsonStringifyImpl::TryWriteInstanceDataObjectProperties

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 471 · function

```
bool UE::Private::FJsonStringifyImpl::TryWriteInstanceDataObjectProperties(const UObject * ForObject)
```

AST · строки 471–494

```
473 Ветка препроцессора — #if !UE_INTERNAL_UNIVERSAL_PLACEHOLDERS
475   Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
476   Если (!SerializeContext || !SerializeContext->bImpersonateProperties)
478     Возвращает false
482 Объявляет — UE::FPropertyBagRepository& Repository = UE::FPropertyBagRepository::Get();
483 Объявляет — const UObject* InstanceDataObject = Repository.FindInstanceDataObject(ForObject);
484 Если (!InstanceDataObject)
486   Возвращает false
489 Цикл — for (TFieldIterator<FProperty> FieldIt(InstanceDataObject->GetClass()); FieldIt; ++FieldIt)
491   Вызывает WriteIdentifierAndValueToJson(InstanceDataObject, nullptr, *FieldIt)
493 Возвращает true
```

<a id="sym-1426407"></a>

## UE::Private::FJsonStringifyImpl::WriteIndirectlyReferencedContainedObjects

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 497 · function

```
void UE::Private::FJsonStringifyImpl::WriteIndirectlyReferencedContainedObjects(const UObject * ForObject)
```

AST · строки 497–528

```
499 Объявляет — TArray<const UObject*> UnwrittenInners;
500 Вызывает ForEachObjectWithOuter(ForObject, [this, &UnwrittenInners](UObject* ObjectToExport) { if(ObjectsToExport.Contains(ObjectToExport) && !ObjectsExported.Contains(ObjectToExport)) { UnwrittenInners.Add(ObjectToExport); } }, EGetObjectsFlags::None, RF_Transient)
510 Если (UnwrittenInners.Num() == 0)
512   Завершает вызов без значения
515 Вызывает UnwrittenInners.Sort([](const UObject& A, const UObject& B) { return A.GetName().Compare(B.GetName()) < 0; })
520 Вызывает Writer->WriteIdentifierPrefix(UE_JSON_OBJECT_INDIRECTLY_REFERENCED_KEY_TCHAR)
521 Вызывает Writer->WriteArrayStartInline()
522 Вызывает Writer->WriteLineTerminator()
523 Перебор — for (const UObject* Object : UnwrittenInners)
525   Вызывает WriteObjectToJson(Object)
527 Вызывает Writer->WriteArrayEnd()
```

<a id="sym-1426408"></a>

## UE::Private::FJsonStringifyImpl::WriteIndirectlyReferencedContainedObjects::__anonc802a1ed0602

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 502 · function

```
UE::Private::FJsonStringifyImpl::WriteIndirectlyReferencedContainedObjects::__anonc802a1ed0602(UObject* ObjectToExport)
```

Лямбда AST · строки 502–507

```
501 Захват лямбды — [this, &UnwrittenInners]
503 Если (ObjectsToExport.Contains(ObjectToExport) && !ObjectsExported.Contains(ObjectToExport))
505   Вызывает UnwrittenInners.Add(ObjectToExport)
```

<a id="sym-1426409"></a>

## UE::Private::FJsonStringifyImpl::WriteIndirectlyReferencedContainedObjects::__anonc802a1ed0702

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 515 · function

```
UE::Private::FJsonStringifyImpl::WriteIndirectlyReferencedContainedObjects::__anonc802a1ed0702(const UObject& A, const UObject& B)
```

Лямбда AST · строки 515–515

```
515 Захват лямбды — []
515 Возвращает A.GetName().Compare(B.GetName()) < 0
```

<a id="sym-1426410"></a>

## UE::Private::FJsonStringifyImpl::WriteObjectReference

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 530 · function

```
FUtf8String UE::Private::FJsonStringifyImpl::WriteObjectReference(const UObject * ForObject) const
```

AST с фрагментами · строки 530–548

```
534 Если (!ForObject || !IsValid(ForObject) || (ForObject->HasAnyFlags(RF_Transient) && !ForObject->IsNative()))
538   Возвращает UE_JSON_OBJECT_REF_PREFIX UE_JSON_REF_NONE
544 Объявляет — TUtf8StringBuilder<256> Reference;
545 Операция — Reference << UE_JSON_OBJECT_REF_PREFIX
546 Операция — Reference << ForObject->GetPathName()
547 Возвращает FUtf8String(Reference)
```

<a id="sym-1426411"></a>

## UE::Private::FJsonStringifyImpl::WriteFieldReference

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 550 · function

```
FUtf8String UE::Private::FJsonStringifyImpl::WriteFieldReference(const FField * Value) const
```

AST с фрагментами · строки 550–563

```
552 Если (!Value)
554   Возвращает UE_JSON_FIELD_REF_PREFIX UE_JSON_REF_NONE
559 Объявляет — TUtf8StringBuilder<256> Reference;
560 Операция — Reference << UE_JSON_FIELD_REF_PREFIX
561 Операция — Reference << Value->GetPathName()
562 Возвращает FUtf8String(Reference)
```

<a id="sym-1426412"></a>

## UE::Private::FJsonStringifyImpl::WriteIdentifierAndValueToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 565 · function

```
void UE::Private::FJsonStringifyImpl::WriteIdentifierAndValueToJson(const void * Container,const void * DefaultContainer,const FProperty * Property)
```

AST · строки 565–637

```
567 Если (!Property->ShouldSerializeValue(MemoryWriter))
569   Завершает вызов без значения
572 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
575   Если (const FVCellProperty* VerseProperty = CastField<FVCellProperty>(Property))
577     Завершает вызов без значения
583 Объявляет — bool bMatchesDefault = DefaultContainer != nullptr && IsDeltaEncoding();
584 Цикл — for (int32 Idx = 0; Idx < Property->ArrayDim && bMatchesDefault; ++Idx)
586   Объявляет — const void* Value = Property->ContainerPtrToValuePtr<void>(Container, Idx);
587   Объявляет — const void* ArchetypeValue = Property->ContainerPtrToValuePtr<void>(DefaultContainer, Idx);
589   Объявляет — FString StringValue;
590   Вызывает Property->ExportText_Direct(StringValue, Value, Value, nullptr, PPF_ForDiff)
591   Если (ArchetypeValue)
593     Объявляет — FString DefaultStringValue;
594     Вызывает Property->ExportText_Direct(DefaultStringValue, ArchetypeValue, ArchetypeValue, nullptr, PPF_ForDiff)
595     Записывает в bMatchesDefault значение DefaultStringValue.Equals(StringValue)
599 Если (bMatchesDefault)
601   Завершает вызов без значения
604 Объявляет — FPendingScope PropertyIdentifier(this, [Impl = this, Property]() { Impl->Writer->WriteIdentifierPrefix(Property->GetName()); });
609 Если (Property->ArrayDim > 1)
612   Объявляет — FPendingScope ArrayIdentifier(this, [Impl = this]() { Impl->Writer->WriteArrayStartInline(); Impl->Writer->WriteLineTerminator(); }, [Impl = this]() { Impl->Writer->WriteArrayEnd(); } );
622   Цикл — for (int32 Index = 0; Index < Property->ArrayDim; ++Index)
624     Вызывает WriteValueToJson( Property->ContainerPtrToValuePtr<void>(Container, Index), DefaultContainer ? Property->ContainerPtrToValuePtr<void>(DefaultContainer, Index) : nullptr, Property)
630 Иначе
632   Вызывает WriteValueToJson( Property->ContainerPtrToValuePtr<void>(Container), DefaultContainer ? Property->ContainerPtrToValuePtr<void>(DefaultContainer) : nullptr, Property)
```

<a id="sym-1426413"></a>

## UE::Private::FJsonStringifyImpl::WriteIdentifierAndValueToJson::__anonc802a1ed0802

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 605 · function

```
UE::Private::FJsonStringifyImpl::WriteIdentifierAndValueToJson::__anonc802a1ed0802()
```

Лямбда AST · строки 605–607

```
604 Захват лямбды — [Impl = this, Property]
606 Вызывает Impl->Writer->WriteIdentifierPrefix(Property->GetName())
```

<a id="sym-1426414"></a>

## UE::Private::FJsonStringifyImpl::WriteIdentifierAndValueToJson::__anonc802a1ed0902

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 613 · function

```
UE::Private::FJsonStringifyImpl::WriteIdentifierAndValueToJson::__anonc802a1ed0902()
```

Лямбда AST · строки 613–616

```
612 Захват лямбды — [Impl = this]
614 Вызывает Impl->Writer->WriteArrayStartInline()
615 Вызывает Impl->Writer->WriteLineTerminator()
```

<a id="sym-1426415"></a>

## UE::Private::FJsonStringifyImpl::WriteIdentifierAndValueToJson::__anonc802a1ed0a02

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 618 · function

```
UE::Private::FJsonStringifyImpl::WriteIdentifierAndValueToJson::__anonc802a1ed0a02()
```

Лямбда AST · строки 618–620

```
617 Захват лямбды — [Impl = this]
619 Вызывает Impl->Writer->WriteArrayEnd()
```

<a id="sym-1426416"></a>

## UE::Private::FJsonStringifyImpl::WriteValueToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 639 · function

```
void UE::Private::FJsonStringifyImpl::WriteValueToJson(const void * Value,const void * DefaultValue,const FProperty * Property)
```

AST · строки 639–680

```
641 Объявляет — bool bHandledAsAggregate = true;
642 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
645   Вызывает WriteStructToJson(Value, DefaultValue, StructProperty->Struct, StructProperty->Struct)
647 Иначе
647   Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
649     Объявляет — const TObjectPtr<const UObject>* ObjectPtr = static_cast<const TObjectPtr<const UObject>*>(Value);
651     Объявляет — const UObject* Object = ObjectPtr->Get();
652     Вызывает WriteObjectAsJsonToWriter(CurrentObject, Object, Writer)
655   Иначе
655     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
657       Вызывает WriteArrayToJson(Value, ArrayProperty)
659     Иначе
659       Если (const FSetProperty* SetProperty = CastField<FSetProperty>(Property))
661         Вызывает WriteSetToJson(Value, SetProperty)
663       Иначе
663         Если (const FMapProperty* MapProperty = CastField<FMapProperty>(Property))
665           Вызывает WriteMapToJson(Value, MapProperty)
667         Иначе
667           Если (const FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(Property))
669             Вызывает WriteOptionalToJson(Value, OptionalProperty)
671           Иначе
673             Записывает в bHandledAsAggregate значение false
676 Если (!bHandledAsAggregate)
678   Вызывает WriteIntrinsicToJson(Value, Property)
```

<a id="sym-1426417"></a>

## UE::Private::FJsonStringifyImpl::WriteIntrinsicToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 682 · function

```
void UE::Private::FJsonStringifyImpl::WriteIntrinsicToJson(const void * Value,const FProperty * Property)
```

AST с фрагментами · строки 682–777

```
684 Объявляет — const FName ReferenceProperty{"ReferenceProperty"};
685 Если (Property->GetClass()->GetFName() == ReferenceProperty)
687   Завершает вызов без значения
690 Если (CurrentScope)
692   Вызывает CurrentScope->Apply()
696 Если (const FBoolProperty* BoolProp = CastField<FBoolProperty>(Property))
698   Объявляет — bool bValue = BoolProp->GetPropertyValue(Value);
699   Вызывает Writer->WriteValueInline(bValue)
701 Иначе
701   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
704     Объявляет — uint8 ValueAsIntrinsic = *(uint8*)Value;
705     Если (const UEnum* EnumDef = ByteProperty->Enum)
707       Объявляет — FString StringValue = EnumDef->GetValueOrBitfieldAsAuthoredNameString(ValueAsIntrinsic);
708       Вызывает Writer->WriteValueInline(StringValue)
710     Иначе
712       Вызывает Writer->WriteValueInline(ValueAsIntrinsic)
715   Иначе
715     Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
718       Объявляет — const UEnum* EnumDef = EnumProperty->GetEnum();
719       Объявляет — FString StringValue = EnumDef->GetValueOrBitfieldAsAuthoredNameString( EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(Value));
721       Вызывает Writer->WriteValueInline(StringValue)
723     Иначе
723       Если ( const FTextProperty* TextProperty = CastField<FTextProperty>(Property))
725         Объявляет — FText ValueAsText = *(FText*)Value;
726         Вызывает Writer->WriteValueInline(ValueAsText)
728       Иначе
728         Если ( const FFloatProperty* AsFloatProperty = CastField<FFloatProperty>(Property))
730           Объявляет — float ValueAsIntrinsic = *(float*)Value;
731           Если (FMath::IsFinite(ValueAsIntrinsic))
733             Вызывает Writer->WriteValueInline(ValueAsIntrinsic)
735           Иначе
737             Вызывает Writer->WriteValueInline(TEXT("inf"))
741         Иначе
741           Если ( const FDoubleProperty* AsDoubleProperty = CastField<FDoubleProperty>(Property))
743             Объявляет — double ValueAsIntrinsic = *(double*)Value;
744             Если (FMath::IsFinite(ValueAsIntrinsic))
746               Вызывает Writer->WriteValueInline(ValueAsIntrinsic)
748             Иначе
750               Вызывает Writer->WriteValueInline(TEXT("inf"))
753 Операция — #define INTRINSIC_TABLE \ INTRINSIC_ENTRY(FInt8Property, int8) \ INTRINSIC_ENTRY(FInt16Property, int16) \ INTRINSIC_ENTRY(FIntProperty, int32) \ INTRINSIC_ENTRY(FInt64Property, int64) \ INTRINSIC_ENTRY(FUInt16Property, uint16) \ INTRINSIC_ENTRY(FUInt32Property, uint32) \ INTRINSIC_ENTRY(FUInt64Property, uint64)
762 Операция — #define INTRINSIC_ENTRY(FPropertyType, intrinsic_type) \ else if (const FPropertyType* As##intrinsic_type = CastField<FPropertyType>(Property)) \ { \ intrinsic_type ValueAsIntrinsic = *(intrinsic_type*)Value; \ Writer->WriteValueInline(ValueAsIntrinsic); \ }
768 Операция — INTRINSIC_TABLE
769 Операция — #undef INTRINSIC_ENTRY
770 Операция — #undef INTRINSIC_TABLE
771 Операция — else { FString StringValue; Property->ExportText_Direct(StringValue, Value, Value, nullptr, PPF_None); Writer->WriteValueInline(StringValue); }
```

<a id="sym-1426418"></a>

## UE::Private::FJsonStringifyImpl::WriteStructToJsonWithIdentifier

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 779 · function

```
void UE::Private::FJsonStringifyImpl::WriteStructToJsonWithIdentifier(const TCHAR * Identifier,const void * StructInstance,const void * DefaultInstance,const UScriptStruct * Struct,const UScriptStruct * DefaultStruct)
```

AST · строки 779–792

```
781 Вызывает check(StructInstance && Struct)
782 Объявляет — FPendingScope StructIdentifier(this, [Impl = this, Identifier]() { Impl->Writer->WriteIdentifierPrefix(Identifier); });
787 Вызывает WriteStructToJson( StructInstance, DefaultInstance, Struct, DefaultStruct)
```

<a id="sym-1426419"></a>

## UE::Private::FJsonStringifyImpl::WriteStructToJsonWithIdentifier::__anonc802a1ed0b02

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 783 · function

```
UE::Private::FJsonStringifyImpl::WriteStructToJsonWithIdentifier::__anonc802a1ed0b02()
```

Лямбда AST · строки 783–785

```
782 Захват лямбды — [Impl = this, Identifier]
784 Вызывает Impl->Writer->WriteIdentifierPrefix(Identifier)
```

<a id="sym-1426420"></a>

## UE::Private::FJsonStringifyImpl::WriteStructToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 794 · function

```
void UE::Private::FJsonStringifyImpl::WriteStructToJson(const void * StructInstance,const void * DefaultInstance,const UScriptStruct * Struct,const UScriptStruct * DefaultStruct)
```

AST · строки 794–863

```
797 Объявляет — const FInstancedStruct* StructInstanceTyped = Struct == FInstancedStruct::StaticStruct() ? static_cast<const FInstancedStruct*>(StructInstance) : nullptr;
799 Объявляет — const FInstancedStruct* DefaultInstanceTyped = DefaultStruct == FInstancedStruct::StaticStruct() ? static_cast<const FInstancedStruct*>(DefaultInstance) : nullptr;
801 Объявляет — const UScriptStruct* InstancedStructType = StructInstanceTyped ? StructInstanceTyped->GetScriptStruct() : nullptr;
803 Объявляет — const UScriptStruct* DefaultInstancedStructType = DefaultInstanceTyped ? DefaultInstanceTyped->GetScriptStruct() : nullptr;
812 Объявляет — const UPropertyBag* const PropertyBag = Cast<UPropertyBag>(InstancedStructType);
813 Объявляет — const bool bWriteStructType = InstancedStructType && !PropertyBag;
816 Объявляет — TUniquePtr<FInstancedStruct> FallbackStruct;
817 Если (InstancedStructType)
819   Записывает в StructInstance значение StructInstanceTyped->GetMemory()
820   Записывает в Struct значение InstancedStructType
821   Если (DefaultInstanceTyped)
823     Записывает в DefaultInstance значение DefaultInstanceTyped->GetMemory()
824     Записывает в DefaultStruct значение DefaultInstancedStructType
826   Иначе
829     Записывает в FallbackStruct значение MakeUnique<FInstancedStruct>(InstancedStructType)
830     Записывает в DefaultInstance значение FallbackStruct.Get()->GetMemory()
831     Записывает в DefaultStruct значение InstancedStructType
835 Объявляет — FPendingScope ObjectStartIdentifier( this, [Impl = this, InstancedStructType, bWriteStructType, PropertyBag]() { Impl->Writer->WriteObjectStartInline(); if(PropertyBag) { Impl->WritePropertyBagDescToJson(PropertyBag); } else if(bWriteStructType) { Impl->Writer->WriteUtf8Value(UE_JSON_SCRIPTSTRUCT_TCHAR, Impl->WriteObjectReference(InstancedStructType)); } }, [Impl = this]() { Impl->Writer->WriteObjectEnd(); } );
855 Цикл — for (TFieldIterator<FProperty> PropertyIt(Struct); PropertyIt; ++PropertyIt)
857   Объявляет — FProperty* Property = *PropertyIt;
858   Вызывает WriteIdentifierAndValueToJson( StructInstance, Property->IsInContainer(const_cast<UScriptStruct*>(DefaultStruct)) ? DefaultInstance : nullptr, Property)
```

<a id="sym-1426421"></a>

## UE::Private::FJsonStringifyImpl::WriteStructToJson::__anonc802a1ed0c02

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 838 · function

```
UE::Private::FJsonStringifyImpl::WriteStructToJson::__anonc802a1ed0c02()
```

Лямбда AST · строки 838–848

```
837 Захват лямбды — [Impl = this, InstancedStructType, bWriteStructType, PropertyBag]
839 Вызывает Impl->Writer->WriteObjectStartInline()
840 Если (PropertyBag)
842   Вызывает Impl->WritePropertyBagDescToJson(PropertyBag)
844 Иначе
844   Если (bWriteStructType)
846     Вызывает Impl->Writer->WriteUtf8Value(UE_JSON_SCRIPTSTRUCT_TCHAR, Impl->WriteObjectReference(InstancedStructType))
```

<a id="sym-1426422"></a>

## UE::Private::FJsonStringifyImpl::WriteStructToJson::__anonc802a1ed0d02

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 849 · function

```
UE::Private::FJsonStringifyImpl::WriteStructToJson::__anonc802a1ed0d02()
```

Лямбда AST · строки 849–849

```
849 Захват лямбды — [Impl = this]
849 Вызывает Impl->Writer->WriteObjectEnd()
```

<a id="sym-1426423"></a>

## UE::Private::FJsonStringifyImpl::WriteArrayToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 865 · function

```
void UE::Private::FJsonStringifyImpl::WriteArrayToJson(const void * ArrayInstance,const FArrayProperty * Array)
```

AST · строки 865–887

```
867 Если (CurrentScope)
869   Вызывает CurrentScope->Apply()
872 Вызывает Writer->WriteArrayStartInline()
873 Объявляет — FScriptArrayHelper ArrayHelper(Array, ArrayInstance);
874 Объявляет — const int32 ArrayNum = ArrayHelper.Num();
875 Если (ArrayNum != 0)
877   Вызывает Writer->WriteLineTerminator()
879 Цикл — for (int32 Index = 0; Index < ArrayNum; ++Index)
881   Объявляет — const void* Element = ArrayHelper.GetRawPtr(Index);
882   Объявляет — const FProperty* Property = Array->Inner;
883   Вызывает WriteValueToJson(Element, nullptr, Property)
886 Вызывает Writer->WriteArrayEnd()
```

<a id="sym-1426424"></a>

## UE::Private::FJsonStringifyImpl::WriteSetToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 889 · function

```
void UE::Private::FJsonStringifyImpl::WriteSetToJson(const void * SetInstance,const FSetProperty * SetProperty)
```

AST · строки 889–919

```
891 Если (CurrentScope)
893   Вызывает CurrentScope->Apply()
896 Вызывает Writer->WriteArrayStartInline()
897 Объявляет — FScriptSetHelper SetHelper(SetProperty, SetInstance);
900 Объявляет — int32 SetNum = SetHelper.Num();
901 Если (SetNum != 0)
903   Вызывает Writer->WriteLineTerminator()
905 Цикл — for (int32 Index = 0; SetNum; ++Index)
907   Если (!SetHelper.IsValidIndex(Index))
909     Переходит к следующей итерации — continue;
912   Операция — --SetNum
913   Объявляет — const void* Element = SetHelper.GetElementPtr(Index);
914   Объявляет — const FProperty* Property = SetProperty->ElementProp;
915   Вызывает WriteValueToJson(Element, nullptr, Property)
918 Вызывает Writer->WriteArrayEnd()
```

<a id="sym-1426425"></a>

## UE::Private::FJsonStringifyImpl::WriteMapToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 921 · function

```
void UE::Private::FJsonStringifyImpl::WriteMapToJson(const void * MapInstance,const FMapProperty * MapProperty)
```

AST · строки 921–972

```
923 Если (CurrentScope)
925   Вызывает CurrentScope->Apply()
928 Вызывает Writer->WriteArrayStartInline()
929 Объявляет — FScriptMapHelper MapHelper(MapProperty, MapInstance);
932 Объявляет — int32 MapNum = MapHelper.Num();
933 Если (MapNum != 0)
935   Вызывает Writer->WriteLineTerminator()
937 Цикл — for (int32 Index = 0; MapNum; ++Index)
939   Если (!MapHelper.IsValidIndex(Index))
941     Переходит к следующей итерации — continue;
944   Операция — --MapNum
945   Объявляет — const void* Key = MapHelper.GetKeyPtr(Index);
946   Объявляет — const FProperty* KeyProperty = MapProperty->KeyProp;
947   Объявляет — const void* Value = MapHelper.GetValuePtr(Index);
948   Объявляет — const FProperty* ValueProperty = MapProperty->ValueProp;
952   Вызывает Writer->WriteObjectStartInline()
955   Объявляет — FPendingScope PropertyIdentifier(this, [Impl = this]() { Impl->Writer->WriteIdentifierPrefix(UE_JSON_TMAP_KEY_KEY_TCHAR); });
959   Вызывает WriteValueToJson(Key, nullptr, KeyProperty)
962   Объявляет — FPendingScope PropertyIdentifier(this, [Impl = this]() { Impl->Writer->WriteIdentifierPrefix(UE_JSON_TMAP_VALUE_KEY_TCHAR); });
966   Вызывает WriteValueToJson(Value, nullptr, ValueProperty)
968   Вызывает Writer->WriteObjectEnd()
971 Вызывает Writer->WriteArrayEnd()
```

<a id="sym-1426426"></a>

## UE::Private::FJsonStringifyImpl::WriteMapToJson::__anonc802a1ed0e02

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 956 · function

```
UE::Private::FJsonStringifyImpl::WriteMapToJson::__anonc802a1ed0e02()
```

Лямбда AST · строки 956–958

```
955 Захват лямбды — [Impl = this]
957 Вызывает Impl->Writer->WriteIdentifierPrefix(UE_JSON_TMAP_KEY_KEY_TCHAR)
```

<a id="sym-1426427"></a>

## UE::Private::FJsonStringifyImpl::WriteMapToJson::__anonc802a1ed0f02

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 963 · function

```
UE::Private::FJsonStringifyImpl::WriteMapToJson::__anonc802a1ed0f02()
```

Лямбда AST · строки 963–965

```
962 Захват лямбды — [Impl = this]
964 Вызывает Impl->Writer->WriteIdentifierPrefix(UE_JSON_TMAP_VALUE_KEY_TCHAR)
```

<a id="sym-1426428"></a>

## UE::Private::FJsonStringifyImpl::WriteOptionalToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 974 · function

```
void UE::Private::FJsonStringifyImpl::WriteOptionalToJson(const void * OptionalInstnace,const FOptionalProperty * OptionalProperty)
```

AST · строки 974–990

```
976 Если (CurrentScope)
978   Вызывает CurrentScope->Apply()
980 Вызывает Writer->WriteObjectStartInline()
981 Если (const void* ValueAddress = static_cast<const void*>(OptionalProperty->GetValuePointerForReadOrReplaceIfSet(OptionalInstnace)))
983   Объявляет — FPendingScope PropertyIdentifier(this, [Impl = this]() { Impl->Writer->WriteIdentifierPrefix(UE_JSON_OPTIONAL_VALUE_KEY_TCHAR); });
987   Вызывает WriteValueToJson(ValueAddress, nullptr, OptionalProperty->GetValueProperty())
989 Вызывает Writer->WriteObjectEnd()
```

<a id="sym-1426429"></a>

## UE::Private::FJsonStringifyImpl::WriteOptionalToJson::__anonc802a1ed1002

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 984 · function

```
UE::Private::FJsonStringifyImpl::WriteOptionalToJson::__anonc802a1ed1002()
```

Лямбда AST · строки 984–986

```
983 Захват лямбды — [Impl = this]
985 Вызывает Impl->Writer->WriteIdentifierPrefix(UE_JSON_OPTIONAL_VALUE_KEY_TCHAR)
```

<a id="sym-1426430"></a>

## UE::Private::FJsonStringifyImpl::WritePropertyBagDescToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 992 · function

```
void UE::Private::FJsonStringifyImpl::WritePropertyBagDescToJson(const UPropertyBag * PropertyBag)
```

AST · строки 992–1005

```
994 Объявляет — const FArrayProperty* PropertyDescsProperty = CastFieldChecked<FArrayProperty>( PropertyBag->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UPropertyBag, PropertyDescs)));
997 Вызывает Writer->WriteIdentifierPrefix(UE_JSON_PROPERTYBAG_TCHAR)
998 Вызывает Writer->WriteObjectStartInline()
999 Вызывает Writer->WriteIdentifierPrefix(UE_JSON_PROPERTYDESCS_TCHAR)
1000 Вызывает WriteArrayToJson( PropertyDescsProperty->ContainerPtrToValuePtr<void>(PropertyBag), PropertyDescsProperty )
1004 Вызывает Writer->WriteObjectEnd()
```

<a id="sym-1426431"></a>

## UE::Private::FJsonStringifyImpl::SerialDataToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 1007 · function

```
TArray<uint8> UE::Private::FJsonStringifyImpl::SerialDataToJson(const UObject * Object,int32 InitialIndentLevel)
```

AST · строки 1007–1011

```
1009 Объявляет — FJsonStringifyArchive SerialData(Object, InitialIndentLevel, this, Versions, MemoryWriter.IsFilterEditorOnly());
1010 Возвращает SerialData.ToJson()
```

<a id="sym-1426432"></a>

## UE::Private::FJsonStringifyImpl::StructuredDataToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 1014 · function

```
TArray<uint8> UE::Private::FJsonStringifyImpl::StructuredDataToJson(const UObject * Object,int32 InitialIndentLevel)
```

AST · строки 1014–1018

```
1016 Объявляет — FJsonStringifyStructuredArchive StructuredData(Object, InitialIndentLevel, this, Versions, MemoryWriter.IsFilterEditorOnly());
1017 Возвращает StructuredData.ToJson()
```

<a id="sym-1426433"></a>

## UE::Private::FJsonStringifyImpl::WritePackageSummary

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 1021 · function

```
void UE::Private::FJsonStringifyImpl::WritePackageSummary()
```

AST · строки 1021–1040

```
1023 Объявляет — FPendingScope PackageSummary(this, [this]() { Writer->WriteIdentifierPrefix(UE_JSON_PACKAGE_SUMMARY_KEY_TCHAR); Writer->WriteObjectStartInline(); }, [this]() { Writer->WriteObjectEnd(); } );
1035 Вызывает WriteCustomVersions()
1036 Вызывает WritePackageMetadata()
1037 Ветка препроцессора — #if UE_INTERNAL_UNIVERSAL_PLACEHOLDERS
1038   Вызывает WriteLinkerTables()
```

<a id="sym-1426434"></a>

## UE::Private::FJsonStringifyImpl::WritePackageSummary::__anonc802a1ed1102

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 1025 · function

```
UE::Private::FJsonStringifyImpl::WritePackageSummary::__anonc802a1ed1102()
```

Лямбда AST · строки 1025–1028

```
1024 Захват лямбды — [this]
1026 Вызывает Writer->WriteIdentifierPrefix(UE_JSON_PACKAGE_SUMMARY_KEY_TCHAR)
1027 Вызывает Writer->WriteObjectStartInline()
```

<a id="sym-1426435"></a>

## UE::Private::FJsonStringifyImpl::WritePackageSummary::__anonc802a1ed1202

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 1030 · function

```
UE::Private::FJsonStringifyImpl::WritePackageSummary::__anonc802a1ed1202()
```

Лямбда AST · строки 1030–1032

```
1029 Захват лямбды — [this]
1031 Вызывает Writer->WriteObjectEnd()
```

<a id="sym-1426436"></a>

## UE::Private::FJsonStringifyImpl::WriteCustomVersions

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 1042 · function

```
void UE::Private::FJsonStringifyImpl::WriteCustomVersions()
```

AST · строки 1042–1075

```
1044 Ветка препроцессора — #if WITH_TEXT_ARCHIVE_SUPPORT
1045   Если (Versions.Num() == 0)
1047     Завершает вызов без значения
1050   Если (CurrentScope)
1052     Вызывает CurrentScope->Apply()
1056   Объявляет — TSet<FGuid> Encountered;
1057   Вызывает Versions.SetNum(Algo::StableRemoveIf(Versions, [&Encountered](const FCustomVersion& V) { if (Encountered.Contains(V.Key)) { return true; } else { Encountered.Add(V.Key); return false; } }))
1071   Вызывает Writer->WriteIdentifierPrefix(UE_JSON_CUSTOM_VERSIONS_KEY_TCHAR)
1072   Вызывает FJsonStringifyStructuredArchive::WriteCustomVersionValueInline(Versions, Writer->GetIndentLevel(), MemoryWriter)
1073   Вызывает Writer->HACK_SetPreviousTokenWrittenSquareClose()
```

<a id="sym-1426437"></a>

## UE::Private::FJsonStringifyImpl::WriteCustomVersions::__anonc802a1ed1302

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 1059 · function

```
UE::Private::FJsonStringifyImpl::WriteCustomVersions::__anonc802a1ed1302(const FCustomVersion& V)
```

Лямбда AST · строки 1059–1069

```
1058 Захват лямбды — [&Encountered]
1060 Если (Encountered.Contains(V.Key))
1062   Возвращает true
1064 Иначе
1066   Вызывает Encountered.Add(V.Key)
1067   Возвращает false
```

<a id="sym-1426438"></a>

## UE::Private::FJsonStringifyImpl::WritePackageMetadata

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 1077 · function

```
void UE::Private::FJsonStringifyImpl::WritePackageMetadata()
```

AST · строки 1077–1146

```
1079 Ветка препроцессора — #if WITH_METADATA
1080   Если (!RootPackage)
1082     Завершает вызов без значения
1085   Объявляет — const FPackageFileVersion& Version = RootPackage->GetLinkerPackageVersion();
1086   Если (!Version.IsCompatible( FPackageFileVersion(VER_LATEST_ENGINE_UE4, EUnrealEngineObjectUE5Version::METADATA_SERIALIZATION_OFFSET)) )
1089     Завершает вызов без значения
1091   Объявляет — const FMetaData& MetaData = const_cast<UPackage*>(RootPackage)->GetMetaData();
1092   Объявляет — const bool bHasObjectMetaData = MetaData.ObjectMetaDataMap.Num() > 0;
1093   Объявляет — const bool bHasRootMetaData = MetaData.RootMetaDataMap.Num() > 0;
1094   Объявляет — const bool bHasAnyMetadata = bHasObjectMetaData || bHasRootMetaData;
1095   Если (!bHasAnyMetadata)
1097     Завершает вызов без значения
1100   Объявляет — const auto WriteNameStringMap = [this](const TMap<FName, FString>& NameStringMap) { Writer->WriteArrayStartInline(); for(const TPair<FName, FString>& Values : NameStringMap) { Writer->WriteObjectStart(); Writer->WriteValue(TEXT("Key"), Values.Key.ToString()); Writer->WriteValue(TEXT("Value"), Values.Value); Writer->WriteObjectEnd(); } Writer->WriteArrayEnd(); };
1113   Если (CurrentScope)
1115     Вызывает CurrentScope->Apply()
1118   Вызывает Writer->WriteIdentifierPrefix(TEXT("PackageMetadata"))
1119   Вызывает Writer->WriteObjectStartInline()
1121   Если (bHasObjectMetaData)
1123     Вызывает Writer->WriteIdentifierPrefix(TEXT("ObjectMetadata"))
1124     Вызывает Writer->WriteArrayStartInline()
1125     Перебор — for(const TPair<FSoftObjectPath, TMap<FName, FString>>& ObjectMetaData : MetaData.ObjectMetaDataMap)
1127       Вызывает Writer->WriteObjectStart()
1129       Вызывает Writer->WriteValue(TEXT("Key"), ObjectMetaData.Key.ToString())
1131       Вызывает Writer->WriteIdentifierPrefix(TEXT("Values"))
1132       Вызывает WriteNameStringMap(ObjectMetaData.Value)
1134       Вызывает Writer->WriteObjectEnd()
1136     Вызывает Writer->WriteArrayEnd()
1138   Если (bHasRootMetaData)
1140     Вызывает Writer->WriteIdentifierPrefix(TEXT("RootMetadata"))
1141     Вызывает WriteNameStringMap(MetaData.RootMetaDataMap)
1144   Вызывает Writer->WriteObjectEnd()
```

<a id="sym-1426439"></a>

## UE::Private::FJsonStringifyImpl::WritePackageMetadata::__anonc802a1ed1402

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 1101 · function

```
UE::Private::FJsonStringifyImpl::WritePackageMetadata::__anonc802a1ed1402(const TMap<FName, FString>& NameStringMap)
```

Лямбда AST · строки 1101–1111

```
1100 Захват лямбды — [this]
1102 Вызывает Writer->WriteArrayStartInline()
1103 Перебор — for(const TPair<FName, FString>& Values : NameStringMap)
1105   Вызывает Writer->WriteObjectStart()
1106   Вызывает Writer->WriteValue(TEXT("Key"), Values.Key.ToString())
1107   Вызывает Writer->WriteValue(TEXT("Value"), Values.Value)
1108   Вызывает Writer->WriteObjectEnd()
1110 Вызывает Writer->WriteArrayEnd()
```

<a id="sym-1426440"></a>

## UE::Private::FJsonStringifyImpl::WriteLinkerTables

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 1149 · function

```
void UE::Private::FJsonStringifyImpl::WriteLinkerTables()
```

AST · строки 1149–1233

```
1151 Если (!RootPackage)
1153   Завершает вызов без значения
1156 Объявляет — FLinkerLoad* Linker = FLinkerLoad::FindExistingLinkerForPackage(RootPackage);
1157 Если (!Linker)
1159   Завершает вызов без значения
1162 Если (CurrentScope)
1164   Вызывает CurrentScope->Apply()
1170 Если (Linker->NameMap.Num() > 0)
1172   Вызывает Writer->WriteIdentifierPrefix(UE_JSON_LINKER_NAME_TABLE_KEY_TCHAR)
1173   Вызывает Writer->WriteArrayStartInline()
1174   Вызывает Writer->WriteLineTerminator()
1175   Перебор — for(FNameEntryId EntryId : Linker->NameMap)
1180     Вызывает Writer->WriteValueInline(FName::CreateFromDisplayId(EntryId, NAME_NO_NUMBER_INTERNAL).ToString())
1182   Вызывает Writer->WriteArrayEnd()
1197 Объявляет — const TArray<FObjectImport>& ImportMap = Linker->ImportMap;
1198 Если (ImportMap.Num() > 0)
1203   Объявляет — const auto BuildPath = [&ImportMap](int32 Idx, auto& Self, FUtf8StringBuilderBase& Result) -> void { const FObjectImport& Import = ImportMap[Idx]; if (!Import.OuterIndex.IsImport()) { Import.ObjectName.AppendString(Result); return; } const int32 OuterIdx = Import.OuterIndex.ToImport(); const FObjectImport& Outer = ImportMap[OuterIdx]; Self(OuterIdx, Self, Result); // Use ':' when the outer is not a package but the outer's outer is,
			// matching the SUBOBJECT_DELIMITER_CHAR convention in GetPathName.
			const UTF8CHAR Sep = (Outer.OuterIndex.IsImport() && ImportMap[Outer.OuterIndex.ToImport()].OuterIndex.IsNull()) ? UTF8CHAR(':') : UTF8CHAR('.'); Result << Sep; Import.ObjectName.AppendString(Result); };
1221   Вызывает Writer->WriteIdentifierPrefix(UE_JSON_LINKER_IMPORT_TABLE_KEY_TCHAR)
1222   Вызывает Writer->WriteArrayStartInline()
1223   Вызывает Writer->WriteLineTerminator()
1224   Цикл — for(int32 Idx = 0; Idx < ImportMap.Num(); ++Idx)
1226     Объявляет — TUtf8StringBuilder<256> Ref;
1227     Операция — Ref << UE_JSON_OBJECT_REF_PREFIX
1228     Вызывает BuildPath(Idx, BuildPath, Ref)
1229     Вызывает Writer->WriteValueInline(Ref.ToView())
1231   Вызывает Writer->WriteArrayEnd()
```

<a id="sym-1426441"></a>

## UE::Private::FJsonStringifyImpl::WriteLinkerTables::__anonc802a1ed1502

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 1204 · function

```
void UE::Private::FJsonStringifyImpl::WriteLinkerTables::__anonc802a1ed1502(int32 Idx, auto& Self, FUtf8StringBuilderBase& Result)
```

Лямбда AST · строки 1204–1219

```
1203 Захват лямбды — [&ImportMap]
1205 Объявляет — const FObjectImport& Import = ImportMap[Idx];
1206 Если (!Import.OuterIndex.IsImport())
1208   Вызывает Import.ObjectName.AppendString(Result)
1209   Завершает вызов без значения
1211 Объявляет — const int32 OuterIdx = Import.OuterIndex.ToImport();
1212 Объявляет — const FObjectImport& Outer = ImportMap[OuterIdx];
1213 Вызывает Self(OuterIdx, Self, Result)
1216 Объявляет — const UTF8CHAR Sep = (Outer.OuterIndex.IsImport() && ImportMap[Outer.OuterIndex.ToImport()].OuterIndex.IsNull()) ? UTF8CHAR(':') : UTF8CHAR('.');
1217 Операция — Result << Sep
1218 Вызывает Import.ObjectName.AppendString(Result)
```

<a id="sym-1426442"></a>

## UE::Private::FJsonStringifyImpl::IsDeltaEncoding

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 1236 · function

```
bool UE::Private::FJsonStringifyImpl::IsDeltaEncoding() const
```

AST · строки 1236–1239

```
1238 Возвращает !EnumHasAnyFlags(WriteOptions.Flags, EJsonStringifyFlags::DisableDeltaEncoding)
```

<a id="sym-1426443"></a>

## UE::Private::FJsonStringifyImpl::FPendingScope::FPendingScope

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 1241 · function

```
UE::Private::FJsonStringifyImpl::FPendingScope::FPendingScope(FJsonStringifyImpl * To,const TFunction<void ()> & Prefix)
```

Выполняет присваивание To->CurrentScope из this. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1241–1247

```
1246 Записывает в To->CurrentScope значение this
```

<a id="sym-1426444"></a>

## UE::Private::FJsonStringifyImpl::FPendingScope::FPendingScope

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 1249 · function

```
UE::Private::FJsonStringifyImpl::FPendingScope::FPendingScope(FJsonStringifyImpl * To,const TFunction<void ()> & Prefix,const TFunction<void ()> & Postfix)
```

Выполняет присваивание To->CurrentScope из this. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1249–1256

```
1255 Записывает в To->CurrentScope значение this
```

<a id="sym-1426445"></a>

## UE::Private::FJsonStringifyImpl::FPendingScope::~FPendingScope

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 1258 · function

```
UE::Private::FJsonStringifyImpl::FPendingScope::~FPendingScope()
```

Границы Ctags · строки 1258–1267

```
1260 Если (bHasBeenApplied && PendingPostfix)
1262   Вызывает (*PendingPostfix)()
1266 Записывает в Owner->CurrentScope значение Outer
```

<a id="sym-1426446"></a>

## UE::Private::FJsonStringifyImpl::FPendingScope::Apply

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.cpp, строка 1269 · function

```
void UE::Private::FJsonStringifyImpl::FPendingScope::Apply()
```

Границы Ctags · строки 1269–1283

```
1272 Если (bHasBeenApplied)
1274   Завершает вызов без значения
1277 Записывает в bHasBeenApplied значение true
1278 Если (Outer)
1280   Вызывает Outer->Apply()
1282 Вызывает PendingPrefix()
```

<a id="sym-1426447"></a>

## UE::Private::FJsonStringifyImpl::FJsonStringifyImpl

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 25 · prototype

```
UE::Private::FJsonStringifyImpl::FJsonStringifyImpl(TConstArrayView<const UObject * > Roots,const FJsonStringifyOptions & Options)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426398)

<a id="sym-1426448"></a>

## UE::Private::FJsonStringifyImpl::ToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 29 · prototype

```
FUtf8String UE::Private::FJsonStringifyImpl::ToJson()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426399)

Комментарий исходника

```
Writes and returns the provided root objects as a UTF8 encode Json string, honoring
options specified in our constructor:
```

<a id="sym-1426449"></a>

## UE::Private::FJsonStringifyImpl::WriteObjectAsJsonToWriter

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 36 · prototype

```
void UE::Private::FJsonStringifyImpl::WriteObjectAsJsonToWriter(const UObject * OwningObject,const UObject * InObject,TSharedRef<FJsonWriter> WriterToUse)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426400)

Комментарий исходника

```
Helpers for writing to an object to a specific FJsonWriter, or specific FArchive. These
are used by the native stream serializers and native structured serializers respectively -
WriteObjectAsJsonToWriter is also used as objects are encountered in reflected properties.
The owning object must be provided so that we can determine whether to write InObject as a
peer reference, or inline. For root level serialization use ToJson():
```

<a id="sym-1426450"></a>

## UE::Private::FJsonStringifyImpl::WriteObjectAsJsonToArchive

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 37 · prototype

```
void UE::Private::FJsonStringifyImpl::WriteObjectAsJsonToArchive(const UObject * OwningObject,const UObject * InObject,FArchive * ArchiveToUse,int32 InitialIndentLevel)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426402)

<a id="sym-1426451"></a>

## UE::Private::FJsonStringifyImpl::WriteFieldReferenceTo

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 40 · prototype

```
void UE::Private::FJsonStringifyImpl::WriteFieldReferenceTo(const UObject * OwningObject,const FField * Value,TSharedRef<FJsonWriter> WriterToUse)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426401)

Комментарий исходника

```
Helper to improve support for FField references, which are not uncommon:
```

<a id="sym-1426452"></a>

## UE::Private::FJsonStringifyImpl::ToJsonBytes

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 43 · prototype

```
void UE::Private::FJsonStringifyImpl::ToJsonBytes()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426403)

<a id="sym-1426453"></a>

## UE::Private::FJsonStringifyImpl::WriteObjectToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 44 · prototype

```
void UE::Private::FJsonStringifyImpl::WriteObjectToJson(const UObject * Object)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426404)

<a id="sym-1426454"></a>

## UE::Private::FJsonStringifyImpl::WriteNativeObjectData

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 49 · prototype

```
void UE::Private::FJsonStringifyImpl::WriteNativeObjectData()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426405)

Комментарий исходника

```
Utility for unreflected UObject data - name, class, and flags - this
data is placed into a special key for a loader that needs to order
UObject construction (find archetypes, UClasses, UStructs, etc):
```

<a id="sym-1426455"></a>

## UE::Private::FJsonStringifyImpl::TryWriteInstanceDataObjectProperties

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 51 · prototype

```
bool UE::Private::FJsonStringifyImpl::TryWriteInstanceDataObjectProperties(const UObject * ForObject)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426406)

<a id="sym-1426456"></a>

## UE::Private::FJsonStringifyImpl::WriteIndirectlyReferencedContainedObjects

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 53 · prototype

```
void UE::Private::FJsonStringifyImpl::WriteIndirectlyReferencedContainedObjects(const UObject * ForObject)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426407)

<a id="sym-1426457"></a>

## UE::Private::FJsonStringifyImpl::WriteObjectReference

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 54 · prototype

```
FUtf8String UE::Private::FJsonStringifyImpl::WriteObjectReference(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426410)

<a id="sym-1426458"></a>

## UE::Private::FJsonStringifyImpl::WriteFieldReference

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 55 · prototype

```
FUtf8String UE::Private::FJsonStringifyImpl::WriteFieldReference(const FField * Value) const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426411)

<a id="sym-1426459"></a>

## UE::Private::FJsonStringifyImpl::WriteIdentifierAndValueToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 57 · prototype

```
void UE::Private::FJsonStringifyImpl::WriteIdentifierAndValueToJson(const void * Container,const void * DefaultContainer,const FProperty * Property)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426412)

<a id="sym-1426460"></a>

## UE::Private::FJsonStringifyImpl::WriteValueToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 58 · prototype

```
void UE::Private::FJsonStringifyImpl::WriteValueToJson(const void * Value,const void * DefaultValue,const FProperty * Property)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426416)

<a id="sym-1426461"></a>

## UE::Private::FJsonStringifyImpl::WriteIntrinsicToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 59 · prototype

```
void UE::Private::FJsonStringifyImpl::WriteIntrinsicToJson(const void * Value,const FProperty * Property)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426417)

<a id="sym-1426462"></a>

## UE::Private::FJsonStringifyImpl::WriteStructToJsonWithIdentifier

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 62 · prototype

```
void UE::Private::FJsonStringifyImpl::WriteStructToJsonWithIdentifier(const TCHAR * Identifier,const void * StructInstance,const void * DefaultInstance,const UScriptStruct * Struct,const UScriptStruct * DefaultStruct)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426418)

Комментарий исходника

```
May want to expose WriteStructToJsonWithIdentifier for users to manually write USTRUCT instances into json:
```

<a id="sym-1426463"></a>

## UE::Private::FJsonStringifyImpl::WriteStructToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 63 · prototype

```
void UE::Private::FJsonStringifyImpl::WriteStructToJson(const void * StructInstance,const void * DefaultInstance,const UScriptStruct * Struct,const UScriptStruct * DefaultStruct)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426420)

<a id="sym-1426464"></a>

## UE::Private::FJsonStringifyImpl::WriteArrayToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 64 · prototype

```
void UE::Private::FJsonStringifyImpl::WriteArrayToJson(const void * ArrayInstance,const FArrayProperty * Array)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426423)

<a id="sym-1426465"></a>

## UE::Private::FJsonStringifyImpl::WriteSetToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 65 · prototype

```
void UE::Private::FJsonStringifyImpl::WriteSetToJson(const void * SetInstance,const FSetProperty * SetProperty)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426424)

<a id="sym-1426466"></a>

## UE::Private::FJsonStringifyImpl::WriteMapToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 66 · prototype

```
void UE::Private::FJsonStringifyImpl::WriteMapToJson(const void * MapInstance,const FMapProperty * MapProperty)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426425)

<a id="sym-1426467"></a>

## UE::Private::FJsonStringifyImpl::WriteOptionalToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 67 · prototype

```
void UE::Private::FJsonStringifyImpl::WriteOptionalToJson(const void * OptionalInstnace,const FOptionalProperty * OptionalProperty)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426428)

<a id="sym-1426468"></a>

## UE::Private::FJsonStringifyImpl::WritePropertyBagDescToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 68 · prototype

```
void UE::Private::FJsonStringifyImpl::WritePropertyBagDescToJson(const UPropertyBag * PropertyBag)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426430)

<a id="sym-1426469"></a>

## UE::Private::FJsonStringifyImpl::SerialDataToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 70 · prototype

```
TArray<uint8> UE::Private::FJsonStringifyImpl::SerialDataToJson(const UObject * Object,int32 InitialIndentLevel)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426431)

<a id="sym-1426470"></a>

## UE::Private::FJsonStringifyImpl::StructuredDataToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 72 · prototype

```
TArray<uint8> UE::Private::FJsonStringifyImpl::StructuredDataToJson(const UObject * Object,int32 InitialIndentLevel)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426432)

<a id="sym-1426471"></a>

## UE::Private::FJsonStringifyImpl::WritePackageSummary

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 75 · prototype

```
void UE::Private::FJsonStringifyImpl::WritePackageSummary()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426433)

<a id="sym-1426472"></a>

## UE::Private::FJsonStringifyImpl::WriteCustomVersions

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 76 · prototype

```
void UE::Private::FJsonStringifyImpl::WriteCustomVersions()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426436)

<a id="sym-1426473"></a>

## UE::Private::FJsonStringifyImpl::WritePackageMetadata

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 77 · prototype

```
void UE::Private::FJsonStringifyImpl::WritePackageMetadata()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426438)

<a id="sym-1426474"></a>

## UE::Private::FJsonStringifyImpl::WriteLinkerTables

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 83 · prototype

```
void UE::Private::FJsonStringifyImpl::WriteLinkerTables()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426440)

Комментарий исходника

```
Writes __LinkerNameTable and __LinkerImportTable into the package summary.
In this configuration the live object graph contains placeholder stubs for
imports, so the linker tables are the only reliable source for the full set
of names and external references stored in the binary.
```

<a id="sym-1426475"></a>

## UE::Private::FJsonStringifyImpl::IsDeltaEncoding

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 86 · prototype

```
bool UE::Private::FJsonStringifyImpl::IsDeltaEncoding() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426442)

<a id="sym-1426476"></a>

## UE::Private::FJsonStringifyImpl::FPendingScope::FPendingScope

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 97 · prototype

```
UE::Private::FJsonStringifyImpl::FPendingScope::FPendingScope(FJsonStringifyImpl * To,const TFunction<void ()> & Prefix)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426443)

<a id="sym-1426477"></a>

## UE::Private::FJsonStringifyImpl::FPendingScope::FPendingScope

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 98 · prototype

```
UE::Private::FJsonStringifyImpl::FPendingScope::FPendingScope(FJsonStringifyImpl * To,const TFunction<void ()> & Prefix,const TFunction<void ()> & Postfix)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426444)

<a id="sym-1426478"></a>

## UE::Private::FJsonStringifyImpl::FPendingScope::~FPendingScope

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 99 · prototype

```
UE::Private::FJsonStringifyImpl::FPendingScope::~FPendingScope()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426445)

<a id="sym-1426479"></a>

## UE::Private::FJsonStringifyImpl::FPendingScope::Apply

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 100 · prototype

```
void UE::Private::FJsonStringifyImpl::FPendingScope::Apply()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426446)

<a id="sym-1426480"></a>

## UE::Private::FJsonStringifyImpl::FPendingScope::FPendingScope

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 109 · prototype

```
UE::Private::FJsonStringifyImpl::FPendingScope::FPendingScope(const FPendingScope & RHS)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1426481"></a>

## UE::Private::FJsonStringifyImpl::FPendingScope::FPendingScope

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 110 · prototype

```
UE::Private::FJsonStringifyImpl::FPendingScope::FPendingScope(FPendingScope && RHS)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1426482"></a>

## UE::Private::FJsonStringifyImpl::FPendingScope::operator =

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 111 · prototype

```
FPendingScope & UE::Private::FJsonStringifyImpl::FPendingScope::operator =(const FPendingScope & RHS)
```

Явное объявление · строки 111–111

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1426483"></a>

## UE::Private::FJsonStringifyImpl::FPendingScope::operator =

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyImpl.h, строка 112 · prototype

```
FPendingScope & UE::Private::FJsonStringifyImpl::FPendingScope::operator =(FPendingScope && RHS)
```

Явное объявление · строки 112–112

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1426484"></a>

## UE::Private::FJsonStringifyStructuredArchive::FJsonStringifyStructuredArchive

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 21 · function

```
UE::Private::FJsonStringifyStructuredArchive::FJsonStringifyStructuredArchive(const UObject * JsonObjectGraph,int32 InitialIndentLevel,FJsonStringifyImpl * InRootImpl,TArray<FCustomVersion> & InVersionsToHarvest,bool bFilterEditorOnly)
```

AST · строки 21–42

```
27 Инициализирует — : VersionsToHarvest(&InVersionsToHarvest) , Object(JsonObjectGraph) , RootImpl(InRootImpl) , Inner(ResultBuff)
32 Вызывает Newline.Add('\n')
33 Записывает в IndentLevel значение InitialIndentLevel
34 Цикл — for (int32 I = 0; I < InitialIndentLevel; ++I)
36   Вызывает Newline.Add('\t')
39 Вызывает Inner.SetIsPersistent(true)
40 Вызывает Inner.SetFilterEditorOnly(bFilterEditorOnly)
41 Вызывает Inner.SetIsTextFormat(true)
```

<a id="sym-1426485"></a>

## UE::Private::FJsonStringifyStructuredArchive::FJsonStringifyStructuredArchive

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 44 · function

```
UE::Private::FJsonStringifyStructuredArchive::FJsonStringifyStructuredArchive(FArchive & ToWriter,int32 InitialIndentLevel)
```

AST · строки 44–56

```
45 Инициализирует — : VersionsToHarvest(nullptr) , Object(nullptr) , Inner(ResultBuff) , Override(&ToWriter)
50 Вызывает Newline.Add('\n')
51 Записывает в IndentLevel значение InitialIndentLevel
52 Цикл — for (int32 I = 0; I < InitialIndentLevel; ++I)
54   Вызывает Newline.Add('\t')
```

<a id="sym-1426486"></a>

## UE::Private::FJsonStringifyStructuredArchive::ToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 58 · function

```
TArray<uint8> UE::Private::FJsonStringifyStructuredArchive::ToJson()
```

AST · строки 58–78

```
60 Если (!Object->HasAnyFlags(RF_ClassDefaultObject))
62   Объявляет — FStructuredArchive StructuredArchive(*this);
63   Объявляет — FStructuredArchive::FRecord ExportRecord = StructuredArchive.Open().EnterRecord();
64   Вызывает const_cast<UObject*>(Object)->Serialize(ExportRecord)
69 Если (ResultBuff.Num() > 2)
71   Если (VersionsToHarvest)
73     Вызывает VersionsToHarvest->Append(GetUnderlyingArchive().GetCustomVersions().GetAllVersions())
75   Возвращает ResultBuff
77 Возвращает TArray<uint8>()
```

<a id="sym-1426487"></a>

## UE::Private::FJsonStringifyStructuredArchive::WriteTextValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 80 · function

```
void UE::Private::FJsonStringifyStructuredArchive::WriteTextValueInline(FText Value,int32 IndentLevel,FArchive & ToWriter)
```

AST · строки 80–84

```
82 Объявляет — FJsonStringifyStructuredArchive Formatter(ToWriter, IndentLevel);
83 Вызывает Formatter.Serialize(Value)
```

<a id="sym-1426488"></a>

## UE::Private::FJsonStringifyStructuredArchive::WriteCustomVersionValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 86 · function

```
void UE::Private::FJsonStringifyStructuredArchive::WriteCustomVersionValueInline(const TArray<FCustomVersion> & Version,int32 IndentLevel,FArchive & ToWriter)
```

AST · строки 86–92

```
88 Объявляет — FJsonStringifyStructuredArchive Formatter(ToWriter, IndentLevel);
89 Объявляет — FStructuredArchive ChildArchive(Formatter);
90 Операция — ChildArchive.Open() << (TArray<FCustomVersion>&)Version
91 Вызывает ChildArchive.Close()
```

<a id="sym-1426489"></a>

## UE::Private::FJsonStringifyStructuredArchive::GetUnderlyingArchive

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 94 · function

```
FArchive & UE::Private::FJsonStringifyStructuredArchive::GetUnderlyingArchive()
```

Границы Ctags · строки 94–97

```
96 Возвращает Override ? *Override : Inner
```

<a id="sym-1426490"></a>

## UE::Private::FJsonStringifyStructuredArchive::HasDocumentTree

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 99 · function

```
bool UE::Private::FJsonStringifyStructuredArchive::HasDocumentTree() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–102

```
101 Возвращает true
```

<a id="sym-1426491"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterRecord

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 104 · function

```
void UE::Private::FJsonStringifyStructuredArchive::EnterRecord()
```

AST · строки 104–119

```
106 Если (ScopeSkipCount > 0)
108   Завершает вызов без значения
111 Вызывает WriteOptionalComma()
112 Вызывает WriteOptionalNewline()
113 Вызывает Write("{")
114 Вызывает Newline.Add('\t')
115 Операция — ++IndentLevel
116 Записывает в bNeedsNewline значение true
118 Вызывает TextStartPosStack.Push(GetUnderlyingArchive().Tell())
```

<a id="sym-1426492"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveRecord

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 121 · function

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveRecord()
```

AST · строки 121–138

```
123 Если (ScopeSkipCount > 0)
125   Завершает вызов без значения
128 Операция — --IndentLevel
129 Вызывает Newline.Pop(EAllowShrinking::No)
130 Если (TextStartPosStack.Pop() == GetUnderlyingArchive().Tell())
132   Записывает в bNeedsNewline значение false
134 Вызывает WriteOptionalNewline()
135 Вызывает Write("}")
136 Записывает в bNeedsComma значение true
137 Записывает в bNeedsNewline значение true
```

<a id="sym-1426493"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterField

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 140 · function

```
void UE::Private::FJsonStringifyStructuredArchive::EnterField(FArchiveFieldName Name)
```

AST · строки 140–159

```
147 Если (FCString::Strcmp(Name.Name, TEXT("Properties")) == 0 || FCString::Strcmp(Name.Name, TEXT("BaseClassAutoGen")) == 0 || ScopeSkipCount != 0)
151   Операция — ++ScopeSkipCount
154 Вызывает check(ScopeSkipCount >= 0)
156 Вызывает WriteOptionalComma()
157 Вызывает WriteOptionalNewline()
158 Вызывает WriteFieldName(Name.Name)
```

<a id="sym-1426494"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveField

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 161 · function

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveField()
```

AST · строки 161–176

```
163 Объявляет — const bool bWasSkipping = ScopeSkipCount > 0;
164 Если (ScopeSkipCount)
166   Операция — --ScopeSkipCount
169 Если (bWasSkipping)
171   Завершает вызов без значения
174 Записывает в bNeedsComma значение true
175 Записывает в bNeedsNewline значение true
```

<a id="sym-1426495"></a>

## UE::Private::FJsonStringifyStructuredArchive::TryEnterField

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 178 · function

```
bool UE::Private::FJsonStringifyStructuredArchive::TryEnterField(FArchiveFieldName Name,bool bEnterWhenSaving)
```

AST · строки 178–185

```
180 Если (bEnterWhenSaving)
182   Вызывает EnterField(Name)
184 Возвращает bEnterWhenSaving
```

<a id="sym-1426496"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterArray

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 187 · function

```
void UE::Private::FJsonStringifyStructuredArchive::EnterArray(int32 & NumElements)
```

Передаёт управление EnterStream без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает EnterStream()
```

<a id="sym-1426497"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveArray

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 192 · function

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveArray()
```

Передаёт управление LeaveStream без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает LeaveStream()
```

<a id="sym-1426498"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterArrayElement

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 197 · function

```
void UE::Private::FJsonStringifyStructuredArchive::EnterArrayElement()
```

Передаёт управление EnterStreamElement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает EnterStreamElement()
```

<a id="sym-1426499"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveArrayElement

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 202 · function

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveArrayElement()
```

Передаёт управление LeaveStreamElement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает LeaveStreamElement()
```

<a id="sym-1426500"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterStream

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 207 · function

```
void UE::Private::FJsonStringifyStructuredArchive::EnterStream()
```

AST · строки 207–221

```
209 Если (ScopeSkipCount > 0)
211   Завершает вызов без значения
214 Вызывает WriteOptionalComma()
215 Вызывает WriteOptionalNewline()
216 Вызывает Write("[")
217 Вызывает Newline.Add('\t')
218 Операция — ++IndentLevel
219 Записывает в bNeedsNewline значение true
220 Вызывает TextStartPosStack.Push(GetUnderlyingArchive().Tell())
```

<a id="sym-1426501"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveStream

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 223 · function

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveStream()
```

AST · строки 223–240

```
225 Если (ScopeSkipCount > 0)
227   Завершает вызов без значения
230 Операция — --IndentLevel
231 Вызывает Newline.Pop(EAllowShrinking::No)
232 Если (TextStartPosStack.Pop() == GetUnderlyingArchive().Tell())
234   Записывает в bNeedsNewline значение false
236 Вызывает WriteOptionalNewline()
237 Вызывает Write("]")
238 Записывает в bNeedsComma значение true
239 Записывает в bNeedsNewline значение true
```

<a id="sym-1426502"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterStreamElement

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 242 · function

```
void UE::Private::FJsonStringifyStructuredArchive::EnterStreamElement()
```

AST · строки 242–251

```
244 Если (ScopeSkipCount > 0)
246   Завершает вызов без значения
249 Вызывает WriteOptionalComma()
250 Вызывает WriteOptionalNewline()
```

<a id="sym-1426503"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveStreamElement

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 253 · function

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveStreamElement()
```

AST · строки 253–262

```
255 Если (ScopeSkipCount > 0)
257   Завершает вызов без значения
260 Записывает в bNeedsComma значение true
261 Записывает в bNeedsNewline значение true
```

<a id="sym-1426504"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterMap

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 264 · function

```
void UE::Private::FJsonStringifyStructuredArchive::EnterMap(int32 & NumElements)
```

Передаёт управление EnterRecord без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает EnterRecord()
```

<a id="sym-1426505"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveMap

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 269 · function

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveMap()
```

Передаёт управление LeaveRecord без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает LeaveRecord()
```

<a id="sym-1426506"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterMapElement

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 274 · function

```
void UE::Private::FJsonStringifyStructuredArchive::EnterMapElement(FString & Name)
```

AST · строки 274–277

```
276 Вызывает EnterField(FArchiveFieldName(*Name))
```

<a id="sym-1426507"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveMapElement

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 279 · function

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveMapElement()
```

AST · строки 279–287

```
281 Если (ScopeSkipCount > 0)
283   Завершает вызов без значения
286 Вызывает LeaveField()
```

<a id="sym-1426508"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterAttributedValue

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 289 · function

```
void UE::Private::FJsonStringifyStructuredArchive::EnterAttributedValue()
```

AST · строки 289–297

```
291 Если (ScopeSkipCount > 0)
293   Завершает вызов без значения
296 Вызывает NumAttributesStack.Push(0)
```

<a id="sym-1426509"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterAttribute

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 299 · function

```
void UE::Private::FJsonStringifyStructuredArchive::EnterAttribute(FArchiveFieldName AttributeName)
```

AST · строки 299–314

```
301 Если (ScopeSkipCount > 0)
303   Завершает вызов без значения
306 Вызывает WriteOptionalComma()
307 Вызывает WriteOptionalNewline()
308 Вызывает WriteOptionalAttributedBlockOpening()
309 Вызывает WriteOptionalComma()
310 Вызывает WriteOptionalNewline()
311 Вызывает checkf(FCString::Strcmp(AttributeName.Name, TEXT("Value")) != 0, TEXT("Attributes called 'Value' are reserved by the implementation"))
312 Вызывает WriteFieldName(*FString::Printf(TEXT("_%s"), AttributeName.Name))
313 Операция — ++NumAttributesStack.Top()
```

<a id="sym-1426510"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveAttribute

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 316 · function

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveAttribute()
```

AST · строки 316–325

```
318 Если (ScopeSkipCount > 0)
320   Завершает вызов без значения
323 Записывает в bNeedsComma значение true
324 Записывает в bNeedsNewline значение true
```

<a id="sym-1426511"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveAttributedValue

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 327 · function

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveAttributedValue()
```

AST · строки 327–338

```
329 Если (ScopeSkipCount > 0)
331   Завершает вызов без значения
334 Вызывает WriteOptionalAttributedBlockClosing()
335 Вызывает NumAttributesStack.Pop()
336 Записывает в bNeedsComma значение true
337 Записывает в bNeedsNewline значение true
```

<a id="sym-1426512"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterAttributedValueValue

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 340 · function

```
void UE::Private::FJsonStringifyStructuredArchive::EnterAttributedValueValue()
```

AST · строки 340–345

```
342 Вызывает WriteOptionalComma()
343 Вызывает WriteOptionalNewline()
344 Вызывает WriteOptionalAttributedBlockValue()
```

<a id="sym-1426513"></a>

## UE::Private::FJsonStringifyStructuredArchive::TryEnterAttributedValueValue

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 347 · function

```
bool UE::Private::FJsonStringifyStructuredArchive::TryEnterAttributedValueValue()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 347–350

```
349 Возвращает false
```

<a id="sym-1426514"></a>

## UE::Private::FJsonStringifyStructuredArchive::TryEnterAttribute

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 352 · function

```
bool UE::Private::FJsonStringifyStructuredArchive::TryEnterAttribute(FArchiveFieldName AttributeName,bool bEnterWhenSaving)
```

AST · строки 352–359

```
354 Если (bEnterWhenSaving)
356   Вызывает EnterAttribute(AttributeName)
358 Возвращает bEnterWhenSaving
```

<a id="sym-1426515"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 361 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(uint8 & Value)
```

AST · строки 361–364

```
363 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-1426516"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 366 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(uint16 & Value)
```

AST · строки 366–369

```
368 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-1426517"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 371 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(uint32 & Value)
```

AST · строки 371–374

```
373 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-1426518"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 376 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(uint64 & Value)
```

AST · строки 376–379

```
378 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-1426519"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 381 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(int8 & Value)
```

AST · строки 381–384

```
383 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-1426520"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 386 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(int16 & Value)
```

AST · строки 386–389

```
388 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-1426521"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 391 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(int32 & Value)
```

AST · строки 391–394

```
393 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-1426522"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 396 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(int64 & Value)
```

AST · строки 396–399

```
398 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-1426523"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 401 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(float & Value)
```

AST с фрагментами · строки 401–424

```
403 Если (FPlatformMath::IsFinite(Value))
405   Объявляет — FString String = FString::Printf(TEXT("%.17g"), Value);
406   Ветка препроцессора — #if DO_GUARD_SLOW
407     Объявляет — float RoundTripped;
408     Вызывает LexFromString(RoundTripped, *String)
409     Вызывает check(RoundTripped == Value)
411   Вызывает WriteValue(String)
413 Иначе
413   Если (FPlatformMath::IsNaN(Value))
415     Объявляет — const uint32 ValueAsInt = BitCast<uint32>(Value);
416     Объявляет — const bool bIsNegative = !!(ValueAsInt & 0x80000000);
417     Объявляет — const uint32 Significand = ValueAsInt & 0x007fffff;
418     Вызывает WriteValue(FString::Printf(TEXT("\"Number:%snan:0x%" PRIx32 "\""), bIsNegative ? TEXT("-") : TEXT("+"), Significand))
420   Иначе
422     Вызывает WriteValue(Value < 0.0f ? TEXT("\"Number:-inf\"") : TEXT("\"Number:+inf\""))
```

<a id="sym-1426524"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 426 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(double & Value)
```

AST с фрагментами · строки 426–449

```
428 Если (FPlatformMath::IsFinite(Value))
430   Объявляет — FString String = FString::Printf(TEXT("%.17g"), Value);
431   Ветка препроцессора — #if DO_GUARD_SLOW
432     Объявляет — double RoundTripped;
433     Вызывает LexFromString(RoundTripped, *String)
434     Вызывает check(RoundTripped == Value)
436   Вызывает WriteValue(String)
438 Иначе
438   Если (FPlatformMath::IsNaN(Value))
440     Объявляет — const uint64 ValueAsInt = BitCast<uint64>(Value);
441     Объявляет — const bool bIsNegative = !!(ValueAsInt & 0x8000000000000000);
442     Объявляет — const uint64 Significand = ValueAsInt & 0x000fffffffffffff;
443     Вызывает WriteValue(FString::Printf(TEXT("\"Number:%snan:0x%" PRIx64 "\""), bIsNegative ? TEXT("-") : TEXT("+"), Significand))
445   Иначе
447     Вызывает WriteValue(Value < 0.0 ? TEXT("\"Number:-inf\"") : TEXT("\"Number:+inf\""))
```

<a id="sym-1426525"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 451 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(bool & Value)
```

AST · строки 451–454

```
453 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-1426526"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 456 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(UTF32CHAR & Value)
```

AST · строки 456–459

```
458 Вызывает WriteValue(LexToString(*(uint32*)&Value))
```

<a id="sym-1426527"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 461 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(FString & Value)
```

AST · строки 461–472

```
464 Если (Value.StartsWith(TEXT("Object:")) || Value.StartsWith(TEXT("String:")) || Value.StartsWith(TEXT("Base64:")))
466   Вызывает SerializeStringInternal(FString::Printf(TEXT("String:%s"), *Value))
468 Иначе
470   Вызывает SerializeStringInternal(Value)
```

<a id="sym-1426528"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 474 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(FName & Value)
```

AST · строки 474–477

```
476 Вызывает SerializeStringInternal(*Value.ToString())
```

<a id="sym-1426529"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 479 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(UObject * & Value)
```

AST · строки 479–487

```
481 Если (ScopeSkipCount > 0)
483   Завершает вызов без значения
486 Вызывает RootImpl->WriteObjectAsJsonToArchive(Object, Value, &Inner, IndentLevel)
```

<a id="sym-1426530"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 490 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(Verse::VCell * & Value)
```

AST · строки 490–493

```
492 Вызывает WriteValue(TEXT("null"))
```

<a id="sym-1426531"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 496 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(FText & Value)
```

AST · строки 496–510

```
507 Объявляет — FString AsString;
508 Вызывает FTextStringHelper::WriteToBuffer(AsString, Value)
509 Вызывает Serialize(AsString)
```

<a id="sym-1426532"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 512 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(FWeakObjectPtr & Value)
```

AST · строки 512–516

```
514 Объявляет — UObject* Ptr = Value.IsValid() ? Value.Get() : nullptr;
515 Вызывает Serialize(Ptr)
```

<a id="sym-1426533"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 518 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(FSoftObjectPtr & Value)
```

AST · строки 518–522

```
520 Объявляет — FSoftObjectPath Path = Value.ToSoftObjectPath();
521 Вызывает Serialize(Path)
```

<a id="sym-1426534"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 524 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(FSoftObjectPath & Value)
```

AST · строки 524–529

```
526 Объявляет — FString ValueStr;
527 Вызывает Value.ExportTextItem(ValueStr, FSoftObjectPath(), nullptr, 0, nullptr)
528 Вызывает Serialize(ValueStr)
```

<a id="sym-1426535"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 531 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(FLazyObjectPtr & Value)
```

AST · строки 531–535

```
533 Объявляет — UObject* ObjectResolved = Value.Get();
534 Вызывает Serialize(ObjectResolved)
```

<a id="sym-1426536"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 537 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(FObjectPtr & Value)
```

AST · строки 537–541

```
539 Объявляет — UObject* ResolvedObject = Value.Get();
540 Вызывает Serialize(ResolvedObject)
```

<a id="sym-1426537"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 543 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(TArray<uint8> & Data)
```

AST · строки 543–546

```
545 Вызывает Serialize(Data.GetData(), Data.Num())
```

<a id="sym-1426538"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 548 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(void * Data,uint64 DataSize)
```

AST · строки 548–613

```
550 Если (ScopeSkipCount > 0)
552   Завершает вызов без значения
555 Объявляет — static const int32 MaxLineChars = 120;
556 Объявляет — static const int32 MaxLineBytes = FBase64::GetMaxDecodedDataSize(MaxLineChars);
558 Если (DataSize < MaxLineBytes)
561   Вызывает WriteValue(FString::Printf(TEXT("\"Base64:%s\""), *FBase64::Encode((const uint8*)Data, static_cast<uint32>(DataSize))))
563 Иначе
566   Вызывает EnterRecord()
567   Вызывает GetUnderlyingArchive().Serialize(Newline.GetData(), Newline.Num())
570   Объявляет — uint8 Digest[FSHA1::DigestSize];
571   Вызывает FSHA1::HashBuffer(Data, DataSize, Digest)
574   Объявляет — ANSICHAR DigestString[(FSHA1::DigestSize * 2) + 1];
575   Цикл — for (int32 Idx = 0; Idx < UE_ARRAY_COUNT(Digest); Idx++)
577     Объявляет — static const ANSICHAR HexDigits[] = "0123456789abcdef";
578     Записывает в DigestString[(Idx * 2) + 0] значение HexDigits[Digest[Idx] >> 4]
579     Записывает в DigestString[(Idx * 2) + 1] значение HexDigits[Digest[Idx] & 15]
581   Записывает в DigestString[UE_ARRAY_COUNT(DigestString) - 1] значение 0
583   Объявляет — FArchive& Writer = GetUnderlyingArchive();
585   Вызывает Write("\"Digest\": \"")
586   Вызывает Write(DigestString)
587   Вызывает Write("\",")
588   Вызывает Writer.Serialize(Newline.GetData(), Newline.Num())
591   Вызывает Write("\"Base64\": ")
592   Цикл — for (uint64 DataPos = 0; DataPos < DataSize; DataPos += MaxLineBytes)
594     Вызывает Write((DataPos > 0) ? ',' : '[')
595     Вызывает Writer.Serialize(Newline.GetData(), Newline.Num())
596     Вызывает Write("\t\"")
598     Объявляет — ANSICHAR LineData[MaxLineChars + 1];
599     Объявляет — uint64 NumLineChars = FBase64::Encode((const uint8*)Data + DataPos, FMath::Min<uint32>(IntCastChecked<uint32>(DataSize - DataPos), MaxLineBytes), LineData);
600     Вызывает Writer.Serialize(LineData, NumLineChars)
602     Вызывает Write("\"")
606   Вызывает Writer.Serialize(Newline.GetData(), Newline.Num())
607   Вызывает Write(']')
608   Записывает в bNeedsNewline значение true
611   Вызывает LeaveRecord()
```

<a id="sym-1426539"></a>

## UE::Private::FJsonStringifyStructuredArchive::Write

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 615 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Write(ANSICHAR Character)
```

AST · строки 615–623

```
617 Если (ScopeSkipCount > 0)
619   Завершает вызов без значения
622 Вызывает GetUnderlyingArchive().Serialize((void*)&Character, 1)
```

<a id="sym-1426540"></a>

## UE::Private::FJsonStringifyStructuredArchive::Write

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 625 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Write(const ANSICHAR * Text)
```

AST · строки 625–633

```
627 Если (ScopeSkipCount > 0)
629   Завершает вызов без значения
632 Вызывает GetUnderlyingArchive().Serialize((void*)Text, TCString<ANSICHAR>::Strlen(Text))
```

<a id="sym-1426541"></a>

## UE::Private::FJsonStringifyStructuredArchive::Write

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 635 · function

```
void UE::Private::FJsonStringifyStructuredArchive::Write(const FString & Text)
```

AST · строки 635–638

```
637 Вызывает Write(TCHAR_TO_UTF8(*Text))
```

<a id="sym-1426542"></a>

## UE::Private::FJsonStringifyStructuredArchive::WriteFieldName

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 640 · function

```
void UE::Private::FJsonStringifyStructuredArchive::WriteFieldName(const TCHAR * Name)
```

AST · строки 640–654

```
642 Если (FCString::Stricmp(Name, TEXT("Base64")) == 0 || FCString::Stricmp(Name, TEXT("Digest")) == 0)
644   Вызывает Write(FString::Printf(TEXT("\"_%s\": "), Name))
646 Иначе
646   Если (Name[0] == '_')
648     Вызывает Write(FString::Printf(TEXT("\"_%s\": "), Name))
650   Иначе
652     Вызывает Write(FString::Printf(TEXT("\"%s\": "), Name))
```

<a id="sym-1426543"></a>

## UE::Private::FJsonStringifyStructuredArchive::WriteValue

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 656 · function

```
void UE::Private::FJsonStringifyStructuredArchive::WriteValue(const FString & Text)
```

Передаёт управление Write с аргументами Text. Сам вызов записан как отдельная инструкция.

AST · строки 656–659

```
658 Вызывает Write(Text)
```

<a id="sym-1426544"></a>

## UE::Private::FJsonStringifyStructuredArchive::WriteOptionalComma

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 661 · function

```
void UE::Private::FJsonStringifyStructuredArchive::WriteOptionalComma()
```

AST · строки 661–673

```
663 Если (ScopeSkipCount > 0)
665   Завершает вызов без значения
668 Если (bNeedsComma)
670   Вызывает Write(',')
671   Записывает в bNeedsComma значение false
```

<a id="sym-1426545"></a>

## UE::Private::FJsonStringifyStructuredArchive::WriteOptionalNewline

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 675 · function

```
void UE::Private::FJsonStringifyStructuredArchive::WriteOptionalNewline()
```

AST · строки 675–687

```
677 Если (ScopeSkipCount > 0)
679   Завершает вызов без значения
682 Если (bNeedsNewline)
684   Вызывает GetUnderlyingArchive().Serialize(Newline.GetData(), Newline.Num())
685   Записывает в bNeedsNewline значение false
```

<a id="sym-1426546"></a>

## UE::Private::FJsonStringifyStructuredArchive::WriteOptionalAttributedBlockOpening

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 689 · function

```
void UE::Private::FJsonStringifyStructuredArchive::WriteOptionalAttributedBlockOpening()
```

AST · строки 689–703

```
691 Если (ScopeSkipCount > 0)
693   Завершает вызов без значения
696 Если (NumAttributesStack.Top() == 0)
698   Вызывает Write('{')
699   Вызывает Newline.Add('\t')
700   Операция — ++IndentLevel
701   Записывает в bNeedsNewline значение true
```

<a id="sym-1426547"></a>

## UE::Private::FJsonStringifyStructuredArchive::WriteOptionalAttributedBlockValue

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 705 · function

```
void UE::Private::FJsonStringifyStructuredArchive::WriteOptionalAttributedBlockValue()
```

AST · строки 705–716

```
707 Если (ScopeSkipCount > 0)
709   Завершает вызов без значения
712 Если (NumAttributesStack.Top() != 0)
714   Вызывает WriteFieldName(TEXT("_Value"))
```

<a id="sym-1426548"></a>

## UE::Private::FJsonStringifyStructuredArchive::WriteOptionalAttributedBlockClosing

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 718 · function

```
void UE::Private::FJsonStringifyStructuredArchive::WriteOptionalAttributedBlockClosing()
```

AST · строки 718–734

```
720 Если (ScopeSkipCount > 0)
722   Завершает вызов без значения
725 Если (NumAttributesStack.Top() != 0)
727   Операция — --IndentLevel
728   Вызывает Newline.Pop(EAllowShrinking::No)
729   Вызывает WriteOptionalNewline()
730   Вызывает Write("}")
731   Записывает в bNeedsComma значение true
732   Записывает в bNeedsNewline значение true
```

<a id="sym-1426549"></a>

## UE::Private::FJsonStringifyStructuredArchive::SerializeStringInternal

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.cpp, строка 736 · function

```
void UE::Private::FJsonStringifyStructuredArchive::SerializeStringInternal(const FString & String)
```

AST · строки 736–786

```
738 Если (ScopeSkipCount > 0)
740   Завершает вызов без значения
743 Объявляет — FString Result = "\"";
746 Цикл — for (int32 Idx = 0; Idx < String.Len(); Idx++)
748   Выбор ветви — switch (String[Idx])
750     Ветка '\"'
751       Обновляет Result операцией += с "\\\""
752       Выходит из ближайшего цикла или switch — break;
753     Ветка '\\'
754       Обновляет Result операцией += с "\\\\"
755       Выходит из ближайшего цикла или switch — break;
756     Ветка '\b'
757       Обновляет Result операцией += с "\\b"
758       Выходит из ближайшего цикла или switch — break;
759     Ветка '\f'
760       Обновляет Result операцией += с "\\f"
761       Выходит из ближайшего цикла или switch — break;
762     Ветка '\n'
763       Обновляет Result операцией += с "\\n"
764       Выходит из ближайшего цикла или switch — break;
765     Ветка '\r'
766       Обновляет Result операцией += с "\\r"
767       Выходит из ближайшего цикла или switch — break;
768     Ветка '\t'
769       Обновляет Result операцией += с "\\t"
770       Выходит из ближайшего цикла или switch — break;
771     Ветка default
772       Если (String[Idx] <= 0x1f || String[Idx] >= 0x7f)
774         Обновляет Result операцией += с FString::Printf(TEXT("\\u%04x"), String[Idx])
776       Иначе
778         Вызывает Result.AppendChar(String[Idx])
780       Выходит из ближайшего цикла или switch — break;
783 Обновляет Result операцией += с TEXT("\"")
785 Вызывает WriteValue(Result)
```

<a id="sym-1426550"></a>

## UE::Private::FJsonStringifyStructuredArchive::FJsonStringifyStructuredArchive

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 24 · prototype

```
UE::Private::FJsonStringifyStructuredArchive::FJsonStringifyStructuredArchive(const UObject * InObject,int32 InitialIndentLevel,FJsonStringifyImpl * InRootImpl,TArray<FCustomVersion> & InVersionsToHarvest,bool bFilterEditorOnly)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426484)

<a id="sym-1426551"></a>

## UE::Private::FJsonStringifyStructuredArchive::ToJson

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 32 · prototype

```
TArray<uint8> UE::Private::FJsonStringifyStructuredArchive::ToJson()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426486)

Комментарий исходника

```
FMemoryWriter wants a byte array, so that's what we're working with at this level:
```

<a id="sym-1426552"></a>

## UE::Private::FJsonStringifyStructuredArchive::WriteTextValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 36 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::WriteTextValueInline(FText Value,int32 IndentLevel,FArchive & ToWriter)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426487)

Комментарий исходника

```
Unsure if we want to use the structured archive for FText or the string encoding
long term, this provides us the option:
```

<a id="sym-1426553"></a>

## UE::Private::FJsonStringifyStructuredArchive::WriteCustomVersionValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 38 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::WriteCustomVersionValueInline(const TArray<FCustomVersion> & Version,int32 IndentLevel,FArchive & ToWriter)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426488)

Комментарий исходника

```
FCustomVersion is best encoded via operator<<(FStructuredArchive::FSlot Slot, FCustomVersion& Version):
```

<a id="sym-1426554"></a>

## UE::Private::FJsonStringifyStructuredArchive::FJsonStringifyStructuredArchive

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 40 · prototype

```
UE::Private::FJsonStringifyStructuredArchive::FJsonStringifyStructuredArchive(FArchive & ToWriter,int32 InitialIndentLevel)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426485)

<a id="sym-1426555"></a>

## UE::Private::FJsonStringifyStructuredArchive::GetUnderlyingArchive

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 42 · prototype

```
FArchive & UE::Private::FJsonStringifyStructuredArchive::GetUnderlyingArchive()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426489)

<a id="sym-1426556"></a>

## UE::Private::FJsonStringifyStructuredArchive::HasDocumentTree

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 44 · prototype

```
bool UE::Private::FJsonStringifyStructuredArchive::HasDocumentTree() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426490)

<a id="sym-1426557"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterRecord

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 46 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::EnterRecord()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426491)

<a id="sym-1426558"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveRecord

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 47 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveRecord()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426492)

<a id="sym-1426559"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterField

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 48 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::EnterField(FArchiveFieldName Name)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426493)

<a id="sym-1426560"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveField

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 49 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveField()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426494)

<a id="sym-1426561"></a>

## UE::Private::FJsonStringifyStructuredArchive::TryEnterField

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 50 · prototype

```
bool UE::Private::FJsonStringifyStructuredArchive::TryEnterField(FArchiveFieldName Name,bool bEnterWhenSaving)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426495)

<a id="sym-1426562"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterArray

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 52 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::EnterArray(int32 & NumElements)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426496)

<a id="sym-1426563"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveArray

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 53 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveArray()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426497)

<a id="sym-1426564"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterArrayElement

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 54 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::EnterArrayElement()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426498)

<a id="sym-1426565"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveArrayElement

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 55 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveArrayElement()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426499)

<a id="sym-1426566"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterStream

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 57 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::EnterStream()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426500)

<a id="sym-1426567"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveStream

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 58 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveStream()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426501)

<a id="sym-1426568"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterStreamElement

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 59 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::EnterStreamElement()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426502)

<a id="sym-1426569"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveStreamElement

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 60 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveStreamElement()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426503)

<a id="sym-1426570"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterMap

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 62 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::EnterMap(int32 & NumElements)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426504)

<a id="sym-1426571"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveMap

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 63 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveMap()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426505)

<a id="sym-1426572"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterMapElement

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 64 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::EnterMapElement(FString & Name)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426506)

<a id="sym-1426573"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveMapElement

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 65 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveMapElement()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426507)

<a id="sym-1426574"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterAttributedValue

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 67 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::EnterAttributedValue()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426508)

<a id="sym-1426575"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterAttribute

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 68 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::EnterAttribute(FArchiveFieldName AttributeName)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426509)

<a id="sym-1426576"></a>

## UE::Private::FJsonStringifyStructuredArchive::EnterAttributedValueValue

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 69 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::EnterAttributedValueValue()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426512)

<a id="sym-1426577"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveAttribute

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 70 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveAttribute()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426510)

<a id="sym-1426578"></a>

## UE::Private::FJsonStringifyStructuredArchive::LeaveAttributedValue

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 71 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::LeaveAttributedValue()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426511)

<a id="sym-1426579"></a>

## UE::Private::FJsonStringifyStructuredArchive::TryEnterAttribute

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 72 · prototype

```
bool UE::Private::FJsonStringifyStructuredArchive::TryEnterAttribute(FArchiveFieldName AttributeName,bool bEnterWhenSaving)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426514)

<a id="sym-1426580"></a>

## UE::Private::FJsonStringifyStructuredArchive::TryEnterAttributedValueValue

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 74 · prototype

```
bool UE::Private::FJsonStringifyStructuredArchive::TryEnterAttributedValueValue()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426513)

<a id="sym-1426581"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 76 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(uint8 & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426515)

<a id="sym-1426582"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 77 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(uint16 & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426516)

<a id="sym-1426583"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 78 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(uint32 & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426517)

<a id="sym-1426584"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 79 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(uint64 & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426518)

<a id="sym-1426585"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 80 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(int8 & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426519)

<a id="sym-1426586"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 81 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(int16 & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426520)

<a id="sym-1426587"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 82 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(int32 & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426521)

<a id="sym-1426588"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 83 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(int64 & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426522)

<a id="sym-1426589"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 84 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(float & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426523)

<a id="sym-1426590"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 85 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(double & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426524)

<a id="sym-1426591"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 86 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(bool & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426525)

<a id="sym-1426592"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 87 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(UTF32CHAR & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426526)

<a id="sym-1426593"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 88 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(FString & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426527)

<a id="sym-1426594"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 89 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(FName & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426528)

<a id="sym-1426595"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 90 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(UObject * & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426529)

<a id="sym-1426596"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 92 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(Verse::VCell * & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426530)

<a id="sym-1426597"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 94 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(FText & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426531)

<a id="sym-1426598"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 95 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426532)

<a id="sym-1426599"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 96 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426533)

<a id="sym-1426600"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 97 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426534)

<a id="sym-1426601"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 98 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(FLazyObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426535)

<a id="sym-1426602"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 99 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426536)

<a id="sym-1426603"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 100 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(TArray<uint8> & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426537)

<a id="sym-1426604"></a>

## UE::Private::FJsonStringifyStructuredArchive::Serialize

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 101 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Serialize(void * Data,uint64 DataSize)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426538)

<a id="sym-1426605"></a>

## UE::Private::FJsonStringifyStructuredArchive::Write

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 103 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Write(ANSICHAR Character)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426539)

<a id="sym-1426606"></a>

## UE::Private::FJsonStringifyStructuredArchive::Write

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 105 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Write(const ANSICHAR * Text)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426540)

<a id="sym-1426607"></a>

## UE::Private::FJsonStringifyStructuredArchive::Write

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 106 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::Write(const FString & Text)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426541)

<a id="sym-1426608"></a>

## UE::Private::FJsonStringifyStructuredArchive::WriteFieldName

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 108 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::WriteFieldName(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426542)

<a id="sym-1426609"></a>

## UE::Private::FJsonStringifyStructuredArchive::WriteValue

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 109 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::WriteValue(const FString & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426543)

<a id="sym-1426610"></a>

## UE::Private::FJsonStringifyStructuredArchive::WriteOptionalComma

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 111 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::WriteOptionalComma()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426544)

<a id="sym-1426611"></a>

## UE::Private::FJsonStringifyStructuredArchive::WriteOptionalNewline

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 112 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::WriteOptionalNewline()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426545)

<a id="sym-1426612"></a>

## UE::Private::FJsonStringifyStructuredArchive::WriteOptionalAttributedBlockOpening

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 113 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::WriteOptionalAttributedBlockOpening()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426546)

<a id="sym-1426613"></a>

## UE::Private::FJsonStringifyStructuredArchive::WriteOptionalAttributedBlockValue

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 114 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::WriteOptionalAttributedBlockValue()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426547)

<a id="sym-1426614"></a>

## UE::Private::FJsonStringifyStructuredArchive::WriteOptionalAttributedBlockClosing

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 115 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::WriteOptionalAttributedBlockClosing()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426548)

<a id="sym-1426615"></a>

## UE::Private::FJsonStringifyStructuredArchive::SerializeStringInternal

Source/Runtime/Experimental/JsonObjectGraph/Private/JsonStringifyStructuredArchive.h, строка 117 · prototype

```
void UE::Private::FJsonStringifyStructuredArchive::SerializeStringInternal(const FString & String)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426549)

<a id="sym-1426616"></a>

## UE::Private::FPrettyJsonWriter::FPrettyJsonWriter

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.cpp, строка 9 · function

```
UE::Private::FPrettyJsonWriter::FPrettyJsonWriter(FArchive * const InStream,int32 InitialIndentLevel)
```

AST · строки 9–12

```
10 Инициализирует — : TJsonWriter<UTF8CHAR, TPrettyJsonPrintPolicySingleNewLine>(InStream, InitialIndentLevel)
11 Пустое тело функции.
```

<a id="sym-1426617"></a>

## UE::Private::FPrettyJsonWriter::Create

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.cpp, строка 14 · function

```
TSharedRef<FPrettyJsonWriter> UE::Private::FPrettyJsonWriter::Create(FArchive * const InStream,int32 InitialIndent)
```

AST · строки 14–17

```
16 Возвращает MakeShareable(new FPrettyJsonWriter(InStream, InitialIndent))
```

<a id="sym-1426618"></a>

## UE::Private::FPrettyJsonWriter::WriteJsonRaw

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.cpp, строка 19 · function

```
void UE::Private::FPrettyJsonWriter::WriteJsonRaw(FAnsiStringView Value)
```

AST · строки 19–25

```
21 Вызывает check(CanWriteValueWithoutIdentifier())
22 Вызывает WriteCommaAndNewlineIfNeeded()
23 Вызывает PrintPolicy::WriteString(Stream, Value)
24 Записывает в PreviousTokenWritten значение EJsonToken::String
```

<a id="sym-1426619"></a>

## UE::Private::FPrettyJsonWriter::WriteValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.cpp, строка 27 · function

```
void UE::Private::FPrettyJsonWriter::WriteValueInline(FText Value)
```

AST · строки 27–39

```
30 Ветка препроцессора — #if WITH_TEXT_ARCHIVE_SUPPORT
31   Вызывает WriteCommaAndNewlineIfNeeded()
32   Вызывает FJsonStringifyStructuredArchive::WriteTextValueInline(Value, GetIndentLevel(), *Stream)
33   Записывает в PreviousTokenWritten значение EJsonToken::String
34   Ветка препроцессора — #else
35     Объявляет — FString AsString;
36     Вызывает FTextStringHelper::WriteToBuffer(AsString, Value)
37     Вызывает WriteValueInline(AsString)
```

<a id="sym-1426620"></a>

## UE::Private::FPrettyJsonWriter::WriteValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.cpp, строка 41 · function

```
void UE::Private::FPrettyJsonWriter::WriteValueInline(const FString & Value)
```

AST · строки 41–46

```
43 Вызывает check(CanWriteValueWithoutIdentifier())
44 Вызывает WriteCommaAndNewlineIfNeeded()
45 Записывает в PreviousTokenWritten значение Super::WriteValueOnly(Value)
```

<a id="sym-1426621"></a>

## UE::Private::FPrettyJsonWriter::WriteValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.cpp, строка 48 · function

```
void UE::Private::FPrettyJsonWriter::WriteValueInline(FAnsiStringView UTF8Value)
```

AST · строки 48–54

```
50 Вызывает check(CanWriteValueWithoutIdentifier())
51 Вызывает WriteCommaAndNewlineIfNeeded()
52 Вызывает Super::WriteStringValue(UTF8Value)
53 Записывает в PreviousTokenWritten значение EJsonToken::String
```

<a id="sym-1426622"></a>

## UE::Private::FPrettyJsonWriter::WriteValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.cpp, строка 56 · function

```
void UE::Private::FPrettyJsonWriter::WriteValueInline(FUtf8StringView UTF8Value)
```

AST · строки 56–64

```
58 Вызывает check(CanWriteValueWithoutIdentifier())
59 Вызывает WriteCommaAndNewlineIfNeeded()
61 Объявляет — FAnsiStringView Hack((char*)UTF8Value.GetData(), UTF8Value.Len());
62 Вызывает Super::WriteStringValue(Hack)
63 Записывает в PreviousTokenWritten значение EJsonToken::String
```

<a id="sym-1426623"></a>

## UE::Private::FPrettyJsonWriter::WriteValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.cpp, строка 66 · function

```
void UE::Private::FPrettyJsonWriter::WriteValueInline(int16 Value)
```

AST · строки 66–70

```
68 Вызывает WriteCommaAndNewlineIfNeeded()
69 Записывает в PreviousTokenWritten значение Super::WriteValueOnly((int64)Value)
```

<a id="sym-1426624"></a>

## UE::Private::FPrettyJsonWriter::WriteValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.cpp, строка 72 · function

```
void UE::Private::FPrettyJsonWriter::WriteValueInline(uint16 Value)
```

AST · строки 72–76

```
74 Вызывает WriteCommaAndNewlineIfNeeded()
75 Записывает в PreviousTokenWritten значение Super::WriteValueOnly((uint64)Value)
```

<a id="sym-1426625"></a>

## UE::Private::FPrettyJsonWriter::WriteValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.cpp, строка 78 · function

```
void UE::Private::FPrettyJsonWriter::WriteValueInline(uint32 Value)
```

AST · строки 78–82

```
80 Вызывает WriteCommaAndNewlineIfNeeded()
81 Записывает в PreviousTokenWritten значение Super::WriteValueOnly((uint64)Value)
```

<a id="sym-1426626"></a>

## UE::Private::FPrettyJsonWriter::WriteUtf8Value

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.cpp, строка 84 · function

```
void UE::Private::FPrettyJsonWriter::WriteUtf8Value(FStringView Identifier,FUtf8StringView UTF8Value)
```

AST · строки 84–95

```
86 Вызывает check(Stack.Top() == EJson::Object)
87 Вызывает WriteIdentifier(Forward<FStringView>(Identifier))
89 Вызывает PrintPolicy::WriteSpace(Stream)
92 Объявляет — FAnsiStringView Hack((char*)UTF8Value.GetData(), UTF8Value.Len());
93 Вызывает Super::WriteStringValue(Hack)
94 Записывает в PreviousTokenWritten значение EJsonToken::String
```

<a id="sym-1426627"></a>

## UE::Private::FPrettyJsonWriter::WriteObjectStartInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.cpp, строка 97 · function

```
void UE::Private::FPrettyJsonWriter::WriteObjectStartInline()
```

AST · строки 97–109

```
99 Вызывает check(CanWriteObjectWithoutIdentifier())
100 Если (PreviousTokenWritten != EJsonToken::None)
102   Вызывает WriteCommaAndNewlineIfNeeded()
105 Вызывает PrintPolicy::WriteChar(Stream, CharType('{'))
106 Операция — ++IndentLevel
107 Вызывает Stack.Push(EJson::Object)
108 Записывает в PreviousTokenWritten значение EJsonToken::CurlyOpen
```

<a id="sym-1426628"></a>

## UE::Private::FPrettyJsonWriter::WriteArrayStartInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.cpp, строка 111 · function

```
void UE::Private::FPrettyJsonWriter::WriteArrayStartInline()
```

AST · строки 111–123

```
113 Вызывает check(CanWriteObjectWithoutIdentifier())
114 Если (PreviousTokenWritten != EJsonToken::None)
116   Вызывает WriteCommaAndNewlineIfNeeded()
119 Вызывает PrintPolicy::WriteChar(Stream, CharType('['))
120 Операция — ++IndentLevel
121 Вызывает Stack.Push(EJson::Array)
122 Записывает в PreviousTokenWritten значение EJsonToken::SquareOpen
```

<a id="sym-1426629"></a>

## UE::Private::FPrettyJsonWriter::WriteNewlineAndArrayEnd

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.cpp, строка 125 · function

```
void UE::Private::FPrettyJsonWriter::WriteNewlineAndArrayEnd()
```

AST · строки 125–136

```
127 Вызывает check(Stack.Top() == EJson::Array)
129 Операция — --IndentLevel
131 Вызывает PrintPolicy::WriteLineTerminator(Stream)
132 Вызывает PrintPolicy::WriteTabs(Stream, IndentLevel)
133 Вызывает PrintPolicy::WriteChar(Stream, CharType(']'))
134 Вызывает Stack.Pop()
135 Записывает в PreviousTokenWritten значение EJsonToken::SquareClose
```

<a id="sym-1426630"></a>

## UE::Private::FPrettyJsonWriter::WriteLineTerminator

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.cpp, строка 138 · function

```
void UE::Private::FPrettyJsonWriter::WriteLineTerminator()
```

AST · строки 138–142

```
140 Вызывает PrintPolicy::WriteLineTerminator(Stream)
141 Вызывает PrintPolicy::WriteTabs(Stream, IndentLevel)
```

<a id="sym-1426631"></a>

## UE::Private::FPrettyJsonWriter::HACK_SetPreviousTokenWritten

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.cpp, строка 144 · function

```
void UE::Private::FPrettyJsonWriter::HACK_SetPreviousTokenWritten()
```

Выполняет присваивание PreviousTokenWritten из EJsonToken::CurlyOpen. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–150

```
149 Записывает в PreviousTokenWritten значение EJsonToken::CurlyOpen
```

<a id="sym-1426632"></a>

## UE::Private::FPrettyJsonWriter::HACK_SetPreviousTokenWrittenSquareClose

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.cpp, строка 152 · function

```
void UE::Private::FPrettyJsonWriter::HACK_SetPreviousTokenWrittenSquareClose()
```

Выполняет присваивание PreviousTokenWritten из EJsonToken::SquareClose. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–155

```
154 Записывает в PreviousTokenWritten значение EJsonToken::SquareClose
```

<a id="sym-1426633"></a>

## UE::Private::FPrettyJsonWriter::WriteCommaAndNewlineIfNeeded

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.cpp, строка 157 · function

```
void UE::Private::FPrettyJsonWriter::WriteCommaAndNewlineIfNeeded()
```

AST · строки 157–167

```
159 Если (PreviousTokenWritten != EJsonToken::CurlyOpen && PreviousTokenWritten != EJsonToken::SquareOpen && PreviousTokenWritten != EJsonToken::Identifier)
163   Вызывает PrintPolicy::WriteChar(Stream, CharType(','))
164   Вызывает PrintPolicy::WriteLineTerminator(Stream)
165   Вызывает PrintPolicy::WriteTabs(Stream, IndentLevel)
```

<a id="sym-1426634"></a>

## UE::Private::TPrettyJsonPrintPolicySingleNewLine::WriteLineTerminator

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 13 · function

```
void UE::Private::TPrettyJsonPrintPolicySingleNewLine::WriteLineTerminator(FArchive * Stream)
```

AST · строки 13–16

```
15 Вызывает TJsonPrintPolicy<UTF8CHAR>::WriteString(Stream, FStringView(TEXT("\n")))
```

<a id="sym-1426635"></a>

## UE::Private::FPrettyJsonWriter::FPrettyJsonWriter

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 26 · prototype

```
UE::Private::FPrettyJsonWriter::FPrettyJsonWriter(FArchive * const InStream,int32 InitialIndentLevel)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426616)

<a id="sym-1426636"></a>

## UE::Private::FPrettyJsonWriter::Create

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 28 · prototype

```
TSharedRef<FPrettyJsonWriter> UE::Private::FPrettyJsonWriter::Create(FArchive * const InStream,int32 InitialIndent=0)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426617)

<a id="sym-1426637"></a>

## UE::Private::FPrettyJsonWriter::WriteJsonRaw

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 31 · prototype

```
void UE::Private::FPrettyJsonWriter::WriteJsonRaw(FAnsiStringView Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426618)

Комментарий исходника

```
useful for composing blocks of json
```

<a id="sym-1426638"></a>

## UE::Private::FPrettyJsonWriter::WriteValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 33 · prototype

```
void UE::Private::FPrettyJsonWriter::WriteValueInline(FText Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426619)

<a id="sym-1426639"></a>

## UE::Private::FPrettyJsonWriter::WriteValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 34 · prototype

```
void UE::Private::FPrettyJsonWriter::WriteValueInline(const FString & Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426620)

<a id="sym-1426640"></a>

## UE::Private::FPrettyJsonWriter::WriteValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 35 · prototype

```
void UE::Private::FPrettyJsonWriter::WriteValueInline(FAnsiStringView UTF8Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426621)

<a id="sym-1426641"></a>

## UE::Private::FPrettyJsonWriter::WriteValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 36 · prototype

```
void UE::Private::FPrettyJsonWriter::WriteValueInline(FUtf8StringView UTF8Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426622)

<a id="sym-1426642"></a>

## UE::Private::FPrettyJsonWriter::WriteValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 37 · prototype

```
void UE::Private::FPrettyJsonWriter::WriteValueInline(int16 Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426623)

<a id="sym-1426643"></a>

## UE::Private::FPrettyJsonWriter::WriteValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 38 · prototype

```
void UE::Private::FPrettyJsonWriter::WriteValueInline(uint16 Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426624)

<a id="sym-1426644"></a>

## UE::Private::FPrettyJsonWriter::WriteValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 39 · prototype

```
void UE::Private::FPrettyJsonWriter::WriteValueInline(uint32 Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426625)

<a id="sym-1426645"></a>

## UE::Private::FPrettyJsonWriter::WriteValueInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 41 · function

```
void UE::Private::FPrettyJsonWriter::WriteValueInline(T Value)
```

AST · строки 41–46

```
43 Вызывает check(CanWriteValueWithoutIdentifier())
44 Вызывает WriteCommaAndNewlineIfNeeded()
45 Записывает в PreviousTokenWritten значение WriteValueOnly(Value)
```

<a id="sym-1426646"></a>

## UE::Private::FPrettyJsonWriter::WriteUtf8Value

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 47 · prototype

```
void UE::Private::FPrettyJsonWriter::WriteUtf8Value(FStringView Identifier,FUtf8StringView UTF8Value)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426626)

<a id="sym-1426647"></a>

## UE::Private::FPrettyJsonWriter::WriteObjectStartInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 49 · prototype

```
void UE::Private::FPrettyJsonWriter::WriteObjectStartInline()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426627)

<a id="sym-1426648"></a>

## UE::Private::FPrettyJsonWriter::WriteArrayStartInline

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 50 · prototype

```
void UE::Private::FPrettyJsonWriter::WriteArrayStartInline()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426628)

<a id="sym-1426649"></a>

## UE::Private::FPrettyJsonWriter::WriteNewlineAndArrayEnd

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 51 · prototype

```
void UE::Private::FPrettyJsonWriter::WriteNewlineAndArrayEnd()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426629)

<a id="sym-1426650"></a>

## UE::Private::FPrettyJsonWriter::WriteLineTerminator

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 52 · prototype

```
void UE::Private::FPrettyJsonWriter::WriteLineTerminator()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426630)

<a id="sym-1426651"></a>

## UE::Private::FPrettyJsonWriter::HACK_SetPreviousTokenWritten

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 53 · prototype

```
void UE::Private::FPrettyJsonWriter::HACK_SetPreviousTokenWritten()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426631)

<a id="sym-1426652"></a>

## UE::Private::FPrettyJsonWriter::HACK_SetPreviousTokenWrittenSquareClose

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 54 · prototype

```
void UE::Private::FPrettyJsonWriter::HACK_SetPreviousTokenWrittenSquareClose()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426632)

<a id="sym-1426653"></a>

## UE::Private::FPrettyJsonWriter::WriteCommaAndNewlineIfNeeded

Source/Runtime/Experimental/JsonObjectGraph/Private/PrettyJsonWriter.h, строка 56 · prototype

```
void UE::Private::FPrettyJsonWriter::WriteCommaAndNewlineIfNeeded()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426633)

<a id="sym-1426654"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Experimental/JsonObjectGraph/Public/JsonObjectGraph/Stringify.h, строка 24 · prototype

```
ENUM_CLASS_FLAGS(EJsonStringifyFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1426655"></a>

## FJsonStringifyOptions::FJsonStringifyOptions

Source/Runtime/Experimental/JsonObjectGraph/Public/JsonObjectGraph/Stringify.h, строка 31 · function

```
FJsonStringifyOptions::FJsonStringifyOptions(EJsonStringifyFlags InFlags)
```

AST · строки 31–34

```
32 Инициализирует — : Flags(InFlags)
33 Пустое тело функции.
```

<a id="sym-1426656"></a>

## FJsonStringifyOptions::FJsonStringifyOptions

Source/Runtime/Experimental/JsonObjectGraph/Public/JsonObjectGraph/Stringify.h, строка 36 · prototype

```
FJsonStringifyOptions::FJsonStringifyOptions()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426657"></a>

## FJsonStringifyOptions::~FJsonStringifyOptions

Source/Runtime/Experimental/JsonObjectGraph/Public/JsonObjectGraph/Stringify.h, строка 37 · prototype

```
FJsonStringifyOptions::~FJsonStringifyOptions()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426658"></a>

## FJsonStringifyOptions::FJsonStringifyOptions

Source/Runtime/Experimental/JsonObjectGraph/Public/JsonObjectGraph/Stringify.h, строка 38 · prototype

```
FJsonStringifyOptions::FJsonStringifyOptions(const FJsonStringifyOptions &)
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426659"></a>

## FJsonStringifyOptions::FJsonStringifyOptions

Source/Runtime/Experimental/JsonObjectGraph/Public/JsonObjectGraph/Stringify.h, строка 39 · prototype

```
FJsonStringifyOptions::FJsonStringifyOptions(FJsonStringifyOptions &&)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426660"></a>

## FJsonStringifyOptions::operator =

Source/Runtime/Experimental/JsonObjectGraph/Public/JsonObjectGraph/Stringify.h, строка 40 · prototype

```
FJsonStringifyOptions & FJsonStringifyOptions::operator =(const FJsonStringifyOptions &)
```

Явное объявление · строки 40–40

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426661"></a>

## FJsonStringifyOptions::operator =

Source/Runtime/Experimental/JsonObjectGraph/Public/JsonObjectGraph/Stringify.h, строка 41 · prototype

```
FJsonStringifyOptions & FJsonStringifyOptions::operator =(FJsonStringifyOptions &&)
```

Явное объявление · строки 41–41

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426662"></a>

## UE::JsonObjectGraph::Stringify

Source/Runtime/Experimental/JsonObjectGraph/Public/JsonObjectGraph/Stringify.h, строка 56 · prototype

```
FUtf8String UE::JsonObjectGraph::Stringify(TConstArrayView<const UObject * > RootObjects,const FJsonStringifyOptions & Options=FJsonStringifyOptions ())
```

[Разбор связанной реализации](symbols-1427.md#sym-1426355)

Комментарий исходника

```
! EXPERIMENTAL ! contents of return string will change. Currently this is used
as a debugging facility.

@return: A string containing single JSON object with serialized representations of the 
provided Objects in that single object's __RootObjects field.
```

<a id="sym-1426663"></a>

## UE::Physics::GeometryToString

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/AnyGeometry.cpp, строка 9 · function

```
FString UE::Physics::GeometryToString(const GeometryType & Geometry)
```

Возвращает результат Geometry.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает Geometry.ToString()
```

<a id="sym-1426664"></a>

## UE::Physics::GeometryToString

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/AnyGeometry.cpp, строка 15 · function

```
FString UE::Physics::GeometryToString(const TRefCountPtr<GeometryType> & Geometry)
```

AST · строки 15–18

```
17 Возвращает Geometry.IsValid() ? Geometry->ToString() : FString("Null")
```

<a id="sym-1426665"></a>

## UE::Physics::FAnyGeometry::operator ==

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/AnyGeometry.cpp, строка 20 · function

```
bool UE::Physics::FAnyGeometry::operator ==(const FAnyGeometry & Rhs) const
```

AST · строки 20–31

```
22 Если (Geometry.GetIndex() != Rhs.Geometry.GetIndex())
24   Возвращает false
26 Возвращает Visit([&Rhs]<typename GeometryType>(const GeometryType& SelfGeometry) { const GeometryType& RhsGeometry = Rhs.Geometry.template Get<GeometryType>(); return SelfGeometry == RhsGeometry; })
```

<a id="sym-1426666"></a>

## UE::Physics::FAnyGeometry::ToString

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/AnyGeometry.cpp, строка 33 · function

```
FString UE::Physics::FAnyGeometry::ToString() const
```

AST · строки 33–39

```
35 Возвращает Visit([]<typename GeometryType>(const GeometryType& Geometry) { return GeometryToString(Geometry); })
```

<a id="sym-1426667"></a>

## UE::Physics::FSphereGeometry::FSphereGeometry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/CommonCoreGeometry.cpp, строка 8 · function

```
UE::Physics::FSphereGeometry::FSphereGeometry(const float InRadius)
```

AST · строки 8–11

```
9 Инициализирует — : Radius(InRadius)
10 Пустое тело функции.
```

<a id="sym-1426668"></a>

## UE::Physics::FSphereGeometry::GetRadius

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/CommonCoreGeometry.cpp, строка 13 · function

```
float UE::Physics::FSphereGeometry::GetRadius() const
```

AST · строки 13–16

```
15 Возвращает Radius
```

<a id="sym-1426669"></a>

## UE::Physics::FSphereGeometry::SetRadius

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/CommonCoreGeometry.cpp, строка 18 · function

```
void UE::Physics::FSphereGeometry::SetRadius(float InRadius)
```

Выполняет присваивание Radius из InRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в Radius значение InRadius
```

<a id="sym-1426670"></a>

## UE::Physics::FSphereGeometry::ToString

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/CommonCoreGeometry.cpp, строка 23 · function

```
FString UE::Physics::FSphereGeometry::ToString() const
```

AST · строки 23–26

```
25 Возвращает FString::Printf(TEXT("Sphere: Radius: %f"), GetRadius())
```

<a id="sym-1426671"></a>

## UE::Physics::FBoxGeometry::FBoxGeometry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/CommonCoreGeometry.cpp, строка 28 · function

```
UE::Physics::FBoxGeometry::FBoxGeometry(const FVector3f & InExtents)
```

AST · строки 28–31

```
29 Инициализирует — : Extents(InExtents)
30 Пустое тело функции.
```

<a id="sym-1426672"></a>

## UE::Physics::FBoxGeometry::GetExtents

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/CommonCoreGeometry.cpp, строка 33 · function

```
FVector3f UE::Physics::FBoxGeometry::GetExtents() const
```

AST · строки 33–36

```
35 Возвращает Extents
```

<a id="sym-1426673"></a>

## UE::Physics::FBoxGeometry::SetExtents

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/CommonCoreGeometry.cpp, строка 38 · function

```
void UE::Physics::FBoxGeometry::SetExtents(const FVector3f & InExtents)
```

Выполняет присваивание Extents из InExtents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в Extents значение InExtents
```

<a id="sym-1426674"></a>

## UE::Physics::FBoxGeometry::ToString

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/CommonCoreGeometry.cpp, строка 43 · function

```
FString UE::Physics::FBoxGeometry::ToString() const
```

AST · строки 43–46

```
45 Возвращает FString::Printf(TEXT("Box: Extents: [%s]"), *Extents.ToString())
```

<a id="sym-1426675"></a>

## UE::Physics::FCapsuleGeometry::FCapsuleGeometry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/CommonCoreGeometry.cpp, строка 48 · function

```
UE::Physics::FCapsuleGeometry::FCapsuleGeometry(float InRadius,float InSegmentHalfLength)
```

AST · строки 48–52

```
49 Инициализирует — : Radius(InRadius) , SegmentHalfLength(InSegmentHalfLength)
51 Пустое тело функции.
```

<a id="sym-1426676"></a>

## UE::Physics::FCapsuleGeometry::GetRadius

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/CommonCoreGeometry.cpp, строка 54 · function

```
float UE::Physics::FCapsuleGeometry::GetRadius() const
```

AST · строки 54–57

```
56 Возвращает Radius
```

<a id="sym-1426677"></a>

## UE::Physics::FCapsuleGeometry::SetRadius

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/CommonCoreGeometry.cpp, строка 59 · function

```
void UE::Physics::FCapsuleGeometry::SetRadius(const float InRadius)
```

Выполняет присваивание Radius из InRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в Radius значение InRadius
```

<a id="sym-1426678"></a>

## UE::Physics::FCapsuleGeometry::GetSegmentHalfLength

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/CommonCoreGeometry.cpp, строка 64 · function

```
float UE::Physics::FCapsuleGeometry::GetSegmentHalfLength() const
```

AST · строки 64–67

```
66 Возвращает SegmentHalfLength
```

<a id="sym-1426679"></a>

## UE::Physics::FCapsuleGeometry::SetSegmentHalfLength

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/CommonCoreGeometry.cpp, строка 69 · function

```
void UE::Physics::FCapsuleGeometry::SetSegmentHalfLength(const float InHalfLength)
```

Выполняет присваивание SegmentHalfLength из InHalfLength. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в SegmentHalfLength значение InHalfLength
```

<a id="sym-1426680"></a>

## UE::Physics::FCapsuleGeometry::ToString

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/CommonCoreGeometry.cpp, строка 74 · function

```
FString UE::Physics::FCapsuleGeometry::ToString() const
```

AST · строки 74–77

```
76 Возвращает FString::Printf(TEXT("Capsule: Radius: %f, SegmentHalfLength: %f"), Radius, SegmentHalfLength)
```

<a id="sym-1426681"></a>

## UE::Physics::Convert

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/ConvexGeometry.cpp, строка 11 · function

```
Chaos::FConvexBuilder::EBuildMethod UE::Physics::Convert(const FConvexGeometrySetup::EBuildMethod InMethod)
```

AST · строки 11–25

```
13 Выбор ветви — switch (InMethod)
15   Ветка FConvexGeometrySetup::EBuildMethod::Default
15     Возвращает Chaos::FConvexBuilder::EBuildMethod::Default
16   Ветка FConvexGeometrySetup::EBuildMethod::Original
16     Возвращает Chaos::FConvexBuilder::EBuildMethod::Original
17   Ветка FConvexGeometrySetup::EBuildMethod::ConvexHull3
17     Возвращает Chaos::FConvexBuilder::EBuildMethod::ConvexHull3
18   Ветка FConvexGeometrySetup::EBuildMethod::ConvexHull3Simplified
18     Возвращает Chaos::FConvexBuilder::EBuildMethod::ConvexHull3Simplified
19   Ветка default
21     Вызывает ensureMsgf(false, TEXT("Unhandled conversion for FConvexGeometrySetup::EBuildMethod"))
22     Возвращает Chaos::FConvexBuilder::EBuildMethod::Default
```

<a id="sym-1426682"></a>

## UE::Physics::FConvexGeometry::~FConvexGeometry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/ConvexGeometry.cpp, строка 27 · prototype

```
UE::Physics::FConvexGeometry::~FConvexGeometry()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426683"></a>

## UE::Physics::FConvexGeometry::FConvexGeometry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/ConvexGeometry.cpp, строка 28 · prototype

```
UE::Physics::FConvexGeometry::FConvexGeometry(const FConvexGeometry &)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426684"></a>

## UE::Physics::FConvexGeometry::FConvexGeometry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/ConvexGeometry.cpp, строка 29 · prototype

```
UE::Physics::FConvexGeometry::FConvexGeometry(FConvexGeometry &&)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426685"></a>

## UE::Physics::FConvexGeometry::operator =

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/ConvexGeometry.cpp, строка 30 · prototype

```
FConvexGeometry & UE::Physics::FConvexGeometry::operator =(const FConvexGeometry &)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426686"></a>

## UE::Physics::FConvexGeometry::operator =

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/ConvexGeometry.cpp, строка 31 · prototype

```
FConvexGeometry & UE::Physics::FConvexGeometry::operator =(FConvexGeometry &&)
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426687"></a>

## UE::Physics::FConvexGeometry::FConvexGeometry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/ConvexGeometry.cpp, строка 33 · function

```
UE::Physics::FConvexGeometry::FConvexGeometry(FConvexGeometrySetup && InSetup)
```

AST · строки 33–42

```
35 Объявляет — TArray<Chaos::FVec3f> Vertices;
36 Вызывает Vertices.SetNum(InSetup.Vertices.Num())
37 Цикл — for (int32 I = 0; I < InSetup.Vertices.Num(); ++I)
39   Записывает в Vertices[I] значение InSetup.Vertices[I]
41 Записывает в Implicit значение new Chaos::FConvex(Vertices, InSetup.Margin, Convert(InSetup.BuildMethod))
```

<a id="sym-1426688"></a>

## UE::Physics::FConvexGeometry::FConvexGeometry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/ConvexGeometry.cpp, строка 44 · function

```
UE::Physics::FConvexGeometry::FConvexGeometry(Chaos::FConvex * InImplicit)
```

AST · строки 44–47

```
45 Инициализирует — : Implicit(InImplicit)
46 Пустое тело функции.
```

<a id="sym-1426689"></a>

## UE::Physics::FConvexGeometry::GetNumVertices

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/ConvexGeometry.cpp, строка 49 · function

```
int32 UE::Physics::FConvexGeometry::GetNumVertices() const
```

Возвращает результат Implicit->NumVertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает Implicit->NumVertices()
```

<a id="sym-1426690"></a>

## UE::Physics::FConvexGeometry::GetVertex

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/ConvexGeometry.cpp, строка 54 · function

```
FVector3f UE::Physics::FConvexGeometry::GetVertex(const int32 InIndex) const
```

AST · строки 54–57

```
56 Возвращает FVector3f(Implicit->GetVertex(InIndex))
```

<a id="sym-1426691"></a>

## UE::Physics::FConvexGeometry::GetMargin

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/ConvexGeometry.cpp, строка 59 · function

```
float UE::Physics::FConvexGeometry::GetMargin() const
```

AST · строки 59–62

```
61 Возвращает (float)Implicit->GetMargin()
```

<a id="sym-1426692"></a>

## UE::Physics::FConvexGeometry::ToString

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/ConvexGeometry.cpp, строка 64 · function

```
FString UE::Physics::FConvexGeometry::ToString() const
```

Возвращает результат TEXT с аргументами "Convex". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает TEXT("Convex")
```

<a id="sym-1426693"></a>

## UE::Physics::FConvexGeometry::GetImplicit

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/ConvexGeometry.cpp, строка 69 · function

```
TRefCountPtr<Chaos::FConvex> UE::Physics::FConvexGeometry::GetImplicit() const
```

AST · строки 69–72

```
71 Возвращает Implicit
```

<a id="sym-1426694"></a>

## UE::Physics::FHeightFieldGeometry::~FHeightFieldGeometry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/HeightFieldGeometry.cpp, строка 10 · prototype

```
UE::Physics::FHeightFieldGeometry::~FHeightFieldGeometry()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426695"></a>

## UE::Physics::FHeightFieldGeometry::FHeightFieldGeometry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/HeightFieldGeometry.cpp, строка 11 · prototype

```
UE::Physics::FHeightFieldGeometry::FHeightFieldGeometry(const FHeightFieldGeometry &)
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426696"></a>

## UE::Physics::FHeightFieldGeometry::FHeightFieldGeometry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/HeightFieldGeometry.cpp, строка 12 · prototype

```
UE::Physics::FHeightFieldGeometry::FHeightFieldGeometry(FHeightFieldGeometry &&)
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426697"></a>

## UE::Physics::FHeightFieldGeometry::operator =

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/HeightFieldGeometry.cpp, строка 13 · prototype

```
FHeightFieldGeometry & UE::Physics::FHeightFieldGeometry::operator =(const FHeightFieldGeometry &)
```

Явное объявление · строки 13–13

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426698"></a>

## UE::Physics::FHeightFieldGeometry::operator =

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/HeightFieldGeometry.cpp, строка 14 · prototype

```
FHeightFieldGeometry & UE::Physics::FHeightFieldGeometry::operator =(FHeightFieldGeometry &&)
```

Явное объявление · строки 14–14

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426699"></a>

## UE::Physics::FHeightFieldGeometry::FHeightFieldGeometry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/HeightFieldGeometry.cpp, строка 16 · function

```
UE::Physics::FHeightFieldGeometry::FHeightFieldGeometry(FHeightFieldGeometrySetup && InSetup)
```

AST · строки 16–45

```
18 Если (!ensure(InSetup.NumCols * InSetup.NumRows == InSetup.Heights.Num()))
20   Вызывает InSetup.Heights.SetNumZeroed(InSetup.NumCols * InSetup.NumRows)
22 Объявляет — const int32 NumCellCols = FMath::Max(0, InSetup.NumCols - 1);
23 Объявляет — const int32 NumCellRows = FMath::Max(0, InSetup.NumRows - 1);
24 Объявляет — const int32 NumQuads = NumCellCols * NumCellRows;
25 Если (!ensure(NumQuads == InSetup.MaterialIndices.Num()))
27   Вызывает InSetup.MaterialIndices.SetNumZeroed(NumQuads)
30 Объявляет — TArray<Chaos::FReal> Heights;
31 Вызывает Heights.SetNum(InSetup.Heights.Num())
32 Цикл — for (int32 I = 0; I < InSetup.Heights.Num(); ++I)
34   Записывает в Heights[I] значение (Chaos::FReal)InSetup.Heights[I]
36 Объявляет — const Chaos::FVec3 Scale(InSetup.Scale);
38 Записывает в Implicit значение new Chaos::FHeightField( MoveTemp(Heights), MoveTemp(InSetup.MaterialIndices), InSetup.NumRows, InSetup.NumCols, Scale )
```

<a id="sym-1426700"></a>

## UE::Physics::FHeightFieldGeometry::FHeightFieldGeometry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/HeightFieldGeometry.cpp, строка 47 · function

```
UE::Physics::FHeightFieldGeometry::FHeightFieldGeometry(Chaos::FHeightField * InImplicit)
```

AST · строки 47–50

```
48 Инициализирует — : Implicit(InImplicit)
49 Пустое тело функции.
```

<a id="sym-1426701"></a>

## UE::Physics::FHeightFieldGeometry::GetNumRows

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/HeightFieldGeometry.cpp, строка 52 · function

```
int32 UE::Physics::FHeightFieldGeometry::GetNumRows() const
```

Возвращает результат Implicit->GetNumRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает Implicit->GetNumRows()
```

<a id="sym-1426702"></a>

## UE::Physics::FHeightFieldGeometry::GetNumCols

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/HeightFieldGeometry.cpp, строка 57 · function

```
int32 UE::Physics::FHeightFieldGeometry::GetNumCols() const
```

Возвращает результат Implicit->GetNumCols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает Implicit->GetNumCols()
```

<a id="sym-1426703"></a>

## UE::Physics::FHeightFieldGeometry::GetScale

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/HeightFieldGeometry.cpp, строка 62 · function

```
FVector3f UE::Physics::FHeightFieldGeometry::GetScale() const
```

Возвращает результат FVector3f с аргументами Implicit->GeomData.Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает FVector3f(Implicit->GeomData.Scale)
```

<a id="sym-1426704"></a>

## UE::Physics::FHeightFieldGeometry::GetHeight

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/HeightFieldGeometry.cpp, строка 67 · function

```
float UE::Physics::FHeightFieldGeometry::GetHeight(const int32 InIndex) const
```

AST · строки 67–70

```
69 Возвращает (float)Implicit->GetHeight(InIndex)
```

<a id="sym-1426705"></a>

## UE::Physics::FHeightFieldGeometry::GetMaterialIndex

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/HeightFieldGeometry.cpp, строка 72 · function

```
uint8 UE::Physics::FHeightFieldGeometry::GetMaterialIndex(const int32 InIndex) const
```

Возвращает результат Implicit->GetMaterialIndex с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает Implicit->GetMaterialIndex(InIndex)
```

<a id="sym-1426706"></a>

## UE::Physics::FHeightFieldGeometry::ToString

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/HeightFieldGeometry.cpp, строка 77 · function

```
FString UE::Physics::FHeightFieldGeometry::ToString() const
```

Возвращает результат TEXT с аргументами "HeightField". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает TEXT("HeightField")
```

<a id="sym-1426707"></a>

## UE::Physics::FHeightFieldGeometry::GetImplicit

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/HeightFieldGeometry.cpp, строка 82 · function

```
TRefCountPtr<Chaos::FHeightField> UE::Physics::FHeightFieldGeometry::GetImplicit() const
```

AST · строки 82–85

```
84 Возвращает Implicit
```

<a id="sym-1426708"></a>

## UE::Physics::FTriangleMeshGeometry::~FTriangleMeshGeometry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 10 · prototype

```
UE::Physics::FTriangleMeshGeometry::~FTriangleMeshGeometry()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426709"></a>

## UE::Physics::FTriangleMeshGeometry::FTriangleMeshGeometry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 11 · prototype

```
UE::Physics::FTriangleMeshGeometry::FTriangleMeshGeometry(const FTriangleMeshGeometry &)
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426710"></a>

## UE::Physics::FTriangleMeshGeometry::FTriangleMeshGeometry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 12 · prototype

```
UE::Physics::FTriangleMeshGeometry::FTriangleMeshGeometry(FTriangleMeshGeometry &&)
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426711"></a>

## UE::Physics::FTriangleMeshGeometry::operator =

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 13 · prototype

```
FTriangleMeshGeometry & UE::Physics::FTriangleMeshGeometry::operator =(const FTriangleMeshGeometry &)
```

Явное объявление · строки 13–13

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426712"></a>

## UE::Physics::FTriangleMeshGeometry::operator =

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 14 · prototype

```
FTriangleMeshGeometry & UE::Physics::FTriangleMeshGeometry::operator =(FTriangleMeshGeometry &&)
```

Явное объявление · строки 14–14

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426713"></a>

## UE::Physics::Convert

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 16 · function

```
Chaos::FTrimeshBVH::EPerFaceBoundsRepresentation UE::Physics::Convert(FTriangleMeshGeometrySetup::EPerFaceBoundsRepresentation InValue)
```

AST · строки 16–34

```
18 Выбор ветви — switch (InValue)
20   Ветка FTriangleMeshGeometrySetup::EPerFaceBoundsRepresentation::VectorizedFloat
22     Возвращает Chaos::FTrimeshBVH::EPerFaceBoundsRepresentation::VectorizedFloat
24   Ветка FTriangleMeshGeometrySetup::EPerFaceBoundsRepresentation::Byte
26     Возвращает Chaos::FTrimeshBVH::EPerFaceBoundsRepresentation::Byte
28   Ветка default
30     Вызывает ensureMsgf(false, TEXT("Unhandled conversion for FTriangleMeshGeometrySetup::EPerFaceBoundsRepresentation"))
31     Возвращает Chaos::FTrimeshBVH::EPerFaceBoundsRepresentation::VectorizedFloat
```

<a id="sym-1426714"></a>

## UE::Physics::FTriangleMeshGeometry::FTriangleMeshGeometry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 36 · function

```
UE::Physics::FTriangleMeshGeometry::FTriangleMeshGeometry(TRefCountPtr<Chaos::FTriangleMeshImplicitObject> InImplicit)
```

AST · строки 36–39

```
37 Инициализирует — : Implicit(InImplicit)
38 Пустое тело функции.
```

<a id="sym-1426715"></a>

## UE::Physics::FTriangleMeshGeometry::FTriangleMeshGeometry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 41 · function

```
UE::Physics::FTriangleMeshGeometry::FTriangleMeshGeometry(FTriangleMeshGeometrySetup && InSetup)
```

AST · строки 41–51

```
43 Если (InSetup.Vertices.Num() < TNumericLimits<uint16>::Max())
45   Вызывает BuildInternal<uint16>(MoveTemp(InSetup))
47 Иначе
49   Вызывает BuildInternal<int32>(MoveTemp(InSetup))
```

<a id="sym-1426716"></a>

## UE::Physics::FTriangleMeshGeometry::GetNumVertices

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 53 · function

```
int32 UE::Physics::FTriangleMeshGeometry::GetNumVertices() const
```

AST · строки 53–56

```
55 Возвращает (int32)Implicit->Particles().Size()
```

<a id="sym-1426717"></a>

## UE::Physics::FTriangleMeshGeometry::GetVertex

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 58 · function

```
FVector3f UE::Physics::FTriangleMeshGeometry::GetVertex(const int32 InIndex) const
```

AST · строки 58–61

```
60 Возвращает FVector3f(Implicit->Particles().GetX(InIndex))
```

<a id="sym-1426718"></a>

## UE::Physics::FTriangleMeshGeometry::GetNumTriangleIndices

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 63 · function

```
int32 UE::Physics::FTriangleMeshGeometry::GetNumTriangleIndices() const
```

AST · строки 63–66

```
65 Возвращает Implicit->Elements().GetNumTriangles()
```

<a id="sym-1426719"></a>

## UE::Physics::FTriangleMeshGeometry::GetTriangleIndices

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 68 · function

```
FInt32Vector3 UE::Physics::FTriangleMeshGeometry::GetTriangleIndices(const int32 InIndex) const
```

AST · строки 68–81

```
70 Объявляет — const Chaos::FTrimeshIndexBuffer& Elements = Implicit->Elements();
71 Если (Elements.RequiresLargeIndices())
73   Объявляет — const Chaos::TVec3<int32>& TriIndices = Elements.GetLargeIndexBuffer()[InIndex];
74   Возвращает FInt32Vector3(TriIndices.X, TriIndices.Y, TriIndices.Z)
76 Иначе
78   Объявляет — const Chaos::TVec3<uint16>& TriIndices = Elements.GetSmallIndexBuffer()[InIndex];
79   Возвращает FInt32Vector3(TriIndices.X, TriIndices.Y, TriIndices.Z)
```

<a id="sym-1426720"></a>

## UE::Physics::FTriangleMeshGeometry::GetNumMaterialIndices

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 83 · function

```
int32 UE::Physics::FTriangleMeshGeometry::GetNumMaterialIndices() const
```

Возвращает результат Implicit->MaterialIndices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает Implicit->MaterialIndices.Num()
```

<a id="sym-1426721"></a>

## UE::Physics::FTriangleMeshGeometry::GetMaterialIndex

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 88 · function

```
FMaterialIndex UE::Physics::FTriangleMeshGeometry::GetMaterialIndex(const int32 InIndex) const
```

Возвращает результат Implicit->GetMaterialIndex с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает Implicit->GetMaterialIndex(InIndex)
```

<a id="sym-1426722"></a>

## UE::Physics::FTriangleMeshGeometry::HasExternalFaceIndices

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 93 · function

```
bool UE::Physics::FTriangleMeshGeometry::HasExternalFaceIndices() const
```

Возвращает результат Implicit->ExternalFaceIndexMap.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает Implicit->ExternalFaceIndexMap.IsValid()
```

<a id="sym-1426723"></a>

## UE::Physics::FTriangleMeshGeometry::GetExternalFaceIndex

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 98 · function

```
int32 UE::Physics::FTriangleMeshGeometry::GetExternalFaceIndex(const int32 InIndex) const
```

AST · строки 98–108

```
100 Если (InIndex > INDEX_NONE && HasExternalFaceIndices())
102   Если (ensure(InIndex < Implicit->ExternalFaceIndexMap->Num()))
104     Возвращает (*Implicit->ExternalFaceIndexMap)[InIndex]
107 Возвращает INDEX_NONE
```

<a id="sym-1426724"></a>

## UE::Physics::FTriangleMeshGeometry::HasExternalVertexIndices

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 110 · function

```
bool UE::Physics::FTriangleMeshGeometry::HasExternalVertexIndices() const
```

Возвращает результат Implicit->ExternalVertexIndexMap.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает Implicit->ExternalVertexIndexMap.IsValid()
```

<a id="sym-1426725"></a>

## UE::Physics::FTriangleMeshGeometry::GetExternalVertexIndex

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 115 · function

```
int32 UE::Physics::FTriangleMeshGeometry::GetExternalVertexIndex(const int32 InIndex) const
```

AST · строки 115–125

```
117 Если (InIndex > INDEX_NONE && HasExternalVertexIndices())
119   Если (ensure(InIndex < Implicit->ExternalVertexIndexMap->Num()))
121     Возвращает (*Implicit->ExternalVertexIndexMap)[InIndex]
124 Возвращает INDEX_NONE
```

<a id="sym-1426726"></a>

## UE::Physics::FTriangleMeshGeometry::GetCullsBackFaceRaycast

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 127 · function

```
bool UE::Physics::FTriangleMeshGeometry::GetCullsBackFaceRaycast() const
```

Возвращает результат Implicit->GetCullsBackFaceRaycast без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает Implicit->GetCullsBackFaceRaycast()
```

<a id="sym-1426727"></a>

## UE::Physics::FTriangleMeshGeometry::GetPerFaceBoundsRepresentation

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 132 · function

```
FTriangleMeshGeometrySetup::EPerFaceBoundsRepresentation UE::Physics::FTriangleMeshGeometry::GetPerFaceBoundsRepresentation() const
```

AST · строки 132–136

```
134 Объявляет — const bool bQuantizedFaceBounds = EnumHasAnyFlags(Implicit->MeshSettingsFlags, Chaos::FTriangleMeshImplicitObject::ETriangleMeshSettingsFlags::QuantizePerFaceBounds);
135 Возвращает bQuantizedFaceBounds ? EPerFaceBoundsRepresentation::Byte : EPerFaceBoundsRepresentation::VectorizedFloat
```

<a id="sym-1426728"></a>

## UE::Physics::FTriangleMeshGeometry::ToString

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 138 · function

```
FString UE::Physics::FTriangleMeshGeometry::ToString() const
```

Возвращает результат TEXT с аргументами "TriangleMesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает TEXT("TriangleMesh")
```

<a id="sym-1426729"></a>

## UE::Physics::FTriangleMeshGeometry::GetImplicit

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 143 · function

```
TRefCountPtr<Chaos::FTriangleMeshImplicitObject> UE::Physics::FTriangleMeshGeometry::GetImplicit() const
```

AST · строки 143–146

```
145 Возвращает Implicit
```

<a id="sym-1426730"></a>

## UE::Physics::FTriangleMeshGeometry::BuildInternal

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Geometry/TriangleMeshGeometry.cpp, строка 149 · function

```
void UE::Physics::FTriangleMeshGeometry::BuildInternal(FTriangleMeshGeometrySetup && InSetup)
```

AST · строки 149–214

```
151 Объявляет — const int32 VerticesNum = InSetup.Vertices.Num();
152 Объявляет — const int32 TriIndicesNum = InSetup.TriangleIndices.Num();
155 Если (!ensure(InSetup.MaterialIndices.Num() == TriIndicesNum))
157   Вызывает InSetup.MaterialIndices.SetNumZeroed(TriIndicesNum)
160 Если (!ensure(InSetup.ExternalFaceIndexMap.IsEmpty() || InSetup.ExternalFaceIndexMap.Num() == TriIndicesNum))
162   Вызывает InSetup.ExternalFaceIndexMap.SetNumZeroed(TriIndicesNum)
164 Если (!ensure(InSetup.ExternalVertexIndexMap.IsEmpty() || InSetup.ExternalVertexIndexMap.Num() == VerticesNum))
166   Вызывает InSetup.ExternalVertexIndexMap.SetNumZeroed(VerticesNum)
169 Объявляет — TArray<Chaos::FVec3f> Vertices;
170 Вызывает Vertices.SetNum(VerticesNum)
171 Цикл — for (int32 I = 0; I < VerticesNum; ++I)
173   Записывает в Vertices[I] значение InSetup.Vertices[I]
176 Объявляет — TArray<Chaos::TVec3<IndexType>> TriangleIndices;
177 Вызывает TriangleIndices.SetNum(TriIndicesNum)
178 Цикл — for (int32 I = 0; I < TriIndicesNum; ++I)
180   Записывает в TriangleIndices[I][0] значение IndexType(InSetup.TriangleIndices[I][0])
181   Записывает в TriangleIndices[I][1] значение IndexType(InSetup.TriangleIndices[I][1])
182   Записывает в TriangleIndices[I][2] значение IndexType(InSetup.TriangleIndices[I][2])
185 Объявляет — TArray<uint16> MaterialIndices;
186 Вызывает MaterialIndices.SetNum(InSetup.MaterialIndices.Num())
187 Цикл — for (int32 I = 0; I < InSetup.MaterialIndices.Num(); ++I)
189   Записывает в MaterialIndices[I] значение InSetup.MaterialIndices[I]
192 Объявляет — TUniquePtr<TArray<int32>> ExternalFaceIndexMap;
193 Объявляет — TUniquePtr<TArray<int32>> ExternalVertexIndexMap;
194 Если (!InSetup.ExternalFaceIndexMap.IsEmpty())
196   Записывает в ExternalFaceIndexMap значение MakeUnique<TArray<int32>>(MoveTemp(InSetup.ExternalFaceIndexMap))
198 Если (!InSetup.ExternalVertexIndexMap.IsEmpty())
200   Записывает в ExternalVertexIndexMap значение MakeUnique<TArray<int32>>(MoveTemp(InSetup.ExternalVertexIndexMap))
203 Объявляет — Chaos::FTriangleMeshImplicitObject::FBuildSettings BuildSettings;
204 Записывает в BuildSettings.PerFaceBounds значение Convert(InSetup.PerFaceBoundsRepresentation)
206 Записывает в Implicit значение new Chaos::FTriangleMeshImplicitObject( MoveTemp(Vertices), MoveTemp(TriangleIndices), MoveTemp(MaterialIndices), MoveTemp(ExternalFaceIndexMap), MoveTemp(ExternalVertexIndexMap), InSetup.bCullsBackFaceRaycast, BuildSettings)
```

<a id="sym-1426731"></a>

## UE::Physics::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint.cpp, строка 8 · prototype

```
UE::Physics::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(IJointConstraint,IRigidTyped)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-1426732"></a>

## UE::Physics::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 10 · prototype

```
UE::Physics::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(IJointConstraint6DOF,IJointConstraint)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-1426733"></a>

## UE::Physics::IJointConstraint6DOF::GetTypedHandle

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 12 · function

```
FJointConstraint6DOFHandle UE::Physics::IJointConstraint6DOF::GetTypedHandle() const
```

AST · строки 12–15

```
14 Возвращает FJointConstraint6DOFHandle(GetHandle())
```

<a id="sym-1426734"></a>

## UE::Physics::IJointConstraint6DOF::Activate

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 17 · function

```
void UE::Physics::IJointConstraint6DOF::Activate()
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426735"></a>

## UE::Physics::IJointConstraint6DOF::SetBodies

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 22 · function

```
void UE::Physics::IJointConstraint6DOF::SetBodies(IRigidBody * Body0,IRigidBody * Body1)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426736"></a>

## UE::Physics::IJointConstraint6DOF::SetJointTransforms

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 27 · function

```
void UE::Physics::IJointConstraint6DOF::SetJointTransforms(const FTransform3d & InTransform0,const FTransform3d & InTransform1)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426737"></a>

## UE::Physics::IJointConstraint6DOF::GetLinearLimit

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 32 · function

```
double UE::Physics::IJointConstraint6DOF::GetLinearLimit() const
```

AST · строки 32–36

```
34 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
35 Возвращает 0
```

<a id="sym-1426738"></a>

## UE::Physics::IJointConstraint6DOF::SetLinearLimit

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 38 · function

```
void UE::Physics::IJointConstraint6DOF::SetLinearLimit(const double InLinearLimit)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426739"></a>

## UE::Physics::IJointConstraint6DOF::GetLinearMotionTypesX

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 43 · function

```
EJointMotionType UE::Physics::IJointConstraint6DOF::GetLinearMotionTypesX() const
```

AST · строки 43–47

```
45 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
46 Возвращает EJointMotionType::Free
```

<a id="sym-1426740"></a>

## UE::Physics::IJointConstraint6DOF::SetLinearMotionTypesX

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 49 · function

```
void UE::Physics::IJointConstraint6DOF::SetLinearMotionTypesX(EJointMotionType InMotionType)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426741"></a>

## UE::Physics::IJointConstraint6DOF::GetLinearMotionTypesY

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 54 · function

```
EJointMotionType UE::Physics::IJointConstraint6DOF::GetLinearMotionTypesY() const
```

AST · строки 54–58

```
56 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
57 Возвращает EJointMotionType::Free
```

<a id="sym-1426742"></a>

## UE::Physics::IJointConstraint6DOF::SetLinearMotionTypesY

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 60 · function

```
void UE::Physics::IJointConstraint6DOF::SetLinearMotionTypesY(EJointMotionType InMotionType)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426743"></a>

## UE::Physics::IJointConstraint6DOF::GetLinearMotionTypesZ

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 65 · function

```
EJointMotionType UE::Physics::IJointConstraint6DOF::GetLinearMotionTypesZ() const
```

AST · строки 65–69

```
67 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
68 Возвращает EJointMotionType::Free
```

<a id="sym-1426744"></a>

## UE::Physics::IJointConstraint6DOF::SetLinearMotionTypesZ

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 71 · function

```
void UE::Physics::IJointConstraint6DOF::SetLinearMotionTypesZ(EJointMotionType InMotionType)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426745"></a>

## UE::Physics::IJointConstraint6DOF::SetAngularMotionTypesX

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 76 · function

```
void UE::Physics::IJointConstraint6DOF::SetAngularMotionTypesX(const EJointMotionType InMotionType)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426746"></a>

## UE::Physics::IJointConstraint6DOF::SetAngularMotionTypesY

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 81 · function

```
void UE::Physics::IJointConstraint6DOF::SetAngularMotionTypesY(const EJointMotionType InMotionType)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426747"></a>

## UE::Physics::IJointConstraint6DOF::SetAngularMotionTypesZ

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 86 · function

```
void UE::Physics::IJointConstraint6DOF::SetAngularMotionTypesZ(const EJointMotionType InMotionType)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426748"></a>

## UE::Physics::IJointConstraint6DOF::SetAngularLimits

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 91 · function

```
void UE::Physics::IJointConstraint6DOF::SetAngularLimits(const FVector3d & InAngularLimits)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426749"></a>

## UE::Physics::IJointConstraint6DOF::SetCollisionEnabled

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 96 · function

```
void UE::Physics::IJointConstraint6DOF::SetCollisionEnabled(const bool bCollisionEnabled)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426750"></a>

## UE::Physics::IJointConstraint6DOF::SetMassConditioningEnabled

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 101 · function

```
void UE::Physics::IJointConstraint6DOF::SetMassConditioningEnabled(const bool bMassConditioningEnabled)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426751"></a>

## UE::Physics::IJointConstraint6DOF::SetUseLinearSolver

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 106 · function

```
void UE::Physics::IJointConstraint6DOF::SetUseLinearSolver(const bool bUseLinearSolver)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426752"></a>

## UE::Physics::IJointConstraint6DOF::SetProjectionEnabled

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 111 · function

```
void UE::Physics::IJointConstraint6DOF::SetProjectionEnabled(const bool bProjectionEnabled)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426753"></a>

## UE::Physics::IJointConstraint6DOF::SetSoftLinearLimitsEnabled

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 116 · function

```
void UE::Physics::IJointConstraint6DOF::SetSoftLinearLimitsEnabled(const bool bSoftLinearLimitsEnabled)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426754"></a>

## UE::Physics::IJointConstraint6DOF::SetSoftTwistLimitsEnabled

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 121 · function

```
void UE::Physics::IJointConstraint6DOF::SetSoftTwistLimitsEnabled(const bool bSoftTwistLimitsEnabled)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426755"></a>

## UE::Physics::IJointConstraint6DOF::SetSoftSwingLimitsEnabled

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 126 · function

```
void UE::Physics::IJointConstraint6DOF::SetSoftSwingLimitsEnabled(const bool bSoftSwingLimitsEnabled)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426756"></a>

## UE::Physics::IJointConstraint6DOF::SetSoftLinearStiffness

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 131 · function

```
void UE::Physics::IJointConstraint6DOF::SetSoftLinearStiffness(const double InSoftLinearStiffness)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426757"></a>

## UE::Physics::IJointConstraint6DOF::SetSoftLinearDamping

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 136 · function

```
void UE::Physics::IJointConstraint6DOF::SetSoftLinearDamping(const double InSoftLinearDamping)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426758"></a>

## UE::Physics::IJointConstraint6DOF::SetSoftTwistStiffness

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 141 · function

```
void UE::Physics::IJointConstraint6DOF::SetSoftTwistStiffness(const double InSoftTwistStiffness)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426759"></a>

## UE::Physics::IJointConstraint6DOF::SetSoftTwistDamping

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 146 · function

```
void UE::Physics::IJointConstraint6DOF::SetSoftTwistDamping(const double InSoftTwistDamping)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426760"></a>

## UE::Physics::IJointConstraint6DOF::SetSoftSwingStiffness

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 151 · function

```
void UE::Physics::IJointConstraint6DOF::SetSoftSwingStiffness(const double InSoftSwingStiffness)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426761"></a>

## UE::Physics::IJointConstraint6DOF::SetSoftSwingDamping

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 156 · function

```
void UE::Physics::IJointConstraint6DOF::SetSoftSwingDamping(const double InSoftSwingDamping)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426762"></a>

## UE::Physics::IJointConstraint6DOF::SetProjectionLinearAlpha

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 161 · function

```
void UE::Physics::IJointConstraint6DOF::SetProjectionLinearAlpha(const double InProjectionLinearAlpha)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426763"></a>

## UE::Physics::IJointConstraint6DOF::SetProjectionAngularAlpha

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 166 · function

```
void UE::Physics::IJointConstraint6DOF::SetProjectionAngularAlpha(const double InProjectionAngularAlpha)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426764"></a>

## UE::Physics::IJointConstraint6DOF::SetProjectionLinearTolerance

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 171 · function

```
void UE::Physics::IJointConstraint6DOF::SetProjectionLinearTolerance(const double InProjectionLinearTolerance)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426765"></a>

## UE::Physics::IJointConstraint6DOF::SetProjectionAngularTolerance

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 176 · function

```
void UE::Physics::IJointConstraint6DOF::SetProjectionAngularTolerance(const double InProjectionAngularTolerance)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426766"></a>

## UE::Physics::IJointConstraint6DOF::SetLinearContactDistance

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 181 · function

```
void UE::Physics::IJointConstraint6DOF::SetLinearContactDistance(const double InLinearContactDistance)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426767"></a>

## UE::Physics::IJointConstraint6DOF::SetTwistContactDistance

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 186 · function

```
void UE::Physics::IJointConstraint6DOF::SetTwistContactDistance(const double InTwistContactDistance)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426768"></a>

## UE::Physics::IJointConstraint6DOF::SetSwingContactDistance

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 191 · function

```
void UE::Physics::IJointConstraint6DOF::SetSwingContactDistance(const double InSwingContactDistance)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426769"></a>

## UE::Physics::IJointConstraint6DOF::SetAngularDriveStiffness

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 196 · function

```
void UE::Physics::IJointConstraint6DOF::SetAngularDriveStiffness(const FVector3d & InAngularDriveStiffness)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426770"></a>

## UE::Physics::IJointConstraint6DOF::SetAngularDriveDamping

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 201 · function

```
void UE::Physics::IJointConstraint6DOF::SetAngularDriveDamping(const FVector3d & InAngularDriveDamping)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426771"></a>

## UE::Physics::IJointConstraint6DOF::SetLinearDriveStiffness

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 206 · function

```
void UE::Physics::IJointConstraint6DOF::SetLinearDriveStiffness(const FVector3d & InLinearDriveStiffness)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426772"></a>

## UE::Physics::IJointConstraint6DOF::SetLinearDriveDamping

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IJointConstraint6DOF.cpp, строка 211 · function

```
void UE::Physics::IJointConstraint6DOF::SetLinearDriveDamping(const FVector3d & InLinearDriveDamping)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426773"></a>

## UE::Physics::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 10 · prototype

```
UE::Physics::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(IRigidBody,IRigidTyped)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-1426774"></a>

## UE::Physics::IRigidBody::IsActive

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 12 · function

```
bool UE::Physics::IRigidBody::IsActive() const
```

AST · строки 12–16

```
14 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
15 Возвращает false
```

<a id="sym-1426775"></a>

## UE::Physics::IRigidBody::Activate

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 18 · function

```
void UE::Physics::IRigidBody::Activate()
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426776"></a>

## UE::Physics::IRigidBody::Deactivate

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 23 · function

```
void UE::Physics::IRigidBody::Deactivate()
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426777"></a>

## UE::Physics::IRigidBody::SetId

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 28 · function

```
void UE::Physics::IRigidBody::SetId(const FRigidObjectId & InId)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426778"></a>

## UE::Physics::IRigidBody::SetIsDynamic

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 33 · function

```
void UE::Physics::IRigidBody::SetIsDynamic(bool bIsDynamic) const
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426779"></a>

## UE::Physics::IRigidBody::IsSleeping

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 38 · function

```
bool UE::Physics::IRigidBody::IsSleeping() const
```

AST · строки 38–42

```
40 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
41 Возвращает false
```

<a id="sym-1426780"></a>

## UE::Physics::IRigidBody::CreateShape

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 44 · function

```
IRigidShapeInstance * UE::Physics::IRigidBody::CreateShape(const FRigidShapeInstanceSetup & InSetup)
```

AST · строки 44–48

```
46 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
47 Возвращает nullptr
```

<a id="sym-1426781"></a>

## UE::Physics::IRigidBody::CreateShape

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 50 · function

```
IRigidShapeInstance * UE::Physics::IRigidBody::CreateShape(TUniquePtr<Chaos::FPerShapeData> && InShapeData)
```

AST · строки 50–54

```
52 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
53 Возвращает nullptr
```

<a id="sym-1426782"></a>

## UE::Physics::IRigidBody::DestroyShape

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 56 · function

```
void UE::Physics::IRigidBody::DestroyShape(IRigidShapeInstance * InShape,bool bWakeTouching)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426783"></a>

## UE::Physics::IRigidBody::InitTransform

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 61 · function

```
void UE::Physics::IRigidBody::InitTransform(const FTransform3d & InTransform)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426784"></a>

## UE::Physics::IRigidBody::UpdateTransform

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 66 · function

```
void UE::Physics::IRigidBody::UpdateTransform(const FTransform3d & InTransform)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426785"></a>

## UE::Physics::IRigidBody::SetKinematicTarget

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 71 · function

```
void UE::Physics::IRigidBody::SetKinematicTarget(const FTransform3d & InTransform)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426786"></a>

## UE::Physics::IRigidBody::GetTransform

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 76 · function

```
FTransform3d UE::Physics::IRigidBody::GetTransform() const
```

AST · строки 76–80

```
78 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
79 Возвращает FTransform3d::Identity
```

<a id="sym-1426787"></a>

## UE::Physics::IRigidBody::GetBounds

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 82 · function

```
FBounds3d UE::Physics::IRigidBody::GetBounds() const
```

AST · строки 82–86

```
84 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
85 Возвращает FBounds3d(FVector3d::Zero(), FVector3d::Zero())
```

<a id="sym-1426788"></a>

## UE::Physics::IRigidBody::GetMass

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 88 · function

```
double UE::Physics::IRigidBody::GetMass() const
```

AST · строки 88–92

```
90 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
91 Возвращает 0
```

<a id="sym-1426789"></a>

## UE::Physics::IRigidBody::SetMass

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 94 · function

```
void UE::Physics::IRigidBody::SetMass(double InM)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426790"></a>

## UE::Physics::IRigidBody::GetInertia

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 99 · function

```
FVector3d UE::Physics::IRigidBody::GetInertia() const
```

AST · строки 99–103

```
101 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
102 Возвращает FVector3d::Zero()
```

<a id="sym-1426791"></a>

## UE::Physics::IRigidBody::SetInertia

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 105 · function

```
void UE::Physics::IRigidBody::SetInertia(const FVector3d & InInertia)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426792"></a>

## UE::Physics::IRigidBody::SetCenterOfMass

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 110 · function

```
void UE::Physics::IRigidBody::SetCenterOfMass(const FVector3d & InCenterOfMass)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426793"></a>

## UE::Physics::IRigidBody::SetRotationOfMass

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 115 · function

```
void UE::Physics::IRigidBody::SetRotationOfMass(const FQuat & InRotationOfMass)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426794"></a>

## UE::Physics::IRigidBody::SetCCDEnabled

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 120 · function

```
void UE::Physics::IRigidBody::SetCCDEnabled(bool bInEnabled)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426795"></a>

## UE::Physics::IRigidBody::SetMACDEnabled

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 125 · function

```
void UE::Physics::IRigidBody::SetMACDEnabled(bool bInEnabled)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426796"></a>

## UE::Physics::IRigidBody::SetSmoothEdgeCollisionsEnabled

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 130 · function

```
void UE::Physics::IRigidBody::SetSmoothEdgeCollisionsEnabled(bool bInEnabled)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426797"></a>

## UE::Physics::IRigidBody::SetMaxLinearVelocity

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 135 · function

```
void UE::Physics::IRigidBody::SetMaxLinearVelocity(float InMax)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426798"></a>

## UE::Physics::IRigidBody::SetMaxAngularVelocity

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 140 · function

```
void UE::Physics::IRigidBody::SetMaxAngularVelocity(float InMax)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426799"></a>

## UE::Physics::IRigidBody::SetInertiaConditioningEnabled

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 145 · function

```
void UE::Physics::IRigidBody::SetInertiaConditioningEnabled(bool bInEnabled)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426800"></a>

## UE::Physics::IRigidBody::SetGyroscopicTorqueEnabled

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 150 · function

```
void UE::Physics::IRigidBody::SetGyroscopicTorqueEnabled(bool bInEnabled)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426801"></a>

## UE::Physics::IRigidBody::SetGravityGroup

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 155 · function

```
void UE::Physics::IRigidBody::SetGravityGroup(int32 InId)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426802"></a>

## UE::Physics::IRigidBody::SetGravityScale

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 160 · function

```
void UE::Physics::IRigidBody::SetGravityScale(float InScale)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426803"></a>

## UE::Physics::IRigidBody::SetWakeEventsEnabled

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 165 · function

```
void UE::Physics::IRigidBody::SetWakeEventsEnabled(bool bInEnabled)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426804"></a>

## UE::Physics::IRigidBody::SetNumPositionIterations

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 170 · function

```
void UE::Physics::IRigidBody::SetNumPositionIterations(int32 InNum)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426805"></a>

## UE::Physics::IRigidBody::SetNumVelocityIterations

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 175 · function

```
void UE::Physics::IRigidBody::SetNumVelocityIterations(int32 InNum)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426806"></a>

## UE::Physics::IRigidBody::SetNumProjectionIterations

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 180 · function

```
void UE::Physics::IRigidBody::SetNumProjectionIterations(int32 InNum)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426807"></a>

## UE::Physics::IRigidBody::SetIsSleeping

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBody.cpp, строка 185 · function

```
void UE::Physics::IRigidBody::SetIsSleeping(bool bInSleeping)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426808"></a>

## UE::Physics::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBodyContainer.cpp, строка 8 · prototype

```
UE::Physics::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(IRigidBodyContainer,IRigidTyped)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-1426809"></a>

## UE::Physics::IRigidBodyContainer::SetId

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBodyContainer.cpp, строка 10 · function

```
void UE::Physics::IRigidBodyContainer::SetId(const FRigidObjectId & InBodyId)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426810"></a>

## UE::Physics::IRigidBodyContainer::CreateBody

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBodyContainer.cpp, строка 15 · function

```
IRigidBody * UE::Physics::IRigidBodyContainer::CreateBody(const FRigidDebugName & InName,ERigidMovementType InMovementType)
```

AST · строки 15–19

```
17 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
18 Возвращает nullptr
```

<a id="sym-1426811"></a>

## UE::Physics::IRigidBodyContainer::DestroyBody

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBodyContainer.cpp, строка 21 · function

```
void UE::Physics::IRigidBodyContainer::DestroyBody(IRigidBody * InBody)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426812"></a>

## UE::Physics::FRigidBodyContainer::FRigidBodyContainer

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBodyContainer.cpp, строка 26 · function

```
UE::Physics::FRigidBodyContainer::FRigidBodyContainer()
```

AST · строки 26–30

```
29 Записывает в BodyRegistry значение MakeUnique<FRigidBodyRegistry>(10)
```

<a id="sym-1426813"></a>

## UE::Physics::FRigidBodyContainer::GetBody

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBodyContainer.cpp, строка 32 · function

```
IRigidBody * UE::Physics::FRigidBodyContainer::GetBody(const FRigidObjectId & InBodyId) const
```

Возвращает результат BodyRegistry->FindObject с аргументами InBodyId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает BodyRegistry->FindObject(InBodyId)
```

<a id="sym-1426814"></a>

## UE::Physics::FRigidBodyContainer::GetBodyRegistry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidBodyContainer.cpp, строка 37 · function

```
FRigidBodyRegistry * UE::Physics::FRigidBodyContainer::GetBodyRegistry() const
```

Возвращает результат BodyRegistry.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает BodyRegistry.Get()
```

<a id="sym-1426815"></a>

## UE::Physics::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidGeometryCollection.cpp, строка 8 · prototype

```
UE::Physics::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(IRigidGeometryCollection,IRigidTyped)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-1426816"></a>

## UE::Physics::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 12 · prototype

```
UE::Physics::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(IRigidScene,IRigidLockable)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-1426817"></a>

## UE::Physics::IRigidScene::Query

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 14 · function

```
bool UE::Physics::IRigidScene::Query(const FRigidQueryDesc & InQueryDesc,TArray<FRigidQueryHit> & OutHits)
```

AST · строки 14–18

```
16 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
17 Возвращает false
```

<a id="sym-1426818"></a>

## UE::Physics::IRigidScene::StartTick

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 20 · function

```
void UE::Physics::IRigidScene::StartTick(float InDt)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426819"></a>

## UE::Physics::IRigidScene::WaitOnTick

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 25 · function

```
void UE::Physics::IRigidScene::WaitOnTick()
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426820"></a>

## UE::Physics::IRigidScene::EndTick

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 30 · function

```
void UE::Physics::IRigidScene::EndTick()
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426821"></a>

## UE::Physics::IRigidScene::RegisterModifier

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 35 · function

```
void UE::Physics::IRigidScene::RegisterModifier(IRigidSceneModifier * InModifier)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426822"></a>

## UE::Physics::IRigidScene::UnregisterModifier

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 40 · function

```
void UE::Physics::IRigidScene::UnregisterModifier(IRigidSceneModifier * InModifier)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426823"></a>

## UE::Physics::IRigidScene::CreateBody

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 45 · function

```
IRigidBody * UE::Physics::IRigidScene::CreateBody(const FRigidDebugName & InName,ERigidMovementType InMovementType)
```

AST · строки 45–49

```
47 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
48 Возвращает nullptr
```

<a id="sym-1426824"></a>

## UE::Physics::IRigidScene::DestroyBody

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 51 · function

```
void UE::Physics::IRigidScene::DestroyBody(IRigidBody * InBody)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426825"></a>

## UE::Physics::IRigidScene::CreateGeometryCollection

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 56 · function

```
IRigidGeometryCollection * UE::Physics::IRigidScene::CreateGeometryCollection(const FRigidDebugName & InName,const FSimulationParameters & InParameters)
```

AST · строки 56–60

```
58 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
59 Возвращает nullptr
```

<a id="sym-1426826"></a>

## UE::Physics::IRigidScene::DestroyGeometryCollection

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 62 · function

```
void UE::Physics::IRigidScene::DestroyGeometryCollection(IRigidGeometryCollection * InGC)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426827"></a>

## UE::Physics::IRigidScene::AddDisabledCollisions

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 67 · function

```
void UE::Physics::IRigidScene::AddDisabledCollisions(const TMap<FRigidBodyHandle,TArray<FRigidBodyHandle>> & InMap)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426828"></a>

## UE::Physics::IRigidScene::CreateJointConstraint6DOF

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 72 · function

```
IJointConstraint6DOF * UE::Physics::IRigidScene::CreateJointConstraint6DOF()
```

AST · строки 72–76

```
74 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
75 Возвращает nullptr
```

<a id="sym-1426829"></a>

## UE::Physics::IRigidScene::DestroyJointConstraint

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 78 · function

```
void UE::Physics::IRigidScene::DestroyJointConstraint(IJointConstraint * InConstraint)
```

Передаёт управление RIGIDPHYSICS_API_UNSUPPORTED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
```

<a id="sym-1426830"></a>

## UE::Physics::IRigidScene::GetJointConstraint

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 83 · function

```
IJointConstraint * UE::Physics::IRigidScene::GetJointConstraint(const FRigidObjectId & InConstraintId) const
```

AST · строки 83–87

```
85 Вызывает RIGIDPHYSICS_API_UNSUPPORTED()
86 Возвращает nullptr
```

<a id="sym-1426831"></a>

## UE::Physics::FRigidScene::FRigidScene

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 89 · function

```
UE::Physics::FRigidScene::FRigidScene()
```

AST · строки 89–95

```
92 Записывает в BodyContainerRegistry значение MakeUnique<FRigidBodyContainerRegistry>(10)
93 Записывает в BodyRegistry значение MakeUnique<FRigidBodyRegistry>(10)
94 Записывает в JointConstraintRegistry значение MakeUnique<FJointConstraintRegistry>(10)
```

<a id="sym-1426832"></a>

## UE::Physics::FRigidScene::GetBody

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 97 · function

```
IRigidBody * UE::Physics::FRigidScene::GetBody(const FRigidObjectId & InBodyId) const
```

Возвращает результат BodyRegistry->FindObject с аргументами InBodyId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает BodyRegistry->FindObject(InBodyId)
```

<a id="sym-1426833"></a>

## UE::Physics::FRigidScene::GetBodyContainer

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 102 · function

```
IRigidBodyContainer * UE::Physics::FRigidScene::GetBodyContainer(const FRigidObjectId & InBodyContainerId) const
```

Возвращает результат BodyContainerRegistry->FindObject с аргументами InBodyContainerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает BodyContainerRegistry->FindObject(InBodyContainerId)
```

<a id="sym-1426834"></a>

## UE::Physics::FRigidScene::GetGeometryCollection

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 107 · function

```
IRigidGeometryCollection * UE::Physics::FRigidScene::GetGeometryCollection(const FRigidObjectId & InGeometryCollectionId) const
```

AST · строки 107–114

```
109 Если (IRigidBodyContainer* BodyContainer = BodyContainerRegistry->FindObject(InGeometryCollectionId))
111   Возвращает BodyContainer->AsA<IRigidGeometryCollection>()
113 Возвращает nullptr
```

<a id="sym-1426835"></a>

## UE::Physics::FRigidScene::DestructScene

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 116 · function

```
void UE::Physics::FRigidScene::DestructScene()
```

AST · строки 116–121

```
118 Вызывает BodyContainerRegistry.Reset()
119 Вызывает BodyRegistry.Reset()
120 Вызывает JointConstraintRegistry.Reset()
```

<a id="sym-1426836"></a>

## UE::Physics::FRigidScene::GetBodyContainerRegistry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 123 · function

```
FRigidBodyContainerRegistry * UE::Physics::FRigidScene::GetBodyContainerRegistry() const
```

Возвращает результат BodyContainerRegistry.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает BodyContainerRegistry.Get()
```

<a id="sym-1426837"></a>

## UE::Physics::FRigidScene::GetBodyRegistry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 128 · function

```
FRigidBodyRegistry * UE::Physics::FRigidScene::GetBodyRegistry() const
```

Возвращает результат BodyRegistry.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает BodyRegistry.Get()
```

<a id="sym-1426838"></a>

## UE::Physics::FRigidScene::GetJointConstraintRegistry

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidScene.cpp, строка 133 · function

```
FJointConstraintRegistry * UE::Physics::FRigidScene::GetJointConstraintRegistry() const
```

Возвращает результат JointConstraintRegistry.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает JointConstraintRegistry.Get()
```

<a id="sym-1426839"></a>

## UE::Physics::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/Internal/IRigidShapeInstance.cpp, строка 10 · prototype

```
UE::Physics::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(IRigidShapeInstance,IRigidTyped)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-1426840"></a>

## UE::Physics::FJointConstraint6DOFHandle::FJointConstraint6DOFHandle

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/JointConstraint6DOFHandle.cpp, строка 10 · function

```
UE::Physics::FJointConstraint6DOFHandle::FJointConstraint6DOFHandle(const FRigidSceneId & InSceneId,const FRigidObjectId & InConstraintId)
```

AST · строки 10–13

```
11 Инициализирует — : FJointConstraintHandle(InSceneId, InConstraintId)
12 Пустое тело функции.
```

<a id="sym-1426841"></a>

## UE::Physics::FJointConstraint6DOFHandle::FJointConstraint6DOFHandle

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/JointConstraint6DOFHandle.cpp, строка 15 · function

```
UE::Physics::FJointConstraint6DOFHandle::FJointConstraint6DOFHandle(const FJointConstraintHandle & InHandle)
```

AST · строки 15–18

```
16 Инициализирует — : FJointConstraintHandle(InHandle)
17 Пустое тело функции.
```

<a id="sym-1426842"></a>

## UE::Physics::FJointConstraintHandle::FJointConstraintHandle

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/JointConstraintHandle.cpp, строка 11 · function

```
UE::Physics::FJointConstraintHandle::FJointConstraintHandle(const FRigidSceneId & InSceneId,const FRigidObjectId & InConstraintId)
```

AST · строки 11–15

```
12 Инициализирует — : SceneId(InSceneId) , ConstraintId(InConstraintId)
14 Пустое тело функции.
```

<a id="sym-1426843"></a>

## UE::Physics::FJointConstraintHandle::GetSceneHandle

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/JointConstraintHandle.cpp, строка 17 · function

```
FRigidSceneHandle UE::Physics::FJointConstraintHandle::GetSceneHandle() const
```

Возвращает результат FRigidSceneHandle с аргументами SceneId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает FRigidSceneHandle(SceneId)
```

<a id="sym-1426844"></a>

## UE::Physics::FJointConstraintHandle::GetId

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/JointConstraintHandle.cpp, строка 22 · function

```
const FRigidObjectId & UE::Physics::FJointConstraintHandle::GetId() const
```

Границы Ctags · строки 22–25

```
24 Возвращает ConstraintId
```

<a id="sym-1426845"></a>

## UE::Physics::FJointConstraintHandle::GetSceneId

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/JointConstraintHandle.cpp, строка 27 · function

```
const FRigidSceneId & UE::Physics::FJointConstraintHandle::GetSceneId() const
```

Границы Ctags · строки 27–30

```
29 Возвращает SceneId
```

<a id="sym-1426846"></a>

## UE::Physics::FJointConstraintHandle::Reset

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/JointConstraintHandle.cpp, строка 32 · function

```
void UE::Physics::FJointConstraintHandle::Reset()
```

AST · строки 32–36

```
34 Вызывает SceneId.Reset()
35 Вызывает ConstraintId.Reset()
```

<a id="sym-1426847"></a>

## UE::Physics::FJointConstraintHandle::PinInternal

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/JointConstraintHandle.cpp, строка 38 · function

```
IJointConstraint * UE::Physics::FJointConstraintHandle::PinInternal(const IRigidScene * Scene) const
```

Возвращает результат Scene->GetJointConstraint с аргументами ConstraintId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает Scene->GetJointConstraint(ConstraintId)
```

<a id="sym-1426848"></a>

## UE::Physics::FRigidBodyContainerHandle::FRigidBodyContainerHandle

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidBodyContainerHandle.cpp, строка 10 · function

```
UE::Physics::FRigidBodyContainerHandle::FRigidBodyContainerHandle(const FRigidSceneId & InSceneId,const FRigidObjectId & InBodyContainerId)
```

AST · строки 10–14

```
11 Инициализирует — : BodyContainerId(InBodyContainerId) , SceneId(InSceneId)
13 Пустое тело функции.
```

<a id="sym-1426849"></a>

## UE::Physics::FRigidBodyContainerHandle::Reset

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidBodyContainerHandle.cpp, строка 16 · function

```
void UE::Physics::FRigidBodyContainerHandle::Reset()
```

AST · строки 16–20

```
18 Вызывает BodyContainerId.Reset()
19 Вызывает SceneId.Reset()
```

<a id="sym-1426850"></a>

## UE::Physics::FRigidBodyContainerHandle::GetId

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidBodyContainerHandle.cpp, строка 22 · function

```
const FRigidObjectId & UE::Physics::FRigidBodyContainerHandle::GetId() const
```

Границы Ctags · строки 22–25

```
24 Возвращает BodyContainerId
```

<a id="sym-1426851"></a>

## UE::Physics::FRigidBodyContainerHandle::GetSceneId

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidBodyContainerHandle.cpp, строка 27 · function

```
const FRigidSceneId & UE::Physics::FRigidBodyContainerHandle::GetSceneId() const
```

Границы Ctags · строки 27–30

```
29 Возвращает SceneId
```

<a id="sym-1426852"></a>

## UE::Physics::FRigidBodyContainerHandle::PinInternal

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidBodyContainerHandle.cpp, строка 32 · function

```
IRigidBodyContainer * UE::Physics::FRigidBodyContainerHandle::PinInternal(const IRigidScene * InScene) const
```

AST · строки 32–35

```
34 Возвращает InScene->GetBodyContainer(GetId())
```

<a id="sym-1426853"></a>

## UE::Physics::FRigidBodyHandle::FRigidBodyHandle

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidBodyHandle.cpp, строка 10 · function

```
UE::Physics::FRigidBodyHandle::FRigidBodyHandle(const FRigidSceneId & InSceneId,const FRigidObjectId & InBodyId)
```

AST · строки 10–14

```
11 Инициализирует — : BodyId(InBodyId) , SceneId(InSceneId)
13 Пустое тело функции.
```

<a id="sym-1426854"></a>

## UE::Physics::FRigidBodyHandle::GetId

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidBodyHandle.cpp, строка 16 · function

```
const FRigidObjectId & UE::Physics::FRigidBodyHandle::GetId() const
```

Границы Ctags · строки 16–19

```
18 Возвращает BodyId
```

<a id="sym-1426855"></a>

## UE::Physics::FRigidBodyHandle::GetSceneId

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidBodyHandle.cpp, строка 21 · function

```
const FRigidSceneId & UE::Physics::FRigidBodyHandle::GetSceneId() const
```

Границы Ctags · строки 21–24

```
23 Возвращает SceneId
```

<a id="sym-1426856"></a>

## UE::Physics::FRigidBodyHandle::Reset

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidBodyHandle.cpp, строка 26 · function

```
void UE::Physics::FRigidBodyHandle::Reset()
```

AST · строки 26–30

```
28 Вызывает SceneId.Reset()
29 Вызывает BodyId.Reset()
```

<a id="sym-1426857"></a>

## UE::Physics::GetTypeHash

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidBodyHandle.cpp, строка 32 · function

```
uint32 UE::Physics::GetTypeHash(const FRigidBodyHandle & InHandle)
```

AST · строки 32–35

```
34 Возвращает HashCombine(GetTypeHash(InHandle.BodyId), GetTypeHash(InHandle.GetSceneId()))
```

<a id="sym-1426858"></a>

## UE::Physics::FRigidBodyHandle::PinInternal

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidBodyHandle.cpp, строка 37 · function

```
IRigidBody * UE::Physics::FRigidBodyHandle::PinInternal(const IRigidScene * Scene) const
```

AST · строки 37–40

```
39 Возвращает Scene->GetBody(GetId())
```

<a id="sym-1426859"></a>

## UE::Physics::FRigidGeometryCollectionHandle::FRigidGeometryCollectionHandle

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidGeometryCollectionHandle.cpp, строка 11 · function

```
UE::Physics::FRigidGeometryCollectionHandle::FRigidGeometryCollectionHandle(const FRigidSceneId & InSceneId,const FRigidObjectId & InBodyContainerId)
```

AST · строки 11–14

```
12 Инициализирует — : BodyContainerHandle(InSceneId, InBodyContainerId)
13 Пустое тело функции.
```

<a id="sym-1426860"></a>

## UE::Physics::FRigidGeometryCollectionHandle::Reset

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidGeometryCollectionHandle.cpp, строка 16 · function

```
void UE::Physics::FRigidGeometryCollectionHandle::Reset()
```

Передаёт управление BodyContainerHandle.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает BodyContainerHandle.Reset()
```

<a id="sym-1426861"></a>

## UE::Physics::FRigidGeometryCollectionHandle::GetId

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidGeometryCollectionHandle.cpp, строка 21 · function

```
const FRigidObjectId & UE::Physics::FRigidGeometryCollectionHandle::GetId() const
```

Возвращает результат BodyContainerHandle.GetId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21–24

```
23 Возвращает BodyContainerHandle.GetId()
```

<a id="sym-1426862"></a>

## UE::Physics::FRigidGeometryCollectionHandle::GetSceneId

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidGeometryCollectionHandle.cpp, строка 26 · function

```
const FRigidSceneId & UE::Physics::FRigidGeometryCollectionHandle::GetSceneId() const
```

Возвращает результат BodyContainerHandle.GetSceneId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 26–29

```
28 Возвращает BodyContainerHandle.GetSceneId()
```

<a id="sym-1426863"></a>

## UE::Physics::FRigidGeometryCollectionHandle::AsBodyContainerHandle

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidGeometryCollectionHandle.cpp, строка 31 · function

```
FRigidBodyContainerHandle UE::Physics::FRigidGeometryCollectionHandle::AsBodyContainerHandle() const
```

AST · строки 31–34

```
33 Возвращает BodyContainerHandle
```

<a id="sym-1426864"></a>

## UE::Physics::FRigidGeometryCollectionHandle::operator FRigidBodyContainerHandle

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidGeometryCollectionHandle.cpp, строка 36 · function

```
UE::Physics::FRigidGeometryCollectionHandle::operator FRigidBodyContainerHandle() const
```

Возвращает результат AsBodyContainerHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 36–39

```
38 Возвращает AsBodyContainerHandle()
```

<a id="sym-1426865"></a>

## UE::Physics::FRigidGeometryCollectionHandle::PinInternal

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidGeometryCollectionHandle.cpp, строка 41 · function

```
IRigidGeometryCollection * UE::Physics::FRigidGeometryCollectionHandle::PinInternal(IRigidBodyContainer * Container) const
```

AST · строки 41–50

```
45 Если (Container != nullptr)
47   Возвращает Container->AsA<IRigidGeometryCollection>()
49 Возвращает nullptr
```

<a id="sym-1426866"></a>

## UE::Physics::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidLockable.cpp, строка 8 · prototype

```
UE::Physics::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(IRigidLockable,IRigidTyped)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-1426867"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidLog.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogRigidPhysics)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1426868"></a>

## UE::Physics::FMaterialIndex::FMaterialIndex

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidMaterialIndex.cpp, строка 8 · function

```
UE::Physics::FMaterialIndex::FMaterialIndex(const uint16 InIndex)
```

AST · строки 8–11

```
9 Инициализирует — : Index(InIndex)
10 Пустое тело функции.
```

<a id="sym-1426869"></a>

## UE::Physics::FMaterialIndex::operator uint16

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidMaterialIndex.cpp, строка 13 · function

```
UE::Physics::FMaterialIndex::operator uint16() const
```

Границы Ctags · строки 13–16

```
15 Возвращает Index
```

<a id="sym-1426870"></a>

## UE::Physics::FMaterialHandle::FMaterialHandle

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidMaterials.cpp, строка 10 · function

```
UE::Physics::FMaterialHandle::FMaterialHandle(const Chaos::FMaterialHandle & InMaterialHandle)
```

AST · строки 10–13

```
11 Инициализирует — : HandleData(InMaterialHandle.InnerHandle.AsUint())
12 Пустое тело функции.
```

<a id="sym-1426871"></a>

## UE::Physics::FMaterialHandle::GetMaterialHandle

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidMaterials.cpp, строка 15 · function

```
Chaos::FMaterialHandle UE::Physics::FMaterialHandle::GetMaterialHandle() const
```

AST · строки 15–20

```
17 Объявляет — Chaos::FMaterialHandle Result;
18 Вызывает Result.InnerHandle.FromUint(HandleData)
19 Возвращает Result
```

<a id="sym-1426872"></a>

## UE::Physics::FMaterialHandle::GetMaterial

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidMaterials.cpp, строка 22 · function

```
Chaos::FChaosPhysicsMaterial * UE::Physics::FMaterialHandle::GetMaterial() const
```

AST · строки 22–25

```
24 Возвращает GetMaterialHandle().Get()
```

<a id="sym-1426873"></a>

## UE::Physics::FMaterialMaskHandle::FMaterialMaskHandle

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidMaterials.cpp, строка 27 · function

```
UE::Physics::FMaterialMaskHandle::FMaterialMaskHandle(const Chaos::FMaterialMaskHandle & InMaterialMaskHandle)
```

AST · строки 27–30

```
28 Инициализирует — : HandleData(InMaterialMaskHandle.InnerHandle.AsUint())
29 Пустое тело функции.
```

<a id="sym-1426874"></a>

## UE::Physics::FMaterialMaskHandle::GetMaterialMaskHandle

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidMaterials.cpp, строка 32 · function

```
Chaos::FMaterialMaskHandle UE::Physics::FMaterialMaskHandle::GetMaterialMaskHandle() const
```

AST · строки 32–37

```
34 Объявляет — Chaos::FMaterialMaskHandle Result;
35 Вызывает Result.InnerHandle.FromUint(HandleData)
36 Возвращает Result
```

<a id="sym-1426875"></a>

## UE::Physics::FMaterialMaskHandle::GetMaterialMask

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidMaterials.cpp, строка 39 · function

```
Chaos::FChaosPhysicsMaterialMask * UE::Physics::FMaterialMaskHandle::GetMaterialMask() const
```

AST · строки 39–42

```
41 Возвращает GetMaterialMaskHandle().Get()
```

<a id="sym-1426876"></a>

## UE::Physics::FRigidPhysicsService::GetInstance

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidPhysicsService.cpp, строка 8 · function

```
FRigidPhysicsService & UE::Physics::FRigidPhysicsService::GetInstance()
```

Границы Ctags · строки 8–12

```
10 Объявляет — static FRigidPhysicsService Instance;
11 Возвращает Instance
```

<a id="sym-1426877"></a>

## UE::Physics::FRigidPhysicsService::RegisterFactory

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidPhysicsService.cpp, строка 14 · function

```
void UE::Physics::FRigidPhysicsService::RegisterFactory(TUniquePtr<IRigidFactory> && InFactory,TUniquePtr<IRigidSceneSettings> && InDefaultSettings)
```

AST · строки 14–18

```
16 Записывает в Factory значение MoveTemp(InFactory)
17 Записывает в SceneSettings значение MoveTemp(InDefaultSettings)
```

<a id="sym-1426878"></a>

## UE::Physics::FRigidPhysicsService::CreateScene

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidPhysicsService.cpp, строка 20 · function

```
FRigidSceneHandle UE::Physics::FRigidPhysicsService::CreateScene(const FRigidDebugName & InName) const
```

AST · строки 20–27

```
22 Если (ensure(Factory.IsValid() && SceneSettings.IsValid()))
24   Возвращает Factory->CreateScene(InName, SceneSettings.Get())
26 Возвращает FRigidSceneHandle()
```

<a id="sym-1426879"></a>

## UE::Physics::FRigidPhysicsService::DestroyScene

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidPhysicsService.cpp, строка 29 · function

```
void UE::Physics::FRigidPhysicsService::DestroyScene(const FRigidSceneHandle & InHandle) const
```

AST · строки 29–35

```
31 Если (ensure(Factory.IsValid()))
33   Возвращает Factory->DestroyScene(InHandle)
```

<a id="sym-1426880"></a>

## UE::Physics::FRigidPhysicsService::Reset

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidPhysicsService.cpp, строка 37 · function

```
void UE::Physics::FRigidPhysicsService::Reset()
```

AST · строки 37–41

```
39 Записывает в Factory значение nullptr
40 Записывает в SceneSettings значение nullptr
```

<a id="sym-1426881"></a>

## UE::Physics::FRigidSceneHandle::FRigidSceneHandle

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidSceneHandle.cpp, строка 12 · function

```
UE::Physics::FRigidSceneHandle::FRigidSceneHandle(FRigidScene * InScene)
```

AST · строки 12–19

```
13 Инициализирует — : SceneId(InScene->GetId()) , SceneRaw(InScene) #if UE_RIGIDPHYSICS_SCENEHANDLE_SAFTEY_ENABLED , SceneWeak(InScene)
18 Пустое тело функции.
```

<a id="sym-1426882"></a>

## UE::Physics::FRigidSceneHandle::FRigidSceneHandle

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidSceneHandle.cpp, строка 21 · function

```
UE::Physics::FRigidSceneHandle::FRigidSceneHandle(const FRigidSceneId & InSceneId)
```

AST · строки 21–33

```
22 Инициализирует — : SceneId(InSceneId)
24 Объявляет — IRigidScene* BaseScene = InSceneId.Get();
25 Вызывает UE_RIGIDPHYSICS_CHECK(BaseScene)
26 Если (BaseScene)
28   Записывает в SceneRaw значение BaseScene->AsAChecked<FRigidScene>()
29   Ветка препроцессора — #if UE_RIGIDPHYSICS_SCENEHANDLE_SAFTEY_ENABLED
30     Записывает в SceneWeak значение SceneRaw
```

<a id="sym-1426883"></a>

## UE::Physics::FRigidSceneHandle::LockRO

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidSceneHandle.cpp, строка 35 · function

```
FRigidContextGameRO UE::Physics::FRigidSceneHandle::LockRO() const
```

AST · строки 35–39

```
37 Вызывает DoSafetyCheck()
38 Возвращает FRigidContextGameRO(GetScene())
```

<a id="sym-1426884"></a>

## UE::Physics::FRigidSceneHandle::LockRW

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidSceneHandle.cpp, строка 41 · function

```
FRigidContextGameRW UE::Physics::FRigidSceneHandle::LockRW() const
```

AST · строки 41–45

```
43 Вызывает DoSafetyCheck()
44 Возвращает FRigidContextGameRW(GetScene())
```

<a id="sym-1426885"></a>

## UE::Physics::FRigidSceneHandle::Reset

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidSceneHandle.cpp, строка 47 · function

```
void UE::Physics::FRigidSceneHandle::Reset()
```

AST · строки 47–54

```
49 Вызывает SceneId.Reset()
50 Записывает в SceneRaw значение nullptr
51 Ветка препроцессора — #if UE_RIGIDPHYSICS_SCENEHANDLE_SAFTEY_ENABLED
52   Вызывает SceneWeak.Reset()
```

<a id="sym-1426886"></a>

## UE::Physics::FRigidSceneHandle::GetId

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidSceneHandle.cpp, строка 56 · function

```
FRigidSceneId UE::Physics::FRigidSceneHandle::GetId() const
```

AST · строки 56–59

```
58 Возвращает SceneId
```

<a id="sym-1426887"></a>

## UE::Physics::FRigidSceneHandle::GetScene

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidSceneHandle.cpp, строка 61 · function

```
IRigidScene * UE::Physics::FRigidSceneHandle::GetScene() const
```

Возвращает результат SceneId.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает SceneId.Get()
```

<a id="sym-1426888"></a>

## UE::Physics::FRigidSceneHandle::DoSafetyCheck

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidSceneHandle.cpp, строка 66 · function

```
void UE::Physics::FRigidSceneHandle::DoSafetyCheck() const
```

AST · строки 66–76

```
68 Ветка препроцессора — #if UE_RIGIDPHYSICS_SCENEHANDLE_SAFTEY_ENABLED
74   Вызывает check(SceneRaw == SceneWeak.Pin().Get())
```

<a id="sym-1426889"></a>

## UE::Physics::FRigidSceneId::Get

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidSceneId.cpp, строка 11 · function

```
IRigidScene * UE::Physics::FRigidSceneId::Get() const
```

AST · строки 11–15

```
13 Объявляет — FRigidSceneRegistry& Registry = FRigidSceneRegistry::GetInstance();
14 Возвращает Registry.Get(*this)
```

<a id="sym-1426890"></a>

## UE::Physics::FRigidSceneId::Reset

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidSceneId.cpp, строка 17 · function

```
void UE::Physics::FRigidSceneId::Reset()
```

Выполняет присваивание Id из INDEX_NONE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в Id значение INDEX_NONE
```

<a id="sym-1426891"></a>

## UE::Physics::GetTypeHash

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidSceneId.cpp, строка 22 · function

```
uint32 UE::Physics::GetTypeHash(const FRigidSceneId & InId)
```

AST · строки 22–25

```
24 Возвращает ::GetTypeHash(InId.Id)
```

<a id="sym-1426892"></a>

## UE::Physics::FRigidSceneRegistry::GetInstance

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidSceneRegistry.cpp, строка 12 · function

```
FRigidSceneRegistry & UE::Physics::FRigidSceneRegistry::GetInstance()
```

Границы Ctags · строки 12–15

```
14 Возвращает Instance
```

<a id="sym-1426893"></a>

## UE::Physics::FRigidSceneRegistry::Register

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidSceneRegistry.cpp, строка 17 · function

```
FRigidSceneId UE::Physics::FRigidSceneRegistry::Register(IRigidScene * Scene)
```

AST · строки 17–32

```
19 Вызывает checkf(SceneCount < MaxScenes, TEXT("FRigidSceneRegistry: Ran out of scenes. Trying to create scene %d when %d is the max"), SceneCount, MaxScenes)
20 Если (SceneCount >= MaxScenes)
22   Возвращает FRigidSceneId()
25 Объявляет — uint8 Id = SceneCount;
26 Операция — ++SceneCount
28 Объявляет — FRigidSceneId Result;
29 Записывает в Result.Id значение Id
30 Записывает в Scenes[Id] значение Scene
31 Возвращает Result
```

<a id="sym-1426894"></a>

## UE::Physics::FRigidSceneRegistry::Unregister

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidSceneRegistry.cpp, строка 34 · function

```
void UE::Physics::FRigidSceneRegistry::Unregister(const FRigidSceneId Id)
```

AST · строки 34–45

```
36 Объявляет — const int32 ArrayIndex = Id.Id;
37 Вызывает check(ArrayIndex < SceneCount)
39 Если (ArrayIndex < SceneCount)
43   Записывает в Scenes[ArrayIndex] значение nullptr
```

<a id="sym-1426895"></a>

## UE::Physics::FRigidSceneRegistry::Get

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidSceneRegistry.cpp, строка 47 · function

```
IRigidScene * UE::Physics::FRigidSceneRegistry::Get(const FRigidSceneId Id) const
```

AST · строки 47–55

```
49 Объявляет — const int32 ArrayIndex = Id.Id;
50 Если (ArrayIndex < SceneCount)
52   Возвращает Scenes[ArrayIndex]
54 Возвращает nullptr
```

<a id="sym-1426896"></a>

## UE::Physics::FRigidSceneRegistry::Reset

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidSceneRegistry.cpp, строка 57 · function

```
void UE::Physics::FRigidSceneRegistry::Reset()
```

AST · строки 57–64

```
59 Цикл — for (int32 I = 0; I < MaxScenes; ++I)
61   Записывает в Scenes[I] значение nullptr
63 Записывает в SceneCount значение 0
```

<a id="sym-1426897"></a>

## UE::Physics::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidSceneSettings.cpp, строка 8 · prototype

```
UE::Physics::UE_RIGIDPHYSICS_RIGIDTYPED_IMPL(IRigidSceneSettings,IRigidTyped)
```

[Одноимённые определения макроса](macros.md#macro-1975)

<a id="sym-1426898"></a>

## UE::Physics::FRigidShapeInstanceHandle::FRigidShapeInstanceHandle

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidShapeInstanceHandle.cpp, строка 10 · function

```
UE::Physics::FRigidShapeInstanceHandle::FRigidShapeInstanceHandle(const FRigidSceneId & InSceneId,const FRigidObjectId & InId)
```

AST · строки 10–14

```
11 Инициализирует — : Id(InId) , SceneId(InSceneId)
13 Пустое тело функции.
```

<a id="sym-1426899"></a>

## UE::Physics::FRigidShapeInstanceHandle::GetId

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidShapeInstanceHandle.cpp, строка 16 · function

```
const FRigidObjectId & UE::Physics::FRigidShapeInstanceHandle::GetId() const
```

Границы Ctags · строки 16–19

```
18 Возвращает Id
```

<a id="sym-1426900"></a>

## UE::Physics::FRigidShapeInstanceHandle::GetSceneId

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidShapeInstanceHandle.cpp, строка 20 · function

```
const FRigidSceneId & UE::Physics::FRigidShapeInstanceHandle::GetSceneId() const
```

Границы Ctags · строки 20–23

```
22 Возвращает SceneId
```

<a id="sym-1426901"></a>

## UE::Physics::FRigidShapeInstanceHandle::PinInternal

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidShapeInstanceHandle.cpp, строка 25 · function

```
IRigidShapeInstance * UE::Physics::FRigidShapeInstanceHandle::PinInternal(const IRigidScene * Scene) const
```

Возвращает результат Scene->GetShape с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает Scene->GetShape(Id)
```

<a id="sym-1426902"></a>

## UE::Physics::FRigidShapeInstanceSetup::FRigidShapeInstanceSetup

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidShapeInstanceSetup.cpp, строка 10 · function

```
UE::Physics::FRigidShapeInstanceSetup::FRigidShapeInstanceSetup(const FAnyGeometry & InGeometry)
```

AST · строки 10–14

```
11 Инициализирует — : Geometry(InGeometry) , ShapeFilterData(Chaos::Filter::FShapeFilterBuilder::BuildBlockAll(DefaultFilterFlags))
13 Пустое тело функции.
```

<a id="sym-1426903"></a>

## UE::Physics::IRigidTyped::GetStaticTypeId

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidTyped.cpp, строка 8 · function

```
const FRigidTypeId & UE::Physics::IRigidTyped::GetStaticTypeId()
```

Границы Ctags · строки 8–13

```
10 Объявляет — static const TCHAR* StaticTypeName = TEXT("IRigidTyped");
11 Объявляет — static FRigidTypeId StaticTypeId = FRigidTypeId(StaticTypeName, nullptr);
12 Возвращает StaticTypeId
```

<a id="sym-1426904"></a>

## UE::Physics::IRigidTyped::GetTypeId

Source/Runtime/Experimental/RigidPhysics/Private/RigidPhysics/RigidTyped.cpp, строка 15 · function

```
const FRigidTypeId & UE::Physics::IRigidTyped::GetTypeId() const
```

Возвращает результат IRigidTyped::GetStaticTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15–18

```
17 Возвращает IRigidTyped::GetStaticTypeId()
```

<a id="sym-1426905"></a>

## UE::Physics::FAnyGeometry::FAnyGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/AnyGeometry.h, строка 20 · prototype

```
UE::Physics::FAnyGeometry::FAnyGeometry()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426906"></a>

## UE::Physics::FAnyGeometry::FAnyGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/AnyGeometry.h, строка 21 · prototype

```
UE::Physics::FAnyGeometry::FAnyGeometry(const FAnyGeometry &)
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426907"></a>

## UE::Physics::FAnyGeometry::FAnyGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/AnyGeometry.h, строка 22 · prototype

```
UE::Physics::FAnyGeometry::FAnyGeometry(FAnyGeometry &&)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426908"></a>

## UE::Physics::FAnyGeometry::FAnyGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/AnyGeometry.h, строка 25 · function

```
UE::Physics::FAnyGeometry::FAnyGeometry(const GeometryType & InGeometry)
```

AST · строки 25–28

```
27 Вызывает Geometry.Set<GeometryType>(InGeometry)
```

<a id="sym-1426909"></a>

## UE::Physics::FAnyGeometry::operator =

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/AnyGeometry.h, строка 30 · prototype

```
FAnyGeometry & UE::Physics::FAnyGeometry::operator =(const FAnyGeometry & InGeometry)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426910"></a>

## UE::Physics::FAnyGeometry::operator =

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/AnyGeometry.h, строка 33 · function

```
FAnyGeometry & UE::Physics::FAnyGeometry::operator =(const GeometryType & InGeometry)
```

Границы Ctags · строки 33–37

```
35 Вызывает Geometry.Set<GeometryType>(InGeometry)
36 Возвращает *this
```

<a id="sym-1426911"></a>

## UE::Physics::FAnyGeometry::operator ==

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/AnyGeometry.h, строка 39 · prototype

```
bool UE::Physics::FAnyGeometry::operator ==(const FAnyGeometry & Rhs) const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426665)

<a id="sym-1426912"></a>

## UE::Physics::FAnyGeometry::operator !=

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/AnyGeometry.h, строка 40 · prototype

```
bool UE::Physics::FAnyGeometry::operator !=(const FAnyGeometry & Rhs) const
```

Явное объявление · строки 40–40

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426913"></a>

## UE::Physics::FAnyGeometry::IsA

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/AnyGeometry.h, строка 43 · function

```
bool UE::Physics::FAnyGeometry::IsA() const
```

AST · строки 43–46

```
45 Возвращает Geometry.IsType<GeometryType>()
```

<a id="sym-1426914"></a>

## UE::Physics::FAnyGeometry::Get

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/AnyGeometry.h, строка 49 · function

```
GeometryType & UE::Physics::FAnyGeometry::Get()
```

Границы Ctags · строки 49–52

```
51 Возвращает Geometry.Get<GeometryType>()
```

<a id="sym-1426915"></a>

## UE::Physics::FAnyGeometry::Get

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/AnyGeometry.h, строка 55 · function

```
const GeometryType & UE::Physics::FAnyGeometry::Get() const
```

Границы Ctags · строки 55–58

```
57 Возвращает Geometry.Get<GeometryType>()
```

<a id="sym-1426916"></a>

## UE::Physics::FAnyGeometry::TryGet

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/AnyGeometry.h, строка 61 · function

```
GeometryType * UE::Physics::FAnyGeometry::TryGet()
```

AST · строки 61–64

```
63 Возвращает Geometry.TryGet<GeometryType>()
```

<a id="sym-1426917"></a>

## UE::Physics::FAnyGeometry::TryGet

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/AnyGeometry.h, строка 67 · function

```
const GeometryType * UE::Physics::FAnyGeometry::TryGet() const
```

AST · строки 67–70

```
69 Возвращает Geometry.TryGet<GeometryType>()
```

<a id="sym-1426918"></a>

## UE::Physics::FAnyGeometry::Visit

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/AnyGeometry.h, строка 73 · function

```
decltype(auto) UE::Physics::FAnyGeometry::Visit(const TLambda & Lambda)
```

AST · строки 73–76

```
75 Возвращает ::Visit(Lambda, Geometry)
```

<a id="sym-1426919"></a>

## UE::Physics::FAnyGeometry::Visit

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/AnyGeometry.h, строка 79 · function

```
decltype(auto) UE::Physics::FAnyGeometry::Visit(const TLambda & Lambda) const
```

AST · строки 79–82

```
81 Возвращает ::Visit(Lambda, Geometry)
```

<a id="sym-1426920"></a>

## UE::Physics::FAnyGeometry::ToString

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/AnyGeometry.h, строка 84 · prototype

```
FString UE::Physics::FAnyGeometry::ToString() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426666)

<a id="sym-1426921"></a>

## UE::Physics::FSphereGeometry::FSphereGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 15 · prototype

```
UE::Physics::FSphereGeometry::FSphereGeometry()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426922"></a>

## UE::Physics::FSphereGeometry::FSphereGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 16 · prototype

```
UE::Physics::FSphereGeometry::FSphereGeometry(const float InRadius)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426667)

<a id="sym-1426923"></a>

## UE::Physics::FSphereGeometry::operator ==

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 18 · prototype

```
bool UE::Physics::FSphereGeometry::operator ==(const FSphereGeometry &) const
```

Явное объявление · строки 18–18

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426924"></a>

## UE::Physics::FSphereGeometry::operator !=

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 19 · prototype

```
bool UE::Physics::FSphereGeometry::operator !=(const FSphereGeometry &) const
```

Явное объявление · строки 19–19

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426925"></a>

## UE::Physics::FSphereGeometry::GetRadius

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 21 · prototype

```
float UE::Physics::FSphereGeometry::GetRadius() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426668)

<a id="sym-1426926"></a>

## UE::Physics::FSphereGeometry::SetRadius

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 22 · prototype

```
void UE::Physics::FSphereGeometry::SetRadius(float InRadius)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426669)

<a id="sym-1426927"></a>

## UE::Physics::FSphereGeometry::ToString

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 24 · prototype

```
FString UE::Physics::FSphereGeometry::ToString() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426670)

<a id="sym-1426928"></a>

## UE::Physics::FBoxGeometry::FBoxGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 32 · prototype

```
UE::Physics::FBoxGeometry::FBoxGeometry()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426929"></a>

## UE::Physics::FBoxGeometry::FBoxGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 33 · prototype

```
UE::Physics::FBoxGeometry::FBoxGeometry(const FVector3f & InExtents)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426671)

<a id="sym-1426930"></a>

## UE::Physics::FBoxGeometry::operator ==

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 35 · prototype

```
bool UE::Physics::FBoxGeometry::operator ==(const FBoxGeometry &) const
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426931"></a>

## UE::Physics::FBoxGeometry::operator !=

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 36 · prototype

```
bool UE::Physics::FBoxGeometry::operator !=(const FBoxGeometry &) const
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426932"></a>

## UE::Physics::FBoxGeometry::GetExtents

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 38 · prototype

```
FVector3f UE::Physics::FBoxGeometry::GetExtents() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426672)

<a id="sym-1426933"></a>

## UE::Physics::FBoxGeometry::SetExtents

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 39 · prototype

```
void UE::Physics::FBoxGeometry::SetExtents(const FVector3f & InExtents)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426673)

<a id="sym-1426934"></a>

## UE::Physics::FBoxGeometry::ToString

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 41 · prototype

```
FString UE::Physics::FBoxGeometry::ToString() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426674)

<a id="sym-1426935"></a>

## UE::Physics::FCapsuleGeometry::FCapsuleGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 49 · prototype

```
UE::Physics::FCapsuleGeometry::FCapsuleGeometry()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1426936"></a>

## UE::Physics::FCapsuleGeometry::FCapsuleGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 50 · prototype

```
UE::Physics::FCapsuleGeometry::FCapsuleGeometry(float InRadius,float InSegmentHalfLength)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426675)

<a id="sym-1426937"></a>

## UE::Physics::FCapsuleGeometry::operator ==

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 52 · prototype

```
bool UE::Physics::FCapsuleGeometry::operator ==(const FCapsuleGeometry &) const
```

Явное объявление · строки 52–52

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426938"></a>

## UE::Physics::FCapsuleGeometry::operator !=

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 53 · prototype

```
bool UE::Physics::FCapsuleGeometry::operator !=(const FCapsuleGeometry &) const
```

Явное объявление · строки 53–53

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426939"></a>

## UE::Physics::FCapsuleGeometry::GetRadius

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 55 · prototype

```
float UE::Physics::FCapsuleGeometry::GetRadius() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426676)

<a id="sym-1426940"></a>

## UE::Physics::FCapsuleGeometry::SetRadius

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 56 · prototype

```
void UE::Physics::FCapsuleGeometry::SetRadius(const float InRadius)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426677)

<a id="sym-1426941"></a>

## UE::Physics::FCapsuleGeometry::GetSegmentHalfLength

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 58 · prototype

```
float UE::Physics::FCapsuleGeometry::GetSegmentHalfLength() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426678)

<a id="sym-1426942"></a>

## UE::Physics::FCapsuleGeometry::SetSegmentHalfLength

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 59 · prototype

```
void UE::Physics::FCapsuleGeometry::SetSegmentHalfLength(const float InHalfLength)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426679)

<a id="sym-1426943"></a>

## UE::Physics::FCapsuleGeometry::ToString

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/CommonCoreGeometry.h, строка 61 · prototype

```
FString UE::Physics::FCapsuleGeometry::ToString() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426680)

<a id="sym-1426944"></a>

## UE::Physics::FConvexGeometry::FConvexGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/ConvexGeometry.h, строка 35 · prototype

```
UE::Physics::FConvexGeometry::FConvexGeometry()
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1426945"></a>

## UE::Physics::FConvexGeometry::~FConvexGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/ConvexGeometry.h, строка 36 · prototype

```
UE::Physics::FConvexGeometry::~FConvexGeometry()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426682)

<a id="sym-1426946"></a>

## UE::Physics::FConvexGeometry::FConvexGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/ConvexGeometry.h, строка 37 · prototype

```
UE::Physics::FConvexGeometry::FConvexGeometry(const FConvexGeometry &)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426683)

<a id="sym-1426947"></a>

## UE::Physics::FConvexGeometry::FConvexGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/ConvexGeometry.h, строка 38 · prototype

```
UE::Physics::FConvexGeometry::FConvexGeometry(FConvexGeometry &&)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426684)

<a id="sym-1426948"></a>

## UE::Physics::FConvexGeometry::operator =

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/ConvexGeometry.h, строка 39 · prototype

```
FConvexGeometry & UE::Physics::FConvexGeometry::operator =(const FConvexGeometry &)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426685)

<a id="sym-1426949"></a>

## UE::Physics::FConvexGeometry::operator =

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/ConvexGeometry.h, строка 40 · prototype

```
FConvexGeometry & UE::Physics::FConvexGeometry::operator =(FConvexGeometry &&)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426686)

<a id="sym-1426950"></a>

## UE::Physics::FConvexGeometry::FConvexGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/ConvexGeometry.h, строка 41 · prototype

```
UE::Physics::FConvexGeometry::FConvexGeometry(FConvexGeometrySetup && InSetup)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426687)

<a id="sym-1426951"></a>

## UE::Physics::FConvexGeometry::FConvexGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/ConvexGeometry.h, строка 42 · prototype

```
UE_INTERNAL UE::Physics::FConvexGeometry::FConvexGeometry(Chaos::FConvex * InImplicit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1426952"></a>

## UE::Physics::FConvexGeometry::operator ==

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/ConvexGeometry.h, строка 44 · prototype

```
bool UE::Physics::FConvexGeometry::operator ==(const FConvexGeometry &) const
```

Явное объявление · строки 44–44

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426953"></a>

## UE::Physics::FConvexGeometry::operator !=

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/ConvexGeometry.h, строка 45 · prototype

```
bool UE::Physics::FConvexGeometry::operator !=(const FConvexGeometry &) const
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426954"></a>

## UE::Physics::FConvexGeometry::GetNumVertices

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/ConvexGeometry.h, строка 47 · prototype

```
int32 UE::Physics::FConvexGeometry::GetNumVertices() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426689)

<a id="sym-1426955"></a>

## UE::Physics::FConvexGeometry::GetVertex

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/ConvexGeometry.h, строка 48 · prototype

```
FVector3f UE::Physics::FConvexGeometry::GetVertex(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426690)

<a id="sym-1426956"></a>

## UE::Physics::FConvexGeometry::GetMargin

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/ConvexGeometry.h, строка 49 · prototype

```
float UE::Physics::FConvexGeometry::GetMargin() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426691)

<a id="sym-1426957"></a>

## UE::Physics::FConvexGeometry::ToString

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/ConvexGeometry.h, строка 51 · prototype

```
FString UE::Physics::FConvexGeometry::ToString() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426692)

<a id="sym-1426958"></a>

## UE::Physics::FConvexGeometry::GetImplicit

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/ConvexGeometry.h, строка 53 · prototype

```
UE_INTERNAL TRefCountPtr<Chaos::FConvex> UE::Physics::FConvexGeometry::GetImplicit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1426959"></a>

## UE::Physics::FHeightFieldGeometry::FHeightFieldGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/HeightFieldGeometry.h, строка 29 · prototype

```
UE::Physics::FHeightFieldGeometry::FHeightFieldGeometry()
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1426960"></a>

## UE::Physics::FHeightFieldGeometry::~FHeightFieldGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/HeightFieldGeometry.h, строка 30 · prototype

```
UE::Physics::FHeightFieldGeometry::~FHeightFieldGeometry()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426694)

<a id="sym-1426961"></a>

## UE::Physics::FHeightFieldGeometry::FHeightFieldGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/HeightFieldGeometry.h, строка 31 · prototype

```
UE::Physics::FHeightFieldGeometry::FHeightFieldGeometry(const FHeightFieldGeometry &)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426695)

<a id="sym-1426962"></a>

## UE::Physics::FHeightFieldGeometry::FHeightFieldGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/HeightFieldGeometry.h, строка 32 · prototype

```
UE::Physics::FHeightFieldGeometry::FHeightFieldGeometry(FHeightFieldGeometry &&)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426696)

<a id="sym-1426963"></a>

## UE::Physics::FHeightFieldGeometry::operator =

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/HeightFieldGeometry.h, строка 33 · prototype

```
FHeightFieldGeometry & UE::Physics::FHeightFieldGeometry::operator =(const FHeightFieldGeometry &)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426697)

<a id="sym-1426964"></a>

## UE::Physics::FHeightFieldGeometry::operator =

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/HeightFieldGeometry.h, строка 34 · prototype

```
FHeightFieldGeometry & UE::Physics::FHeightFieldGeometry::operator =(FHeightFieldGeometry &&)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426698)

<a id="sym-1426965"></a>

## UE::Physics::FHeightFieldGeometry::FHeightFieldGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/HeightFieldGeometry.h, строка 35 · prototype

```
UE::Physics::FHeightFieldGeometry::FHeightFieldGeometry(FHeightFieldGeometrySetup && InSetup)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426699)

<a id="sym-1426966"></a>

## UE::Physics::FHeightFieldGeometry::FHeightFieldGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/HeightFieldGeometry.h, строка 36 · prototype

```
UE_INTERNAL UE::Physics::FHeightFieldGeometry::FHeightFieldGeometry(Chaos::FHeightField * InImplicit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1426967"></a>

## UE::Physics::FHeightFieldGeometry::operator ==

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/HeightFieldGeometry.h, строка 38 · prototype

```
bool UE::Physics::FHeightFieldGeometry::operator ==(const FHeightFieldGeometry &) const
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426968"></a>

## UE::Physics::FHeightFieldGeometry::operator !=

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/HeightFieldGeometry.h, строка 39 · prototype

```
bool UE::Physics::FHeightFieldGeometry::operator !=(const FHeightFieldGeometry &) const
```

Явное объявление · строки 39–39

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426969"></a>

## UE::Physics::FHeightFieldGeometry::GetNumRows

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/HeightFieldGeometry.h, строка 41 · prototype

```
int32 UE::Physics::FHeightFieldGeometry::GetNumRows() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426701)

<a id="sym-1426970"></a>

## UE::Physics::FHeightFieldGeometry::GetNumCols

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/HeightFieldGeometry.h, строка 42 · prototype

```
int32 UE::Physics::FHeightFieldGeometry::GetNumCols() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426702)

<a id="sym-1426971"></a>

## UE::Physics::FHeightFieldGeometry::GetScale

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/HeightFieldGeometry.h, строка 43 · prototype

```
FVector3f UE::Physics::FHeightFieldGeometry::GetScale() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426703)

<a id="sym-1426972"></a>

## UE::Physics::FHeightFieldGeometry::GetHeight

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/HeightFieldGeometry.h, строка 45 · prototype

```
float UE::Physics::FHeightFieldGeometry::GetHeight(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426704)

<a id="sym-1426973"></a>

## UE::Physics::FHeightFieldGeometry::GetMaterialIndex

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/HeightFieldGeometry.h, строка 46 · prototype

```
uint8 UE::Physics::FHeightFieldGeometry::GetMaterialIndex(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426705)

<a id="sym-1426974"></a>

## UE::Physics::FHeightFieldGeometry::ToString

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/HeightFieldGeometry.h, строка 48 · prototype

```
FString UE::Physics::FHeightFieldGeometry::ToString() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426706)

<a id="sym-1426975"></a>

## UE::Physics::FHeightFieldGeometry::GetImplicit

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/HeightFieldGeometry.h, строка 50 · prototype

```
UE_INTERNAL TRefCountPtr<Chaos::FHeightField> UE::Physics::FHeightFieldGeometry::GetImplicit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1426976"></a>

## UE::Physics::FTriangleMeshGeometry::~FTriangleMeshGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 41 · prototype

```
UE::Physics::FTriangleMeshGeometry::~FTriangleMeshGeometry()
```

[Разбор связанной реализации](symbols-1427.md#sym-1426708)

<a id="sym-1426977"></a>

## UE::Physics::FTriangleMeshGeometry::FTriangleMeshGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 42 · prototype

```
UE::Physics::FTriangleMeshGeometry::FTriangleMeshGeometry(const FTriangleMeshGeometry &)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426709)

<a id="sym-1426978"></a>

## UE::Physics::FTriangleMeshGeometry::FTriangleMeshGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 43 · prototype

```
UE::Physics::FTriangleMeshGeometry::FTriangleMeshGeometry(FTriangleMeshGeometry &&)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426710)

<a id="sym-1426979"></a>

## UE::Physics::FTriangleMeshGeometry::operator =

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 44 · prototype

```
FTriangleMeshGeometry & UE::Physics::FTriangleMeshGeometry::operator =(const FTriangleMeshGeometry &)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426711)

<a id="sym-1426980"></a>

## UE::Physics::FTriangleMeshGeometry::operator =

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 45 · prototype

```
FTriangleMeshGeometry & UE::Physics::FTriangleMeshGeometry::operator =(FTriangleMeshGeometry &&)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426712)

<a id="sym-1426981"></a>

## UE::Physics::FTriangleMeshGeometry::FTriangleMeshGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 46 · prototype

```
UE_INTERNAL UE::Physics::FTriangleMeshGeometry::FTriangleMeshGeometry(TRefCountPtr<Chaos::FTriangleMeshImplicitObject> InImplicit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1426982"></a>

## UE::Physics::FTriangleMeshGeometry::FTriangleMeshGeometry

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 47 · prototype

```
UE::Physics::FTriangleMeshGeometry::FTriangleMeshGeometry(FTriangleMeshGeometrySetup && InSetup)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426715)

<a id="sym-1426983"></a>

## UE::Physics::FTriangleMeshGeometry::operator ==

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 49 · prototype

```
bool UE::Physics::FTriangleMeshGeometry::operator ==(const FTriangleMeshGeometry &) const
```

Явное объявление · строки 49–49

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426984"></a>

## UE::Physics::FTriangleMeshGeometry::operator !=

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 50 · prototype

```
bool UE::Physics::FTriangleMeshGeometry::operator !=(const FTriangleMeshGeometry &) const
```

Явное объявление · строки 50–50

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1426985"></a>

## UE::Physics::FTriangleMeshGeometry::GetNumVertices

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 52 · prototype

```
int32 UE::Physics::FTriangleMeshGeometry::GetNumVertices() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426716)

<a id="sym-1426986"></a>

## UE::Physics::FTriangleMeshGeometry::GetVertex

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 53 · prototype

```
FVector3f UE::Physics::FTriangleMeshGeometry::GetVertex(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426717)

<a id="sym-1426987"></a>

## UE::Physics::FTriangleMeshGeometry::GetNumTriangleIndices

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 55 · prototype

```
int32 UE::Physics::FTriangleMeshGeometry::GetNumTriangleIndices() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426718)

<a id="sym-1426988"></a>

## UE::Physics::FTriangleMeshGeometry::GetTriangleIndices

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 56 · prototype

```
FInt32Vector3 UE::Physics::FTriangleMeshGeometry::GetTriangleIndices(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426719)

<a id="sym-1426989"></a>

## UE::Physics::FTriangleMeshGeometry::GetNumMaterialIndices

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 58 · prototype

```
int32 UE::Physics::FTriangleMeshGeometry::GetNumMaterialIndices() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426720)

<a id="sym-1426990"></a>

## UE::Physics::FTriangleMeshGeometry::GetMaterialIndex

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 59 · prototype

```
FMaterialIndex UE::Physics::FTriangleMeshGeometry::GetMaterialIndex(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426721)

<a id="sym-1426991"></a>

## UE::Physics::FTriangleMeshGeometry::HasExternalFaceIndices

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 61 · prototype

```
bool UE::Physics::FTriangleMeshGeometry::HasExternalFaceIndices() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426722)

<a id="sym-1426992"></a>

## UE::Physics::FTriangleMeshGeometry::GetExternalFaceIndex

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 62 · prototype

```
int32 UE::Physics::FTriangleMeshGeometry::GetExternalFaceIndex(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426723)

<a id="sym-1426993"></a>

## UE::Physics::FTriangleMeshGeometry::HasExternalVertexIndices

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 64 · prototype

```
bool UE::Physics::FTriangleMeshGeometry::HasExternalVertexIndices() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426724)

<a id="sym-1426994"></a>

## UE::Physics::FTriangleMeshGeometry::GetExternalVertexIndex

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 65 · prototype

```
int32 UE::Physics::FTriangleMeshGeometry::GetExternalVertexIndex(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426725)

<a id="sym-1426995"></a>

## UE::Physics::FTriangleMeshGeometry::GetCullsBackFaceRaycast

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 67 · prototype

```
bool UE::Physics::FTriangleMeshGeometry::GetCullsBackFaceRaycast() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426726)

<a id="sym-1426996"></a>

## UE::Physics::FTriangleMeshGeometry::GetPerFaceBoundsRepresentation

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 68 · prototype

```
EPerFaceBoundsRepresentation UE::Physics::FTriangleMeshGeometry::GetPerFaceBoundsRepresentation() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426727)

<a id="sym-1426997"></a>

## UE::Physics::FTriangleMeshGeometry::ToString

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 70 · prototype

```
FString UE::Physics::FTriangleMeshGeometry::ToString() const
```

[Разбор связанной реализации](symbols-1427.md#sym-1426728)

<a id="sym-1426998"></a>

## UE::Physics::FTriangleMeshGeometry::GetImplicit

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 72 · prototype

```
UE_INTERNAL TRefCountPtr<Chaos::FTriangleMeshImplicitObject> UE::Physics::FTriangleMeshGeometry::GetImplicit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1426999"></a>

## UE::Physics::FTriangleMeshGeometry::BuildInternal

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Geometry/TriangleMeshGeometry.h, строка 76 · prototype

```
void UE::Physics::FTriangleMeshGeometry::BuildInternal(FTriangleMeshGeometrySetup && InSetup)
```

[Разбор связанной реализации](symbols-1427.md#sym-1426730)

<a id="sym-1427000"></a>

## UE::Physics::IJointConstraint::IJointConstraint

Source/Runtime/Experimental/RigidPhysics/Public/RigidPhysics/Internal/IJointConstraint.h, строка 18 · prototype

```
UE::Physics::IJointConstraint::IJointConstraint()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

