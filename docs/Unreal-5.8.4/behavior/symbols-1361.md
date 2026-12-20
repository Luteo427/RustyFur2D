# Записи 1360001–1361000

[По модулям](README.md) · [Предыдущий том](symbols-1360.md) · [Следующий том](symbols-1362.md)

<a id="sym-1360001"></a>

## FVirtualTextureTileOffsetData::AddTile

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 95 · prototype

```
void FVirtualTextureTileOffsetData::AddTile(uint32 InAddress)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359977)

Комментарий исходника

```
Call to mark a tile as non-empty.
```

<a id="sym-1360002"></a>

## FVirtualTextureTileOffsetData::Finalize

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 97 · prototype

```
void FVirtualTextureTileOffsetData::Finalize()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359978)

Комментарий исходника

```
Call after all calls to AddTile() to build the final blocks and offsets.
```

<a id="sym-1360003"></a>

## FVirtualTextureTileOffsetData::GetTileOffset

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 101 · prototype

```
uint32 FVirtualTextureTileOffsetData::GetTileOffset(uint32 InAddress) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359979)

Комментарий исходника

```
Call at runtime to get the final tile offset in the chunk.
```

<a id="sym-1360004"></a>

## operator <<

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 104 · function

```
FArchive & operator <<(FArchive & Ar,FVirtualTextureTileOffsetData & TileOffsetData)
```

Границы Ctags · строки 104–112

```
106 Операция — Ar << TileOffsetData.Width
107 Операция — Ar << TileOffsetData.Height
108 Операция — Ar << TileOffsetData.MaxAddress
109 Операция — Ar << TileOffsetData.Addresses
110 Операция — Ar << TileOffsetData.Offsets
111 Возвращает Ar
```

<a id="sym-1360005"></a>

## FVirtualTextureBuiltData::FVirtualTextureBuiltData

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 190 · function

```
FVirtualTextureBuiltData::FVirtualTextureBuiltData()
```

AST · строки 190–202

```
191 Инициализирует — : NumLayers(0u) , NumMips(0u) , Width(0u) , Height(0u) , WidthInBlocks(0u) , HeightInBlocks(0u) , TileSize(0u) , TileBorderSize(0u)
200 Вызывает FMemory::Memzero(LayerTypes)
201 Вызывает FMemory::Memzero(LayerFallbackColors)
```

<a id="sym-1360006"></a>

## FVirtualTextureBuiltData::IsInitialized

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 204 · function

```
bool FVirtualTextureBuiltData::IsInitialized() const
```

Результат определяет оператор != для левого операнда TileSize и правого операнда 0u.

AST · строки 204–204

```
204 Возвращает TileSize != 0u
```

<a id="sym-1360007"></a>

## FVirtualTextureBuiltData::GetNumMips

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 205 · function

```
uint32 FVirtualTextureBuiltData::GetNumMips() const
```

AST · строки 205–205

```
205 Возвращает NumMips
```

<a id="sym-1360008"></a>

## FVirtualTextureBuiltData::GetNumLayers

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 206 · function

```
uint32 FVirtualTextureBuiltData::GetNumLayers() const
```

AST · строки 206–206

```
206 Возвращает NumLayers
```

<a id="sym-1360009"></a>

## FVirtualTextureBuiltData::GetPhysicalTileSize

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 207 · function

```
uint32 FVirtualTextureBuiltData::GetPhysicalTileSize() const
```

AST · строки 207–207

```
207 Возвращает TileSize + TileBorderSize * 2u
```

<a id="sym-1360010"></a>

## FVirtualTextureBuiltData::GetWidthInTiles

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 208 · function

```
uint32 FVirtualTextureBuiltData::GetWidthInTiles() const
```

Возвращает результат FMath::DivideAndRoundUp с аргументами Width, TileSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает FMath::DivideAndRoundUp(Width, TileSize)
```

<a id="sym-1360011"></a>

## FVirtualTextureBuiltData::GetHeightInTiles

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 209 · function

```
uint32 FVirtualTextureBuiltData::GetHeightInTiles() const
```

Возвращает результат FMath::DivideAndRoundUp с аргументами Height, TileSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–209

```
209 Возвращает FMath::DivideAndRoundUp(Height, TileSize)
```

<a id="sym-1360012"></a>

## FVirtualTextureBuiltData::GetMemoryFootprint

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 211 · prototype

```
uint32 FVirtualTextureBuiltData::GetMemoryFootprint() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359981)

<a id="sym-1360013"></a>

## FVirtualTextureBuiltData::GetTileMemoryFootprint

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 212 · prototype

```
uint32 FVirtualTextureBuiltData::GetTileMemoryFootprint() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359982)

<a id="sym-1360014"></a>

## FVirtualTextureBuiltData::GetDiskMemoryFootprint

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 213 · prototype

```
uint64 FVirtualTextureBuiltData::GetDiskMemoryFootprint() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359980)

<a id="sym-1360015"></a>

## FVirtualTextureBuiltData::GetNumTileHeaders

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 214 · prototype

```
uint32 FVirtualTextureBuiltData::GetNumTileHeaders() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359983)

<a id="sym-1360016"></a>

## FVirtualTextureBuiltData::Serialize

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 216 · prototype

```
void FVirtualTextureBuiltData::Serialize(FArchive & Ar,UObject * Owner,int32 FirstMipToSerialize)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359990)

<a id="sym-1360017"></a>

## FVirtualTextureBuiltData::IsValidAddress

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 219 · prototype

```
bool FVirtualTextureBuiltData::IsValidAddress(uint32 vLevel,uint32 vAddress)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359987)

Комментарий исходника

```
Returns false if the address isn't inside the texture bounds.
```

<a id="sym-1360018"></a>

## FVirtualTextureBuiltData::GetChunkIndex

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 222 · prototype

```
int32 FVirtualTextureBuiltData::GetChunkIndex(uint8 vLevel) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359988)

Комментарий исходника

```
Return the index of the chunk that contains the given mip level. Returns -1 if the mip level doesn't exist.
```

<a id="sym-1360019"></a>

## FVirtualTextureBuiltData::GetTileOffset

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 225 · prototype

```
uint32 FVirtualTextureBuiltData::GetTileOffset(uint32 vLevel,uint32 vAddress,uint32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359989)

Комментарий исходника

```
Return the byte offset of a tile within a chunk. Returns ~0u if the tile doesn't exist.
```

<a id="sym-1360020"></a>

## FVirtualTextureBuiltData::ValidateData

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 231 · prototype

```
bool FVirtualTextureBuiltData::ValidateData(FStringView const & InDDCDebugContext,bool bValidateCompression) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359992)

Комментарий исходника

```
Validates the VT data
If bValidateCompression is true, attempts to decompress every VT tile, to verify data is valid. This will be very slow
```

<a id="sym-1360021"></a>

## FVirtualTextureBuiltData::IsLegacyData

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 234 · prototype

```
bool FVirtualTextureBuiltData::IsLegacyData() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359984)

<a id="sym-1360022"></a>

## FVirtualTextureBuiltData::GetTileIndex_Legacy

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 235 · prototype

```
uint32 FVirtualTextureBuiltData::GetTileIndex_Legacy(uint8 vLevel,uint32 vAddress) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359985)

<a id="sym-1360023"></a>

## FVirtualTextureBuiltData::GetTileOffset_Legacy

Source/Runtime/Engine/Private/VT/VirtualTextureBuiltData.h, строка 236 · prototype

```
uint32 FVirtualTextureBuiltData::GetTileOffset_Legacy(uint32 ChunkIndex,uint32 TileIndex) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359986)

<a id="sym-1360024"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.cpp, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVTDiskCache,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1360025"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogVTDiskCache)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1360026"></a>

## operator <<

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.cpp, строка 30 · function

```
FArchive & operator <<(FArchive & Ar,FVirtualTextureFileHeader & Ref)
```

Границы Ctags · строки 30–33

```
32 Возвращает Ar << Ref.Magic << Ref.Version << Ref.HashSize << Ref.Hash
```

<a id="sym-1360027"></a>

## FAsyncFillCacheWorker::FAsyncFillCacheWorker

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.cpp, строка 44 · function

```
FAsyncFillCacheWorker::FAsyncFillCacheWorker(const FString & InTempFilename,const FString & InFinalFilename,FVirtualTextureDataChunk * InChunk)
```

AST · строки 44–49

```
45 Инициализирует — : TempFilename(InTempFilename) , FinalFilename(InFinalFilename) , Chunk(InChunk)
48 Пустое тело функции.
```

<a id="sym-1360028"></a>

## FAsyncFillCacheWorker::DoWork

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.cpp, строка 51 · function

```
void FAsyncFillCacheWorker::DoWork()
```

AST с фрагментами · строки 51–179

```
53 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncFillCacheWorker::DoWork)
55 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
58 Объявляет — static const uint32 kMaxHashSize = 32 * 1024;
62 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(*FinalFilename, 0));
63 Если (Ar)
65   Объявляет — FVirtualTextureFileHeader Header;
66   Операция — *Ar << Header
67   Объявляет — const int64 ExpectedFileSize = static_cast<int64>(sizeof(FVirtualTextureFileHeader)) + Chunk->SizeInBytes;
68   Если (Ar->TotalSize() != ExpectedFileSize)
70     Вызывает UE_LOGF(LogVTDiskCache, Log, "Found invalid existing VT DDC cache %ls, size %" INT64_FMT " but expected %" INT64_FMT ", deleting", *FinalFilename, Ar->TotalSize(), ExpectedFileSize)
72   Иначе
72     Если (Header.Magic == FVirtualTextureFileHeader::CurrentMagic && Header.Version == FVirtualTextureFileHeader::CurrentVersion && Header.HashSize <= kMaxHashSize)
76       Объявляет — TArray64<uint8> FileContents;
77       Вызывает FileContents.AddUninitialized(Header.HashSize)
78       Вызывает Ar->Serialize(FileContents.GetData(), Header.HashSize)
80       Объявляет — FSHAHash FileHash;
81       Вызывает FSHA1::HashBuffer(FileContents.GetData(), FileContents.Num(), FileHash.Hash)
82       Если (FileHash == Header.Hash)
84         Вызывает Ar.Reset()
85         Записывает в Chunk->bFileAvailableInVTDDCDache значение true
86         Завершает вызов без значения
88       Иначе
90         Вызывает UE_LOGF(LogVTDiskCache, Log, "Found invalid existing VT DDC cache %ls, mismatched hash, deleting", *FinalFilename)
93     Иначе
95       Вызывает UE_LOGF(LogVTDiskCache, Log, "Found invalid existing VT DDC cache %ls, Magic: %d Version: %d HashSize: %d, deleting", *FinalFilename, Header.Magic, Header.Version, Header.HashSize)
98   Вызывает Ar.Reset()
99   Объявляет — const bool bDeleteResult = PlatformFile.DeleteFile(*FinalFilename);
100   Вызывает ensureMsgf(bDeleteResult, TEXT("Failed to delete invalid VT DDC file %s"), *FinalFilename)
105 Объявляет — using namespace UE::DerivedData;
106 Объявляет — FSharedBuffer Results;
107 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
108 Вызывает GetCache().GetValue({{{FinalFilename}, ConvertLegacyCacheKey(Chunk->DerivedDataKey)}}, BlockingOwner, [&Results](FCacheGetValueResponse&& Response) { Results = Response.Value.GetData().Decompress(); })
112 Вызывает BlockingOwner.Wait()
114 Если (Results.IsNull())
116   Вызывает UE_LOGF(LogVTDiskCache, Log, "Failed to fetch data from DDC (key: %ls)", *Chunk->DerivedDataKey)
117   Завершает вызов без значения
120 Если (Results.GetSize() <= sizeof(FVirtualTextureChunkHeader))
122   Вызывает UE_LOG(LogVTDiskCache, Error, TEXT("VT DDC data is too small %" UINT64_FMT " (key: %s)"), Results.GetSize(), *Chunk->DerivedDataKey)
123   Завершает вызов без значения
126 Объявляет — const void* ChunkData = Results.GetData();
127 Объявляет — const uint64 ChunkDataSize = Results.GetSize();
129 Объявляет — FSHAHash Hash;
130 Вызывает FSHA1::HashBuffer(ChunkData, ChunkDataSize, Hash.Hash)
131 Если (Hash != Chunk->BulkDataHash)
133   Вызывает UE_LOGF(LogVTDiskCache, Error, "VT DDC data is corrupt (key: %ls)", *Chunk->DerivedDataKey)
134   Завершает вызов без значения
138 Объявляет — bool bWriteSucceeded = false;
140 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(*TempFilename, 0));
141 Если (!Ar)
143   Вызывает UE_LOGF(LogVTDiskCache, Error, "Failed to write to %ls", *TempFilename)
144   Завершает вызов без значения
147 Объявляет — FVirtualTextureFileHeader Header;
148 Записывает в Header.Magic значение FVirtualTextureFileHeader::CurrentMagic
149 Записывает в Header.Version значение FVirtualTextureFileHeader::CurrentVersion
150 Записывает в Header.HashSize значение FMath::Min<uint32>(ChunkDataSize, kMaxHashSize)
151 Вызывает FSHA1::HashBuffer(ChunkData, Header.HashSize, Header.Hash.Hash)
152 Операция — *Ar << Header
153 Объявляет — const int64 ArchiveOffset = Ar->Tell();
154 Вызывает check(ArchiveOffset == sizeof(FVirtualTextureFileHeader))
155 Вызывает Ar->Serialize(const_cast<void*>(ChunkData), ChunkDataSize)
156 Записывает в bWriteSucceeded значение Ar->Close()
159 Если (!bWriteSucceeded)
162   Вызывает UE_LOGF(LogVTDiskCache, Warning, "Failed to write VT DDC cache file %ls, deleting the partial file", *TempFilename)
163   Вызывает PlatformFile.DeleteFile(*TempFilename)
164   Завершает вызов без значения
167 Если (PlatformFile.MoveFile(*FinalFilename, *TempFilename))
170   Записывает в Chunk->bFileAvailableInVTDDCDache значение true
172 Иначе
175   Вызывает PlatformFile.DeleteFile(*TempFilename)
176   Записывает в Chunk->bFileAvailableInVTDDCDache значение PlatformFile.FileExists(*FinalFilename)
177   Вызывает check(Chunk->bFileAvailableInVTDDCDache)
```

<a id="sym-1360029"></a>

## FAsyncFillCacheWorker::DoWork::__anon930c87210102

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.cpp, строка 109 · function

```
FAsyncFillCacheWorker::DoWork::__anon930c87210102(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — [&Results]
110 Записывает в Results значение Response.Value.GetData().Decompress()
```

<a id="sym-1360030"></a>

## FAsyncFillCacheWorker::GetStatId

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.cpp, строка 181 · function

```
TStatId FAsyncFillCacheWorker::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает TStatId()
```

<a id="sym-1360031"></a>

## GetVirtualTextureChunkDDCCache

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.cpp, строка 187 · function

```
FVirtualTextureChunkDDCCache * GetVirtualTextureChunkDDCCache()
```

AST · строки 187–191

```
189 Объявляет — static FVirtualTextureChunkDDCCache DDCCache;
190 Возвращает &DDCCache
```

<a id="sym-1360032"></a>

## FVirtualTextureChunkDDCCache::Initialize

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.cpp, строка 193 · function

```
void FVirtualTextureChunkDDCCache::Initialize()
```

AST · строки 193–244

```
195 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureChunkDDCCache::Initialize)
198 Объявляет — auto& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
200 Вызывает check(GConfig)
201 Вызывает GConfig->GetString(TEXT("VirtualTextureChunkDDCCache"), TEXT("Path"), AbsoluteCachePath, GEngineIni)
202 Записывает в AbsoluteCachePath значение FPaths::ConvertRelativePathToFull(AbsoluteCachePath)
203 Если (PlatformFile.DirectoryExists(*AbsoluteCachePath) == false)
205   Вызывает PlatformFile.CreateDirectoryTree(*AbsoluteCachePath)
209 Объявляет — FString TempFilename = AbsoluteCachePath / FGuid::NewGuid().ToString() + ".tmp";
210 Вызывает FFileHelper::SaveStringToFile(FString("TEST"), *TempFilename)
211 Объявляет — int32 TestFileSize = IFileManager::Get().FileSize(*TempFilename);
212 Если (TestFileSize < 4)
214   Вызывает UE_LOGF(LogVTDiskCache, Warning, "Fail to write to %ls, derived data cache to this directory will be read only.", *AbsoluteCachePath)
216 Если (TestFileSize >= 0)
218   Вызывает IFileManager::Get().Delete(*TempFilename, false, false, true)
222 Вызывает check(GConfig)
223 Объявляет — int32 UnusedFileAge = 17;
224 Вызывает GConfig->GetInt(TEXT("VirtualTextureChunkDDCCache"), TEXT("UnusedFileAge"), UnusedFileAge, GEngineIni)
225 Объявляет — const FTimespan UnusedFileTime = FTimespan(UnusedFileAge, 0, 0, 0);
228 Вызывает IFileManager::Get().IterateDirectoryStatRecursively(*AbsoluteCachePath, [UnusedFileTime](const TCHAR* FileName, const FFileStatData& Stat) { if (!Stat.bIsDirectory && (Stat.AccessTime != FDateTime::MinValue() || Stat.ModificationTime != FDateTime::MinValue())) { const FTimespan TimeSinceLastAccess = FDateTime::UtcNow() - Stat.AccessTime; const FTimespan TimeSinceLastModification = FDateTime::UtcNow() - Stat.ModificationTime; if (TimeSinceLastAccess >= UnusedFileTime && TimeSinceLastModification >= UnusedFileTime) { // Delete the file const bool Result = IFileManager::Get().Delete(FileName, false, true, true); UE_LOGF(LogVTDiskCache, Log, "Deleted old VT cache file %ls", FileName); } } return true; })
```

<a id="sym-1360033"></a>

## FVirtualTextureChunkDDCCache::Initialize::__anon930c87210202

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.cpp, строка 229 · function

```
FVirtualTextureChunkDDCCache::Initialize::__anon930c87210202(const TCHAR* FileName, const FFileStatData& Stat)
```

Лямбда AST · строки 229–243

```
228 Захват лямбды — [UnusedFileTime]
230 Если (!Stat.bIsDirectory && (Stat.AccessTime != FDateTime::MinValue() || Stat.ModificationTime != FDateTime::MinValue()))
232   Объявляет — const FTimespan TimeSinceLastAccess = FDateTime::UtcNow() - Stat.AccessTime;
233   Объявляет — const FTimespan TimeSinceLastModification = FDateTime::UtcNow() - Stat.ModificationTime;
234   Если (TimeSinceLastAccess >= UnusedFileTime && TimeSinceLastModification >= UnusedFileTime)
237     Объявляет — const bool Result = IFileManager::Get().Delete(FileName, false, true, true);
238     Вызывает UE_LOGF(LogVTDiskCache, Log, "Deleted old VT cache file %ls", FileName)
242 Возвращает true
```

<a id="sym-1360034"></a>

## FVirtualTextureChunkDDCCache::ShutDown

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.cpp, строка 246 · function

```
void FVirtualTextureChunkDDCCache::ShutDown()
```

Передаёт управление WaitFlushRequests_AnyThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает WaitFlushRequests_AnyThread()
```

<a id="sym-1360035"></a>

## FVirtualTextureChunkDDCCache::UpdateRequests

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.cpp, строка 251 · function

```
void FVirtualTextureChunkDDCCache::UpdateRequests()
```

AST · строки 251–273

```
253 Вызывает check(IsInRenderingThread())
257 Объявляет — FScopeLock Lock(&ActiveTasksLock);
260 Вызывает ActiveChunks.RemoveAllSwap([](auto Chunk) -> bool {return Chunk->bFileAvailableInVTDDCDache == true; }, EAllowShrinking::No)
263 Цикл — for (int32 TaskIndex = 0; TaskIndex < ActiveTasks.Num(); ++TaskIndex)
265   Объявляет — FAsyncTask<FAsyncFillCacheWorker>* Task = ActiveTasks[TaskIndex];
266   Если (Task->IsWorkDone())
268     Вызывает Task->EnsureCompletion()
269     Операция — delete Task
270     Вызывает ActiveTasks.RemoveAtSwap(TaskIndex--, EAllowShrinking::No)
```

<a id="sym-1360036"></a>

## FVirtualTextureChunkDDCCache::UpdateRequests::__anon930c87210302

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.cpp, строка 260 · function

```
bool FVirtualTextureChunkDDCCache::UpdateRequests::__anon930c87210302(auto Chunk)
```

Лямбда AST · строки 260–260

```
260 Захват лямбды — []
260 Возвращает Chunk->bFileAvailableInVTDDCDache == true
```

<a id="sym-1360037"></a>

## FVirtualTextureChunkDDCCache::WaitFlushRequests_AnyThread

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.cpp, строка 275 · function

```
void FVirtualTextureChunkDDCCache::WaitFlushRequests_AnyThread()
```

AST · строки 275–289

```
277 Объявляет — TArray<FAsyncTask<FAsyncFillCacheWorker>*> ActiveTasksCopy;
279 Объявляет — FScopeLock Lock(&ActiveTasksLock);
280 Вызывает ActiveChunks.Empty()
281 Записывает в ActiveTasksCopy значение MoveTemp(ActiveTasks)
283 Цикл — for (int32 TaskIndex = 0; TaskIndex < ActiveTasksCopy.Num(); ++TaskIndex)
285   Объявляет — FAsyncTask<FAsyncFillCacheWorker>* Task = ActiveTasksCopy[TaskIndex];
286   Вызывает Task->EnsureCompletion()
287   Операция — delete Task
```

<a id="sym-1360038"></a>

## FVirtualTextureChunkDDCCache::MakeChunkAvailable

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.cpp, строка 291 · function

```
bool FVirtualTextureChunkDDCCache::MakeChunkAvailable(struct FVirtualTextureDataChunk * Chunk,bool bAsync,FString & OutChunkFileName,int64 & OutOffsetInFile)
```

AST · строки 291–352

```
293 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureChunkDDCCache::MakeChunkAvailable)
295 Вызывает check(IsInParallelRenderingThread())
297 Объявляет — const FString CachedFilePath = AbsoluteCachePath / Chunk->ShortDerivedDataKey;
298 Объявляет — const FString TempFilePath = AbsoluteCachePath / FGuid::NewGuid().ToString() + ".tmp";
300 Если (Chunk->bCorruptDataLoadedFromDDC)
303   Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*CachedFilePath)
304   Записывает в Chunk->bCorruptDataLoadedFromDDC значение false
305   Записывает в Chunk->bFileAvailableInVTDDCDache значение false
309 Если (Chunk->bFileAvailableInVTDDCDache)
311   Записывает в OutChunkFileName значение CachedFilePath
312   Записывает в OutOffsetInFile значение sizeof(FVirtualTextureFileHeader)
313   Возвращает true
318 Объявляет — FScopeLock Lock(&ActiveTasksLock);
319 Объявляет — const int32 ChunkInProgressIdx = ActiveChunks.Find(Chunk);
320 Если (ChunkInProgressIdx != -1)
322   Возвращает false
327 Если (bAsync)
329   Объявляет — FAsyncTask<FAsyncFillCacheWorker>* Task = (new FAsyncTask<FAsyncFillCacheWorker>(TempFilePath, CachedFilePath, Chunk));
332   Объявляет — FScopeLock Lock(&ActiveTasksLock);
333   Вызывает ActiveTasks.Add(Task)
334   Вызывает ActiveChunks.Add(Chunk)
337   Вызывает Task->StartBackgroundTask()
339 Иначе
341   Объявляет — FAsyncFillCacheWorker SyncWorker(TempFilePath, CachedFilePath, Chunk);
342   Вызывает SyncWorker.DoWork()
343   Если (Chunk->bFileAvailableInVTDDCDache)
345     Записывает в OutChunkFileName значение CachedFilePath
346     Записывает в OutOffsetInFile значение sizeof(FVirtualTextureFileHeader)
347     Возвращает true
351 Возвращает false
```

<a id="sym-1360039"></a>

## FVirtualTextureChunkDDCCache::MakeChunkAvailable_Concurrent

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.cpp, строка 354 · function

```
void FVirtualTextureChunkDDCCache::MakeChunkAvailable_Concurrent(struct FVirtualTextureDataChunk * Chunk)
```

AST · строки 354–377

```
356 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVirtualTextureChunkDDCCache::MakeChunkAvailable_Concurrent)
358 Объявляет — const FString CachedFilePath = AbsoluteCachePath / Chunk->ShortDerivedDataKey;
359 Объявляет — const FString TempFilePath = AbsoluteCachePath / FGuid::NewGuid().ToString() + ".tmp";
361 Если (Chunk->bCorruptDataLoadedFromDDC)
364   Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*CachedFilePath)
365   Записывает в Chunk->bCorruptDataLoadedFromDDC значение false
366   Записывает в Chunk->bFileAvailableInVTDDCDache значение false
370 Если (Chunk->bFileAvailableInVTDDCDache)
372   Завершает вызов без значения
375 Объявляет — FAsyncFillCacheWorker SyncWorker(TempFilePath, CachedFilePath, Chunk);
376 Вызывает SyncWorker.DoWork()
```

<a id="sym-1360040"></a>

## FVirtualTextureChunkDDCCache::Initialize

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.h, строка 16 · prototype

```
void FVirtualTextureChunkDDCCache::Initialize()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360032)

<a id="sym-1360041"></a>

## FVirtualTextureChunkDDCCache::ShutDown

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.h, строка 17 · prototype

```
void FVirtualTextureChunkDDCCache::ShutDown()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360034)

<a id="sym-1360042"></a>

## FVirtualTextureChunkDDCCache::UpdateRequests

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.h, строка 19 · prototype

```
void FVirtualTextureChunkDDCCache::UpdateRequests()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360035)

<a id="sym-1360043"></a>

## FVirtualTextureChunkDDCCache::WaitFlushRequests_AnyThread

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.h, строка 20 · prototype

```
void FVirtualTextureChunkDDCCache::WaitFlushRequests_AnyThread()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360037)

<a id="sym-1360044"></a>

## FVirtualTextureChunkDDCCache::MakeChunkAvailable

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.h, строка 22 · prototype

```
bool FVirtualTextureChunkDDCCache::MakeChunkAvailable(FVirtualTextureDataChunk * Chunk,bool bAsync,FString & OutChunkFileName,int64 & OutOffsetInFile)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360038)

<a id="sym-1360045"></a>

## FVirtualTextureChunkDDCCache::MakeChunkAvailable_Concurrent

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.h, строка 24 · prototype

```
void FVirtualTextureChunkDDCCache::MakeChunkAvailable_Concurrent(FVirtualTextureDataChunk * Chunk)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360039)

<a id="sym-1360046"></a>

## GetVirtualTextureChunkDDCCache

Source/Runtime/Engine/Private/VT/VirtualTextureChunkDDCCache.h, строка 32 · prototype

```
FVirtualTextureChunkDDCCache * GetVirtualTextureChunkDDCCache()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360031)

<a id="sym-1360047"></a>

## FVirtualTextureChunkStreamingManager::FVirtualTextureChunkStreamingManager

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.cpp, строка 18 · function

```
FVirtualTextureChunkStreamingManager::FVirtualTextureChunkStreamingManager()
```

AST · строки 18–24

```
20 Ветка препроцессора — #if WITH_EDITOR
21   Вызывает GetVirtualTextureChunkDDCCache()->Initialize()
23 Вызывает BeginInitResource(&UploadCache)
```

<a id="sym-1360048"></a>

## FVirtualTextureChunkStreamingManager::~FVirtualTextureChunkStreamingManager

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.cpp, строка 26 · function

```
FVirtualTextureChunkStreamingManager::~FVirtualTextureChunkStreamingManager()
```

AST · строки 26–32

```
28 Вызывает UploadCache.ReleaseResource()
29 Ветка препроцессора — #if WITH_EDITOR
30   Вызывает GetVirtualTextureChunkDDCCache()->ShutDown()
```

<a id="sym-1360049"></a>

## FVirtualTextureChunkStreamingManager::UpdateResourceStreaming

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.cpp, строка 34 · function

```
void FVirtualTextureChunkStreamingManager::UpdateResourceStreaming(float DeltaTime,bool bProcessEverything)
```

AST · строки 34–53

```
37 Если (UseVirtualTexturing(GMaxRHIShaderPlatform))
39   Объявляет — FVirtualTextureChunkStreamingManager* StreamingManager = this;
41   Вызывает ENQUEUE_RENDER_COMMAND(UpdateVirtualTextureStreaming)( [StreamingManager](FRHICommandListImmediate& RHICmdList) { #if WITH_EDITOR GetVirtualTextureChunkDDCCache()->UpdateRequests(); #endif // WITH_EDITOR StreamingManager->TranscodeCache.RetireOldTasks(RHICmdList, StreamingManager->UploadCache); StreamingManager->UploadCache.UpdateFreeList(RHICmdList); FVirtualTextureCodec::RetireOldCodecs(); })
```

<a id="sym-1360050"></a>

## FVirtualTextureChunkStreamingManager::UpdateResourceStreaming::__anona2801f3d0102

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.cpp, строка 43 · function

```
FVirtualTextureChunkStreamingManager::UpdateResourceStreaming::__anona2801f3d0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 43–51

```
42 Захват лямбды — [StreamingManager]
44 Ветка препроцессора — #if WITH_EDITOR
45   Вызывает GetVirtualTextureChunkDDCCache()->UpdateRequests()
47 Вызывает StreamingManager->TranscodeCache.RetireOldTasks(RHICmdList, StreamingManager->UploadCache)
48 Вызывает StreamingManager->UploadCache.UpdateFreeList(RHICmdList)
50 Вызывает FVirtualTextureCodec::RetireOldCodecs()
```

<a id="sym-1360051"></a>

## FVirtualTextureChunkStreamingManager::BlockTillAllRequestsFinished

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.cpp, строка 55 · function

```
int32 FVirtualTextureChunkStreamingManager::BlockTillAllRequestsFinished(float TimeLimit,bool bLogResults)
```

AST · строки 55–59

```
57 Объявляет — int32 Result = 0;
58 Возвращает Result
```

<a id="sym-1360052"></a>

## FVirtualTextureChunkStreamingManager::CancelForcedResources

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.cpp, строка 61 · function

```
void FVirtualTextureChunkStreamingManager::CancelForcedResources()
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-1360053"></a>

## FVirtualTextureChunkStreamingManager::RequestTile

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.cpp, строка 65 · function

```
FVTRequestPageResult FVirtualTextureChunkStreamingManager::RequestTile(FRHICommandListBase & RHICmdList,FUploadingVirtualTexture * VTexture,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint32 vAddress,EVTRequestPagePriority Priority)
```

AST · строки 65–140

```
67 Вызывает SCOPE_CYCLE_COUNTER(STAT_VTP_RequestTile)
69 Объявляет — const FVirtualTextureBuiltData* VTData = VTexture->GetVTData();
70 Объявляет — const uint32 TileOffset = VTData->GetTileOffset(vLevel, vAddress, 0);
71 Если (TileOffset == ~0u)
73   Вызывает UE_LOGF(LogConsoleResponse, Verbose, "vAddr %i@%i has an invalid tile (-1).", vAddress, vLevel)
75   Возвращает EVTRequestPageStatus::Invalid
78 Объявляет — const int32 ChunkIndex = VTData->GetChunkIndex(vLevel);
79 Вызывает check(ChunkIndex >= 0)
82 Объявляет — const FVTTranscodeKey TranscodeKey = FVirtualTextureTranscodeCache::GetKey(ProducerHandle, LayerMask, vLevel, vAddress);
83 Объявляет — const FVTTranscodeTileHandleAndStatus TranscodeTaskResult = TranscodeCache.FindTask(TranscodeKey);
84 Если (TranscodeTaskResult.Handle.IsValid())
86   Объявляет — const EVTRequestPageStatus Status = TranscodeTaskResult.IsComplete ? EVTRequestPageStatus::Available : EVTRequestPageStatus::Pending;
87   Возвращает FVTRequestPageResult(Status, TranscodeTaskResult.Handle.PackedData)
92 Если (!UploadCache.IsInMemoryBudget() && Priority != EVTRequestPagePriority::High)
94   Вызывает INC_DWORD_STAT(STAT_VTP_NumTranscodeDropped)
95   Возвращает EVTRequestPageStatus::Saturated
98 Объявляет — FGraphEventArray GraphCompletionEvents;
99 Объявляет — const FVTCodecAndStatus CodecResult = VTexture->GetCodecForChunk(GraphCompletionEvents, ChunkIndex, Priority);
100 Если (!VTRequestPageStatus_HasData(CodecResult.Status))
103   Возвращает CodecResult.Status
106 Объявляет — uint32 MinLayerIndex = ~0u;
107 Объявляет — uint32 MaxLayerIndex = 0u;
108 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < VTData->GetNumLayers(); ++LayerIndex)
110   Если (LayerMask & (1u << LayerIndex))
112     Записывает в MinLayerIndex значение FMath::Min(MinLayerIndex, LayerIndex)
113     Записывает в MaxLayerIndex значение LayerIndex
118 Объявляет — const uint32 OffsetStart = VTData->GetTileOffset(vLevel, vAddress, MinLayerIndex);
119 Объявляет — const uint32 OffsetEnd = VTData->GetTileOffset(vLevel, vAddress, MaxLayerIndex + 1u);
120 Объявляет — const uint32 RequestSize = OffsetEnd - OffsetStart;
122 Объявляет — const FVTDataAndStatus TileDataResult = VTexture->ReadData(GraphCompletionEvents, ChunkIndex, OffsetStart, RequestSize, Priority);
123 Если (!VTRequestPageStatus_HasData(TileDataResult.Status))
125   Возвращает TileDataResult.Status
127 Вызывает check(TileDataResult.Data)
129 Объявляет — FVTTranscodeParams TranscodeParams;
130 Записывает в TranscodeParams.Data значение TileDataResult.Data
131 Записывает в TranscodeParams.VTData значение VTData
132 Записывает в TranscodeParams.ChunkIndex значение ChunkIndex
133 Записывает в TranscodeParams.vAddress значение vAddress
134 Записывает в TranscodeParams.vLevel значение vLevel
135 Записывает в TranscodeParams.LayerMask значение LayerMask
136 Записывает в TranscodeParams.Codec значение CodecResult.Codec
137 Записывает в TranscodeParams.Name значение VTexture->GetName()
138 Объявляет — const FVTTranscodeTileHandle TranscodeHandle = TranscodeCache.SubmitTask(RHICmdList, UploadCache, TranscodeKey, ProducerHandle, TranscodeParams, &GraphCompletionEvents);
139 Возвращает FVTRequestPageResult(EVTRequestPageStatus::Pending, TranscodeHandle.PackedData)
```

<a id="sym-1360054"></a>

## FVirtualTextureChunkStreamingManager::ProduceTile

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.cpp, строка 142 · function

```
IVirtualTextureFinalizer * FVirtualTextureChunkStreamingManager::ProduceTile(FRHICommandListBase & RHICmdList,uint32 SkipBorderSize,uint8 NumLayers,uint8 LayerMask,uint64 RequestHandle,const FVTProduceTargetLayer * TargetLayers)
```

AST · строки 142–157

```
144 Вызывает SCOPE_CYCLE_COUNTER(STAT_VTP_ProduceTile)
146 Объявляет — const FVTUploadTileHandle* StageTileHandles = TranscodeCache.AcquireTaskResult(FVTTranscodeTileHandle(RequestHandle));
147 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < NumLayers; ++LayerIndex)
149   Если (LayerMask & (1u << LayerIndex))
151     Объявляет — const FVTProduceTargetLayer& Target = TargetLayers[LayerIndex];
152     Вызывает UploadCache.SubmitTile(RHICmdList, StageTileHandles[LayerIndex], Target, SkipBorderSize)
156 Возвращает &UploadCache
```

<a id="sym-1360055"></a>

## FVirtualTextureChunkStreamingManager::GatherProducePageDataTasks

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.cpp, строка 159 · function

```
void FVirtualTextureChunkStreamingManager::GatherProducePageDataTasks(FVirtualTextureProducerHandle const & ProducerHandle,FGraphEventArray & InOutTasks) const
```

Передаёт управление TranscodeCache.GatherProducePageDataTasks с аргументами ProducerHandle, InOutTasks. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает TranscodeCache.GatherProducePageDataTasks(ProducerHandle, InOutTasks)
```

<a id="sym-1360056"></a>

## FVirtualTextureChunkStreamingManager::GatherProducePageDataTasks

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.cpp, строка 164 · function

```
void FVirtualTextureChunkStreamingManager::GatherProducePageDataTasks(uint64 RequestHandle,FGraphEventArray & InOutTasks) const
```

AST · строки 164–171

```
166 Объявляет — FGraphEventRef Event = TranscodeCache.GetTaskEvent(FVTTranscodeTileHandle(RequestHandle));
167 Если (Event)
169   Вызывает InOutTasks.Emplace(MoveTemp(Event))
```

<a id="sym-1360057"></a>

## FVirtualTextureChunkStreamingManager::FVirtualTextureChunkStreamingManager

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.h, строка 37 · prototype

```
FVirtualTextureChunkStreamingManager::FVirtualTextureChunkStreamingManager()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360047)

<a id="sym-1360058"></a>

## FVirtualTextureChunkStreamingManager::~FVirtualTextureChunkStreamingManager

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.h, строка 38 · prototype

```
FVirtualTextureChunkStreamingManager::~FVirtualTextureChunkStreamingManager()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360048)

<a id="sym-1360059"></a>

## FVirtualTextureChunkStreamingManager::UpdateResourceStreaming

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.h, строка 41 · prototype

```
void FVirtualTextureChunkStreamingManager::UpdateResourceStreaming(float DeltaTime,bool bProcessEverything=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360049)

Комментарий исходника

```
IStreamingManager interface
```

<a id="sym-1360060"></a>

## FVirtualTextureChunkStreamingManager::BlockTillAllRequestsFinished

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.h, строка 42 · prototype

```
int32 FVirtualTextureChunkStreamingManager::BlockTillAllRequestsFinished(float TimeLimit=0.0f,bool bLogResults=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360051)

<a id="sym-1360061"></a>

## FVirtualTextureChunkStreamingManager::CancelForcedResources

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.h, строка 43 · prototype

```
void FVirtualTextureChunkStreamingManager::CancelForcedResources()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360052)

<a id="sym-1360062"></a>

## FVirtualTextureChunkStreamingManager::NotifyLevelChange

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.h, строка 44 · function

```
void FVirtualTextureChunkStreamingManager::NotifyLevelChange()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1360063"></a>

## FVirtualTextureChunkStreamingManager::SetDisregardWorldResourcesForFrames

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.h, строка 45 · function

```
void FVirtualTextureChunkStreamingManager::SetDisregardWorldResourcesForFrames(int32 NumFrames)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1360064"></a>

## FVirtualTextureChunkStreamingManager::AddLevel

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.h, строка 46 · function

```
void FVirtualTextureChunkStreamingManager::AddLevel(class ULevel * Level)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1360065"></a>

## FVirtualTextureChunkStreamingManager::RemoveLevel

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.h, строка 47 · function

```
void FVirtualTextureChunkStreamingManager::RemoveLevel(class ULevel * Level)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1360066"></a>

## FVirtualTextureChunkStreamingManager::NotifyLevelOffset

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.h, строка 48 · function

```
void FVirtualTextureChunkStreamingManager::NotifyLevelOffset(class ULevel * Level,const FVector & Offset)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1360067"></a>

## FVirtualTextureChunkStreamingManager::RequestTile

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.h, строка 51 · prototype

```
FVTRequestPageResult FVirtualTextureChunkStreamingManager::RequestTile(FRHICommandListBase & RHICmdList,FUploadingVirtualTexture * VTexture,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint32 vAddress,EVTRequestPagePriority Priority)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360053)

<a id="sym-1360068"></a>

## FVirtualTextureChunkStreamingManager::ProduceTile

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.h, строка 52 · prototype

```
IVirtualTextureFinalizer * FVirtualTextureChunkStreamingManager::ProduceTile(FRHICommandListBase & RHICmdList,uint32 SkipBorderSize,uint8 NumLayers,uint8 LayerMask,uint64 RequestHandle,const FVTProduceTargetLayer * TargetLayers)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360054)

<a id="sym-1360069"></a>

## FVirtualTextureChunkStreamingManager::GatherProducePageDataTasks

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.h, строка 53 · prototype

```
void FVirtualTextureChunkStreamingManager::GatherProducePageDataTasks(FVirtualTextureProducerHandle const & ProducerHandle,FGraphEventArray & InOutTasks) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360055)

<a id="sym-1360070"></a>

## FVirtualTextureChunkStreamingManager::GatherProducePageDataTasks

Source/Runtime/Engine/Private/VT/VirtualTextureChunkManager.h, строка 54 · prototype

```
void FVirtualTextureChunkStreamingManager::GatherProducePageDataTasks(uint64 RequestHandle,FGraphEventArray & InOutTasks) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360056)

<a id="sym-1360071"></a>

## FPixelDataRectangle::FPixelDataRectangle

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 44 · function

```
FPixelDataRectangle::FPixelDataRectangle(ETextureSourceFormat SetFormat,int32 SetWidth,int32 SetHeight,uint8 * SetData)
```

AST · строки 44–49

```
44 Инициализирует — : Format(SetFormat), Width(SetWidth), Height(SetHeight), Data(SetData)
49 Пустое тело функции.
```

<a id="sym-1360072"></a>

## FPixelDataRectangle::CopyRectangle

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 55 · function

```
void FPixelDataRectangle::CopyRectangle(int32 DestX,int32 DestY,FPixelDataRectangle & Source,int32 SourceX,int32 SourceY,int32 RectWidth,int32 RectHeight)
```

AST · строки 55–97

```
57 Вызывает checkf(Format == Source.Format, TEXT("Formats need to match"))
58 Вызывает checkf(DestX >= 0 && DestX < Width, TEXT("Destination location out of bounds"))
59 Вызывает checkf(DestY >= 0 && DestY < Height, TEXT("Destination location out of bounds"))
61 Объявляет — int64 PixelSize = FTextureSource::GetBytesPerPixel(Source.Format);
62 Объявляет — int64 SrcScanlineSize = Source.Width * PixelSize;
63 Объявляет — int64 DstScanlineSize = Width * PixelSize;
66 Если (SourceX < 0)
68   Записывает в DestX значение DestX - SourceX
69   Записывает в RectWidth значение RectWidth + SourceX
70   Записывает в SourceX значение 0
74 Если (SourceY < 0)
76   Записывает в DestY значение DestY - SourceY
77   Записывает в RectHeight значение RectHeight + SourceY
78   Записывает в SourceY значение 0
82 Объявляет — int32 ClampedWidth = FMath::Max(FMath::Min(RectWidth, Source.Width - SourceX),0);
83 Объявляет — int32 ClampedHeight = FMath::Max(FMath::Min(RectHeight, Source.Height - SourceY),0);
84 Объявляет — int32 ClampedScanlineSize = ClampedWidth * PixelSize;
88 Объявляет — uint8 *DstScanline = Data + DestX * PixelSize + DestY * DstScanlineSize;
89 Объявляет — const uint8 *SrcScanline = Source.Data + SourceX * PixelSize + SourceY * SrcScanlineSize;
91 Цикл — for (int Y = 0; Y < ClampedHeight; Y++)
93   Вызывает FMemory::Memcpy(DstScanline, SrcScanline, ClampedScanlineSize)
94   Обновляет DstScanline операцией += с DstScanlineSize
95   Обновляет SrcScanline операцией += с SrcScanlineSize
```

<a id="sym-1360073"></a>

## FPixelDataRectangle::ApplyBorderMode

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 99 · function

```
int32 FPixelDataRectangle::ApplyBorderMode(int32 x,int32 Width,TextureAddress Mode)
```

AST · строки 99–121

```
101 Выбор ветви — switch (Mode)
103   Ветка TA_Wrap
106     Объявляет — int x_Wrap = x % Width;
107     Возвращает x_Wrap + ((x_Wrap < 0) ? Width : 0)
109   Ветка TA_Clamp
110     Возвращает FMath::Max(FMath::Min(x, Width-1), 0)
111   Ветка TA_Mirror
113     Объявляет — int32 DoubleWidth = Width + Width;
114     Объявляет — int32 DoubleWrap = x % DoubleWidth;
115     Обновляет DoubleWrap операцией += с ((DoubleWrap < 0) ? DoubleWidth : 0)
116     Возвращает (DoubleWrap < Width) ? DoubleWrap : ((Width-1) - (DoubleWrap - Width))
119 Вызывает check(0)
120 Возвращает x
```

<a id="sym-1360074"></a>

## FPixelDataRectangle::CopyRectangleBordered

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 127 · function

```
void FPixelDataRectangle::CopyRectangleBordered(int32 DestX,int32 DestY,FPixelDataRectangle & Source,int32 SourceX,int32 SourceY,int32 RectWidth,int32 RectHeight,TextureAddress BorderX,TextureAddress BorderY)
```

AST · строки 127–190

```
129 Вызывает checkf(Format == Source.Format, TEXT("Formats need to match"))
130 Вызывает checkf(DestX >= 0 && DestX < Width, TEXT("Destination location out of bounds"))
131 Вызывает checkf(DestY >= 0 && DestY < Height, TEXT("Destination location out of bounds"))
134 Вызывает CopyRectangle(DestX, DestY, Source, SourceX, SourceY, RectWidth, RectHeight)
136 Объявляет — int64 pixelSize = FTextureSource::GetBytesPerPixel(Format);
139 Если (SourceX < 0 || SourceY < 0 || SourceX + RectWidth > Source.Width || SourceY + RectHeight > Source.Height)
145   Цикл — for (int32 y = SourceY; y < 0; y++)
147     Цикл — for (int32 x = SourceX; x < SourceX + RectWidth; x++)
149       Объявляет — int32 xb = ApplyBorderMode(x, Source.Width, BorderX);
150       Объявляет — int32 yb = ApplyBorderMode(y, Source.Height, BorderY);
151       Вызывает SetPixel(x - SourceX + DestX, y - SourceY + DestY, Source.GetPixel(xb, yb, pixelSize), pixelSize)
156   Цикл — for (int32 y = Source.Height; y < SourceY + RectHeight; y++)
158     Цикл — for (int32 x = SourceX; x < SourceX + RectWidth; x++)
160       Объявляет — int32 xb = ApplyBorderMode(x, Source.Width, BorderX);
161       Объявляет — int32 yb = ApplyBorderMode(y, Source.Height, BorderY);
162       Вызывает SetPixel(x - SourceX + DestX, y - SourceY + DestY, Source.GetPixel(xb, yb, pixelSize), pixelSize)
167   Цикл — for (int32 x = SourceX; x < 0; x++)
170     Цикл — for (int32 y = FMath::Max(0, SourceY); y < FMath::Min(SourceY + RectHeight, Source.Height); y++)
172       Объявляет — int32 xb = ApplyBorderMode(x, Source.Width, BorderX);
173       Объявляет — int32 yb = ApplyBorderMode(y, Source.Height, BorderY);
174       Вызывает SetPixel(x - SourceX + DestX, y - SourceY + DestY, Source.GetPixel(xb, yb, pixelSize), pixelSize)
179   Цикл — for (int32 x = Source.Width; x < SourceX + RectWidth; x++)
182     Цикл — for (int32 y = FMath::Max(0, SourceY); y < FMath::Min(SourceY + RectHeight, Source.Height); y++)
184       Объявляет — int32 xb = ApplyBorderMode(x, Source.Width, BorderX);
185       Объявляет — int32 yb = ApplyBorderMode(y, Source.Height, BorderY);
186       Вызывает SetPixel(x - SourceX + DestX, y - SourceY + DestY, Source.GetPixel(xb, yb, pixelSize), pixelSize)
```

<a id="sym-1360075"></a>

## FPixelDataRectangle::Clear

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 192 · function

```
void FPixelDataRectangle::Clear()
```

AST · строки 192–195

```
194 Вызывает FMemory::Memzero(Data, FTextureSource::GetBytesPerPixel(Format) * Width * Height)
```

<a id="sym-1360076"></a>

## FPixelDataRectangle::SetPixel

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 197 · function

```
void FPixelDataRectangle::SetPixel(int32 x,int32 y,void * Value,int64 PixelSize)
```

AST · строки 197–201

```
199 Объявляет — void *DestPixelData = GetPixel(x, y, PixelSize);
200 Вызывает FMemory::Memcpy(DestPixelData, Value, PixelSize)
```

<a id="sym-1360077"></a>

## FPixelDataRectangle::GetPixel

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 203 · function

```
void * FPixelDataRectangle::GetPixel(int32 x,int32 y,int64 PixelSize) const
```

AST · строки 203–210

```
205 Вызывает check(x >= 0)
206 Вызывает check(y >= 0)
207 Вызывает check(x < Width)
208 Вызывает check(y < Height)
209 Возвращает Data + (((y * Width) + x) * PixelSize)
```

<a id="sym-1360078"></a>

## FPixelDataRectangle::GetImageView

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 213 · function

```
FImageView FPixelDataRectangle::GetImageView() const
```

AST · строки 213–217

```
215 Объявляет — ERawImageFormat::Type RawFormat = FImageCoreUtils::ConvertToRawImageFormat(Format);
216 Возвращает FImageView(Data,Width,Height,RawFormat)
```

<a id="sym-1360079"></a>

## FPixelDataRectangle::Save

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 219 · function

```
void FPixelDataRectangle::Save(FString BaseFileName,IImageWrapperModule * ImageWrapperModule)
```

AST · строки 219–227

```
221 Объявляет — FImageView Image = GetImageView();
223 Если ( ! FImageUtils::SaveImageAutoFormat(*BaseFileName,Image) )
225   Вызывает UE_LOGF(LogVirtualTexturing,Warning,"Couldn't save to : %ls",*BaseFileName)
```

<a id="sym-1360080"></a>

## FVirtualTextureDataBuilder::FVirtualTextureDataBuilder

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 234 · function

```
FVirtualTextureDataBuilder::FVirtualTextureDataBuilder(FVirtualTextureBuiltData & SetOutData,const FString & InDebugTexturePathName,ITextureCompressorModule * InCompressor,IImageWrapperModule * InImageWrapper)
```

AST · строки 234–240

```
235 Инициализирует — : OutData(SetOutData) , DebugTexturePathName(InDebugTexturePathName)
238 Записывает в Compressor значение InCompressor ? InCompressor : &FModuleManager::LoadModuleChecked<ITextureCompressorModule>(TEXTURE_COMPRESSOR_MODULENAME)
239 Записывает в ImageWrapper значение InImageWrapper ? InImageWrapper : &FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"))
```

<a id="sym-1360081"></a>

## FVirtualTextureDataBuilder::~FVirtualTextureDataBuilder

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 242 · function

```
FVirtualTextureDataBuilder::~FVirtualTextureDataBuilder()
```

AST · строки 242–244

```
243 Пустое тело функции.
```

<a id="sym-1360082"></a>

## FVirtualTextureBuilderDerivedInfo::InitializeFromBuildSettings

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 246 · function

```
bool FVirtualTextureBuilderDerivedInfo::InitializeFromBuildSettings(const FTextureSourceData & InSourceData,const FTextureBuildSettings * InSettingsPerLayer)
```

AST · строки 246–389

```
248 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.VT.Initialize)
250 Объявляет — const int32 NumLayers = InSourceData.Layers.Num();
251 Вызывает checkf(NumLayers <= (int32)VIRTUALTEXTURE_DATA_MAXLAYERS, TEXT("The maximum amount of layers is exceeded."))
252 Вызывает checkf(NumLayers > 0, TEXT("No layers to build."))
254 Объявляет — const FTextureBuildSettings& BuildSettingsLayer0 = InSettingsPerLayer[0];
255 Объявляет — const int32 TileSize = BuildSettingsLayer0.VirtualTextureTileSize;
257 Если (BuildSettingsLayer0.PowerOfTwoMode == ETexturePowerOfTwoSetting::ResizeToSpecificResolution)
260   Если ((BuildSettingsLayer0.ResizeDuringBuildX && BuildSettingsLayer0.ResizeDuringBuildX < TileSize) || (BuildSettingsLayer0.ResizeDuringBuildY && BuildSettingsLayer0.ResizeDuringBuildY < TileSize))
265     Вызывает UE_LOGF(LogVirtualTexturing, Warning, "InitializeFromBuildSettings failed : Explicit resize to smaller than tile size (%d) not supported (%d x %d) [%ls]", TileSize, BuildSettingsLayer0.ResizeDuringBuildX, BuildSettingsLayer0.ResizeDuringBuildY, *InSourceData.TextureFullName)
268     Возвращает false
271   Перебор — for (const auto& SourceBlock : InSourceData.Blocks)
274     Если (!FMath::IsPowerOfTwo(SourceBlock.SizeX) || !FMath::IsPowerOfTwo(SourceBlock.SizeY) || SourceBlock.SizeX < TileSize || SourceBlock.SizeY < TileSize)
277       Если (BuildSettingsLayer0.ResizeDuringBuildX == 0 || BuildSettingsLayer0.ResizeDuringBuildY == 0)
279         Вызывает UE_LOGF(LogVirtualTexturing, Warning, "InitializeFromBuildSettings failed : Both resized width and height (%d x %d) must be set if any block is smaller than tile size (%d) [%ls]", BuildSettingsLayer0.ResizeDuringBuildX, BuildSettingsLayer0.ResizeDuringBuildY, TileSize, *InSourceData.TextureFullName)
281         Возвращает false
287 Объявляет — int32 BlockSizeZ;
288 Вызывает UE::TextureBuildUtilities::GetPowerOfTwoTargetTextureSize( InSourceData.BlockSizeX, InSourceData.BlockSizeY, 1, false, (ETexturePowerOfTwoSetting::Type)BuildSettingsLayer0.PowerOfTwoMode, BuildSettingsLayer0.ResizeDuringBuildX, BuildSettingsLayer0.ResizeDuringBuildY, BlockSizeX, BlockSizeY, BlockSizeZ)
295 Вызывает check(InSettingsPerLayer[0].MaxTextureResolution >= (uint32)TileSize)
299 Объявляет — const uint32 ClampBlockSize = InSettingsPerLayer[0].MaxTextureResolution;
300 Если (FMath::Max<uint32>(BlockSizeX, BlockSizeY) > ClampBlockSize)
302   Объявляет — const int32 ClampedBlockSizeX = BlockSizeX >= BlockSizeY ? ClampBlockSize : FMath::Max(ClampBlockSize * BlockSizeX / BlockSizeY, 1u);
303   Объявляет — const int32 ClampedBlockSizeY = BlockSizeY >= BlockSizeX ? ClampBlockSize : FMath::Max(ClampBlockSize * BlockSizeY / BlockSizeX, 1u);
304   Записывает в BlockSizeX значение ClampedBlockSizeX
305   Записывает в BlockSizeY значение ClampedBlockSizeY
309 Если ( ! FMath::IsPowerOfTwo(BlockSizeX) || ! FMath::IsPowerOfTwo(BlockSizeY) )
311   Вызывает UE_LOGF(LogVirtualTexturing,Warning,"InitializeFromBuildSettings failed : Block dimensions not power of 2 (%d x %d) [%ls]", BlockSizeX,BlockSizeY,*InSourceData.TextureFullName)
314   Возвращает false
318 Записывает в BlockSizeScaleX значение 1
319 Записывает в BlockSizeScaleY значение 1
320 Цикл с условием — while (BlockSizeX < TileSize)
320   Обновляет BlockSizeX операцией *= с 2
320   Обновляет BlockSizeScaleX операцией *= с 2
321 Цикл с условием — while (BlockSizeY < TileSize)
321   Обновляет BlockSizeY операцией *= с 2
321   Обновляет BlockSizeScaleY операцией *= с 2
323 Записывает в SizeInBlocksX значение InSourceData.SizeInBlocksX
324 Записывает в SizeInBlocksY значение InSourceData.SizeInBlocksY
326 Объявляет — const int64 FullSizeX = (int64)BlockSizeX * SizeInBlocksX;
327 Объявляет — const int64 FullSizeY = (int64)BlockSizeY * SizeInBlocksY;
331 Объявляет — const int64 WidthInTiles = FullSizeX / TileSize;
332 Объявляет — const int64 HeightInTiles = FullSizeY / TileSize;
333 Объявляет — const uint64 MaxSizeInTiles = FMath::Max(WidthInTiles, HeightInTiles);
334 Объявляет — const int64 vLogMaxSize = FMath::CeilLogTwo64(MaxSizeInTiles);
335 Если (vLogMaxSize > VIRTUALTEXTURE_LOG2_MAX_PAGETABLE_SIZE)
339   Вызывает UE_LOGF(LogVirtualTexturing, Warning, "InitializeFromBuildSettings failed: VT dimensions (%lld x %lld) are too large - too many tiles (%lld x %lld) [%ls]", FullSizeX, FullSizeY, WidthInTiles, HeightInTiles, *InSourceData.TextureFullName)
344   Возвращает false
351 Объявляет — const int64 VTCanvasMaxDimension = TileSize * 65536;
352 Если (FullSizeX > VTCanvasMaxDimension || FullSizeY > VTCanvasMaxDimension )
354   Вызывает UE_LOGF(LogVirtualTexturing,Warning,"InitializeFromBuildSettings failed : dimensions exceed VTCanvasMaxDimension " "(%d x %d = %lld) (%d x %d = %lld) [%ls]", BlockSizeX,SizeInBlocksX,FullSizeX, BlockSizeY,SizeInBlocksY,FullSizeY, *InSourceData.TextureFullName)
360   Возвращает false
363 Записывает в SizeX значение (int32)FullSizeX
364 Записывает в SizeY значение (int32)FullSizeY
371 Объявляет — int64 NumBlocks = InSourceData.Blocks.Num();
372 Объявляет — int64 TotalPixels = (int64) BlockSizeX * BlockSizeY * NumBlocks;
373 Если ( TotalPixels > (1ULL<<32) )
375   Вызывает UE_LOGF(LogVirtualTexturing,Warning,"InitializeFromBuildSettings failed : total pixel count over 4G " "(%d x %d = %lld) [%ls]", SizeX,SizeY,(int64)SizeX * SizeY, *InSourceData.TextureFullName)
380   Возвращает false
383 Объявляет — const uint32 Size = FMath::Max(SizeX, SizeY);
386 Записывает в NumMips значение FMath::FloorLog2(Size) + 1
388 Возвращает true
```

<a id="sym-1360083"></a>

## FVirtualTextureDataBuilder::Build

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 391 · function

```
bool FVirtualTextureDataBuilder::Build(FTextureSourceData & InSourceData,FTextureSourceData & InCompositeSourceData,const FTextureBuildSettings * InSettingsPerLayer,bool bAllowAsync)
```

AST · строки 391–519

```
393 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.VT.Build)
395 Объявляет — const int32 NumBlocks = InSourceData.Blocks.Num();
397 Объявляет — const int32 NumLayers = InSourceData.Layers.Num();
398 Вызывает checkf(NumLayers <= (int32)VIRTUALTEXTURE_DATA_MAXLAYERS, TEXT("The maximum amount of layers is exceeded."))
399 Вызывает checkf(NumLayers > 0, TEXT("No layers to build."))
401 Вызывает SettingsPerLayer.AddUninitialized(NumLayers)
402 Вызывает FMemory::Memcpy(&SettingsPerLayer[0], InSettingsPerLayer, sizeof(FTextureBuildSettings) * NumLayers)
403 Объявляет — const FTextureBuildSettings& BuildSettingsLayer0 = SettingsPerLayer[0];
404 Объявляет — const int32 TileSize = BuildSettingsLayer0.VirtualTextureTileSize;
406 Если ( ! DerivedInfo.InitializeFromBuildSettings(InSourceData, InSettingsPerLayer) )
408   Возвращает false
414 Записывает в OutData.TileBorderSize значение BuildSettingsLayer0.VirtualTextureBorderSize
415 Записывает в OutData.TileSize значение TileSize
416 Записывает в OutData.NumLayers значение NumLayers
417 Записывает в OutData.Width значение DerivedInfo.SizeX
418 Записывает в OutData.Height значение DerivedInfo.SizeY
419 Записывает в OutData.WidthInBlocks значение InSourceData.SizeInBlocksX
420 Записывает в OutData.HeightInBlocks значение InSourceData.SizeInBlocksY
422 Вызывает OutData.TileDataOffsetPerLayer.Empty()
423 Вызывает OutData.ChunkIndexPerMip.Empty()
424 Вызывает OutData.BaseOffsetPerMip.Empty()
425 Вызывает OutData.TileOffsetData.Empty()
427 Вызывает OutData.TileIndexPerChunk.Empty()
428 Вызывает OutData.TileIndexPerMip.Empty()
429 Вызывает OutData.TileOffsetInChunk.Empty()
431 Вызывает OutData.Chunks.Empty()
432 Записывает в OutData.NumMips значение DerivedInfo.NumMips
435 Записывает в bAllowAsync значение bAllowAsync && CVarVTParallelTileCompression.GetValueOnAnyThread()
437 Вызывает LayerPayload.SetNum(NumLayers)
440 Объявляет — FScopedSlowTask BuildTask(NumLayers * NumBlocks);
444 Цикл — for (int32 LayerIndex = 0; LayerIndex < NumLayers; ++LayerIndex)
446   Объявляет — const FTextureBuildSettings& BuildSettingsForLayer = SettingsPerLayer[LayerIndex];
447   Объявляет — FVirtualTextureSourceLayerData LayerData;
450   Записывает в LayerData.ImageFormat значение UE::TextureBuildUtilities::GetVirtualTextureBuildIntermediateFormat(BuildSettingsForLayer)
451   Записывает в LayerData.GammaSpace значение BuildSettingsForLayer.GetDestGammaSpace()
454   Если (!ERawImageFormat::GetFormatNeedsGammaSpace(LayerData.ImageFormat))
456     Записывает в LayerData.GammaSpace значение EGammaSpace::Linear
459   Записывает в LayerData.FormatName значение FImageCoreUtils::ConvertToUncompressedTextureFormatName(LayerData.ImageFormat)
460   Записывает в LayerData.PixelFormat значение FImageCoreUtils::GetPixelFormatForRawImageFormat(LayerData.ImageFormat)
461   Записывает в LayerData.SourceFormat значение FImageCoreUtils::ConvertToTextureSourceFormat(LayerData.ImageFormat)
466   Записывает в LayerData.TextureFormatName значение UE::TextureBuildUtilities::TextureFormatRemovePlatformPrefixFromName(BuildSettingsForLayer.TextureFormatName)
468   Если ( BuildSettingsForLayer.bKnowAlphaTransparency )
471     Записывает в LayerData.bHasAlpha значение BuildSettingsForLayer.bHasTransparentAlpha
473   Иначе
473     Если ( BuildSettingsForLayer.bForceNoAlphaChannel )
475       Записывает в LayerData.bHasAlpha значение false
477     Иначе
477       Если ( BuildSettingsForLayer.bForceAlphaChannel )
479         Записывает в LayerData.bHasAlpha значение true
481       Иначе
487         Цикл — for (int32 BlockIndex = 0; BlockIndex < NumBlocks; ++BlockIndex)
489           Объявляет — const TArray<FImage>& SourceMips = InSourceData.Blocks[BlockIndex].MipsPerLayer[LayerIndex];
490           Если (!SourceMips.IsEmpty())
492             Записывает в LayerData.bHasAlpha значение FImageCore::DetectAlphaChannel(SourceMips[0])
493             Если (LayerData.bHasAlpha)
495               Выходит из ближайшего цикла или switch — break;
502   Вызывает BuildLayerBlocks(BuildTask, LayerIndex, LayerData, InSourceData, InCompositeSourceData, bAllowAsync)
506 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
508   Возвращает false
513 Объявляет — bool ok = BuildChunks();
516 Вызывает LayerPayload.Empty()
518 Возвращает ok
```

<a id="sym-1360084"></a>

## FVirtualTextureDataBuilder::BuildChunks

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 521 · function

```
bool FVirtualTextureDataBuilder::BuildChunks()
```

AST · строки 521–691

```
523 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.VT.BuildChunks)
525 Объявляет — static const uint32 MinSizePerChunk = 1024u;
526 Объявляет — const uint32 NumLayers = LayerPayload.Num();
527 Объявляет — const int32 TileSize = SettingsPerLayer[0].VirtualTextureTileSize;
528 Объявляет — const uint32 MinSizePerChunkInTiles = FMath::DivideAndRoundUp<uint32>(MinSizePerChunk, TileSize);
529 Объявляет — const uint32 MinTilesPerChunk = MinSizePerChunkInTiles * MinSizePerChunkInTiles;
530 Объявляет — const int32 BlockSizeInTilesX = FMath::DivideAndRoundUp(DerivedInfo.BlockSizeX, TileSize);
531 Объявляет — const int32 BlockSizeInTilesY = FMath::DivideAndRoundUp(DerivedInfo.BlockSizeY, TileSize);
533 Объявляет — uint32 MipWidthInTiles = FMath::DivideAndRoundUp(DerivedInfo.SizeX, TileSize);
534 Объявляет — uint32 MipHeightInTiles = FMath::DivideAndRoundUp(DerivedInfo.SizeY, TileSize);
535 Объявляет — int64 NumTiles64 = 0;
537 Вызывает check(MipWidthInTiles <= (1<<16))
538 Вызывает check(MipHeightInTiles <= (1<<16))
540 Цикл — for (uint32 Mip = 0; Mip < OutData.NumMips; ++Mip)
542   Объявляет — const uint32 MaxTileInMip = FMath::MortonCode2(MipWidthInTiles - 1) | (FMath::MortonCode2(MipHeightInTiles - 1) << 1);
543   Обновляет NumTiles64 операцией += с (MaxTileInMip + 1u)
544   Записывает в MipWidthInTiles значение FMath::DivideAndRoundUp(MipWidthInTiles, 2u)
545   Записывает в MipHeightInTiles значение FMath::DivideAndRoundUp(MipHeightInTiles, 2u)
548 Если ( NumTiles64 > INT32_MAX )
550   Возвращает false
553 Объявляет — uint32 NumTiles = (uint32)NumTiles64;
554 Объявляет — FScopedSlowTask BuildTask(NumTiles);
556 Объявляет — TArray<FVTSourceTileEntry> TilesInChunk;
557 Вызывает TilesInChunk.Reserve(NumTiles)
563 Объявляет — uint32 TileIndex = 0u;
564 Объявляет — bool bInFinalChunk = false;
566 Вызывает OutData.ChunkIndexPerMip.Reserve(OutData.NumMips)
567 Вызывает OutData.BaseOffsetPerMip.Init(~0u, OutData.NumMips)
568 Вызывает OutData.TileOffsetData.Reserve(OutData.NumMips)
570 Вызывает OutData.TileOffsetInChunk.Init(~0u, NumTiles * NumLayers)
571 Вызывает OutData.TileIndexPerChunk.Reserve(OutData.NumMips + 1)
572 Вызывает OutData.TileIndexPerMip.Reserve(OutData.NumMips + 1)
574 Вызывает OutData.TileIndexPerChunk.Add(TileIndex)
576 Записывает в MipWidthInTiles значение FMath::DivideAndRoundUp(DerivedInfo.SizeX, TileSize)
577 Записывает в MipHeightInTiles значение FMath::DivideAndRoundUp(DerivedInfo.SizeY, TileSize)
578 Цикл — for (uint32 Mip = 0; Mip < OutData.NumMips; ++Mip)
580   Объявляет — FVirtualTextureTileOffsetData& OffsetData = OutData.TileOffsetData.AddDefaulted_GetRef();
581   Вызывает OffsetData.Init(MipWidthInTiles, MipHeightInTiles)
583   Вызывает OutData.ChunkIndexPerMip.Add(OutData.Chunks.Num())
584   Вызывает OutData.TileIndexPerMip.Add(TileIndex)
586   Объявляет — const int32 MipBlockSizeInTilesX = FMath::Max(BlockSizeInTilesX >> Mip, 1);
587   Объявляет — const int32 MipBlockSizeInTilesY = FMath::Max(BlockSizeInTilesY >> Mip, 1);
588   Объявляет — const uint32 MaxTileInMip = FMath::MortonCode2(MipWidthInTiles - 1) | (FMath::MortonCode2(MipHeightInTiles - 1) << 1);
590   Цикл — for (uint32 TileIndexInMip = 0u; TileIndexInMip <= MaxTileInMip; ++TileIndexInMip)
592     Вызывает BuildTask.EnterProgressFrame()
594     Объявляет — const uint32 TileX = FMath::ReverseMortonCode2(TileIndexInMip);
595     Объявляет — const uint32 TileY = FMath::ReverseMortonCode2(TileIndexInMip >> 1);
596     Если (TileX < MipWidthInTiles && TileY < MipHeightInTiles)
598       Объявляет — const int32 BlockX = TileX / MipBlockSizeInTilesX;
599       Объявляет — const int32 BlockY = TileY / MipBlockSizeInTilesY;
601       Объявляет — int32 BlockIndex = FindSourceBlockIndex(Mip, BlockX, BlockY);
602       Если (BlockIndex != INDEX_NONE)
604         Объявляет — FVTBlockPayload& Block = LayerPayload[0].Blocks[BlockIndex];
605         Объявляет — FVTSourceTileEntry* TileEntry = new(TilesInChunk) FVTSourceTileEntry;
606         Записывает в TileEntry->BlockIndex значение BlockIndex
607         Записывает в TileEntry->TileIndex значение TileIndex
608         Записывает в TileEntry->MipIndex значение Mip
609         Записывает в TileEntry->MipIndexInBlock значение Mip - Block.MipBias
610         Записывает в TileEntry->TileX значение TileX
611         Записывает в TileEntry->TileY значение TileY
612         Вызывает OffsetData.AddTile(TileIndexInMip)
615     Обновляет TileIndex операцией += с NumLayers
618   Вызывает OffsetData.Finalize()
620   Если (!bInFinalChunk && TilesInChunk.Num() >= (int32)MinTilesPerChunk)
622     Вызывает OutData.TileIndexPerChunk.Add(TileIndex)
623     Если ( ! BuildPagesForChunk(TilesInChunk) )
624       Возвращает false
625     Вызывает TilesInChunk.Reset()
627   Иначе
629     Записывает в bInFinalChunk значение true
632   Записывает в MipWidthInTiles значение FMath::DivideAndRoundUp(MipWidthInTiles, 2u)
633   Записывает в MipHeightInTiles значение FMath::DivideAndRoundUp(MipHeightInTiles, 2u)
636 Вызывает check(TileIndex == NumTiles * NumLayers)
637 Вызывает OutData.TileIndexPerChunk.Add(TileIndex)
638 Вызывает OutData.TileIndexPerMip.Add(TileIndex)
640 Если (TilesInChunk.Num() > 0)
642   Если ( ! BuildPagesForChunk(TilesInChunk) )
643     Возвращает false
646 Вызывает check(OutData.BaseOffsetPerMip.Num() == OutData.NumMips)
651 Объявляет — const bool bUseLegacyData = OutData.TileDataOffsetPerLayer.Num() != NumLayers;
652 Если (bUseLegacyData)
655   Вызывает OutData.TileOffsetData.Empty()
658   Цикл — for (int32 ChunkIndex = 0; ChunkIndex < OutData.Chunks.Num(); ++ChunkIndex)
660     Объявляет — uint32 CurrentOffset = OutData.Chunks[ChunkIndex].SizeInBytes;
661     Цикл — for (int32 TileIndex = OutData.TileIndexPerChunk[ChunkIndex + 1] - 1u; TileIndex >= (int32)OutData.TileIndexPerChunk[ChunkIndex]; --TileIndex)
663       Объявляет — const uint32 TileOffset = OutData.TileOffsetInChunk[TileIndex];
664       Если (TileOffset > CurrentOffset)
666         Вызывает check(TileOffset == ~0u)
667         Записывает в OutData.TileOffsetInChunk[TileIndex] значение CurrentOffset
669       Иначе
671         Записывает в CurrentOffset значение TileOffset
676   Цикл — for (int32 TileIndex = 0u; TileIndex < OutData.TileOffsetInChunk.Num(); ++TileIndex)
678     Объявляет — const uint32 TileOffset = OutData.TileOffsetInChunk[TileIndex];
679     Вызывает check(TileOffset != ~0u)
682 Иначе
685   Вызывает OutData.TileIndexPerChunk.Empty()
686   Вызывает OutData.TileIndexPerMip.Empty()
687   Вызывает OutData.TileOffsetInChunk.Empty()
690 Возвращает true
```

<a id="sym-1360085"></a>

## GetSafePixelFormatName

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 693 · function

```
const TCHAR * GetSafePixelFormatName(EPixelFormat Format)
```

AST · строки 693–703

```
695 Если (Format >= PF_MAX)
697   Возвращает TEXT("INVALID")
699 Иначе
701   Возвращает GPixelFormats[Format].Name
```

<a id="sym-1360086"></a>

## FVirtualTextureDataBuilder::BuildBlockTiles

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 705 · function

```
void FVirtualTextureDataBuilder::BuildBlockTiles(uint32 LayerIndex,uint32 BlockIndex,FVTBlockPayload & Block,const FVirtualTextureSourceLayerData & LayerData,bool bAllowAsync)
```

AST · строки 705–855

```
707 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.VT.BuildBlockTiles)
709 Объявляет — const FTextureBuildSettings& BuildSettingsLayer0 = SettingsPerLayer[0];
710 Объявляет — const FTextureBuildSettings& BuildSettingsForLayer = SettingsPerLayer[LayerIndex];
712 Объявляет — const int32 TileSize = BuildSettingsLayer0.VirtualTextureTileSize;
713 Объявляет — const int32 BorderSize = BuildSettingsLayer0.VirtualTextureBorderSize;
714 Объявляет — const int32 PhysicalTileSize = TileSize + BorderSize * 2;
716 Объявляет — FThreadSafeBool bCompressionError = false;
717 Объявляет — EPixelFormat CompressedFormat = PF_Unknown;
726 Объявляет — FTextureBuildSettings TBSettings;
727 Записывает в TBSettings.MaxTextureResolution значение FTextureBuildSettings::MaxTextureResolutionDefault
728 Записывает в TBSettings.TextureFormatName значение LayerData.TextureFormatName
729 Записывает в TBSettings.BaseTextureFormatName значение TBSettings.TextureFormatName
730 Записывает в TBSettings.bSRGB значение BuildSettingsForLayer.bSRGB
731 Записывает в TBSettings.bUseLegacyGamma значение BuildSettingsForLayer.bUseLegacyGamma
732 Записывает в TBSettings.MipGenSettings значение TMGS_NoMipmaps
737 Записывает в TBSettings.bForceAlphaChannel значение LayerData.bHasAlpha
738 Записывает в TBSettings.bForceNoAlphaChannel значение !LayerData.bHasAlpha
740 Записывает в TBSettings.bHDRSource значение BuildSettingsForLayer.bHDRSource
741 Записывает в TBSettings.bVirtualStreamable значение true
744 Записывает в TBSettings.LossyCompressionAmount значение BuildSettingsForLayer.LossyCompressionAmount
745 Записывает в TBSettings.CompressionQuality значение BuildSettingsForLayer.CompressionQuality
746 Записывает в TBSettings.OodleEncodeEffort значение BuildSettingsForLayer.OodleEncodeEffort
747 Записывает в TBSettings.OodleUniversalTiling значение BuildSettingsForLayer.OodleUniversalTiling
748 Записывает в TBSettings.bOodleUsesRDO значение BuildSettingsForLayer.bOodleUsesRDO
749 Записывает в TBSettings.OodleRDO значение BuildSettingsForLayer.OodleRDO
750 Записывает в TBSettings.bOodlePreserveExtremes значение BuildSettingsForLayer.bOodlePreserveExtremes
751 Записывает в TBSettings.OodleTextureSdkVersion значение BuildSettingsForLayer.OodleTextureSdkVersion
753 Записывает в TBSettings.bKnowAlphaTransparency значение BuildSettingsForLayer.bKnowAlphaTransparency
754 Записывает в TBSettings.bHasTransparentAlpha значение BuildSettingsForLayer.bHasTransparentAlpha
756 Вызывает check(TBSettings.GetDestGammaSpace() == BuildSettingsForLayer.GetDestGammaSpace())
759 Цикл — for (int32 MipIndex = 0; MipIndex < Block.NumMips; ++MipIndex)
761   Объявляет — int32 Mip = MipIndex + Block.MipBias;
762   Объявляет — const int32 MipBlockSizeX = FMath::Max(Block.SizeX >> MipIndex, 1);
763   Объявляет — const int32 MipBlockSizeY = FMath::Max(Block.SizeY >> MipIndex, 1);
764   Объявляет — const int32 MipBlockSizeInTilesX = FMath::DivideAndRoundUp(MipBlockSizeX, TileSize);
765   Объявляет — const int32 MipBlockSizeInTilesY = FMath::DivideAndRoundUp(MipBlockSizeY, TileSize);
766   Объявляет — const int32 NumTiles = MipBlockSizeInTilesY * MipBlockSizeInTilesX;
768   Если (MipIndex == 0)
770     Вызывает Block.Tiles.SetNum(NumTiles)
775   Объявляет — const bool bIsSingleThreaded = !bAllowAsync;
777   Объявляет — UE::Tasks::FCancellationToken* CancellationToken = UE::Tasks::FCancellationTokenScope::GetCurrentCancellationToken();
780   Вызывает ParallelFor(TEXT("Texture.VT.BuildTiles.PF"), NumTiles, 1, [&](int32 TileIndex) { if (CancellationToken && CancellationToken->IsCanceled()) { return; } int32 TileY = TileIndex / MipBlockSizeInTilesX; int32 TileX = TileIndex % MipBlockSizeInTilesX; Block.Tiles[TileIndex].Mips.SetNum(Block.NumMips); const FImage& SourceMip = Block.Mips[MipIndex]; check(SourceMip.Format == LayerData.ImageFormat); check(SourceMip.GammaSpace == LayerData.GammaSpace); FPixelDataRectangle SourceData(LayerData.SourceFormat, SourceMip.SizeX, SourceMip.SizeY, const_cast<uint8*>(SourceMip.RawData.GetData())); TArray<FImage> TileImages; FImage* TileImage = new(TileImages) FImage(PhysicalTileSize, PhysicalTileSize, LayerData.ImageFormat, LayerData.GammaSpace); FPixelDataRectangle TileData(LayerData.SourceFormat, PhysicalTileSize, PhysicalTileSize, TileImage->RawData.GetData()); TileData.Clear(); TileData.CopyRectangleBordered(0, 0, SourceData, TileX * TileSize - BorderSize, TileY * TileSize - BorderSize, PhysicalTileSize, PhysicalTileSize, (TextureAddress)BuildSettingsLayer0.VirtualAddressingModeX, (TextureAddress)BuildSettingsLayer0.VirtualAddressingModeY); #if SAVE_TILES { FString DebugName = FPaths::MakeValidFileName(*DebugTexturePathName, TEXT('_')); FString BasePath = FPaths::ProjectUserDir(); FString TileFileName = BasePath / FString::Format(TEXT("{0}_L{1}_B{2}_M{3}_X{4}_Y{5}.png"), TArray<FStringFormatArg>({ *DebugName, LayerIndex, BlockIndex, Mip, TileX, TileY })); TileData.Save(TileFileName, ImageWrapper); } #endif // SAVE_TILES // give each tile a unique DebugTexturePathName for DebugDump option : FString DebugTilePathName = FString::Printf(TEXT("%s_L%d_VT%04d_B%d_M%d_X%d_Y%d"), *DebugTexturePathName, LayerIndex, TileIndex, BlockIndex, Mip, TileX, TileY); TArray<FCompressedImage2D> CompressedMip; TArray<FImage> EmptyList; uint32 NumMipsInTail, ExtData; // this is the Build for Tiles to do the encode to GPU formats, with no processing bool bResult = Compressor->BuildTexture(TileImages, EmptyList, TBSettings, DebugTilePathName, CompressedMip, NumMipsInTail, ExtData, nullptr); if (CancellationToken && CancellationToken->IsCanceled()) { return; } if (!ensure(bResult)) { bCompressionError = true; } check(CompressedMip.Num() == 1); checkf(CompressedFormat == PF_Unknown || CompressedFormat == CompressedMip[0].PixelFormat, TEXT("CompressedFormat: %s (%d), CompressedMip[0].PixelFormat: %s (%d)"), GetSafePixelFormatName(CompressedFormat), (int32)CompressedFormat, GetSafePixelFormatName((EPixelFormat)CompressedMip[0].PixelFormat), (int32)CompressedMip[0].PixelFormat); FVTTileMipPayload& MipPayload = Block.Tiles[TileIndex].Mips[MipIndex]; MipPayload.Payload = MoveTemp(CompressedMip[0].RawData); MipPayload.CompressedFormat = (EPixelFormat)CompressedMip[0].PixelFormat; }, (bIsSingleThreaded ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None))
```

<a id="sym-1360087"></a>

## FVirtualTextureDataBuilder::BuildBlockTiles::__anon0364cd0a0102

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 781 · function

```
FVirtualTextureDataBuilder::BuildBlockTiles::__anon0364cd0a0102(int32 TileIndex)
```

Лямбда AST · строки 781–851

```
780 Захват лямбды — [&]
782 Если (CancellationToken && CancellationToken->IsCanceled())
784   Завершает вызов без значения
787 Объявляет — int32 TileY = TileIndex / MipBlockSizeInTilesX;
788 Объявляет — int32 TileX = TileIndex % MipBlockSizeInTilesX;
790 Вызывает Block.Tiles[TileIndex].Mips.SetNum(Block.NumMips)
792 Объявляет — const FImage& SourceMip = Block.Mips[MipIndex];
793 Вызывает check(SourceMip.Format == LayerData.ImageFormat)
794 Вызывает check(SourceMip.GammaSpace == LayerData.GammaSpace)
796 Объявляет — FPixelDataRectangle SourceData(LayerData.SourceFormat, SourceMip.SizeX, SourceMip.SizeY, const_cast<uint8*>(SourceMip.RawData.GetData()));
801 Объявляет — TArray<FImage> TileImages;
802 Объявляет — FImage* TileImage = new(TileImages) FImage(PhysicalTileSize, PhysicalTileSize, LayerData.ImageFormat, LayerData.GammaSpace);
803 Объявляет — FPixelDataRectangle TileData(LayerData.SourceFormat, PhysicalTileSize, PhysicalTileSize, TileImage->RawData.GetData());
805 Вызывает TileData.Clear()
806 Вызывает TileData.CopyRectangleBordered(0, 0, SourceData, TileX * TileSize - BorderSize, TileY * TileSize - BorderSize, PhysicalTileSize, PhysicalTileSize, (TextureAddress)BuildSettingsLayer0.VirtualAddressingModeX, (TextureAddress)BuildSettingsLayer0.VirtualAddressingModeY)
814 Ветка препроцессора — #if SAVE_TILES
816   Объявляет — FString DebugName = FPaths::MakeValidFileName(*DebugTexturePathName, TEXT('_'));
817   Объявляет — FString BasePath = FPaths::ProjectUserDir();
818   Объявляет — FString TileFileName = BasePath / FString::Format(TEXT("{0}_L{1}_B{2}_M{3}_X{4}_Y{5}.png"), TArray<FStringFormatArg>({ *DebugName, LayerIndex, BlockIndex, Mip, TileX, TileY }));
819   Вызывает TileData.Save(TileFileName, ImageWrapper)
824 Объявляет — FString DebugTilePathName = FString::Printf(TEXT("%s_L%d_VT%04d_B%d_M%d_X%d_Y%d"), *DebugTexturePathName, LayerIndex, TileIndex, BlockIndex, Mip, TileX, TileY);
826 Объявляет — TArray<FCompressedImage2D> CompressedMip;
827 Объявляет — TArray<FImage> EmptyList;
828 Объявляет — uint32 NumMipsInTail, ExtData;
830 Объявляет — bool bResult = Compressor->BuildTexture(TileImages, EmptyList, TBSettings, DebugTilePathName, CompressedMip, NumMipsInTail, ExtData, nullptr);
832 Если (CancellationToken && CancellationToken->IsCanceled())
834   Завершает вызов без значения
837 Если (!ensure(bResult))
839   Записывает в bCompressionError значение true
842 Вызывает check(CompressedMip.Num() == 1)
843 Вызывает checkf(CompressedFormat == PF_Unknown || CompressedFormat == CompressedMip[0].PixelFormat, TEXT("CompressedFormat: %s (%d), CompressedMip[0].PixelFormat: %s (%d)"), GetSafePixelFormatName(CompressedFormat), (int32)CompressedFormat, GetSafePixelFormatName((EPixelFormat)CompressedMip[0].PixelFormat), (int32)CompressedMip[0].PixelFormat)
848 Объявляет — FVTTileMipPayload& MipPayload = Block.Tiles[TileIndex].Mips[MipIndex];
849 Записывает в MipPayload.Payload значение MoveTemp(CompressedMip[0].RawData)
850 Записывает в MipPayload.CompressedFormat значение (EPixelFormat)CompressedMip[0].PixelFormat
```

<a id="sym-1360088"></a>

## FVirtualTextureDataBuilder::BuildLayerBlocks

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 857 · function

```
void FVirtualTextureDataBuilder::BuildLayerBlocks(FSlowTask & BuildTask,uint32 LayerIndex,const FVirtualTextureSourceLayerData & LayerData,FTextureSourceData & SourceData,FTextureSourceData & CompositeSourceData,bool bAllowAsync)
```

AST · строки 857–1207

```
859 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.VT.BuildLayerBlocks)
861 Объявляет — const int32 TileSize = SettingsPerLayer[0].VirtualTextureTileSize;
862 Объявляет — const int32 NumLayers = SourceData.Layers.Num();
863 Объявляет — const int32 NumBlocks = SourceData.Blocks.Num();
866 Объявляет — TArray<FImage> MiptailInputImages;
867 Объявляет — FPixelDataRectangle MiptailPixelData{ LayerData.SourceFormat, 0, 0, 0 };
868 Объявляет — const uint32 BlockSize = FMath::Min(DerivedInfo.BlockSizeX, DerivedInfo.BlockSizeY);
869 Объявляет — const uint32 BlockSizeInTiles = FMath::DivideAndRoundUp<uint32>(BlockSize, TileSize);
870 Объявляет — const uint32 MaxMipInBlock = FMath::CeilLogTwo(BlockSizeInTiles);
871 Объявляет — const uint32 MipWidthInBlock = FMath::Max<uint32>(DerivedInfo.BlockSizeX >> MaxMipInBlock, 1);
872 Объявляет — const uint32 MipHeightInBlock = FMath::Max<uint32>(DerivedInfo.BlockSizeY >> MaxMipInBlock, 1);
873 Объявляет — const uint32 MipInputSizeX = FMath::RoundUpToPowerOfTwo(DerivedInfo.SizeInBlocksX * MipWidthInBlock);
874 Объявляет — const uint32 MipInputSizeY = FMath::RoundUpToPowerOfTwo(DerivedInfo.SizeInBlocksY * MipHeightInBlock);
879 Объявляет — const bool bNeedsMiptailBlock = (NumBlocks > 1) && (OutData.NumMips > (MaxMipInBlock + 1));
881 Если (bNeedsMiptailBlock)
883   Вызывает MiptailInputImages.Reset(1)
884   Объявляет — FImage* MiptailInputImage = new(MiptailInputImages) FImage();
885   Вызывает MiptailInputImage->Init(MipInputSizeX, MipInputSizeY, LayerData.ImageFormat, LayerData.GammaSpace)
886   Записывает в MiptailPixelData значение FPixelDataRectangle(LayerData.SourceFormat, MipInputSizeX, MipInputSizeY, MiptailInputImage->RawData.GetData())
887   Вызывает MiptailPixelData.Clear()
890 Вызывает LayerPayload[LayerIndex].Blocks.SetNum(NumBlocks + (bNeedsMiptailBlock ? 1 : 0))
894 Цикл — for (int32 BlockIndex = 0; BlockIndex < NumBlocks; ++BlockIndex)
896   Вызывает BuildTask.EnterProgressFrame()
898   Объявляет — FTextureSourceBlockData& SourceBlockData = SourceData.Blocks[BlockIndex];
901   Объявляет — FVTBlockPayload& BlockData = LayerPayload[LayerIndex].Blocks[BlockIndex];
903   Записывает в BlockData.BlockX значение SourceBlockData.BlockX
906   Записывает в BlockData.BlockY значение (DerivedInfo.SizeInBlocksY - SourceBlockData.BlockY) % DerivedInfo.SizeInBlocksY
907   Записывает в BlockData.NumMips значение SourceBlockData.NumMips
908   Записывает в BlockData.NumSlices значение SourceBlockData.NumSlices
909   Записывает в BlockData.MipBias значение SourceBlockData.MipBias
910   Записывает в BlockData.SizeX значение 0u
911   Записывает в BlockData.SizeY значение 0u
913   Объявляет — const FTextureBuildSettings& BuildSettingsForLayer = SettingsPerLayer[LayerIndex];
915   Объявляет — TArray<FImage>& SourceMips = SourceBlockData.MipsPerLayer[LayerIndex];
916   Объявляет — TArray<FImage> EmptyImageArray;
917   Объявляет — TArray<FImage>* CompositeSourceMips = &EmptyImageArray;
918   Если (CompositeSourceData.Blocks.Num() > 0)
920     Записывает в CompositeSourceMips значение &CompositeSourceData.Blocks[BlockIndex].MipsPerLayer[LayerIndex]
928   Объявляет — FTextureBuildSettings TBSettings = SettingsPerLayer[0];
930   Записывает в TBSettings.TextureFormatName значение LayerData.FormatName
931   Записывает в TBSettings.BaseTextureFormatName значение LayerData.FormatName
933   Если (LayerIndex != 0)
943     Записывает в TBSettings.bSRGB значение BuildSettingsForLayer.bSRGB
944     Записывает в TBSettings.bUseLegacyGamma значение BuildSettingsForLayer.bUseLegacyGamma
945     Записывает в TBSettings.bForceAlphaChannel значение BuildSettingsForLayer.bForceAlphaChannel
946     Записывает в TBSettings.bForceNoAlphaChannel значение BuildSettingsForLayer.bForceNoAlphaChannel
947     Записывает в TBSettings.bHDRSource значение BuildSettingsForLayer.bHDRSource
948     Записывает в TBSettings.bApplyYCoCgBlockScale значение BuildSettingsForLayer.bApplyYCoCgBlockScale
949     Записывает в TBSettings.bReplicateRed значение BuildSettingsForLayer.bReplicateRed
950     Записывает в TBSettings.bReplicateAlpha значение BuildSettingsForLayer.bReplicateAlpha
954   Вызывает check(TBSettings.GetDestGammaSpace() == BuildSettingsForLayer.GetDestGammaSpace())
957   Если (TBSettings.MipGenSettings == TMGS_NoMipmaps)
959     Записывает в TBSettings.MipGenSettings значение TMGS_SimpleAverage
963   Объявляет — int32 AdjustedSizeX, AdjustedSizeY, AdjustedSizeZ;
964   Вызывает UE::TextureBuildUtilities::GetPowerOfTwoTargetTextureSize( SourceMips[0].SizeX, SourceMips[0].SizeY, 1, false, (ETexturePowerOfTwoSetting::Type)SettingsPerLayer[0].PowerOfTwoMode, SettingsPerLayer[0].ResizeDuringBuildX, SettingsPerLayer[0].ResizeDuringBuildY, AdjustedSizeX, AdjustedSizeY, AdjustedSizeZ)
973   Объявляет — int32 LocalBlockSizeScaleX = DerivedInfo.BlockSizeScaleX;
974   Объявляет — int32 LocalBlockSizeScaleY = DerivedInfo.BlockSizeScaleY;
975   Цикл с условием — while (AdjustedSizeX * LocalBlockSizeScaleX < TileSize || AdjustedSizeY * LocalBlockSizeScaleY < TileSize)
977     Вызывает check(BlockData.MipBias > 0u)
978     Операция — --BlockData.MipBias
979     Обновляет LocalBlockSizeScaleX операцией *= с 2
980     Обновляет LocalBlockSizeScaleY операцией *= с 2
984   Объявляет — FString CurDebugTexturePathName = FString::Printf(TEXT("%s_L%d_B%d"), *DebugTexturePathName, LayerIndex, BlockIndex);
988   Объявляет — TArray<FCompressedImage2D> CompressedMips;
989   Объявляет — bool bBuildTextureResult = false;
990   Если (LocalBlockSizeScaleX == 1 && LocalBlockSizeScaleY == 1)
992     Объявляет — uint32 NumMipsInTail, ExtData;
993     Записывает в bBuildTextureResult значение Compressor->BuildTexture(SourceMips, *CompositeSourceMips, TBSettings, CurDebugTexturePathName, CompressedMips, NumMipsInTail, ExtData, nullptr)
996     Вызывает SourceMips.Empty()
997     Вызывает CompositeSourceMips->Empty()
999   Иначе
1003     Объявляет — TArray<FImage> ScaledSourceMips;
1004     Объявляет — TArray<FImage> ScaledCompositeMips;
1005     Вызывает ScaledSourceMips.Reserve(SourceMips.Num())
1006     Вызывает ScaledCompositeMips.Reserve(CompositeSourceMips->Num())
1007     Перебор — for (const FImage& SrcMip : SourceMips)
1009       Объявляет — FImage* ScaledMip = new(ScaledSourceMips) FImage;
1011       Объявляет — EGammaSpace GammaSpace = (SrcMip.GammaSpace == EGammaSpace::Pow22) ? EGammaSpace::sRGB : SrcMip.GammaSpace;
1012       Вызывает SrcMip.ResizeTo(*ScaledMip, SrcMip.SizeX * LocalBlockSizeScaleX, SrcMip.SizeY * LocalBlockSizeScaleY, SrcMip.Format, GammaSpace)
1015     Перебор — for (const FImage& SrcMip : *CompositeSourceMips)
1017       Объявляет — FImage* ScaledMip = new(ScaledCompositeMips) FImage;
1019       Объявляет — EGammaSpace GammaSpace = (SrcMip.GammaSpace == EGammaSpace::Pow22) ? EGammaSpace::sRGB : SrcMip.GammaSpace;
1020       Вызывает SrcMip.ResizeTo(*ScaledMip, SrcMip.SizeX * LocalBlockSizeScaleX, SrcMip.SizeY * LocalBlockSizeScaleY, SrcMip.Format, GammaSpace)
1024     Записывает в TBSettings.bUseLegacyGamma значение false
1026     Объявляет — uint32 NumMipsInTail, ExtData;
1027     Записывает в bBuildTextureResult значение Compressor->BuildTexture(ScaledSourceMips, ScaledCompositeMips, TBSettings, CurDebugTexturePathName, CompressedMips, NumMipsInTail, ExtData, nullptr)
1030   Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
1032     Завершает вызов без значения
1035   Вызывает check(bBuildTextureResult)
1039   Записывает в BlockData.SizeX значение CompressedMips[0].SizeX
1040   Записывает в BlockData.SizeY значение CompressedMips[0].SizeY
1043   Объявляет — const int32 MipBiasX = FMath::CeilLogTwo(DerivedInfo.BlockSizeX / BlockData.SizeX);
1044   Объявляет — const int32 MipBiasY = FMath::CeilLogTwo(DerivedInfo.BlockSizeY / BlockData.SizeY);
1045   Вызывает checkf(MipBiasX == MipBiasY, TEXT("Mismatched aspect ratio (%d x %d), (%d x %d)"), DerivedInfo.BlockSizeX, DerivedInfo.BlockSizeY, BlockData.SizeX, BlockData.SizeY)
1046   Записывает в BlockData.MipBias значение MipBiasX
1049   Вызывает check(BlockData.SizeX << BlockData.MipBias == DerivedInfo.BlockSizeX)
1050   Вызывает check(BlockData.SizeY << BlockData.MipBias == DerivedInfo.BlockSizeY)
1054   Объявляет — const uint32 BlockSizeXY = FMath::Min(BlockData.SizeX, BlockData.SizeY);
1055   Если (NumBlocks == 1u)
1057     Объявляет — const uint32 MaxMipInBlockXY = FMath::CeilLogTwo(BlockSizeXY);
1058     Записывает в BlockData.NumMips значение FMath::Min<int32>(CompressedMips.Num(), MaxMipInBlockXY + 1)
1060   Иначе
1062     Объявляет — const uint32 BlockSizeInTilesXY = FMath::DivideAndRoundUp<uint32>(BlockSizeXY, TileSize);
1063     Объявляет — const uint32 MaxMipInBlockXY = FMath::CeilLogTwo(BlockSizeInTilesXY);
1064     Записывает в BlockData.NumMips значение FMath::Min<int32>(CompressedMips.Num(), MaxMipInBlockXY + 1)
1067   Вызывает BlockData.Mips.Reserve(BlockData.NumMips)
1068   Цикл — for (int32 MipIndex = 0; MipIndex < BlockData.NumMips; ++MipIndex)
1070     Объявляет — FCompressedImage2D& CompressedMip = CompressedMips[MipIndex];
1071     Вызывает check(CompressedMip.PixelFormat == LayerData.PixelFormat)
1072     Объявляет — FImage* Image = new(BlockData.Mips) FImage();
1073     Записывает в Image->SizeX значение CompressedMip.SizeX
1074     Записывает в Image->SizeY значение CompressedMip.SizeY
1075     Записывает в Image->Format значение LayerData.ImageFormat
1076     Записывает в Image->GammaSpace значение LayerData.GammaSpace
1077     Записывает в Image->NumSlices значение 1
1078     Вызывает check(Image->IsImageInfoValid())
1079     Записывает в Image->RawData значение MoveTemp(CompressedMip.RawData)
1082   Если (bNeedsMiptailBlock)
1084     Объявляет — const FImage& SrcMipImage = BlockData.Mips[MaxMipInBlock - BlockData.MipBias];
1085     Вызывает check(SrcMipImage.SizeX == MipWidthInBlock)
1086     Вызывает check(SrcMipImage.SizeY == MipHeightInBlock)
1088     Объявляет — FPixelDataRectangle SrcPixelData(LayerData.SourceFormat, SrcMipImage.SizeX, SrcMipImage.SizeY, const_cast<uint8*>(SrcMipImage.RawData.GetData()));
1089     Вызывает MiptailPixelData.CopyRectangle(BlockData.BlockX * MipWidthInBlock, BlockData.BlockY * MipHeightInBlock, SrcPixelData, 0, 0, MipWidthInBlock, MipHeightInBlock)
1091   Иначе
1097     Объявляет — FImage OnePixelImage(1, 1, 1, ERawImageFormat::RGBA32F);
1098     Вызывает BlockData.Mips.Last().ResizeTo(OnePixelImage, 1, 1, ERawImageFormat::RGBA32F, EGammaSpace::Linear)
1099     Записывает в OutData.LayerFallbackColors[LayerIndex] значение OnePixelImage.AsRGBA32F()[0]
1103   Вызывает BuildBlockTiles(LayerIndex, BlockIndex, BlockData, LayerData, bAllowAsync)
1106   Вызывает BlockData.Mips.Empty()
1109   Вызывает SourceData.Blocks[BlockIndex].MipsPerLayer[LayerIndex].Empty()
1110   Если (CompositeSourceData.Blocks.Num() > 0)
1112     Вызывает CompositeSourceData.Blocks[BlockIndex].MipsPerLayer[LayerIndex].Empty()
1116 Если (bNeedsMiptailBlock)
1118   Ветка препроцессора — #if SAVE_TILES
1120     Объявляет — FString DebugName = FPaths::MakeValidFileName(*DebugTexturePathName, TEXT('_'));
1121     Объявляет — const FString BasePath = FPaths::ProjectUserDir();
1122     Объявляет — const FString MipFileName = BasePath / FString::Format(TEXT("{0}_{1}.png"), TArray<FStringFormatArg>({ *DebugName, LayerIndex }));
1123     Вызывает MiptailPixelData.Save(MipFileName, ImageWrapper)
1127   Объявляет — FVTBlockPayload& BlockData = LayerPayload[LayerIndex].Blocks.Last();
1128   Записывает в BlockData.BlockX значение 0
1129   Записывает в BlockData.BlockY значение 0
1130   Записывает в BlockData.SizeInBlocksX значение DerivedInfo.SizeInBlocksX
1131   Записывает в BlockData.SizeInBlocksY значение DerivedInfo.SizeInBlocksY
1132   Записывает в BlockData.SizeX значение FMath::Max(MipInputSizeX >> 1, 1u)
1133   Записывает в BlockData.SizeY значение FMath::Max(MipInputSizeY >> 1, 1u)
1134   Записывает в BlockData.NumMips значение OutData.NumMips - MaxMipInBlock - 1
1135   Записывает в BlockData.NumSlices значение 1
1136   Записывает в BlockData.MipBias значение MaxMipInBlock + 1
1138   Объявляет — const FTextureBuildSettings& BuildSettingsForLayer = SettingsPerLayer[LayerIndex];
1142   Объявляет — FTextureBuildSettings TBSettings = SettingsPerLayer[0];
1143   Записывает в TBSettings.MaxTextureResolution значение FTextureBuildSettings::MaxTextureResolutionDefault
1143   Операция — ;
1144   Записывает в TBSettings.TextureFormatName значение LayerData.FormatName
1145   Записывает в TBSettings.BaseTextureFormatName значение LayerData.FormatName
1146   Записывает в TBSettings.bSRGB значение BuildSettingsForLayer.bSRGB
1147   Записывает в TBSettings.bUseLegacyGamma значение BuildSettingsForLayer.bUseLegacyGamma
1148   Записывает в TBSettings.PowerOfTwoMode значение ETexturePowerOfTwoSetting::None
1151   Вызывает check(TBSettings.GetDestGammaSpace() == BuildSettingsForLayer.GetDestGammaSpace())
1154   Если (TBSettings.MipGenSettings == TMGS_NoMipmaps || TBSettings.MipGenSettings == TMGS_LeaveExistingMips)
1156     Записывает в TBSettings.MipGenSettings значение TMGS_SimpleAverage
1160   Объявляет — FString CurDebugTexturePathName = FString::Printf(TEXT("%s_L%d_MT"), *DebugTexturePathName, LayerIndex);
1164   Объявляет — TArray<FCompressedImage2D> CompressedMips;
1165   Объявляет — uint32 NumMipsInTail, ExtData;
1167   Объявляет — TArray<FImage> EmptyImageArray;
1168   Если (!Compressor->BuildTexture(MiptailInputImages, EmptyImageArray, TBSettings, CurDebugTexturePathName, CompressedMips, NumMipsInTail, ExtData, nullptr))
1170     Вызывает check(false)
1173   Вызывает MiptailInputImages.Empty()
1176   Вызывает check(CompressedMips.Num() >= BlockData.NumMips + 1)
1181   Вызывает BlockData.Mips.Reserve(CompressedMips.Num() - 1)
1182   Цикл — for (int32 MipIndex = 1; MipIndex < BlockData.NumMips + 1; ++MipIndex)
1184     Объявляет — FCompressedImage2D& CompressedMip = CompressedMips[MipIndex];
1185     Вызывает check(CompressedMip.PixelFormat == LayerData.PixelFormat)
1186     Объявляет — FImage* Image = new(BlockData.Mips) FImage();
1187     Записывает в Image->SizeX значение CompressedMip.SizeX
1188     Записывает в Image->SizeY значение CompressedMip.SizeY
1189     Записывает в Image->Format значение LayerData.ImageFormat
1190     Записывает в Image->GammaSpace значение LayerData.GammaSpace
1191     Записывает в Image->NumSlices значение 1
1192     Вызывает check(Image->IsImageInfoValid())
1193     Записывает в Image->RawData значение MoveTemp(CompressedMip.RawData)
1196   Вызывает BuildBlockTiles(LayerIndex, NumBlocks, BlockData, LayerData, bAllowAsync)
1202   Объявляет — FImage OnePixelImage(1, 1, 1, ERawImageFormat::RGBA32F);
1203   Вызывает BlockData.Mips.Last().ResizeTo(OnePixelImage, 1, 1, ERawImageFormat::RGBA32F, EGammaSpace::Linear)
1204   Записывает в OutData.LayerFallbackColors[LayerIndex] значение OnePixelImage.AsRGBA32F()[0]
```

<a id="sym-1360089"></a>

## FVirtualTextureDataBuilder::BuildPagesForChunk

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 1209 · function

```
bool FVirtualTextureDataBuilder::BuildPagesForChunk(const TArray<FVTSourceTileEntry> & ActiveTileList)
```

AST · строки 1209–1245

```
1211 Объявляет — TArray<FLayerData> LayerData;
1212 Вызывает LayerData.AddDefaulted(LayerPayload.Num())
1214 Цикл — for (int32 LayerIndex = 0; LayerIndex < LayerData.Num(); LayerIndex++)
1216   Вызывает BuildTiles(ActiveTileList, LayerIndex, LayerData[LayerIndex])
1220 Если (OutData.TileDataOffsetPerLayer.Num() == 0)
1222   Объявляет — bool bIsRawGPUData = true;
1223   Цикл — for (int32 LayerIndex = 0; LayerIndex < LayerData.Num(); LayerIndex++)
1225     Если (LayerData[LayerIndex].Codec != EVirtualTextureCodec::RawGPU)
1227       Записывает в bIsRawGPUData значение false
1228       Выходит из ближайшего цикла или switch — break;
1231   Если (bIsRawGPUData)
1233     Объявляет — int64 TileDataOffset = 0;
1234     Вызывает OutData.TileDataOffsetPerLayer.Reserve(LayerData.Num())
1235     Цикл — for (int32 LayerIndex = 0; LayerIndex < LayerData.Num(); LayerIndex++)
1237       Обновляет TileDataOffset операцией += с LayerData[LayerIndex].TilePayload[0].Num()
1238       Вызывает OutData.TileDataOffsetPerLayer.Add( IntCastChecked<uint32>(TileDataOffset) )
1244 Возвращает PushDataToChunk(ActiveTileList, LayerData)
```

<a id="sym-1360090"></a>

## FVirtualTextureDataBuilder::BuildTiles

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 1247 · function

```
void FVirtualTextureDataBuilder::BuildTiles(const TArray<FVTSourceTileEntry> & TileList,uint32 LayerIndex,FLayerData & GeneratedData)
```

AST · строки 1247–1311

```
1249 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Texture.VT.BuildTiles)
1251 Объявляет — FThreadSafeBool bCompressionError = false;
1252 Объявляет — EPixelFormat CompressedFormat = PF_Unknown;
1253 Объявляет — const int32 TileSize = SettingsPerLayer[0].VirtualTextureTileSize;
1254 Объявляет — const int32 BlockSizeInTilesX = FMath::DivideAndRoundUp(DerivedInfo.BlockSizeX, TileSize);
1255 Объявляет — const int32 BlockSizeInTilesY = FMath::DivideAndRoundUp(DerivedInfo.BlockSizeY, TileSize);
1258 Вызывает GeneratedData.TilePayload.AddDefaulted(TileList.Num())
1260 Цикл — for (int32 TileIndex = 0; TileIndex < TileList.Num(); TileIndex++)
1262   Объявляет — const FVTSourceTileEntry& Tile = TileList[TileIndex];
1263   Объявляет — FVTBlockPayload& Block = LayerPayload[LayerIndex].Blocks[Tile.BlockIndex];
1265   Объявляет — int32 MipIndex = Tile.MipIndex - Block.MipBias;
1266   Объявляет — int32 BlockWidth = FMath::Max(Block.SizeX >> MipIndex, 1);
1267   Объявляет — int32 BlockWidthInTiles = FMath::DivideAndRoundUp(BlockWidth, TileSize);
1269   Объявляет — int32 MipBlockSizeInTilesX = FMath::Max(BlockSizeInTilesX >> Tile.MipIndex, 1);
1270   Объявляет — int32 MipBlockSizeInTilesY = FMath::Max(BlockSizeInTilesY >> Tile.MipIndex, 1);
1272   Объявляет — int32 TileInBlockX = Tile.TileX - Block.BlockX * MipBlockSizeInTilesX;
1273   Объявляет — int32 TileInBlockY = Tile.TileY - Block.BlockY * MipBlockSizeInTilesY;
1274   Объявляет — int32 TileIndexInBlock = TileInBlockY * BlockWidthInTiles + TileInBlockX;
1276   Объявляет — FVTTileMipPayload& MipPayload = Block.Tiles[TileIndexInBlock].Mips[Tile.MipIndexInBlock];
1277   Записывает в GeneratedData.TilePayload[TileIndex] значение MoveTemp(MipPayload.Payload)
1278   Записывает в CompressedFormat значение MipPayload.CompressedFormat
1281 Записывает в GeneratedData.Codec значение EVirtualTextureCodec::RawGPU
1284 Если (OutData.LayerTypes[LayerIndex] == EPixelFormat::PF_Unknown)
1286   Записывает в OutData.LayerTypes[LayerIndex] значение CompressedFormat
1288 Иначе
1290   Вызывает checkf(OutData.LayerTypes[LayerIndex] == CompressedFormat, TEXT("The texture compressor used a different pixel format for some tiles."))
1293 Если (bCompressionError)
1295   Вызывает GeneratedData.TilePayload.Empty()
1296   Вызывает GeneratedData.CodecPayload.Empty()
1297   Записывает в GeneratedData.Codec значение EVirtualTextureCodec::Max
1298   Вызывает UE_LOGF(LogVirtualTexturing, Fatal, "Failed build tile")
1300 Иначе
1302   Объявляет — int CodecPayloadSize = GeneratedData.CodecPayload.Num();
1303   Объявляет — int64 TilePayloadTotalSize = 0;
1304   Цикл — for(int i=0;i<GeneratedData.TilePayload.Num();i++)
1306     Обновляет TilePayloadTotalSize операцией += с GeneratedData.TilePayload[i].Num()
1309   Вызывает UE_LOGF(LogVirtualTexturing, Verbose, "VT CodecPayloadSize = %d TilePayloadTotalSize = %lld", CodecPayloadSize, TilePayloadTotalSize )
```

<a id="sym-1360091"></a>

## FVirtualTextureDataBuilder::PushDataToChunk

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 1313 · function

```
bool FVirtualTextureDataBuilder::PushDataToChunk(const TArray<FVTSourceTileEntry> & Tiles,const TArray<FLayerData> & LayerData)
```

AST · строки 1313–1402

```
1315 Объявляет — const int32 NumLayers = LayerPayload.Num();
1317 Объявляет — int64 TotalSize = sizeof(FVirtualTextureChunkHeader);
1318 Цикл — for (int32 Layer = 0; Layer < NumLayers; ++Layer)
1320   Обновляет TotalSize операцией += с LayerData[Layer].CodecPayload.Num()
1321   Перебор — for (const TArray<uint8>& TilePayload : LayerData[Layer].TilePayload)
1323     Обновляет TotalSize операцией += с TilePayload.Num()
1328 Если ( TotalSize >= MAX_uint32 )
1330   Вызывает UE_LOGF(LogVirtualTexturing,Error,"Cannot build VT; data bigger than 4 GB : %lld",TotalSize)
1331   Возвращает false
1334 Объявляет — FVirtualTextureDataChunk& Chunk = OutData.Chunks.AddDefaulted_GetRef();
1335 Записывает в Chunk.SizeInBytes значение TotalSize
1336 Объявляет — FByteBulkData& BulkData = Chunk.BulkData;
1337 Вызывает BulkData.Lock(LOCK_READ_WRITE)
1338 Объявляет — uint8* NewChunkData = (uint8*)BulkData.Realloc(TotalSize);
1339 Объявляет — int64 ChunkOffset = 0;
1342 Объявляет — FVirtualTextureChunkHeader* Header = (FVirtualTextureChunkHeader*)NewChunkData;
1343 Вызывает FMemory::Memzero(*Header)
1345 Обновляет ChunkOffset операцией += с sizeof(FVirtualTextureChunkHeader)
1348 Цикл — for (int32 Layer = 0; Layer < NumLayers; ++Layer)
1350   Записывает в Chunk.CodecPayloadOffset[Layer] значение IntCastChecked<uint32>( ChunkOffset )
1351   Записывает в Chunk.CodecType[Layer] значение LayerData[Layer].Codec
1352   Если (LayerData[Layer].CodecPayload.Num() > 0)
1354     Вызывает FMemory::Memcpy(NewChunkData + ChunkOffset, LayerData[Layer].CodecPayload.GetData(), LayerData[Layer].CodecPayload.Num())
1355     Обновляет ChunkOffset операцией += с LayerData[Layer].CodecPayload.Num()
1358 Записывает в Chunk.CodecPayloadSize значение ChunkOffset
1360 Цикл — for (int32 TileIdx = 0; TileIdx < Tiles.Num(); ++TileIdx)
1362   Объявляет — const FVTSourceTileEntry& Tile = Tiles[TileIdx];
1363   Объявляет — const int32 MipIndex = Tile.MipIndex;
1365   Если (OutData.BaseOffsetPerMip[MipIndex] == ~0u)
1367     Записывает в OutData.BaseOffsetPerMip[MipIndex] значение IntCastChecked<uint32>( ChunkOffset )
1369   Объявляет — int32 TileIndex = Tile.TileIndex;
1370   Цикл — for (int32 Layer = 0; Layer < NumLayers; ++Layer)
1372     Вызывает check(OutData.TileOffsetInChunk[TileIndex] == ~0u)
1373     Записывает в OutData.TileOffsetInChunk[TileIndex] значение IntCastChecked<uint32>( ChunkOffset )
1374     Операция — ++TileIndex
1376     Объявляет — const TArray<uint8>& TilePayload = LayerData[Layer].TilePayload[TileIdx];
1377     Объявляет — const uint32 Size = TilePayload.Num();
1378     Вызывает check(Size > 0u)
1380     Вызывает FMemory::Memcpy(NewChunkData + ChunkOffset, TilePayload.GetData(), Size)
1381     Обновляет ChunkOffset операцией += с Size
1385 Вызывает check(ChunkOffset == TotalSize)
1387 Вызывает FSHA1::HashBuffer(NewChunkData, TotalSize, Chunk.BulkDataHash.Hash)
1389 Ветка препроцессора — #if SAVE_CHUNKS
1391   Объявляет — FString DebugName = FPaths::MakeValidFileName(*DebugTexturePathName, TEXT('_'));
1392   Объявляет — FString BasePath = FPaths::ProjectUserDir();
1393   Объявляет — FString Name = BasePath / FString::Format(TEXT("chunk_{0}_{1}.bin"), TArray<FStringFormatArg>({ ChunkDumpIndex++, Chunk.BulkDataHash.ToString() }));
1394   Вызывает FFileHelper::SaveArrayToFile(TArrayView<uint8> { NewChunkData, (int32)TotalSize }, * Name)
1398 Вызывает BulkData.Unlock()
1399 Вызывает BulkData.SetBulkDataFlags(BULKDATA_Force_NOT_InlinePayload)
1401 Возвращает true
```

<a id="sym-1360092"></a>

## FVirtualTextureDataBuilder::FindSourceBlockIndex

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.cpp, строка 1404 · function

```
int32 FVirtualTextureDataBuilder::FindSourceBlockIndex(int32 MipIndex,int32 BlockX,int32 BlockY)
```

AST · строки 1404–1420

```
1407 Объявляет — TArray<FVTBlockPayload>& Blocks = LayerPayload[0].Blocks;
1408 Цикл — for (int32 BlockIndex = 0; BlockIndex < Blocks.Num(); ++BlockIndex)
1410   Объявляет — FVTBlockPayload& Block = Blocks[BlockIndex];
1411   Если (BlockX >= Block.BlockX && BlockX < Block.BlockX + Block.SizeInBlocksX && BlockY >= Block.BlockY && BlockY < Block.BlockY + Block.SizeInBlocksY && MipIndex >= Block.MipBias && (MipIndex - Block.MipBias) < Block.NumMips)
1416     Возвращает BlockIndex
1419 Возвращает INDEX_NONE
```

<a id="sym-1360093"></a>

## FVirtualTextureBuilderDerivedInfo::InitializeFromBuildSettings

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.h, строка 98 · prototype

```
bool FVirtualTextureBuilderDerivedInfo::InitializeFromBuildSettings(const FTextureSourceData & InSourceData,const FTextureBuildSettings * InSettingsPerLayer)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360082)

<a id="sym-1360094"></a>

## FVirtualTextureDataBuilder::FVirtualTextureDataBuilder

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.h, строка 120 · prototype

```
FVirtualTextureDataBuilder::FVirtualTextureDataBuilder(FVirtualTextureBuiltData & SetOutData,const FString & DebugTexturePathName,ITextureCompressorModule * InCompressor=nullptr,IImageWrapperModule * InImageWrapper=nullptr)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360080)

<a id="sym-1360095"></a>

## FVirtualTextureDataBuilder::~FVirtualTextureDataBuilder

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.h, строка 121 · prototype

```
FVirtualTextureDataBuilder::~FVirtualTextureDataBuilder()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360081)

<a id="sym-1360096"></a>

## FVirtualTextureDataBuilder::Build

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.h, строка 124 · prototype

```
bool FVirtualTextureDataBuilder::Build(FTextureSourceData & InSourceData,FTextureSourceData & InCompositeSourceData,const FTextureBuildSettings * InSettingsPerLayer,bool bAllowAsync)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360083)

Комментарий исходника

```
note: InSourceData is freed by this function
```

<a id="sym-1360097"></a>

## FVirtualTextureDataBuilder::BuildPagesForChunk

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.h, строка 129 · prototype

```
bool FVirtualTextureDataBuilder::BuildPagesForChunk(const TArray<FVTSourceTileEntry> & ActiveTileList)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360089)

<a id="sym-1360098"></a>

## FVirtualTextureDataBuilder::BuildTiles

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.h, строка 130 · prototype

```
void FVirtualTextureDataBuilder::BuildTiles(const TArray<FVTSourceTileEntry> & TileList,uint32 layer,FLayerData & GeneratedData)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360090)

<a id="sym-1360099"></a>

## FVirtualTextureDataBuilder::PushDataToChunk

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.h, строка 131 · prototype

```
bool FVirtualTextureDataBuilder::PushDataToChunk(const TArray<FVTSourceTileEntry> & Tiles,const TArray<FLayerData> & LayerData)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360091)

<a id="sym-1360100"></a>

## FVirtualTextureDataBuilder::FindSourceBlockIndex

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.h, строка 133 · prototype

```
int32 FVirtualTextureDataBuilder::FindSourceBlockIndex(int32 MipIndex,int32 BlockX,int32 BlockY)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360092)

<a id="sym-1360101"></a>

## FVirtualTextureDataBuilder::BuildLayerBlocks

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.h, строка 135 · prototype

```
void FVirtualTextureDataBuilder::BuildLayerBlocks(FSlowTask & BuildTask,uint32 LayerIndex,const FVirtualTextureSourceLayerData & LayerData,FTextureSourceData & SourceData,FTextureSourceData & CompositeSourceData,bool bAllowAsync)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360088)

<a id="sym-1360102"></a>

## FVirtualTextureDataBuilder::BuildBlockTiles

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.h, строка 136 · prototype

```
void FVirtualTextureDataBuilder::BuildBlockTiles(uint32 LayerIndex,uint32 BlockIndex,FVTBlockPayload & Block,const FVirtualTextureSourceLayerData & LayerData,bool bAllowAsync)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360086)

<a id="sym-1360103"></a>

## FVirtualTextureDataBuilder::BuildChunks

Source/Runtime/Engine/Private/VT/VirtualTextureDataBuilder.h, строка 137 · prototype

```
bool FVirtualTextureDataBuilder::BuildChunks()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360084)

<a id="sym-1360104"></a>

## FVirtualTextureLevelRedirector::FVirtualTextureLevelRedirector

Source/Runtime/Engine/Private/VT/VirtualTextureLevelRedirector.cpp, строка 5 · function

```
FVirtualTextureLevelRedirector::FVirtualTextureLevelRedirector(IVirtualTexture * InVirtualTexture0,IVirtualTexture * InVirtualTexture1,int32 InTransitionLevel)
```

AST · строки 5–9

```
6 Инициализирует — : VirtualTextures{ InVirtualTexture0, InVirtualTexture1 } , TransitionLevel(InTransitionLevel)
8 Пустое тело функции.
```

<a id="sym-1360105"></a>

## FVirtualTextureLevelRedirector::~FVirtualTextureLevelRedirector

Source/Runtime/Engine/Private/VT/VirtualTextureLevelRedirector.cpp, строка 11 · function

```
FVirtualTextureLevelRedirector::~FVirtualTextureLevelRedirector()
```

AST · строки 11–15

```
13 Операция — delete VirtualTextures[0]
14 Операция — delete VirtualTextures[1]
```

<a id="sym-1360106"></a>

## FVirtualTextureLevelRedirector::IsPageStreamed

Source/Runtime/Engine/Private/VT/VirtualTextureLevelRedirector.cpp, строка 17 · function

```
bool FVirtualTextureLevelRedirector::IsPageStreamed(uint8 vLevel,uint32 vAddress) const
```

AST · строки 17–22

```
19 Объявляет — const int32 VirtualTextureIndex = vLevel < TransitionLevel ? 0 : 1;
20 Объявляет — const int32 vLevelOffset = vLevel < TransitionLevel ? 0 : TransitionLevel;
21 Возвращает VirtualTextures[VirtualTextureIndex]->IsPageStreamed(vLevel - vLevelOffset, vAddress)
```

<a id="sym-1360107"></a>

## FVirtualTextureLevelRedirector::RequestPageData

Source/Runtime/Engine/Private/VT/VirtualTextureLevelRedirector.cpp, строка 24 · function

```
FVTRequestPageResult FVirtualTextureLevelRedirector::RequestPageData(FRHICommandListBase & RHICmdList,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,EVTRequestPagePriority Priority)
```

AST · строки 24–35

```
32 Объявляет — int32 VirtualTextureIndex = vLevel < TransitionLevel ? 0 : 1;
33 Объявляет — int32 vLevelOffset = vLevel < TransitionLevel ? 0 : TransitionLevel;
34 Возвращает VirtualTextures[VirtualTextureIndex]->RequestPageData(RHICmdList, ProducerHandle, LayerMask, vLevel - vLevelOffset, vAddress, Priority)
```

<a id="sym-1360108"></a>

## FVirtualTextureLevelRedirector::ProducePageData

Source/Runtime/Engine/Private/VT/VirtualTextureLevelRedirector.cpp, строка 37 · function

```
IVirtualTextureFinalizer * FVirtualTextureLevelRedirector::ProducePageData(FRHICommandListBase & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,EVTProducePageFlags Flags,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,uint64 RequestHandle,const FVTProduceTargetLayer * TargetLayers)
```

AST · строки 37–51

```
48 Объявляет — int32 VirtualTextureIndex = vLevel < TransitionLevel ? 0 : 1;
49 Объявляет — int32 vLevelOffset = vLevel < TransitionLevel ? 0 : TransitionLevel;
50 Возвращает VirtualTextures[VirtualTextureIndex]->ProducePageData(RHICmdList, FeatureLevel, Flags, ProducerHandle, LayerMask, vLevel - vLevelOffset, vAddress, RequestHandle, TargetLayers)
```

<a id="sym-1360109"></a>

## FVirtualTextureLevelRedirector::GatherProducePageDataTasks

Source/Runtime/Engine/Private/VT/VirtualTextureLevelRedirector.cpp, строка 53 · function

```
void FVirtualTextureLevelRedirector::GatherProducePageDataTasks(FVirtualTextureProducerHandle const & ProducerHandle,FGraphEventArray & InOutTasks) const
```

AST · строки 53–59

```
57 Вызывает VirtualTextures[0]->GatherProducePageDataTasks(ProducerHandle, InOutTasks)
58 Вызывает VirtualTextures[1]->GatherProducePageDataTasks(ProducerHandle, InOutTasks)
```

<a id="sym-1360110"></a>

## FVirtualTextureLevelRedirector::GatherProducePageDataTasks

Source/Runtime/Engine/Private/VT/VirtualTextureLevelRedirector.cpp, строка 61 · function

```
void FVirtualTextureLevelRedirector::GatherProducePageDataTasks(uint64 RequestHandle,FGraphEventArray & InOutTasks) const
```

AST · строки 61–67

```
65 Вызывает VirtualTextures[0]->GatherProducePageDataTasks(RequestHandle, InOutTasks)
66 Вызывает VirtualTextures[1]->GatherProducePageDataTasks(RequestHandle, InOutTasks)
```

<a id="sym-1360111"></a>

## FVirtualTextureLevelRedirector::FVirtualTextureLevelRedirector

Source/Runtime/Engine/Private/VT/VirtualTextureLevelRedirector.h, строка 15 · prototype

```
FVirtualTextureLevelRedirector::FVirtualTextureLevelRedirector(IVirtualTexture * InVirtualTexture0,IVirtualTexture * InVirtualTexture1,int32 InTransitionLevel)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360104)

<a id="sym-1360112"></a>

## FVirtualTextureLevelRedirector::~FVirtualTextureLevelRedirector

Source/Runtime/Engine/Private/VT/VirtualTextureLevelRedirector.h, строка 16 · prototype

```
FVirtualTextureLevelRedirector::~FVirtualTextureLevelRedirector()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360105)

<a id="sym-1360113"></a>

## FVirtualTextureLevelRedirector::IsPageStreamed

Source/Runtime/Engine/Private/VT/VirtualTextureLevelRedirector.h, строка 19 · prototype

```
bool FVirtualTextureLevelRedirector::IsPageStreamed(uint8 vLevel,uint32 vAddress) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360106)

Комментарий исходника

```
~ Begin IVirtualTexture Interface.
```

<a id="sym-1360114"></a>

## FVirtualTextureLevelRedirector::RequestPageData

Source/Runtime/Engine/Private/VT/VirtualTextureLevelRedirector.h, строка 21 · prototype

```
FVTRequestPageResult FVirtualTextureLevelRedirector::RequestPageData(FRHICommandListBase & RHICmdList,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,EVTRequestPagePriority Priority)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360107)

<a id="sym-1360115"></a>

## FVirtualTextureLevelRedirector::ProducePageData

Source/Runtime/Engine/Private/VT/VirtualTextureLevelRedirector.h, строка 30 · prototype

```
IVirtualTextureFinalizer * FVirtualTextureLevelRedirector::ProducePageData(FRHICommandListBase & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,EVTProducePageFlags Flags,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,uint64 RequestHandle,const FVTProduceTargetLayer * TargetLayers)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360108)

<a id="sym-1360116"></a>

## FVirtualTextureLevelRedirector::GatherProducePageDataTasks

Source/Runtime/Engine/Private/VT/VirtualTextureLevelRedirector.h, строка 42 · prototype

```
void FVirtualTextureLevelRedirector::GatherProducePageDataTasks(FVirtualTextureProducerHandle const & ProducerHandle,FGraphEventArray & InOutTasks) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360109)

<a id="sym-1360117"></a>

## FVirtualTextureLevelRedirector::GatherProducePageDataTasks

Source/Runtime/Engine/Private/VT/VirtualTextureLevelRedirector.h, строка 47 · prototype

```
void FVirtualTextureLevelRedirector::GatherProducePageDataTasks(uint64 RequestHandle,FGraphEventArray & InOutTasks) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360110)

<a id="sym-1360118"></a>

## OnVirtualTexturePoolConfigUpdate

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 47 · function

```
void OnVirtualTexturePoolConfigUpdate()
```

AST · строки 47–65

```
52 Если (!IsClassLoaded<UVirtualTexturePoolConfig>())
54   Завершает вызов без значения
57 Объявляет — const uint32 ConfigHash = VirtualTexturePool::GetConfigHash();
58 Объявляет — static float LastConfigHash = ConfigHash;
60 Если (LastConfigHash != ConfigHash)
62   Записывает в LastConfigHash значение ConfigHash
63   Вызывает VirtualTexture::Recreate()
```

<a id="sym-1360119"></a>

## GVirtualTexturePoolConfigCVarSink

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 67 · prototype

```
FAutoConsoleVariableSink GVirtualTexturePoolConfigCVarSink(FConsoleCommandDelegate::CreateStatic (& OnVirtualTexturePoolConfigUpdate))
```

Реализация для этой записи пока не установлена.

<a id="sym-1360120"></a>

## FVirtualTexturePoolVersion::Get

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 75 · function

```
uint32 FVirtualTexturePoolVersion::Get() const
```

AST · строки 75–78

```
77 Возвращает IsInRenderingThread() ? Version_RenderThread : Version_GameThread
```

<a id="sym-1360121"></a>

## FVirtualTexturePoolVersion::Increment_GameThread

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 80 · function

```
void FVirtualTexturePoolVersion::Increment_GameThread()
```

AST · строки 80–87

```
82 Объявляет — uint32 Version = ++Version_GameThread;
83 Вызывает ENQUEUE_RENDER_COMMAND(IncrementVersion)([this, Version](FRHICommandListImmediate& RHICmdList) { Version_RenderThread = Version; })
```

<a id="sym-1360122"></a>

## FVirtualTexturePoolVersion::Increment_GameThread::__anone1f60d590102

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 84 · function

```
FVirtualTexturePoolVersion::Increment_GameThread::__anone1f60d590102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [this, Version]
85 Записывает в Version_RenderThread значение Version
```

<a id="sym-1360123"></a>

## __anone1f60d590202

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 95 · function

```
__anone1f60d590202(const TArray<FString>&)
```

Лямбда AST · строки 95–98

```
94 Захват лямбды — []
96 Вызывает GVirtualTexturePoolVersion.Increment_GameThread()
97 Вызывает OnVirtualTexturePoolConfigUpdate()
```

<a id="sym-1360124"></a>

## UVirtualTexturePoolConfig::UVirtualTexturePoolConfig

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 101 · function

```
UVirtualTexturePoolConfig::UVirtualTexturePoolConfig(const FObjectInitializer & ObjectInitializer)
```

AST · строки 101–104

```
102 Инициализирует — : Super(ObjectInitializer)
103 Пустое тело функции.
```

<a id="sym-1360125"></a>

## UVirtualTexturePoolConfig::FindPoolConfig

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 106 · function

```
void UVirtualTexturePoolConfig::FindPoolConfig(TEnumAsByte<EPixelFormat> const * InFormats,int32 InNumLayers,int32 InTileSize,FVirtualTextureSpacePoolConfig & OutConfig) const
```

AST · строки 106–172

```
109 Объявляет — FVirtualTextureSpacePoolConfig DefaultConfig;
110 Записывает в DefaultConfig.SizeInMegabyte значение DefaultSizeInMegabyte
111 Записывает в DefaultConfig.bEnableResidencyMipMapBias значение true
112 Записывает в DefaultConfig.ResidencyMipMapBiasGroup значение 0
113 Записывает в DefaultConfig.bAllowSizeScale значение true
115 Объявляет — bool bFoundDefaultConfig = false;
118 Цикл — for (int32 Id = TransientPools.Num() - 1; Id >= 0; Id--)
120   Объявляет — const FVirtualTextureSpacePoolConfig& Config = TransientPools[Id];
121   Если (Config.MinTileSize <= InTileSize && (Config.MaxTileSize == 0 || Config.MaxTileSize >= InTileSize) && InNumLayers == Config.Formats.Num())
123     Объявляет — bool bAllFormatsMatch = true;
124     Цикл — for (int Layer = 0; Layer < InNumLayers && bAllFormatsMatch; ++Layer)
126       Если (InFormats[Layer] != Config.Formats[Layer])
128         Записывает в bAllFormatsMatch значение false
132     Если (bAllFormatsMatch)
134       Записывает в OutConfig значение Config
135       Завершает вызов без значения
142 Цикл — for (int32 Id = Pools.Num() - 1; Id >= 0; Id--)
144   Объявляет — const FVirtualTextureSpacePoolConfig& Config = Pools[Id];
145   Если (Config.MinTileSize <= InTileSize && (Config.MaxTileSize == 0 || Config.MaxTileSize >= InTileSize) && InNumLayers == Config.Formats.Num())
147     Объявляет — bool bAllFormatsMatch = true;
148     Цикл — for (int Layer = 0; Layer < InNumLayers && bAllFormatsMatch; ++Layer)
150       Если (InFormats[Layer] != Config.Formats[Layer])
152         Записывает в bAllFormatsMatch значение false
156     Если (bAllFormatsMatch)
158       Записывает в OutConfig значение Config
159       Завершает вызов без значения
163   Если (!bFoundDefaultConfig && Config.IsDefault())
165     Записывает в DefaultConfig значение Config
166     Записывает в bFoundDefaultConfig значение true
171 Записывает в OutConfig значение DefaultConfig
```

<a id="sym-1360126"></a>

## UVirtualTexturePoolConfig::AddOrModifyTransientPoolConfig

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 174 · function

```
bool UVirtualTexturePoolConfig::AddOrModifyTransientPoolConfig(FVirtualTextureSpacePoolConfig const & InConfig)
```

AST · строки 174–196

```
176 Цикл — for (int32 Index = TransientPools.Num() - 1; Index >= 0; Index--)
178   Объявляет — FVirtualTextureSpacePoolConfig& Config = TransientPools[Index];
179   Если (InConfig.Formats == Config.Formats && InConfig.MaxTileSize == Config.MaxTileSize && InConfig.MinTileSize == Config.MinTileSize)
181     Если (Config.SizeInMegabyte != InConfig.SizeInMegabyte)
183       Записывает в Config.SizeInMegabyte значение InConfig.SizeInMegabyte
184       Вызывает GVirtualTexturePoolVersion.Increment_GameThread()
185       Возвращает true
189     Возвращает false
193 Вызывает GVirtualTexturePoolVersion.Increment_GameThread()
194 Вызывает TransientPools.Add(InConfig)
195 Возвращает true
```

<a id="sym-1360127"></a>

## UVirtualTexturePoolConfig::PostEditChangeProperty

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 200 · function

```
void UVirtualTexturePoolConfig::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 200–205

```
202 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
203 Вызывает GVirtualTexturePoolVersion.Increment_GameThread()
204 Вызывает VirtualTexture::Recreate()
```

<a id="sym-1360128"></a>

## AddOrModifyTransientPoolConfigs_GameThread

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 214 · function

```
void AddOrModifyTransientPoolConfigs_GameThread(TArray<FVirtualTextureSpacePoolConfig> const & InConfigs)
```

AST · строки 214–252

```
216 Вызывает check(IsInGameThread())
218 Объявляет — TArray<int32, TInlineAllocator<8>> ChangedConfigs;
220 Объявляет — UVirtualTexturePoolConfig* PoolConfig = GetMutableDefault<UVirtualTexturePoolConfig>();
221 Цикл — for (int32 ConfigIndex = 0; ConfigIndex < InConfigs.Num(); ++ConfigIndex)
223   Если (PoolConfig->AddOrModifyTransientPoolConfig(InConfigs[ConfigIndex]))
225     Вызывает ChangedConfigs.Add(ConfigIndex)
230 Перебор — for (int32 ConfigIndex : ChangedConfigs)
232   Вызывает VirtualTexture::Recreate(InConfigs[ConfigIndex].Formats)
235 Ветка препроцессора — #if WITH_EDITOR
237   Если (ChangedConfigs.Num())
239     Объявляет — static TWeakPtr<class SNotificationItem> NotificationHandle;
240     Если (!NotificationHandle.IsValid())
242       Объявляет — FNotificationInfo Info(LOCTEXT("PoolResizeNotify", "Resizing Virtual Texture Pools."));
243       Записывает в Info.SubText значение LOCTEXT("PoolResizeNotifySubtext", "Size changes are not saved by default. To keep changes, copy from 'Transient Pools' to 'Fixed Pools' in the Virtual Texture Pool settings.")
244       Записывает в Info.ExpireDuration значение 8.0f
245       Записывает в Info.HyperlinkText значение LOCTEXT("OpenSettings", "Open Project Settings")
246       Записывает в Info.Hyperlink значение FSimpleDelegate::CreateStatic([]() { FGlobalTabmanager::Get()->TryInvokeTab(FName("ProjectSettings")); })
248       Записывает в NotificationHandle значение FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1360129"></a>

## AddOrModifyTransientPoolConfigs_GameThread::__anone1f60d590302

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 246 · function

```
AddOrModifyTransientPoolConfigs_GameThread::__anone1f60d590302()
```

Лямбда AST · строки 246–246

```
246 Захват лямбды — []
246 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("ProjectSettings"))
```

<a id="sym-1360130"></a>

## VirtualTexturePool::FindPoolConfig

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 254 · function

```
void VirtualTexturePool::FindPoolConfig(TEnumAsByte<EPixelFormat> const * InFormats,int32 InNumLayers,int32 InTileSize,FVirtualTextureSpacePoolConfig & OutConfig)
```

AST · строки 254–258

```
256 Объявляет — UVirtualTexturePoolConfig const* PoolConfig = GetDefault<UVirtualTexturePoolConfig>();
257 Вызывает PoolConfig->FindPoolConfig(InFormats, InNumLayers, InTileSize, OutConfig)
```

<a id="sym-1360131"></a>

## VirtualTexturePool::AddOrModifyTransientPoolConfigs_RenderThread

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 260 · function

```
void VirtualTexturePool::AddOrModifyTransientPoolConfigs_RenderThread(TArray<FVirtualTextureSpacePoolConfig> & InConfigs)
```

AST · строки 260–268

```
262 Вызывает check(IsInRenderingThread())
264 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [Configs = MoveTemp(InConfigs)]() { AddOrModifyTransientPoolConfigs_GameThread(Configs); })
```

<a id="sym-1360132"></a>

## VirtualTexturePool::AddOrModifyTransientPoolConfigs_RenderThread::__anone1f60d590402

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 265 · function

```
VirtualTexturePool::AddOrModifyTransientPoolConfigs_RenderThread::__anone1f60d590402()
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — [Configs = MoveTemp(InConfigs)]
266 Вызывает AddOrModifyTransientPoolConfigs_GameThread(Configs)
```

<a id="sym-1360133"></a>

## VirtualTexturePool::GetPoolSizeScale

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 270 · function

```
float VirtualTexturePool::GetPoolSizeScale()
```

Возвращает результат CVarVTPoolSizeScale.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает CVarVTPoolSizeScale.GetValueOnAnyThread()
```

<a id="sym-1360134"></a>

## VirtualTexturePool::GetPoolAutoGrow

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 275 · function

```
bool VirtualTexturePool::GetPoolAutoGrow()
```

AST · строки 275–288

```
277 Ветка препроцессора — #if WITH_EDITOR
278   Если (GIsEditor)
280     Объявляет — UVirtualTexturePoolConfig const* PoolConfig = GetDefault<UVirtualTexturePoolConfig>();
281     Если (PoolConfig->bPoolAutoGrowInEditor)
283       Возвращает true
287 Возвращает CVarVTPoolAutoGrow.GetValueOnAnyThread()
```

<a id="sym-1360135"></a>

## VirtualTexturePool::Support16BitPageTables

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 290 · function

```
bool VirtualTexturePool::Support16BitPageTables()
```

Результат определяет оператор != для левого операнда GPageTableMode и правого операнда 0.

AST · строки 290–293

```
292 Возвращает GPageTableMode != 0
```

<a id="sym-1360136"></a>

## VirtualTexturePool::GetSplitPhysicalPoolSize

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 295 · function

```
int32 VirtualTexturePool::GetSplitPhysicalPoolSize()
```

AST · строки 295–298

```
297 Возвращает GPageTableMode == 2 ? 64 : 0
```

<a id="sym-1360137"></a>

## VirtualTexturePool::GetConfigHash

Source/Runtime/Engine/Private/VT/VirtualTexturePoolConfig.cpp, строка 300 · function

```
uint32 VirtualTexturePool::GetConfigHash()
```

AST · строки 300–308

```
302 Объявляет — uint32 Hash = GetTypeHash(GetPoolSizeScale());
303 Записывает в Hash значение HashCombine(Hash, GetTypeHash(GetPoolAutoGrow()))
304 Записывает в Hash значение HashCombine(Hash, GetTypeHash(GPageTableMode))
305 Записывает в Hash значение HashCombine(Hash, GetTypeHash(GVirtualTexturePoolVersion.Get()))
307 Возвращает Hash
```

<a id="sym-1360138"></a>

## VirtualTexture::Recreate

Source/Runtime/Engine/Private/VT/VirtualTextureRecreate.cpp, строка 23 · function

```
void VirtualTexture::Recreate()
```

AST · строки 23–57

```
25 Вызывает UE_LOGF(LogVirtualTexturing, Display, "Recreating virtual texture pools.")
28 Цикл — for (TObjectIterator<UTexture> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
30   Если (It->IsCurrentlyVirtualTextured())
32     Вызывает It->UpdateResource()
37 Цикл — for (TObjectIterator<URuntimeVirtualTextureComponent> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
39   Вызывает It->MarkRenderStateDirty()
43 Цикл — for (TObjectIterator<UMaterialCacheVirtualTexture> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
45   Вызывает It->RecreateAllocation()
48 Цикл — for (TObjectIterator<UVirtualTextureCollection> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
50   Вызывает It->UpdateResource()
53 Если (IMaterialCacheTagProvider* TagProvider = GetRendererModule().GetMaterialCacheTagProvider())
55   Вызывает TagProvider->NotifyAllTagSceneInvalidation()
```

<a id="sym-1360139"></a>

## VirtualTexture::Recreate

Source/Runtime/Engine/Private/VT/VirtualTextureRecreate.cpp, строка 59 · function

```
void VirtualTexture::Recreate(TConstArrayView<TEnumAsByte<EPixelFormat>> InFormat)
```

AST · строки 59–148

```
61 Вызывает UE_LOGF(LogVirtualTexturing, Display, "Recreating virtual texture pools for formats.")
64 Цикл — for (TObjectIterator<UTexture> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
66   Если (It->IsCurrentlyVirtualTextured())
68     Если (FVirtualTexture2DResource* Resource = static_cast<FVirtualTexture2DResource*>(It->GetResource()))
70       Объявляет — bool bIsMatchingFormat = Resource->GetNumLayers() == InFormat.Num();
71       Цикл — for (int32 LayerIndex = 0; bIsMatchingFormat && LayerIndex < InFormat.Num(); LayerIndex++)
73         Если (Resource->GetFormat(LayerIndex) != InFormat[LayerIndex])
75           Записывает в bIsMatchingFormat значение false
76           Выходит из ближайшего цикла или switch — break;
80       Если (bIsMatchingFormat)
82         Вызывает It->UpdateResource()
89 Цикл — for (TObjectIterator<URuntimeVirtualTextureComponent> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
91   Если (URuntimeVirtualTexture* VirtualTexture = It->GetVirtualTexture())
93     Объявляет — bool bIsMatchingFormat = VirtualTexture->GetLayerCount() == InFormat.Num();
94     Цикл — for (int32 LayerIndex = 0; bIsMatchingFormat && LayerIndex < InFormat.Num(); LayerIndex++)
96       Если (VirtualTexture->GetLayerFormat(LayerIndex) != InFormat[LayerIndex])
98         Записывает в bIsMatchingFormat значение false
99         Выходит из ближайшего цикла или switch — break;
103     Если (bIsMatchingFormat)
105       Вызывает It->MarkRenderStateDirty()
111 Цикл — for (TObjectIterator<UMaterialCacheVirtualTexture> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
113   Объявляет — FMaterialCacheTagLayout Layout = It->GetRuntimeLayout();
115   Если (Layout.Layers.Num() != InFormat.Num())
117     Переходит к следующей итерации — continue;
120   Объявляет — bool bFormatsMatch = true;
121   Цикл — for (int32 i = 0; i < Layout.Layers.Num(); i++)
123     Если (Layout.Layers[i].StorageFormat != InFormat[i])
125       Записывает в bFormatsMatch значение false
126       Выходит из ближайшего цикла или switch — break;
130   Если (bFormatsMatch)
132     Вызывает It->RecreateAllocation()
136 Цикл — for (TObjectIterator<UVirtualTextureCollection> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
138   Если (InFormat.Num() == 1 && It->RuntimePixelFormat == InFormat[0])
140     Вызывает It->UpdateResource()
144 Если (IMaterialCacheTagProvider* TagProvider = GetRendererModule().GetMaterialCacheTagProvider())
146   Вызывает TagProvider->NotifyAllTagSceneInvalidation()
```

<a id="sym-1360140"></a>

## VirtualTexture::Recreate

Source/Runtime/Engine/Private/VT/VirtualTextureRecreate.h, строка 10 · prototype

```
void VirtualTexture::Recreate()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360138)

Комментарий исходника

```
Reinitialize all virtual texture producers.
```

<a id="sym-1360141"></a>

## VirtualTexture::Recreate

Source/Runtime/Engine/Private/VT/VirtualTextureRecreate.h, строка 13 · prototype

```
void VirtualTexture::Recreate(TConstArrayView<TEnumAsByte<EPixelFormat>> InFormat)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360139)

Комментарий исходника

```
Reinitialize all virtual texture that match the passed in format.
```

<a id="sym-1360142"></a>

## VirtualTextureScalability::OnUpdate

Source/Runtime/Engine/Private/VT/VirtualTextureScalability.cpp, строка 171 · function

```
void VirtualTextureScalability::OnUpdate()
```

AST · строки 171–196

```
173 Объявляет — const float MaxAnisotropy = CVarVTMaxAnisotropy.GetValueOnGameThread();
175 Объявляет — static float LastMaxAnisotropy = MaxAnisotropy;
176 Объявляет — static float LastTileCountBiases[3] = { GTileCountBiases[0], GTileCountBiases[1], GTileCountBiases[2] };
178 Объявляет — bool bUpdate = false;
179 Если (LastMaxAnisotropy != MaxAnisotropy)
181   Записывает в LastMaxAnisotropy значение MaxAnisotropy
182   Записывает в bUpdate значение true
184 Если (LastTileCountBiases[0] != GTileCountBiases[0] || LastTileCountBiases[1] != GTileCountBiases[1] || LastTileCountBiases[2] != GTileCountBiases[2])
186   Записывает в LastTileCountBiases[0] значение GTileCountBiases[0]
187   Записывает в LastTileCountBiases[1] значение GTileCountBiases[1]
188   Записывает в LastTileCountBiases[2] значение GTileCountBiases[2]
189   Записывает в bUpdate значение true
192 Если (bUpdate)
194   Вызывает VirtualTexture::Recreate()
```

<a id="sym-1360143"></a>

## VirtualTextureScalability::GConsoleVariableSink

Source/Runtime/Engine/Private/VT/VirtualTextureScalability.cpp, строка 198 · prototype

```
FAutoConsoleVariableSink VirtualTextureScalability::GConsoleVariableSink(FConsoleCommandDelegate::CreateStatic (& OnUpdate))
```

Реализация для этой записи пока не установлена.

<a id="sym-1360144"></a>

## VirtualTextureScalability::GetMaxUploadsPerFrame

Source/Runtime/Engine/Private/VT/VirtualTextureScalability.cpp, строка 201 · function

```
int32 VirtualTextureScalability::GetMaxUploadsPerFrame()
```

AST · строки 201–209

```
203 Ветка препроцессора — #if WITH_EDITOR
205   Возвращает GIsEditor ? CVarVTMaxUploadsPerFrameInEditor.GetValueOnAnyThread() : CVarVTMaxUploadsPerFrame.GetValueOnAnyThread()
206   Ветка препроцессора — #else
207     Возвращает CVarVTMaxUploadsPerFrame.GetValueOnAnyThread()
```

<a id="sym-1360145"></a>

## VirtualTextureScalability::GetMaxUploadsPerFrameForStreamingVT

Source/Runtime/Engine/Private/VT/VirtualTextureScalability.cpp, строка 211 · function

```
int32 VirtualTextureScalability::GetMaxUploadsPerFrameForStreamingVT()
```

AST · строки 211–219

```
213 Объявляет — int32 Budget = CVarVTMaxUploadsPerFrameStreaming.GetValueOnAnyThread();
214 Ветка препроцессора — #if WITH_EDITOR
216   Записывает в Budget значение GIsEditor ? CVarVTMaxUploadsPerFrameStreamingInEditor.GetValueOnAnyThread() : Budget
218 Возвращает (Budget < 0) ? MAX_int32 : Budget
```

<a id="sym-1360146"></a>

## VirtualTextureScalability::GetMaxPagesProducedPerFrame

Source/Runtime/Engine/Private/VT/VirtualTextureScalability.cpp, строка 221 · function

```
int32 VirtualTextureScalability::GetMaxPagesProducedPerFrame()
```

AST · строки 221–229

```
223 Ветка препроцессора — #if WITH_EDITOR
225   Возвращает GIsEditor ? CVarMaxPagesProducedPerFrameInEditor.GetValueOnAnyThread() : CVarMaxPagesProducedPerFrame.GetValueOnAnyThread()
226   Ветка препроцессора — #else
227     Возвращает CVarMaxPagesProducedPerFrame.GetValueOnAnyThread()
```

<a id="sym-1360147"></a>

## VirtualTextureScalability::GetMaxContinuousUpdatesPerFrame

Source/Runtime/Engine/Private/VT/VirtualTextureScalability.cpp, строка 231 · function

```
int32 VirtualTextureScalability::GetMaxContinuousUpdatesPerFrame()
```

AST · строки 231–239

```
233 Ветка препроцессора — #if WITH_EDITOR
235   Возвращает GIsEditor ? CVarVTMaxContinuousUpdatesPerFrameInEditor.GetValueOnAnyThread() : CVarVTMaxContinuousUpdatesPerFrame.GetValueOnAnyThread()
236   Ветка препроцессора — #else
237     Возвращает CVarVTMaxContinuousUpdatesPerFrame.GetValueOnAnyThread()
```

<a id="sym-1360148"></a>

## VirtualTextureScalability::GetMaxGatherTimePerFrame

Source/Runtime/Engine/Private/VT/VirtualTextureScalability.cpp, строка 241 · function

```
float VirtualTextureScalability::GetMaxGatherTimePerFrame()
```

AST · строки 241–250

```
243 Ветка препроцессора — #if WITH_EDITOR
244   Если (GIsEditor)
246     Возвращает 0.0f
249 Возвращает CVarVTMaxGatherTimePerFrame.GetValueOnAnyThread() * 0.001f
```

<a id="sym-1360149"></a>

## VirtualTextureScalability::GetMaxSubmitTimePerFrame

Source/Runtime/Engine/Private/VT/VirtualTextureScalability.cpp, строка 252 · function

```
float VirtualTextureScalability::GetMaxSubmitTimePerFrame()
```

AST · строки 252–261

```
254 Ветка препроцессора — #if WITH_EDITOR
255   Если (GIsEditor)
257     Возвращает 0.0f
260 Возвращает CVarVTMaxSubmitTimePerFrame.GetValueOnAnyThread() * 0.001f
```

<a id="sym-1360150"></a>

## VirtualTextureScalability::GetMaxAllocatedVTReleasedPerFrame

Source/Runtime/Engine/Private/VT/VirtualTextureScalability.cpp, строка 263 · function

```
int32 VirtualTextureScalability::GetMaxAllocatedVTReleasedPerFrame()
```

AST · строки 263–272

```
265 Ветка препроцессора — #if WITH_EDITOR
266   Если (GIsEditor)
268     Возвращает 0
271 Возвращает CVarVTMaxReleasedPerFrame.GetValueOnAnyThread()
```

<a id="sym-1360151"></a>

## VirtualTextureScalability::GetVirtualTextureFeedbackFactor

Source/Runtime/Engine/Private/VT/VirtualTextureScalability.cpp, строка 274 · function

```
uint32 VirtualTextureScalability::GetVirtualTextureFeedbackFactor()
```

Возвращает результат CVarVirtualTextureFeedbackFactor.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает CVarVirtualTextureFeedbackFactor.GetValueOnAnyThread()
```

<a id="sym-1360152"></a>

## VirtualTextureScalability::GetPageFreeThreshold

Source/Runtime/Engine/Private/VT/VirtualTextureScalability.cpp, строка 279 · function

```
uint32 VirtualTextureScalability::GetPageFreeThreshold()
```

AST · строки 279–282

```
281 Возвращает FMath::Max(CVarVTPageFreeThreshold.GetValueOnRenderThread(), 0)
```

<a id="sym-1360153"></a>

## VirtualTextureScalability::GetKeepDirtyPageMappedFrameThreshold

Source/Runtime/Engine/Private/VT/VirtualTextureScalability.cpp, строка 284 · function

```
uint32 VirtualTextureScalability::GetKeepDirtyPageMappedFrameThreshold()
```

AST · строки 284–287

```
286 Возвращает FMath::Max(CVarVTKeepDirtyPageMappedFrameThreshold.GetValueOnRenderThread(), 0)
```

<a id="sym-1360154"></a>

## VirtualTextureScalability::GetRuntimeVirtualTextureSizeBias

Source/Runtime/Engine/Private/VT/VirtualTextureScalability.cpp, строка 289 · function

```
int32 VirtualTextureScalability::GetRuntimeVirtualTextureSizeBias(uint32 GroupIndex)
```

AST · строки 289–292

```
291 Возвращает GroupIndex < NumScalabilityGroups ? GTileCountBiases[GroupIndex] : 0
```

<a id="sym-1360155"></a>

## VirtualTextureScalability::IsAnisotropicFilteringEnabled

Source/Runtime/Engine/Private/VT/VirtualTextureScalability.cpp, строка 294 · function

```
bool VirtualTextureScalability::IsAnisotropicFilteringEnabled()
```

AST · строки 294–297

```
296 Возвращает CVarVTEnableAnisotropy.GetValueOnAnyThread() != 0
```

<a id="sym-1360156"></a>

## VirtualTextureScalability::GetMaxAnisotropy

Source/Runtime/Engine/Private/VT/VirtualTextureScalability.cpp, строка 299 · function

```
int32 VirtualTextureScalability::GetMaxAnisotropy()
```

Возвращает результат CVarVTMaxAnisotropy.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает CVarVTMaxAnisotropy.GetValueOnAnyThread()
```

<a id="sym-1360157"></a>

## __anon00fa33a00102

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 29 · function

```
__anon00fa33a00102(const TArray< FString >& Args)
```

Лямбда AST · строки 29–40

```
28 Захват лямбды — []
30 Если (Args.Num() != 1)
32   Записывает в GShowDecodeErrors значение !GShowDecodeErrors
34 Иначе
36   Записывает в GShowDecodeErrors значение TCString<TCHAR>::Atoi(*Args[0]) != 0
39 Вызывает GetRendererModule().FlushVirtualTextureCache()
```

<a id="sym-1360158"></a>

## __anon00fa33a00202

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 49 · function

```
__anon00fa33a00202(IConsoleVariable* InVariable)
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — []
49 Вызывает GetRendererModule().FlushVirtualTextureCache()
```

<a id="sym-1360159"></a>

## __anon00fa33a00302

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 59 · function

```
__anon00fa33a00302(IConsoleVariable* InVariable)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — []
59 Вызывает GetRendererModule().FlushVirtualTextureCache()
```

<a id="sym-1360160"></a>

## FTranscodeTask::FTranscodeTask

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 68 · function

```
FTranscodeTask::FTranscodeTask(const FVTUploadTileBuffer * InStagingBuffers,const FVTTranscodeParams & InParams)
```

AST · строки 68–77

```
69 Инициализирует — : Params(InParams)
71 Если (Params.Codec)
73   Вызывает Params.Codec->BeginTranscodeTask()
76 Вызывает FMemory::Memcpy(StagingBuffer, InStagingBuffers, sizeof(FVTUploadTileBuffer) * VIRTUALTEXTURE_SPACE_MAXLAYERS)
```

<a id="sym-1360161"></a>

## FTranscodeTask::~FTranscodeTask

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 79 · function

```
FTranscodeTask::~FTranscodeTask()
```

AST · строки 79–85

```
81 Если (Params.Codec)
83   Вызывает Params.Codec->EndTranscodeTask()
```

<a id="sym-1360162"></a>

## FTranscodeTask::DoTask

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 87 · function

```
void FTranscodeTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление DoTask с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает DoTask(true)
```

<a id="sym-1360163"></a>

## FTranscodeTask::DoTask

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 92 · function

```
void FTranscodeTask::DoTask(bool bAsync)
```

AST · строки 92–247

```
94 Вызывает SCOPED_NAMED_EVENT(VirtualTextureTranscodeTask_DoTask, FColor::Cyan)
96 Объявляет — static uint8 Black[4] = { 0,0,0,0 };
97 Объявляет — static uint8 OpaqueBlack[4] = { 0,0,0,255 };
98 Объявляет — static uint8 White[4] = { 0xFF, 0xFF, 0xFF, 0xFF };
99 Объявляет — static uint8 Flat[4] = { 127,127,255,255 };
100 Объявляет — static uint8 ErrorColor[4] = { 255, 0, 255, 255 };
102 Объявляет — const uint32 ChunkIndex = Params.ChunkIndex;
103 Объявляет — const FVirtualTextureDataChunk& Chunk = Params.VTData->Chunks[ChunkIndex];
104 Объявляет — const uint32 TilePixelSize = Params.VTData->GetPhysicalTileSize();
105 Объявляет — const uint32 TileBorderPixelSize = Params.VTData->TileBorderSize;
106 Объявляет — const uint32 NumLayers = Params.VTData->GetNumLayers();
107 Объявляет — const uint8 vLevel = Params.vLevel;
108 Объявляет — const uint32 vAddress = Params.vAddress;
111 Вызывает check(!Params.Codec || Params.Codec->IsCreationComplete())
117 Объявляет — TArray<uint8, TInlineAllocator<16u * 1024>> TempBuffer;
119 Объявляет — uint32 TileBaseOffset = ~0u;
120 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < NumLayers; ++LayerIndex)
122   Если (!(Params.LayerMask & (1u << LayerIndex)))
124     Переходит к следующей итерации — continue;
127   Объявляет — const uint32 TileLayerOffset = Params.VTData->GetTileOffset(vLevel, vAddress, LayerIndex);
128   Объявляет — const uint32 NextTileLayerOffset = Params.VTData->GetTileOffset(vLevel, vAddress, LayerIndex + 1u);
129   Если (TileBaseOffset == ~0u)
131     Записывает в TileBaseOffset значение TileLayerOffset
137   Объявляет — const uint32 DataOffset = TileLayerOffset - TileBaseOffset;
138   Объявляет — const uint32 TileLayerSize = NextTileLayerOffset - TileLayerOffset;
140   Объявляет — const EPixelFormat LayerFormat = Params.VTData->LayerTypes[LayerIndex];
141   Объявляет — const uint32 TileWidthInBlocks = FMath::DivideAndRoundUp(TilePixelSize, (uint32)GPixelFormats[LayerFormat].BlockSizeX);
142   Объявляет — const uint32 TileHeightInBlocks = FMath::DivideAndRoundUp(TilePixelSize, (uint32)GPixelFormats[LayerFormat].BlockSizeY);
143   Объявляет — const uint32 PackedStride = TileWidthInBlocks * GPixelFormats[LayerFormat].BlockBytes;
144   Объявляет — const size_t PackedOutputSize = PackedStride * TileHeightInBlocks;
145   Объявляет — const FVTUploadTileBuffer& StagingBufferForLayer = StagingBuffer[LayerIndex];
147   Объявляет — const EVirtualTextureCodec VTCodec = Chunk.CodecType[LayerIndex];
148   Объявляет — bool bDecodeResult = true;
149   Выбор ветви — switch (VTCodec)
151     Ветка EVirtualTextureCodec::Black
152       Вызывает UniformColorPixels(StagingBufferForLayer, TilePixelSize, TilePixelSize, LayerFormat, Black)
153       Выходит из ближайшего цикла или switch — break;
154     Ветка EVirtualTextureCodec::OpaqueBlack
155       Вызывает UniformColorPixels(StagingBufferForLayer, TilePixelSize, TilePixelSize, LayerFormat, OpaqueBlack)
156       Выходит из ближайшего цикла или switch — break;
157     Ветка EVirtualTextureCodec::White
158       Вызывает UniformColorPixels(StagingBufferForLayer, TilePixelSize, TilePixelSize, LayerFormat, White)
159       Выходит из ближайшего цикла или switch — break;
160     Ветка EVirtualTextureCodec::Flat
161       Вызывает UniformColorPixels(StagingBufferForLayer, TilePixelSize, TilePixelSize, LayerFormat, Flat)
162       Выходит из ближайшего цикла или switch — break;
163     Ветка EVirtualTextureCodec::RawGPU
164       Если (StagingBufferForLayer.Stride == PackedStride)
166         Записывает в bDecodeResult значение bDecodeResult && ensure(TileLayerSize <= StagingBufferForLayer.MemorySize)
167         Если (bDecodeResult)
169           Вызывает Params.Data->CopyTo(StagingBufferForLayer.Memory, DataOffset, TileLayerSize)
172       Иначе
174         Записывает в bDecodeResult значение bDecodeResult && ensure(PackedStride <= StagingBufferForLayer.Stride)
175         Записывает в bDecodeResult значение bDecodeResult && ensure(TileLayerSize <= PackedOutputSize)
176         Записывает в bDecodeResult значение bDecodeResult && ensure(TileHeightInBlocks * StagingBufferForLayer.Stride <= StagingBufferForLayer.MemorySize)
177         Если (bDecodeResult)
179           Вызывает TempBuffer.SetNumUninitialized(PackedOutputSize, EAllowShrinking::No)
180           Вызывает Params.Data->CopyTo(TempBuffer.GetData(), DataOffset, TileLayerSize)
181           Цикл — for (uint32 y = 0; y < TileHeightInBlocks; ++y)
183             Вызывает FMemory::Memcpy((uint8*)StagingBufferForLayer.Memory + y * StagingBufferForLayer.Stride, TempBuffer.GetData() + y * PackedStride, PackedStride)
187       Выходит из ближайшего цикла или switch — break;
188     Ветка EVirtualTextureCodec::Crunch_DEPRECATED
190       Записывает в bDecodeResult значение false
191       Выходит из ближайшего цикла или switch — break;
193     Ветка EVirtualTextureCodec::ZippedGPU_DEPRECATED
194       Если (StagingBufferForLayer.Stride == PackedStride)
197         Записывает в bDecodeResult значение bDecodeResult && ensure(PackedOutputSize <= StagingBufferForLayer.MemorySize)
198         Записывает в bDecodeResult значение bDecodeResult && FCompression::UncompressMemoryStream(NAME_Zlib, StagingBufferForLayer.Memory, PackedOutputSize, Params.Data, DataOffset, TileLayerSize)
200       Иначе
203         Записывает в bDecodeResult значение bDecodeResult && ensure(PackedStride <= StagingBufferForLayer.Stride)
204         Если (bDecodeResult)
206           Вызывает TempBuffer.SetNumUninitialized(PackedOutputSize, EAllowShrinking::No)
207           Записывает в bDecodeResult значение FCompression::UncompressMemoryStream(NAME_Zlib, TempBuffer.GetData(), PackedOutputSize, Params.Data, DataOffset, TileLayerSize)
208           Если (bDecodeResult)
210             Вызывает check(TileHeightInBlocks * StagingBufferForLayer.Stride <= StagingBufferForLayer.MemorySize)
211             Цикл — for (uint32 y = 0; y < TileHeightInBlocks; ++y)
213               Вызывает FMemory::Memcpy((uint8*)StagingBufferForLayer.Memory + y * StagingBufferForLayer.Stride, TempBuffer.GetData() + y * PackedStride, PackedStride)
218       Выходит из ближайшего цикла или switch — break;
220     Ветка default
221       Вызывает checkNoEntry()
222       Записывает в bDecodeResult значение false
223       Выходит из ближайшего цикла или switch — break;
226   Если (!bDecodeResult && GShowDecodeErrors)
228     Вызывает UE_LOGF(LogVirtualTexturing, Error, "Failed to decode VT tile (vAddress %08X, vLevel %d) for '%ls'", Params.vAddress, Params.vLevel, *Params.Name.ToString())
229     Вызывает UniformColorPixels(StagingBufferForLayer, TilePixelSize, TilePixelSize, LayerFormat, ErrorColor)
233   Объявляет — const int32 DebugBorderSize = CVarVirtualTextureBorders.GetValueOnAnyThread();
234   Если (DebugBorderSize > 0)
236     Объявляет — const int32 DebugBorderMip = CVarVirtualTextureBordersMip.GetValueOnAnyThread();
237     Если (DebugBorderMip < 0 || DebugBorderMip == vLevel)
239       Вызывает BakeDebugInfo(StagingBufferForLayer, TilePixelSize, TilePixelSize, TileBorderPixelSize + DebugBorderSize, LayerFormat, vLevel)
246 Вызывает Params.Data.SafeRelease()
```

<a id="sym-1360164"></a>

## FTranscodeTask::GetSubsequentsMode

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 249 · function

```
ESubsequentsMode::Type FTranscodeTask::GetSubsequentsMode()
```

AST · строки 249–249

```
249 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1360165"></a>

## FTranscodeTask::GetDesiredThread

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 250 · function

```
ENamedThreads::Type FTranscodeTask::GetDesiredThread()
```

AST · строки 250–250

```
250 Возвращает ENamedThreads::AnyNormalThreadNormalTask
```

<a id="sym-1360166"></a>

## FTranscodeTask::GetStatId

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 252 · function

```
TStatId FTranscodeTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами TranscodeJob, STATGROUP_VTP. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(TranscodeJob, STATGROUP_VTP)
```

<a id="sym-1360167"></a>

## FVirtualTextureTranscodeCache::FVirtualTextureTranscodeCache

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 258 · function

```
FVirtualTextureTranscodeCache::FVirtualTextureTranscodeCache()
```

AST · строки 258–267

```
260 Вызывает Tasks.AddDefaulted(LIST_COUNT)
261 Цикл — for (int i = 0; i < LIST_COUNT; ++i)
263   Объявляет — FTaskEntry& Task = Tasks[i];
264   Записывает в Task.Magic значение 0u
265   Записывает в Task.NextIndex значение Task.PrevIndex = i
```

<a id="sym-1360168"></a>

## FVirtualTextureTranscodeCache::GetKey

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 269 · function

```
FVTTranscodeKey FVirtualTextureTranscodeCache::GetKey(const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint32 vAddress)
```

AST · строки 269–278

```
271 Объявляет — FVTTranscodeKey Result;
272 Записывает в Result.ProducerID значение ProducerHandle.PackedValue
273 Записывает в Result.vAddress значение vAddress
274 Записывает в Result.vLevel значение vLevel
275 Записывает в Result.LayerMask значение LayerMask
276 Записывает в Result.Hash значение (uint16)MurmurFinalize64(Result.Key)
277 Возвращает Result
```

<a id="sym-1360169"></a>

## FVirtualTextureTranscodeCache::FindTask

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 280 · function

```
FVTTranscodeTileHandleAndStatus FVirtualTextureTranscodeCache::FindTask(const FVTTranscodeKey & InKey) const
```

AST · строки 280–293

```
282 Цикл — for (uint32 Index = TileIDToTaskIndex.First(InKey.Hash); TileIDToTaskIndex.IsValid(Index); Index = TileIDToTaskIndex.Next(Index))
284   Объявляет — const FTaskEntry& Task = Tasks[Index];
285   Если (Task.Key == InKey.Key)
287     Объявляет — const bool IsComplete = !Task.GraphEvent || Task.GraphEvent->IsComplete();
288     Возвращает FVTTranscodeTileHandleAndStatus(FVTTranscodeTileHandle(Index, Task.Magic), IsComplete)
292 Возвращает FVTTranscodeTileHandleAndStatus()
```

<a id="sym-1360170"></a>

## FVirtualTextureTranscodeCache::IsTaskFinished

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 295 · function

```
bool FVirtualTextureTranscodeCache::IsTaskFinished(FVTTranscodeTileHandle InHandle) const
```

AST · строки 295–302

```
297 Объявляет — const uint32 TaskIndex = InHandle.Index;
298 Вызывает check(TaskIndex >= LIST_COUNT)
299 Объявляет — const FTaskEntry& TaskEntry = Tasks[TaskIndex];
300 Вызывает check(TaskEntry.Magic == InHandle.Magic)
301 Возвращает !TaskEntry.GraphEvent || TaskEntry.GraphEvent->IsComplete()
```

<a id="sym-1360171"></a>

## FVirtualTextureTranscodeCache::WaitTaskFinished

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 304 · function

```
void FVirtualTextureTranscodeCache::WaitTaskFinished(FVTTranscodeTileHandle InHandle) const
```

AST · строки 304–314

```
306 Объявляет — const uint32 TaskIndex = InHandle.Index;
307 Вызывает check(TaskIndex >= LIST_COUNT)
308 Объявляет — const FTaskEntry& TaskEntry = Tasks[TaskIndex];
309 Вызывает check(TaskEntry.Magic == InHandle.Magic)
310 Если (TaskEntry.GraphEvent)
312   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(TaskEntry.GraphEvent, ENamedThreads::GetRenderThread_Local())
```

<a id="sym-1360172"></a>

## FVirtualTextureTranscodeCache::GetTaskEvent

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 316 · function

```
FGraphEventRef FVirtualTextureTranscodeCache::GetTaskEvent(FVTTranscodeTileHandle InHandle) const
```

AST · строки 316–323

```
318 Объявляет — const uint32 TaskIndex = InHandle.Index;
319 Вызывает check(TaskIndex >= LIST_COUNT)
320 Объявляет — const FTaskEntry& TaskEntry = Tasks[TaskIndex];
321 Вызывает check(TaskEntry.Magic == InHandle.Magic)
322 Возвращает TaskEntry.GraphEvent
```

<a id="sym-1360173"></a>

## FVirtualTextureTranscodeCache::GatherProducePageDataTasks

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 325 · function

```
void FVirtualTextureTranscodeCache::GatherProducePageDataTasks(FVirtualTextureProducerHandle const & ProducerHandle,FGraphEventArray & InOutTasks) const
```

AST · строки 325–336

```
327 Объявляет — const uint32 Hash = MurmurFinalize32(ProducerHandle.PackedValue);
328 Цикл — for (uint32 TaskIndex = ProducerToTaskIndex.First(Hash); ProducerToTaskIndex.IsValid(TaskIndex); TaskIndex = ProducerToTaskIndex.Next(TaskIndex))
330   Объявляет — FTaskEntry const& TaskEntry = Tasks[TaskIndex];
331   Если (TaskEntry.PackedProducerHandle == ProducerHandle.PackedValue && TaskEntry.GraphEvent && !TaskEntry.GraphEvent->IsComplete())
333     Вызывает InOutTasks.Add(TaskEntry.GraphEvent)
```

<a id="sym-1360174"></a>

## FVirtualTextureTranscodeCache::AcquireTaskResult

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 338 · function

```
const FVTUploadTileHandle * FVirtualTextureTranscodeCache::AcquireTaskResult(FVTTranscodeTileHandle InHandle)
```

AST · строки 338–360

```
340 Объявляет — const uint32 TaskIndex = InHandle.Index;
341 Вызывает check(TaskIndex >= LIST_COUNT)
342 Объявляет — FTaskEntry& TaskEntry = Tasks[TaskIndex];
343 Вызывает check(TaskEntry.Magic == InHandle.Magic)
345 Если (TaskEntry.GraphEvent && !TaskEntry.GraphEvent->IsComplete())
348   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(TaskEntry.GraphEvent, ENamedThreads::GetRenderThread_Local())
350 Вызывает TaskEntry.GraphEvent.SafeRelease()
352 Вызывает RemoveFromList(TaskIndex)
353 Вызывает AddToList(LIST_FREE, TaskIndex)
355 Операция — ++TaskEntry.Magic
356 Вызывает TileIDToTaskIndex.Remove(TaskEntry.Hash, TaskIndex)
357 Вызывает ProducerToTaskIndex.Remove(MurmurFinalize32(TaskEntry.PackedProducerHandle), TaskIndex)
359 Возвращает TaskEntry.StageTileHandle
```

<a id="sym-1360175"></a>

## FVirtualTextureTranscodeCache::SubmitTask

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 362 · function

```
FVTTranscodeTileHandle FVirtualTextureTranscodeCache::SubmitTask(FRHICommandListBase & RHICmdList,FVirtualTextureUploadCache & InUploadCache,const FVTTranscodeKey & InKey,const FVirtualTextureProducerHandle & InProducerHandle,const FVTTranscodeParams & InParams,const FGraphEventArray * InPrerequisites)
```

AST · строки 362–464

```
371 Вызывает checkSlow(!FindTask(InKey).Handle.IsValid())
373 Объявляет — int32 TaskIndex = Tasks[LIST_FREE].NextIndex;
374 Если (TaskIndex == LIST_FREE)
376   Записывает в TaskIndex значение Tasks.AddDefaulted()
377   Объявляет — FTaskEntry& NewTask = Tasks[TaskIndex];
378   Записывает в NewTask.NextIndex значение NewTask.PrevIndex = TaskIndex
380 Иначе
382   Вызывает RemoveFromList(TaskIndex)
385 Вызывает AddToList(LIST_PENDING, TaskIndex)
386 Вызывает TileIDToTaskIndex.Add(InKey.Hash, TaskIndex)
387 Вызывает ProducerToTaskIndex.Add(MurmurFinalize32(InProducerHandle.PackedValue), TaskIndex)
389 Объявляет — FTaskEntry& TaskEntry = Tasks[TaskIndex];
390 Записывает в TaskEntry.Key значение InKey.Key
391 Записывает в TaskEntry.PackedProducerHandle значение InProducerHandle.PackedValue
392 Записывает в TaskEntry.Hash значение InKey.Hash
393 Записывает в TaskEntry.FrameSubmitted значение GFrameNumberRenderThread
394 Вызывает FMemory::Memzero(TaskEntry.StageTileHandle)
396 Вызывает check(!TaskEntry.GraphEvent || TaskEntry.GraphEvent->IsComplete())
398 Если (TaskEntry.GraphEvent)
400   Вызывает TaskEntry.GraphEvent.SafeRelease()
403 Объявляет — const FGraphEventArray* Prerequisites = InPrerequisites;
404 Если (Prerequisites)
406   Объявляет — bool bAnyEventPending = false;
407   Перебор — for (const FGraphEventRef& Event : *Prerequisites)
409     Если (!Event->IsComplete())
411       Записывает в bAnyEventPending значение true
412       Выходит из ближайшего цикла или switch — break;
415   Если (!bAnyEventPending)
417     Записывает в Prerequisites значение nullptr
421 Объявляет — const uint32 ChunkIndex = InParams.ChunkIndex;
422 Объявляет — const FVirtualTextureDataChunk& Chunk = InParams.VTData->Chunks[ChunkIndex];
423 Объявляет — const uint32 TilePixelSize = InParams.VTData->GetPhysicalTileSize();
424 Объявляет — FVTUploadTileBuffer StagingBuffer[VIRTUALTEXTURE_SPACE_MAXLAYERS];
425 Объявляет — bool bNeedToLaunchTask = false;
427 Объявляет — uint32 TileBaseOffset = ~0u;
428 Цикл — for (uint32 LayerIndex = 0u; LayerIndex < InParams.VTData->GetNumLayers(); ++LayerIndex)
430   Если (InParams.LayerMask & (1u << LayerIndex))
432     Объявляет — const EPixelFormat LayerFormat = InParams.VTData->LayerTypes[LayerIndex];
433     Объявляет — FVTUploadTileBuffer& StagingBufferForLayer = StagingBuffer[LayerIndex];
435     Объявляет — const uint32 TileLayerOffset = InParams.VTData->GetTileOffset(InParams.vLevel, InParams.vAddress, LayerIndex);
436     Объявляет — const uint32 NextTileLayerOffset = InParams.VTData->GetTileOffset(InParams.vLevel, InParams.vAddress, LayerIndex + 1u);
437     Если (TileBaseOffset == ~0u)
439       Записывает в TileBaseOffset значение TileLayerOffset
442     Записывает в TaskEntry.StageTileHandle[LayerIndex] значение InUploadCache.PrepareTileForUpload(RHICmdList, StagingBufferForLayer, LayerFormat, TilePixelSize)
445     Если (Prerequisites || Chunk.CodecType[LayerIndex] != EVirtualTextureCodec::RawGPU)
449       Записывает в bNeedToLaunchTask значение true
454 Если (bNeedToLaunchTask)
456   Записывает в TaskEntry.GraphEvent значение TGraphTask<FTranscodeTask>::CreateTask(Prerequisites).ConstructAndDispatchWhenReady(StagingBuffer, InParams)
458 Иначе
460   Объявляет — FTranscodeTask LocalTask(StagingBuffer, InParams);
461   Вызывает LocalTask.DoTask(false)
463 Возвращает FVTTranscodeTileHandle(TaskIndex, TaskEntry.Magic)
```

<a id="sym-1360176"></a>

## FVirtualTextureTranscodeCache::RetireOldTasks

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.cpp, строка 466 · function

```
void FVirtualTextureTranscodeCache::RetireOldTasks(FRHICommandListBase & RHICmdList,FVirtualTextureUploadCache & InUploadCache)
```

AST · строки 466–514

```
468 Объявляет — const uint32 CurrentFrame = GFrameNumberRenderThread;
470 Объявляет — int32 TaskIndex = Tasks[LIST_PENDING].NextIndex;
471 Цикл с условием — while (TaskIndex != LIST_PENDING)
473   Объявляет — FTaskEntry& TaskEntry = Tasks[TaskIndex];
474   Объявляет — const int32 NextIndex = TaskEntry.NextIndex;
475   Вызывает check(CurrentFrame >= TaskEntry.FrameSubmitted)
476   Объявляет — const uint32 Age = CurrentFrame - TaskEntry.FrameSubmitted;
477   Если (Age < (uint32)TranscodeRetireAge)
479     Выходит из ближайшего цикла или switch — break;
484   Если (TaskEntry.GraphEvent && !TaskEntry.GraphEvent->IsComplete())
486     Выходит из ближайшего цикла или switch — break;
489   Вызывает INC_DWORD_STAT(STAT_VTP_NumTranscodeRetired)
491   Операция — ++TaskEntry.Magic
492   Вызывает TaskEntry.GraphEvent.SafeRelease()
495   Объявляет — FVTTranscodeKey Key;
496   Записывает в Key.Key значение TaskEntry.Key
497   Цикл — for (uint32 LayerIndex = 0u; LayerIndex < VIRTUALTEXTURE_SPACE_MAXLAYERS; ++LayerIndex)
499     Объявляет — const FVTUploadTileHandle StageTileHandle = TaskEntry.StageTileHandle[LayerIndex];
500     Если (Key.LayerMask & (1u << LayerIndex))
502       Вызывает InUploadCache.CancelTile(RHICmdList, StageTileHandle)
507   Вызывает RemoveFromList(TaskIndex)
508   Вызывает AddToList(LIST_FREE, TaskIndex)
509   Вызывает TileIDToTaskIndex.Remove(TaskEntry.Hash, TaskIndex)
510   Вызывает ProducerToTaskIndex.Remove(MurmurFinalize32(TaskEntry.PackedProducerHandle), TaskIndex)
512   Записывает в TaskIndex значение NextIndex
```

<a id="sym-1360177"></a>

## FVTTranscodeTileHandle::FVTTranscodeTileHandle

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.h, строка 28 · function

```
FVTTranscodeTileHandle::FVTTranscodeTileHandle(uint64 InPacked=0u)
```

AST · строки 28–28

```
28 Инициализирует — : PackedData(InPacked)
28 Пустое тело функции.
```

<a id="sym-1360178"></a>

## FVTTranscodeTileHandle::FVTTranscodeTileHandle

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.h, строка 29 · function

```
FVTTranscodeTileHandle::FVTTranscodeTileHandle(uint32 InIndex,uint32 InMagic)
```

AST · строки 29–29

```
29 Инициализирует — : Index(InIndex), Magic(InMagic)
29 Пустое тело функции.
```

<a id="sym-1360179"></a>

## FVTTranscodeTileHandle::IsValid

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.h, строка 31 · function

```
bool FVTTranscodeTileHandle::IsValid() const
```

Результат определяет оператор != для левого операнда PackedData и правого операнда 0u.

AST · строки 31–31

```
31 Возвращает PackedData != 0u
```

<a id="sym-1360180"></a>

## FVTTranscodeTileHandleAndStatus::FVTTranscodeTileHandleAndStatus

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.h, строка 60 · function

```
FVTTranscodeTileHandleAndStatus::FVTTranscodeTileHandleAndStatus()
```

AST · строки 60–60

```
60 Инициализирует — : IsComplete(false)
60 Пустое тело функции.
```

<a id="sym-1360181"></a>

## FVTTranscodeTileHandleAndStatus::FVTTranscodeTileHandleAndStatus

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.h, строка 61 · function

```
FVTTranscodeTileHandleAndStatus::FVTTranscodeTileHandleAndStatus(const FVTTranscodeTileHandle & InHandle,bool InComplete)
```

AST · строки 61–61

```
61 Инициализирует — : Handle(InHandle), IsComplete(InComplete)
61 Пустое тело функции.
```

<a id="sym-1360182"></a>

## FVirtualTextureTranscodeCache::FVirtualTextureTranscodeCache

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.h, строка 70 · prototype

```
FVirtualTextureTranscodeCache::FVirtualTextureTranscodeCache()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360167)

<a id="sym-1360183"></a>

## FVirtualTextureTranscodeCache::GetKey

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.h, строка 72 · prototype

```
FVTTranscodeKey FVirtualTextureTranscodeCache::GetKey(const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint32 vAddress)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360168)

<a id="sym-1360184"></a>

## FVirtualTextureTranscodeCache::FindTask

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.h, строка 74 · prototype

```
FVTTranscodeTileHandleAndStatus FVirtualTextureTranscodeCache::FindTask(const FVTTranscodeKey & InKey) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360169)

<a id="sym-1360185"></a>

## FVirtualTextureTranscodeCache::SubmitTask

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.h, строка 76 · prototype

```
FVTTranscodeTileHandle FVirtualTextureTranscodeCache::SubmitTask(FRHICommandListBase & RHICmdList,FVirtualTextureUploadCache & InUploadCache,const FVTTranscodeKey & InKey,const FVirtualTextureProducerHandle & InProducerHandle,const FVTTranscodeParams & InParams,const FGraphEventArray * InPrerequisites=NULL)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360175)

<a id="sym-1360186"></a>

## FVirtualTextureTranscodeCache::IsTaskFinished

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.h, строка 84 · prototype

```
bool FVirtualTextureTranscodeCache::IsTaskFinished(FVTTranscodeTileHandle InHandle) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360170)

<a id="sym-1360187"></a>

## FVirtualTextureTranscodeCache::WaitTaskFinished

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.h, строка 85 · prototype

```
void FVirtualTextureTranscodeCache::WaitTaskFinished(FVTTranscodeTileHandle InHandle) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360171)

<a id="sym-1360188"></a>

## FVirtualTextureTranscodeCache::AcquireTaskResult

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.h, строка 86 · prototype

```
const FVTUploadTileHandle * FVirtualTextureTranscodeCache::AcquireTaskResult(FVTTranscodeTileHandle InHandle)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360174)

<a id="sym-1360189"></a>

## FVirtualTextureTranscodeCache::GetTaskEvent

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.h, строка 88 · prototype

```
FGraphEventRef FVirtualTextureTranscodeCache::GetTaskEvent(FVTTranscodeTileHandle InHandle) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360172)

<a id="sym-1360190"></a>

## FVirtualTextureTranscodeCache::GatherProducePageDataTasks

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.h, строка 89 · prototype

```
void FVirtualTextureTranscodeCache::GatherProducePageDataTasks(FVirtualTextureProducerHandle const & ProducerHandle,FGraphEventArray & InOutTasks) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360173)

<a id="sym-1360191"></a>

## FVirtualTextureTranscodeCache::RetireOldTasks

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.h, строка 91 · prototype

```
void FVirtualTextureTranscodeCache::RetireOldTasks(FRHICommandListBase & RHICmdList,FVirtualTextureUploadCache & InUploadCache)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360176)

<a id="sym-1360192"></a>

## FVirtualTextureTranscodeCache::RemoveFromList

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.h, строка 115 · function

```
void FVirtualTextureTranscodeCache::RemoveFromList(int32 Index)
```

AST · строки 115–122

```
117 Объявляет — FTaskEntry& Entry = Tasks[Index];
118 Вызывает check(Index >= LIST_COUNT)
119 Записывает в Tasks[Entry.PrevIndex].NextIndex значение Entry.NextIndex
120 Записывает в Tasks[Entry.NextIndex].PrevIndex значение Entry.PrevIndex
121 Записывает в Entry.NextIndex значение Entry.PrevIndex = Index
```

<a id="sym-1360193"></a>

## FVirtualTextureTranscodeCache::AddToList

Source/Runtime/Engine/Private/VT/VirtualTextureTranscodeCache.h, строка 124 · function

```
void FVirtualTextureTranscodeCache::AddToList(int32 HeadIndex,int32 Index)
```

AST · строки 124–139

```
126 Объявляет — FTaskEntry& Head = Tasks[HeadIndex];
127 Объявляет — FTaskEntry& Entry = Tasks[Index];
128 Вызывает check(Index >= LIST_COUNT)
129 Вызывает check(Index <= 0xffff)
132 Вызывает check(Entry.NextIndex == Index)
133 Вызывает check(Entry.PrevIndex == Index)
135 Записывает в Entry.NextIndex значение HeadIndex
136 Записывает в Entry.PrevIndex значение Head.PrevIndex
137 Записывает в Tasks[Head.PrevIndex].NextIndex значение Index
138 Записывает в Head.PrevIndex значение Index
```

<a id="sym-1360194"></a>

## FVTUploadTileAllocator::Allocate

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.cpp, строка 38 · function

```
uint32 FVTUploadTileAllocator::Allocate(FRHICommandListBase & RHICmdList,EVTUploadType InUploadType,EPixelFormat InFormat,uint32 InTileSize)
```

AST · строки 38–111

```
40 Объявляет — UE::TScopeLock Lock(Mutex);
43 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[InFormat];
44 Объявляет — const uint32 TileWidthInBlocks = FMath::DivideAndRoundUp(InTileSize, (uint32)FormatInfo.BlockSizeX);
45 Объявляет — const uint32 TileHeightInBlocks = FMath::DivideAndRoundUp(InTileSize, (uint32)FormatInfo.BlockSizeY);
47 Объявляет — FSharedFormatDesc Desc;
48 Записывает в Desc.BlockBytes значение FormatInfo.BlockBytes
49 Записывает в Desc.Stride значение TileWidthInBlocks * FormatInfo.BlockBytes
50 Записывает в Desc.MemorySize значение TileWidthInBlocks * TileHeightInBlocks * FormatInfo.BlockBytes
52 Объявляет — int32 FormatIndex = 0;
53 Цикл — for (; FormatIndex < FormatDescs.Num(); ++FormatIndex)
55   Если (Desc.BlockBytes == FormatDescs[FormatIndex].BlockBytes && Desc.Stride == FormatDescs[FormatIndex].Stride && Desc.MemorySize == FormatDescs[FormatIndex].MemorySize)
57     Выходит из ближайшего цикла или switch — break;
61 Если (FormatIndex == FormatDescs.Num())
64   Вызывает check(FormatDescs.Num() < FHandle::MaxFormats)
65   Вызывает FormatDescs.Add(Desc)
66   Вызывает FormatBuffers.AddDefaulted()
69 Объявляет — FSharedFormatBuffers& FormatBuffer = FormatBuffers[FormatIndex];
72 Объявляет — int32 StagingBufferIndex = 0;
73 Цикл — for (; StagingBufferIndex < FormatBuffer.StagingBuffers.Num(); ++StagingBufferIndex)
75   Если (FormatBuffer.StagingBuffers[StagingBufferIndex].Memory == nullptr)
78     Выходит из ближайшего цикла или switch — break;
81   Если (FormatBuffer.StagingBuffers[StagingBufferIndex].TileFreeList.Num())
84     Выходит из ближайшего цикла или switch — break;
88 Если (StagingBufferIndex == FormatBuffer.StagingBuffers.Num())
91   Вызывает check(FormatBuffer.StagingBuffers.Num() < FHandle::MaxStagingBuffers)
92   Вызывает FormatBuffer.StagingBuffers.AddDefaulted()
95 Объявляет — FStagingBuffer& StagingBuffer = FormatBuffer.StagingBuffers[StagingBufferIndex];
96 Если (StagingBuffer.Memory == nullptr)
99   Вызывает StagingBuffer.Init(RHICmdList, InUploadType, Desc.BlockBytes, Desc.MemorySize)
100   Обновляет NumAllocatedBytes операцией += с StagingBuffer.TileSizeAligned * StagingBuffer.NumTiles
104 Объявляет — int32 TileIndex = StagingBuffer.TileFreeList.Pop(EAllowShrinking::No);
106 Объявляет — FHandle Handle;
107 Записывает в Handle.FormatIndex значение FormatIndex
108 Записывает в Handle.StagingBufferIndex значение StagingBufferIndex
109 Записывает в Handle.TileIndex значение TileIndex
110 Возвращает Handle.PackedValue
```

<a id="sym-1360195"></a>

## FVTUploadTileAllocator::Free

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.cpp, строка 113 · function

```
void FVTUploadTileAllocator::Free(FRHICommandListBase & RHICmdList,uint32 InHandle)
```

AST · строки 113–132

```
115 Объявляет — UE::TScopeLock Lock(Mutex);
117 Объявляет — FHandle Handle;
118 Записывает в Handle.PackedValue значение InHandle
121 Объявляет — FStagingBuffer& StagingBuffer = FormatBuffers[Handle.FormatIndex].StagingBuffers[Handle.StagingBufferIndex];
122 Вызывает StagingBuffer.TileFreeList.Push(Handle.TileIndex)
124 Если (StagingBuffer.NumTiles == StagingBuffer.TileFreeList.Num())
127   Вызывает check(NumAllocatedBytes >= StagingBuffer.TileSizeAligned * StagingBuffer.NumTiles)
128   Обновляет NumAllocatedBytes операцией -= с StagingBuffer.TileSizeAligned * StagingBuffer.NumTiles
130   Вызывает StagingBuffer.Release(&RHICmdList)
```

<a id="sym-1360196"></a>

## FVTUploadTileAllocator::GetBufferFromHandle

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.cpp, строка 134 · function

```
FVTUploadTileBuffer FVTUploadTileAllocator::GetBufferFromHandle(uint32 InHandle) const
```

AST · строки 134–147

```
136 Объявляет — FHandle Handle;
137 Записывает в Handle.PackedValue значение InHandle
139 Объявляет — FSharedFormatDesc const& FormatDesc = FormatDescs[Handle.FormatIndex];
140 Объявляет — FStagingBuffer const& StagingBuffer = FormatBuffers[Handle.FormatIndex].StagingBuffers[Handle.StagingBufferIndex];
142 Объявляет — FVTUploadTileBuffer Buffer;
143 Записывает в Buffer.Memory значение (uint8*)StagingBuffer.Memory + StagingBuffer.TileSizeAligned * Handle.TileIndex
144 Записывает в Buffer.MemorySize значение StagingBuffer.TileSize
145 Записывает в Buffer.Stride значение FormatDesc.Stride
146 Возвращает Buffer
```

<a id="sym-1360197"></a>

## FVTUploadTileAllocator::GetBufferFromHandleExt

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.cpp, строка 149 · function

```
FVTUploadTileBufferExt FVTUploadTileAllocator::GetBufferFromHandleExt(uint32 InHandle) const
```

AST · строки 149–163

```
151 Объявляет — FHandle Handle;
152 Записывает в Handle.PackedValue значение InHandle
154 Объявляет — FSharedFormatDesc const& FormatDesc = FormatDescs[Handle.FormatIndex];
155 Объявляет — FStagingBuffer const& StagingBuffer = FormatBuffers[Handle.FormatIndex].StagingBuffers[Handle.StagingBufferIndex];
157 Объявляет — FVTUploadTileBufferExt Buffer;
158 Записывает в Buffer.RHIBuffer значение StagingBuffer.RHIBuffer
159 Записывает в Buffer.BufferMemory значение StagingBuffer.Memory
160 Записывает в Buffer.BufferOffset значение StagingBuffer.TileSizeAligned * Handle.TileIndex
161 Записывает в Buffer.Stride значение FormatDesc.Stride
162 Возвращает Buffer
```

<a id="sym-1360198"></a>

## FVTUploadTileAllocator::FStagingBuffer::~FStagingBuffer

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.cpp, строка 165 · function

```
FVTUploadTileAllocator::FStagingBuffer::~FStagingBuffer()
```

Передаёт управление Release с аргументами nullptr. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 165–168

```
167 Вызывает Release(nullptr)
```

<a id="sym-1360199"></a>

## FVTUploadTileAllocator::FStagingBuffer::Init

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.cpp, строка 170 · function

```
void FVTUploadTileAllocator::FStagingBuffer::Init(FRHICommandListBase & RHICmdList,EVTUploadType InUploadType,uint32 InBufferStrideBytes,uint32 InTileSizeBytes)
```

Границы Ctags · строки 170–210

```
172 Записывает в TileSize значение InTileSizeBytes
173 Записывает в TileSizeAligned значение Align(InTileSizeBytes, 128u)
175 Объявляет — const uint32 RequestedBufferSize = CVarVTUploadMemoryPageSize.GetValueOnRenderThread() * 1024 * 1024;
176 Записывает в NumTiles значение FMath::DivideAndRoundUp(RequestedBufferSize, TileSizeAligned)
177 Записывает в NumTiles значение FMath::Min(NumTiles, FVTUploadTileAllocator::FHandle::MaxTiles)
178 Объявляет — const uint32 BufferSize = TileSizeAligned * NumTiles;
180 Вызывает check(TileFreeList.Num() == 0)
181 Вызывает TileFreeList.AddUninitialized(NumTiles)
182 Цикл — for (uint32 Index = 0; Index < NumTiles; ++Index)
184   Записывает в TileFreeList[Index] значение NumTiles - Index - 1
187 Если (InUploadType == EVTUploadType::PersistentBuffer)
190   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("StagingBuffer"), BufferSize, InBufferStrideBytes) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Static | EBufferUsageFlags::KeepCPUAccessible) .SetInitialState(ERHIAccess::SRVMask);
195   Записывает в RHIBuffer значение RHICmdList.CreateBuffer(CreateDesc)
199   Записывает в Memory значение RHICmdList.LockBuffer(RHIBuffer, 0u, BufferSize, RLM_WriteOnly_NoOverwrite)
201   Вызывает INC_MEMORY_STAT_BY(STAT_TotalGPUUploadSize, BufferSize)
203 Иначе
206   Записывает в Memory значение FMemory::Malloc(BufferSize, 128u)
208   Вызывает INC_MEMORY_STAT_BY(STAT_TotalCPUUploadSize, BufferSize)
```

<a id="sym-1360200"></a>

## FVTUploadTileAllocator::FStagingBuffer::Release

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.cpp, строка 212 · function

```
void FVTUploadTileAllocator::FStagingBuffer::Release(FRHICommandListBase * RHICmdList)
```

Границы Ctags · строки 212–241

```
214 Объявляет — const uint32 BufferSize = TileSizeAligned * NumTiles;
216 Если (RHIBuffer.IsValid())
218   Вызывает check(RHICmdList)
221   Вызывает RHICmdList->UnlockBuffer(RHIBuffer)
222   Вызывает RHIBuffer.SafeRelease()
224   Записывает в Memory значение nullptr
226   Вызывает DEC_MEMORY_STAT_BY(STAT_TotalGPUUploadSize, BufferSize)
229 Если (Memory != nullptr)
232   Вызывает FMemory::Free(Memory)
233   Записывает в Memory значение nullptr
235   Вызывает DEC_MEMORY_STAT_BY(STAT_TotalCPUUploadSize, BufferSize)
238 Записывает в TileSize значение 0u
239 Записывает в NumTiles значение 0u
240 Вызывает TileFreeList.Reset()
```

<a id="sym-1360201"></a>

## FVirtualTextureUploadCache::FVirtualTextureUploadCache

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.cpp, строка 243 · function

```
FVirtualTextureUploadCache::FVirtualTextureUploadCache()
```

AST · строки 243–247

```
245 Объявляет — const bool bSupportPersistentBuffer = (GRHISupportsDirectGPUMemoryLock && GRHISupportsUpdateFromBufferTexture);
246 Записывает в UploadType значение bSupportPersistentBuffer ? EVTUploadType::PersistentBuffer : UploadType = EVTUploadType::StagingCopy
```

<a id="sym-1360202"></a>

## FVirtualTextureUploadCache::GetOrCreatePoolIndex

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.cpp, строка 249 · function

```
int32 FVirtualTextureUploadCache::GetOrCreatePoolIndex(EPixelFormat InFormat,uint32 InTileSize)
```

AST · строки 249–266

```
251 Цикл — for (int32 i = 0; i < Pools.Num(); ++i)
253   Объявляет — const FPoolEntry& Entry = Pools[i];
254   Если (Entry.Format == InFormat && Entry.TileSize == InTileSize)
256     Возвращает i
260 Объявляет — const int32 PoolIndex = Pools.AddDefaulted();
261 Объявляет — FPoolEntry& Entry = Pools[PoolIndex];
262 Записывает в Entry.Format значение InFormat
263 Записывает в Entry.TileSize значение InTileSize
265 Возвращает PoolIndex
```

<a id="sym-1360203"></a>

## RDG_TEXTURE_ACCESS_ARRAY

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.cpp, строка 270 · function

```
FVirtualTextureUploadCacheParameters, RDG_TEXTURE_ACCESS_ARRAY(TextureArray)
```

Границы Ctags с фрагментами · строки 270–352

```
275 Цикл — for (int PoolIndex = 0; PoolIndex < Pools.Num(); ++PoolIndex)
277   Объявляет — FPoolEntry& PoolEntry = Pools[PoolIndex];
278   Объявляет — const uint32 BatchCount = PoolEntry.PendingSubmit.Num();
279   Если (BatchCount == 0)
281     Переходит к следующей итерации — continue;
285   Объявляет — const int32 PoolTileSize = PoolEntry.TileSize;
286   Объявляет — FTileEntry* TileEntries = GraphBuilder.AllocPODArray<FTileEntry>(BatchCount);
287   Объявляет — FVTUploadTileBufferExt* UploadBuffers = GraphBuilder.AllocPODArray<FVTUploadTileBufferExt>(BatchCount);
289   Объявляет — FVirtualTextureUploadCacheParameters* UploadParameters = GraphBuilder.AllocParameters<FVirtualTextureUploadCacheParameters>();
291   Цикл — for (uint32 Index = 0u; Index < BatchCount; ++Index)
293     Объявляет — FTileEntry& TileEntry = PoolEntry.PendingSubmit[Index];
297     Если (Index > 1 && TileEntry.PooledRenderTarget == TileEntries[Index - 1].PooledRenderTarget)
299       Записывает в TileEntry.Texture значение TileEntries[Index - 1].Texture
301     Иначе
303       Записывает в TileEntry.Texture значение GraphBuilder.RegisterExternalTexture(TileEntry.PooledRenderTarget, ERDGTextureFlags::None)
304       Вызывает GraphBuilder.UseInternalAccessMode(TileEntry.Texture)
305       Вызывает UploadParameters->TextureArray.AddUnique(FRDGTextureAccess(TileEntry.Texture, ERHIAccess::CopyDest))
308     Записывает в TileEntries[Index] значение TileEntry
309     Записывает в UploadBuffers[Index] значение TileAllocator.GetBufferFromHandleExt(TileEntry.TileHandle)
313   Вызывает PoolEntry.PendingSubmit.Reset()
316   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("VirtualTextureUpload"), UploadParameters, ERDGPassFlags::Copy, [PoolTileSize, BatchCount, TileEntries, UploadBuffers](FRDGAsyncTask, FRHICommandList& RHICmdList) { SCOPED_GPU_MASK(RHICmdList, FRHIGPUMask::All()); SCOPED_DRAW_EVENT(RHICmdList, FVirtualTextureUploadCache_Finalize); SCOPE_CYCLE_COUNTER(STAT_VTP_FlushUpload) // These are already in the correct state from RDG, so disable the automatic RHI transitions. FRHICommandListScopedAllowExtraTransitions ScopedExtraTransitions(RHICmdList, false); for (uint32 Index = 0u; Index < BatchCount; ++Index) { const FTileEntry& Entry = TileEntries[Index]; const uint32 SubmitTileSize = PoolTileSize - Entry.SubmitSkipBorderSize * 2; const FUpdateTextureRegion2D UpdateRegion( Entry.SubmitDestX * SubmitTileSize, Entry.SubmitDestY * SubmitTileSize, Entry.SubmitSkipBorderSize, Entry.SubmitSkipBorderSize, SubmitTileSize, SubmitTileSize); const FVTUploadTileBufferExt& UploadBuffer = UploadBuffers[Index]; if (UploadBuffer.RHIBuffer != nullptr) { // This is the EVTUploadType::PersistentBuffer upload path. RHICmdList.UpdateFromBufferTexture2D(Entry.Texture->GetRHI(), 0u, UpdateRegion, UploadBuffer.Stride, UploadBuffer.RHIBuffer, UploadBuffer.BufferOffset); } else { // This is the EVTUploadType::StagingCopy upload path. RHICmdList.UpdateTexture2D(Entry.Texture->GetRHI(), 0u, UpdateRegion, UploadBuffer.Stride, (uint8*)UploadBuffer.BufferMemory + UploadBuffer.BufferOffset); } } })
```

<a id="sym-1360204"></a>

## RDG_TEXTURE_ACCESS_ARRAY::__anonaf90a9020102

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.cpp, строка 321 · function

```
RDG_TEXTURE_ACCESS_ARRAY::__anonaf90a9020102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST с фрагментами · строки 321–350

```
320 Захват лямбды — [PoolTileSize, BatchCount, TileEntries, UploadBuffers]
322 Вызывает SCOPED_GPU_MASK(RHICmdList, FRHIGPUMask::All())
323 Вызывает SCOPED_DRAW_EVENT(RHICmdList, FVirtualTextureUploadCache_Finalize)
324 Вызывает SCOPE_CYCLE_COUNTER(STAT_VTP_FlushUpload)
327 Объявляет — FRHICommandListScopedAllowExtraTransitions ScopedExtraTransitions(RHICmdList, false);
329 Цикл — for (uint32 Index = 0u; Index < BatchCount; ++Index)
331   Объявляет — const FTileEntry& Entry = TileEntries[Index];
332   Объявляет — const uint32 SubmitTileSize = PoolTileSize - Entry.SubmitSkipBorderSize * 2;
333   Объявляет — const FUpdateTextureRegion2D UpdateRegion( Entry.SubmitDestX * SubmitTileSize, Entry.SubmitDestY * SubmitTileSize, Entry.SubmitSkipBorderSize, Entry.SubmitSkipBorderSize, SubmitTileSize, SubmitTileSize);
337   Объявляет — const FVTUploadTileBufferExt& UploadBuffer = UploadBuffers[Index];
339   Если (UploadBuffer.RHIBuffer != nullptr)
342     Вызывает RHICmdList.UpdateFromBufferTexture2D(Entry.Texture->GetRHI(), 0u, UpdateRegion, UploadBuffer.Stride, UploadBuffer.RHIBuffer, UploadBuffer.BufferOffset)
344   Иначе
347     Вызывает RHICmdList.UpdateTexture2D(Entry.Texture->GetRHI(), 0u, UpdateRegion, UploadBuffer.Stride, (uint8*)UploadBuffer.BufferMemory + UploadBuffer.BufferOffset)
```

<a id="sym-1360205"></a>

## FVirtualTextureUploadCache::ReleaseRHI

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.cpp, строка 354 · function

```
void FVirtualTextureUploadCache::ReleaseRHI()
```

AST · строки 354–367

```
356 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
359 Вызывает UpdateFreeList(RHICmdList, true)
360 Цикл — for (TSparseArray<FTileEntry>::TIterator It(PendingUpload); It; ++It)
362   Вызывает CancelTile(RHICmdList, FVTUploadTileHandle(It.GetIndex()))
366 Вызывает Pools.Empty()
```

<a id="sym-1360206"></a>

## FVirtualTextureUploadCache::PrepareTileForUpload

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.cpp, строка 369 · function

```
FVTUploadTileHandle FVirtualTextureUploadCache::PrepareTileForUpload(FRHICommandListBase & RHICmdList,FVTUploadTileBuffer & OutBuffer,EPixelFormat InFormat,uint32 InTileSize)
```

AST с фрагментами · строки 369–385

```
371 Вызывает SCOPE_CYCLE_COUNTER(STAT_VTP_StageTile)
373 Объявляет — uint32 TileHandle = TileAllocator.Allocate(RHICmdList, UploadType, InFormat, InTileSize);
374 Записывает в OutBuffer значение TileAllocator.GetBufferFromHandle(TileHandle)
376 Объявляет — const int32 PoolIndex = GetOrCreatePoolIndex(InFormat, InTileSize);
377 Объявляет — const FPoolEntry& PoolEntry = Pools[PoolIndex];
379 Объявляет — FTileEntry Tile;
380 Записывает в Tile.PoolIndex значение PoolIndex
381 Записывает в Tile.TileHandle значение TileHandle
383 Объявляет — uint32 Index = PendingUpload.Emplace(Tile);
384 Возвращает FVTUploadTileHandle(Index)
```

<a id="sym-1360207"></a>

## FVirtualTextureUploadCache::SubmitTile

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.cpp, строка 387 · function

```
void FVirtualTextureUploadCache::SubmitTile(FRHICommandListBase & RHICmdList,const FVTUploadTileHandle & InHandle,const FVTProduceTargetLayer & Target,int InSkipBorderSize)
```

AST · строки 387–406

```
390 Вызывает check(PendingUpload.IsValidIndex(InHandle.Index))
391 Объявляет — FTileEntry Entry = PendingUpload[InHandle.Index];
392 Вызывает PendingUpload.RemoveAt(InHandle.Index)
395 Записывает в Entry.FrameSubmitted значение GFrameNumberRenderThread
396 Вызывает PendingRelease.Emplace(Entry)
399 Записывает в Entry.PooledRenderTarget значение Target.PooledRenderTarget
400 Записывает в Entry.SubmitDestX значение Target.pPageLocation.X
401 Записывает в Entry.SubmitDestY значение Target.pPageLocation.Y
402 Записывает в Entry.SubmitSkipBorderSize значение InSkipBorderSize
404 Объявляет — FPoolEntry& PoolEntry = Pools[Entry.PoolIndex];
405 Вызывает PoolEntry.PendingSubmit.Emplace(Entry)
```

<a id="sym-1360208"></a>

## FVirtualTextureUploadCache::CancelTile

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.cpp, строка 408 · function

```
void FVirtualTextureUploadCache::CancelTile(FRHICommandListBase & RHICmdList,const FVTUploadTileHandle & InHandle)
```

AST · строки 408–414

```
410 Вызывает check(PendingUpload.IsValidIndex(InHandle.Index))
411 Объявляет — FTileEntry& Entry = PendingUpload[InHandle.Index];
412 Вызывает TileAllocator.Free(RHICmdList, Entry.TileHandle)
413 Вызывает PendingUpload.RemoveAt(InHandle.Index)
```

<a id="sym-1360209"></a>

## FVirtualTextureUploadCache::UpdateFreeList

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.cpp, строка 416 · function

```
void FVirtualTextureUploadCache::UpdateFreeList(FRHICommandListBase & RHICmdList,bool bForceFreeAll)
```

AST · строки 416–432

```
419 Объявляет — const uint32 CurrentFrame = GFrameNumberRenderThread;
420 Объявляет — static uint32 ReleaseFrameDelay = 2u;
422 Цикл — for (TSparseArray<FTileEntry>::TIterator It(PendingRelease); It; ++It)
424   Если (CurrentFrame < It->FrameSubmitted + ReleaseFrameDelay)
426     Переходит к следующей итерации — continue;
429   Вызывает TileAllocator.Free(RHICmdList, It->TileHandle)
430   Вызывает It.RemoveCurrent()
```

<a id="sym-1360210"></a>

## FVirtualTextureUploadCache::IsInMemoryBudget

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.cpp, строка 434 · function

```
uint32 FVirtualTextureUploadCache::IsInMemoryBudget() const
```

AST · строки 434–448

```
436 Объявляет — const int32 MaxUploadRequests = CVarMaxUploadRequests.GetValueOnRenderThread();
437 Объявляет — const uint64 MaxUploadMemoryBytes = (uint64)FMath::Max(CVarVTMaxUploadMemory.GetValueOnRenderThread(), 0) * 1024u * 1024u;
439 Если (MaxUploadRequests > 0 && PendingUpload.Num() + PendingRelease.Num() > MaxUploadRequests)
441   Возвращает false
443 Если (MaxUploadMemoryBytes > 0 && TileAllocator.TotalAllocatedBytes() > MaxUploadMemoryBytes)
445   Возвращает false
447 Возвращает true
```

<a id="sym-1360211"></a>

## FVTUploadTileHandle::FVTUploadTileHandle

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 19 · function

```
FVTUploadTileHandle::FVTUploadTileHandle(uint32 InIndex=~0u)
```

AST · строки 19–21

```
20 Инициализирует — : Index(InIndex)
21 Пустое тело функции.
```

<a id="sym-1360212"></a>

## FVTUploadTileHandle::IsValid

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 23 · function

```
bool FVTUploadTileHandle::IsValid() const
```

AST · строки 23–23

```
23 Возвращает Index != ~0u
```

<a id="sym-1360213"></a>

## FVTUploadTileAllocator::Allocate

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 67 · prototype

```
uint32 FVTUploadTileAllocator::Allocate(FRHICommandListBase & RHICmdList,EVTUploadType InUploadType,EPixelFormat InFormat,uint32 InTileSize)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360194)

Комментарий исходника

```
Allocate a tile. Sometimes does an allocation of the backing CPU/GPU block of memory.
```

<a id="sym-1360214"></a>

## FVTUploadTileAllocator::Free

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 69 · prototype

```
void FVTUploadTileAllocator::Free(FRHICommandListBase & RHICmdList,uint32 InHandle)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360195)

Комментарий исходника

```
Free a tile. Sometimes does a free of the backing CPU/GPU block of memory.
```

<a id="sym-1360215"></a>

## FVTUploadTileAllocator::GetBufferFromHandle

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 72 · prototype

```
FVTUploadTileBuffer FVTUploadTileAllocator::GetBufferFromHandle(uint32 InHandle) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360196)

Комментарий исходника

```
Get upload buffer description from handle.
```

<a id="sym-1360216"></a>

## FVTUploadTileAllocator::GetBufferFromHandleExt

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 74 · prototype

```
FVTUploadTileBufferExt FVTUploadTileAllocator::GetBufferFromHandleExt(uint32 InHandle) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360197)

Комментарий исходника

```
Get upload buffer extended description from handle.
```

<a id="sym-1360217"></a>

## FVTUploadTileAllocator::TotalAllocatedBytes

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 77 · function

```
uint64 FVTUploadTileAllocator::TotalAllocatedBytes() const
```

AST · строки 77–77

```
77 Возвращает NumAllocatedBytes
```

<a id="sym-1360218"></a>

## FVTUploadTileAllocator::FStagingBuffer::~FStagingBuffer

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 106 · prototype

```
FVTUploadTileAllocator::FStagingBuffer::~FStagingBuffer()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360198)

<a id="sym-1360219"></a>

## FVTUploadTileAllocator::FStagingBuffer::Init

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 108 · prototype

```
void FVTUploadTileAllocator::FStagingBuffer::Init(FRHICommandListBase & RHICmdList,EVTUploadType InUploadType,uint32 InBufferStrideBytes,uint32 InTileSizeBytes)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360199)

<a id="sym-1360220"></a>

## FVTUploadTileAllocator::FStagingBuffer::Release

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 109 · prototype

```
void FVTUploadTileAllocator::FStagingBuffer::Release(FRHICommandListBase * RHICmdList)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360200)

<a id="sym-1360221"></a>

## FVirtualTextureUploadCache::FVirtualTextureUploadCache

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 155 · prototype

```
FVirtualTextureUploadCache::FVirtualTextureUploadCache()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360201)

<a id="sym-1360222"></a>

## FVirtualTextureUploadCache::ReleaseRHI

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 158 · prototype

```
void FVirtualTextureUploadCache::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360205)

Комментарий исходника

```
~ Begin FRenderResource Interface.
```

<a id="sym-1360223"></a>

## FVirtualTextureUploadCache::PrepareTileForUpload

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 162 · prototype

```
FVTUploadTileHandle FVirtualTextureUploadCache::PrepareTileForUpload(FRHICommandListBase & RHICmdList,FVTUploadTileBuffer & OutBuffer,EPixelFormat InFormat,uint32 InTileSize)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360206)

Комментарий исходника

```
Get a staging upload buffer for streaming texture data into.
```

<a id="sym-1360224"></a>

## FVirtualTextureUploadCache::SubmitTile

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 167 · prototype

```
void FVirtualTextureUploadCache::SubmitTile(FRHICommandListBase & RHICmdList,const FVTUploadTileHandle & InHandle,const FVTProduceTargetLayer & Target,int InSkipBorderSize)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360207)

Комментарий исходника

```
Mark streamed upload data ready for upload to to the physical virtual texture.
Depending on the platform the upload might happen here, or be deferred to the Finalize() call.
```

<a id="sym-1360225"></a>

## FVirtualTextureUploadCache::CancelTile

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 169 · prototype

```
void FVirtualTextureUploadCache::CancelTile(FRHICommandListBase & RHICmdList,const FVTUploadTileHandle & InHandle)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360208)

Комментарий исходника

```
Cancel a tile that was already in flight.
```

<a id="sym-1360226"></a>

## FVirtualTextureUploadCache::Finalize

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 172 · prototype

```
void FVirtualTextureUploadCache::Finalize(FRDGBuilder & GraphBuilder)
```

Комментарий исходника

```
~ Begin IVirtualTextureFinalizer Interface.
```

<a id="sym-1360227"></a>

## FVirtualTextureUploadCache::UpdateFreeList

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 176 · prototype

```
void FVirtualTextureUploadCache::UpdateFreeList(FRHICommandListBase & RHICmdList,bool bForceFreeAll=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360209)

Комментарий исходника

```
Call on a tick to recycle submitted staging buffers.
```

<a id="sym-1360228"></a>

## FVirtualTextureUploadCache::IsInMemoryBudget

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 179 · prototype

```
uint32 FVirtualTextureUploadCache::IsInMemoryBudget() const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360210)

Комментарий исходника

```
Returns true if underlying allocator within the budget set by r.VT.MaxUploadMemory.
```

<a id="sym-1360229"></a>

## FVirtualTextureUploadCache::GetOrCreatePoolIndex

Source/Runtime/Engine/Private/VT/VirtualTextureUploadCache.h, строка 183 · prototype

```
int32 FVirtualTextureUploadCache::GetOrCreatePoolIndex(EPixelFormat InFormat,uint32 InTileSize)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360202)

Комментарий исходника

```
Get a pool for a format and tile size.
```

<a id="sym-1360230"></a>

## FVirtualTextureVisualizationData::GetVisualizeConsoleCommandName

Source/Runtime/Engine/Private/VT/VirtualTextureVisualizationData.cpp, строка 12 · function

```
const TCHAR * FVirtualTextureVisualizationData::GetVisualizeConsoleCommandName()
```

Возвращает результат TEXT с аргументами "r.VT.Visualize". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает TEXT("r.VT.Visualize")
```

<a id="sym-1360231"></a>

## FVirtualTextureVisualizationData::ConfigureConsoleCommand

Source/Runtime/Engine/Private/VT/VirtualTextureVisualizationData.cpp, строка 17 · function

```
void FVirtualTextureVisualizationData::ConfigureConsoleCommand()
```

AST · строки 17–35

```
19 Объявляет — FString AvailableVisualizationModes;
20 Цикл — for (TModeArray::TConstIterator It = ModeArray.CreateConstIterator(); It; ++It)
22   Объявляет — const FModeRecord& Record = *It;
23   Обновляет AvailableVisualizationModes операцией += с FString("\n  ")
24   Обновляет AvailableVisualizationModes операцией += с Record.ModeString
27 Записывает в ConsoleDocumentationVisualizationMode значение TEXT("When the viewport view-mode is set to 'Virtual Texture Visualization', this command specifies which of the various channels to display. Values entered other than the allowed values shown below will be ignored.")
28 Обновляет ConsoleDocumentationVisualizationMode операцией += с AvailableVisualizationModes
30 Вызывает IConsoleManager::Get().RegisterConsoleVariable( GetVisualizeConsoleCommandName(), TEXT(""), *ConsoleDocumentationVisualizationMode, ECVF_Cheat)
```

<a id="sym-1360232"></a>

## FVirtualTextureVisualizationData::AddVisualizationMode

Source/Runtime/Engine/Private/VT/VirtualTextureVisualizationData.cpp, строка 37 · function

```
void FVirtualTextureVisualizationData::AddVisualizationMode(const TCHAR * ModeString,const FText & ModeText,const FText & ModeDesc,EVirtualTextureVisualizationMode ModeID)
```

AST · строки 37–51

```
43 Объявляет — const FName ModeName = FName(ModeString);
45 Объявляет — FModeRecord& Record = ModeArray.AddDefaulted_GetRef();
46 Записывает в Record.ModeString значение FString(ModeString)
47 Записывает в Record.ModeName значение ModeName
48 Записывает в Record.ModeText значение ModeText
49 Записывает в Record.ModeDesc значение ModeDesc
50 Записывает в Record.ModeID значение ModeID
```

<a id="sym-1360233"></a>

## FVirtualTextureVisualizationData::Initialize

Source/Runtime/Engine/Private/VT/VirtualTextureVisualizationData.cpp, строка 53 · function

```
void FVirtualTextureVisualizationData::Initialize()
```

AST · строки 53–73

```
55 Если (!bIsInitialized)
57   Вызывает AddVisualizationMode( TEXT("pending"), LOCTEXT("PendingMips", "Pending Mips"), LOCTEXT("PendingMipsDesc", "The number of pending virtual texture mips to reach the resolution wanted by the GPU at a pixel"), EVirtualTextureVisualizationMode::PendingMips)
63   Вызывает AddVisualizationMode( TEXT("count"), LOCTEXT("StackCount", "Stack Count"), LOCTEXT("StackCountDesc", "The number of virtual texture stack (page table) samples at a pixel"), EVirtualTextureVisualizationMode::StackCount)
69   Вызывает ConfigureConsoleCommand()
71   Записывает в bIsInitialized значение true
```

<a id="sym-1360234"></a>

## FVirtualTextureVisualizationData::GetActiveMode

Source/Runtime/Engine/Private/VT/VirtualTextureVisualizationData.cpp, строка 75 · function

```
FName FVirtualTextureVisualizationData::GetActiveMode(FSceneView const & InView) const
```

AST · строки 75–104

```
77 Если (IsInitialized())
79   Объявляет — static TConsoleVariableData<FString>* CVarViewMode = nullptr;
80   Если (CVarViewMode == nullptr)
82     Если (IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(GetVisualizeConsoleCommandName()))
84       Записывает в CVarViewMode значение ConsoleVariable->AsVariableString()
88   Если (CVarViewMode)
90     Объявляет — const FString& ViewMode = CVarViewMode->GetValueOnAnyThread();
91     Если (const FModeRecord* Record = ModeArray.FindByPredicate([ViewMode](const FModeRecord& Record) { return Record.ModeString == ViewMode; }))
93       Возвращает Record->ModeName
97   Если (InView.Family && InView.Family->EngineShowFlags.VisualizeVirtualTexture)
99     Возвращает InView.CurrentVirtualTextureVisualizationMode
103 Возвращает NAME_None
```

<a id="sym-1360235"></a>

## FVirtualTextureVisualizationData::GetActiveMode::__anon37589b950102

Source/Runtime/Engine/Private/VT/VirtualTextureVisualizationData.cpp, строка 91 · function

```
FVirtualTextureVisualizationData::GetActiveMode::__anon37589b950102(const FModeRecord& Record)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — [ViewMode]
91 Возвращает Record.ModeString == ViewMode
```

<a id="sym-1360236"></a>

## FVirtualTextureVisualizationData::GetModeID

Source/Runtime/Engine/Private/VT/VirtualTextureVisualizationData.cpp, строка 106 · function

```
EVirtualTextureVisualizationMode FVirtualTextureVisualizationData::GetModeID(FName const & InModeName) const
```

AST · строки 106–116

```
108 Если (const FModeRecord* Record = ModeArray.FindByPredicate([InModeName](const FModeRecord& Record) { return Record.ModeName == InModeName; }))
110   Возвращает Record->ModeID
112 Иначе
114   Возвращает EVirtualTextureVisualizationMode::None
```

<a id="sym-1360237"></a>

## FVirtualTextureVisualizationData::GetModeID::__anon37589b950202

Source/Runtime/Engine/Private/VT/VirtualTextureVisualizationData.cpp, строка 108 · function

```
FVirtualTextureVisualizationData::GetModeID::__anon37589b950202(const FModeRecord& Record)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [InModeName]
108 Возвращает Record.ModeName == InModeName
```

<a id="sym-1360238"></a>

## FVirtualTextureVisualizationData::GetModeDisplayName

Source/Runtime/Engine/Private/VT/VirtualTextureVisualizationData.cpp, строка 118 · function

```
FText FVirtualTextureVisualizationData::GetModeDisplayName(FName const & InModeName) const
```

AST · строки 118–128

```
120 Если (const FModeRecord* Record = ModeArray.FindByPredicate([InModeName](const FModeRecord& Record) { return Record.ModeName == InModeName; }))
122   Возвращает Record->ModeText
124 Иначе
126   Возвращает FText::GetEmpty()
```

<a id="sym-1360239"></a>

## FVirtualTextureVisualizationData::GetModeDisplayName::__anon37589b950302

Source/Runtime/Engine/Private/VT/VirtualTextureVisualizationData.cpp, строка 120 · function

```
FVirtualTextureVisualizationData::GetModeDisplayName::__anon37589b950302(const FModeRecord& Record)
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — [InModeName]
120 Возвращает Record.ModeName == InModeName
```

<a id="sym-1360240"></a>

## FVirtualTextureVisualizationData::GetModeDisplayDesc

Source/Runtime/Engine/Private/VT/VirtualTextureVisualizationData.cpp, строка 130 · function

```
FText FVirtualTextureVisualizationData::GetModeDisplayDesc(FName const & InModeName) const
```

AST · строки 130–140

```
132 Если (const FModeRecord* Record = ModeArray.FindByPredicate([InModeName](const FModeRecord& Record) { return Record.ModeName == InModeName; }))
134   Возвращает Record->ModeDesc
136 Иначе
138   Возвращает FText::GetEmpty()
```

<a id="sym-1360241"></a>

## FVirtualTextureVisualizationData::GetModeDisplayDesc::__anon37589b950402

Source/Runtime/Engine/Private/VT/VirtualTextureVisualizationData.cpp, строка 132 · function

```
FVirtualTextureVisualizationData::GetModeDisplayDesc::__anon37589b950402(const FModeRecord& Record)
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — [InModeName]
132 Возвращает Record.ModeName == InModeName
```

<a id="sym-1360242"></a>

## FVirtualTextureVisualizationData::SetModeUsingConsoleCommand

Source/Runtime/Engine/Private/VT/VirtualTextureVisualizationData.cpp, строка 142 · function

```
EVirtualTextureVisualizationMode FVirtualTextureVisualizationData::SetModeUsingConsoleCommand(EVirtualTextureVisualizationMode InMode)
```

AST · строки 142–161

```
144 Объявляет — EVirtualTextureVisualizationMode PreviousMode = EVirtualTextureVisualizationMode::None;
145 Если (IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(GetVisualizeConsoleCommandName()))
147   Объявляет — FString PreviousModeString = ConsoleVariable->GetString();
148   Если (const FModeRecord* Record = ModeArray.FindByPredicate([PreviousModeString](const FModeRecord& Record) { return Record.ModeString == PreviousModeString; }))
150     Записывает в PreviousMode значение Record->ModeID
153   Объявляет — FString ModeString;
154   Если (const FModeRecord* Record = ModeArray.FindByPredicate([InMode](const FModeRecord& Record) { return Record.ModeID == InMode; }))
156     Записывает в ModeString значение Record->ModeString
158   Вызывает ConsoleVariable->AsVariable()->SetWithCurrentPriority(*ModeString)
160 Возвращает PreviousMode
```

<a id="sym-1360243"></a>

## FVirtualTextureVisualizationData::SetModeUsingConsoleCommand::__anon37589b950502

Source/Runtime/Engine/Private/VT/VirtualTextureVisualizationData.cpp, строка 148 · function

```
FVirtualTextureVisualizationData::SetModeUsingConsoleCommand::__anon37589b950502(const FModeRecord& Record)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [PreviousModeString]
148 Возвращает Record.ModeString == PreviousModeString
```

<a id="sym-1360244"></a>

## FVirtualTextureVisualizationData::SetModeUsingConsoleCommand::__anon37589b950602

Source/Runtime/Engine/Private/VT/VirtualTextureVisualizationData.cpp, строка 154 · function

```
FVirtualTextureVisualizationData::SetModeUsingConsoleCommand::__anon37589b950602(const FModeRecord& Record)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — [InMode]
154 Возвращает Record.ModeID == InMode
```

<a id="sym-1360245"></a>

## GetVirtualTextureVisualizationData

Source/Runtime/Engine/Private/VT/VirtualTextureVisualizationData.cpp, строка 163 · function

```
FVirtualTextureVisualizationData & GetVirtualTextureVisualizationData()
```

Границы Ctags · строки 163–171

```
165 Если (!GVirtualTextureVisualizationData.IsInitialized())
167   Вызывает GVirtualTextureVisualizationData.Initialize()
170 Возвращает GVirtualTextureVisualizationData
```

<a id="sym-1360246"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/VectorField.cpp, строка 45 · function

```
DEFINE_LOG_CATEGORY(LogVectorField)
```

Границы Ctags · строки 45–51

```
51 Пустое тело функции.
```

<a id="sym-1360247"></a>

## FVectorFieldResource::~FVectorFieldResource

Source/Runtime/Engine/Private/VectorField.cpp, строка 52 · function

```
FVectorFieldResource::~FVectorFieldResource()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1360248"></a>

## FVectorFieldResource::ReleaseRHI

Source/Runtime/Engine/Private/VectorField.cpp, строка 57 · function

```
void FVectorFieldResource::ReleaseRHI()
```

Передаёт управление VolumeTextureRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает VolumeTextureRHI.SafeRelease()
```

<a id="sym-1360249"></a>

## FVectorFieldInstance::~FVectorFieldInstance

Source/Runtime/Engine/Private/VectorField.cpp, строка 67 · function

```
FVectorFieldInstance::~FVectorFieldInstance()
```

AST · строки 67–81

```
69 Если (Resource && bInstancedResource)
71   Объявляет — FVectorFieldResource* InResource = Resource.GetReference();
72   Вызывает InResource->AddRef()
73   Вызывает ENQUEUE_RENDER_COMMAND(FDestroyVectorFieldResourceCommand)( [InResource](FRHICommandList& RHICmdList) { InResource->ReleaseResource(); InResource->Release(); })
80 Записывает в Resource значение nullptr
```

<a id="sym-1360250"></a>

## FVectorFieldInstance::~FVectorFieldInstance::__anon15baf0af0102

Source/Runtime/Engine/Private/VectorField.cpp, строка 75 · function

```
FVectorFieldInstance::~FVectorFieldInstance::__anon15baf0af0102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 75–78

```
74 Захват лямбды — [InResource]
76 Вызывает InResource->ReleaseResource()
77 Вызывает InResource->Release()
```

<a id="sym-1360251"></a>

## FVectorFieldInstance::Init

Source/Runtime/Engine/Private/VectorField.cpp, строка 88 · function

```
void FVectorFieldInstance::Init(FVectorFieldResource * InResource,bool bInstanced)
```

AST · строки 88–93

```
90 Вызывает check(!Resource)
91 Записывает в Resource значение InResource
92 Записывает в bInstancedResource значение bInstanced
```

<a id="sym-1360252"></a>

## FVectorFieldInstance::UpdateTransforms

Source/Runtime/Engine/Private/VectorField.cpp, строка 99 · function

```
void FVectorFieldInstance::UpdateTransforms(const FMatrix & LocalToWorld)
```

AST · строки 99–108

```
101 Вызывает check(Resource)
102 Объявляет — const FVector VolumeOffset = Resource->LocalBounds.Min;
103 Объявляет — const FVector VolumeScale = Resource->LocalBounds.Max - Resource->LocalBounds.Min;
104 Записывает в VolumeToWorldNoScale значение LocalToWorld.GetMatrixWithoutScale().RemoveTranslation()
105 Записывает в VolumeToWorld значение FScaleMatrix(VolumeScale) * FTranslationMatrix(VolumeOffset) * LocalToWorld
107 Записывает в WorldToVolume значение VolumeToWorld.Inverse()
```

<a id="sym-1360253"></a>

## UVectorField::UVectorField

Source/Runtime/Engine/Private/VectorField.cpp, строка 115 · function

```
UVectorField::UVectorField(const FObjectInitializer & ObjectInitializer)
```

AST · строки 115–119

```
116 Инициализирует — : Super(ObjectInitializer)
118 Записывает в Intensity значение 1.0f
```

<a id="sym-1360254"></a>

## UVectorField::InitInstance

Source/Runtime/Engine/Private/VectorField.cpp, строка 124 · function

```
void UVectorField::InitInstance(class FVectorFieldInstance * Instance,bool bPreviewInstance)
```

AST · строки 124–127

```
126 Вызывает UE_LOGF(LogVectorField, Fatal,"%ls must override InitInstance.", *(GetClass()->GetName()))
```

<a id="sym-1360255"></a>

## FVectorFieldStaticResource::FVectorFieldStaticResource

Source/Runtime/Engine/Private/VectorField.cpp, строка 141 · function

```
FVectorFieldStaticResource::FVectorFieldStaticResource(UVectorFieldStatic * InVectorField)
```

AST · строки 141–153

```
142 Инициализирует — : VolumeData(NULL)
145 Записывает в SizeX значение InVectorField->SizeX
146 Записывает в SizeY значение InVectorField->SizeY
147 Записывает в SizeZ значение InVectorField->SizeZ
148 Записывает в Intensity значение InVectorField->Intensity
149 Записывает в LocalBounds значение InVectorField->Bounds
152 Вызывает InVectorField->SourceData.GetCopy(&VolumeData, /*bDiscardInternalCopy=*/ true)
```

<a id="sym-1360256"></a>

## FVectorFieldStaticResource::~FVectorFieldStaticResource

Source/Runtime/Engine/Private/VectorField.cpp, строка 157 · function

```
FVectorFieldStaticResource::~FVectorFieldStaticResource()
```

AST · строки 157–161

```
159 Вызывает FMemory::Free(VolumeData)
160 Записывает в VolumeData значение NULL
```

<a id="sym-1360257"></a>

## FVectorFieldStaticResource::InitRHI

Source/Runtime/Engine/Private/VectorField.cpp, строка 168 · function

```
void FVectorFieldStaticResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 168–185

```
170 Если (VolumeData && GSupportsTexture3D)
172   Объявляет — const uint32 DataSize = SizeX * SizeY * SizeZ * sizeof(FFloat16Color);
173   Объявляет — FResourceBulkDataArrayView BulkDataInterface(VolumeData, DataSize);
175   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create3D(TEXT("FVectorFieldStaticResource"), SizeX, SizeY, SizeZ, PF_FloatRGBA) .SetFlags(ETextureCreateFlags::ShaderResource) .SetInitActionBulkData(&BulkDataInterface);
180   Записывает в VolumeTextureRHI значение RHICmdList.CreateTexture(Desc)
182   Вызывает FMemory::Free(VolumeData)
183   Записывает в VolumeData значение NULL
```

<a id="sym-1360258"></a>

## FVectorFieldStaticResource::UpdateResource

Source/Runtime/Engine/Private/VectorField.cpp, строка 190 · function

```
void FVectorFieldStaticResource::UpdateResource(UVectorFieldStatic * InVectorField)
```

AST · строки 190–229

```
192 Операция — struct FUpdateParams { int32 SizeX; int32 SizeY; int32 SizeZ; float Intensity; FBox Bounds; void* VolumeData; }
202 Объявляет — FUpdateParams UpdateParams;
203 Записывает в UpdateParams.SizeX значение InVectorField->SizeX
204 Записывает в UpdateParams.SizeY значение InVectorField->SizeY
205 Записывает в UpdateParams.SizeZ значение InVectorField->SizeZ
206 Записывает в UpdateParams.Intensity значение InVectorField->Intensity
207 Записывает в UpdateParams.Bounds значение InVectorField->Bounds
208 Записывает в UpdateParams.VolumeData значение NULL
209 Вызывает InVectorField->SourceData.GetCopy(&UpdateParams.VolumeData, /*bDiscardInternalCopy=*/ true)
211 Объявляет — FVectorFieldStaticResource* Resource = this;
212 Вызывает ENQUEUE_RENDER_COMMAND(FUpdateStaticVectorFieldCommand)( [Resource, UpdateParams](FRHICommandListImmediate& RHICmdList) { // Free any existing volume data on the resource. FMemory::Free(Resource->VolumeData); // Update settings on this resource. Resource->SizeX = UpdateParams.SizeX; Resource->SizeY = UpdateParams.SizeY; Resource->SizeZ = UpdateParams.SizeZ; Resource->Intensity = UpdateParams.Intensity; Resource->LocalBounds = UpdateParams.Bounds; Resource->VolumeData = UpdateParams.VolumeData; // Update RHI resources. Resource->UpdateRHI(RHICmdList); })
```

<a id="sym-1360259"></a>

## FVectorFieldStaticResource::UpdateResource::__anon15baf0af0202

Source/Runtime/Engine/Private/VectorField.cpp, строка 214 · function

```
FVectorFieldStaticResource::UpdateResource::__anon15baf0af0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 214–228

```
213 Захват лямбды — [Resource, UpdateParams]
216 Вызывает FMemory::Free(Resource->VolumeData)
219 Записывает в Resource->SizeX значение UpdateParams.SizeX
220 Записывает в Resource->SizeY значение UpdateParams.SizeY
221 Записывает в Resource->SizeZ значение UpdateParams.SizeZ
222 Записывает в Resource->Intensity значение UpdateParams.Intensity
223 Записывает в Resource->LocalBounds значение UpdateParams.Bounds
224 Записывает в Resource->VolumeData значение UpdateParams.VolumeData
227 Вызывает Resource->UpdateRHI(RHICmdList)
```

<a id="sym-1360260"></a>

## FVectorFieldStaticResource::GetResourceSizeEx

Source/Runtime/Engine/Private/VectorField.cpp, строка 231 · function

```
void FVectorFieldStaticResource::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

AST · строки 231–245

```
233 Если (VolumeData)
235   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(SizeX * SizeY * SizeZ * sizeof(FFloat16Color))
237 Если (VolumeTextureRHI)
239   Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[PF_FloatRGBA];
240   Объявляет — const SIZE_T NumBlocksX = (SIZE_T)FMath::DivideAndRoundUp(SizeX, FormatInfo.BlockSizeX);
241   Объявляет — const SIZE_T NumBlocksY = (SIZE_T)FMath::DivideAndRoundUp(SizeY, FormatInfo.BlockSizeY);
242   Объявляет — const SIZE_T NumBlocksZ = (SIZE_T)FMath::DivideAndRoundUp(SizeZ, FormatInfo.BlockSizeZ);
243   Вызывает CumulativeResourceSize.AddDedicatedVideoMemoryBytes(NumBlocksX * NumBlocksY * NumBlocksZ * (SIZE_T)FormatInfo.BlockBytes)
```

<a id="sym-1360261"></a>

## UVectorFieldStatic::UVectorFieldStatic

Source/Runtime/Engine/Private/VectorField.cpp, строка 253 · function

```
UVectorFieldStatic::UVectorFieldStatic(const FObjectInitializer & ObjectInitializer)
```

AST · строки 253–257

```
254 Инициализирует — : Super(ObjectInitializer) , bAllowCPUAccess(false)
256 Пустое тело функции.
```

<a id="sym-1360262"></a>

## UVectorFieldStatic::InitInstance

Source/Runtime/Engine/Private/VectorField.cpp, строка 259 · function

```
void UVectorFieldStatic::InitInstance(FVectorFieldInstance * Instance,bool bPreviewInstance)
```

Передаёт управление Instance->Init с аргументами Resource, /*bInstanced=*/ false. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает Instance->Init(Resource, /*bInstanced=*/ false)
```

<a id="sym-1360263"></a>

## UVectorFieldStatic::InitResource

Source/Runtime/Engine/Private/VectorField.cpp, строка 265 · function

```
void UVectorFieldStatic::InitResource()
```

AST · строки 265–276

```
267 Вызывает check(!Resource)
270 Вызывает UpdateCPUData(false)
272 Записывает в Resource значение new FVectorFieldStaticResource(this)
273 Вызывает Resource->AddRef()
275 Вызывает BeginInitResource(Resource)
```

<a id="sym-1360264"></a>

## UVectorFieldStatic::UpdateResource

Source/Runtime/Engine/Private/VectorField.cpp, строка 279 · function

```
void UVectorFieldStatic::UpdateResource()
```

AST · строки 279–288

```
281 Вызывает check(Resource)
284 Вызывает UpdateCPUData(false)
286 Объявляет — FVectorFieldStaticResource* StaticResource = (FVectorFieldStaticResource*)Resource;
287 Вызывает StaticResource->UpdateResource(this)
```

<a id="sym-1360265"></a>

## FVectorFieldTextureAccessorImpl::FVectorFieldTextureAccessorImpl

Source/Runtime/Engine/Private/VectorField.cpp, строка 295 · function

```
FVectorFieldTextureAccessorImpl::FVectorFieldTextureAccessorImpl(FVectorFieldResource * InResource)
```

AST · строки 295–298

```
296 Инициализирует — : Resource(InResource)
297 Пустое тело функции.
```

<a id="sym-1360266"></a>

## FVectorFieldTextureAccessorImpl::FVectorFieldTextureAccessorImpl

Source/Runtime/Engine/Private/VectorField.cpp, строка 300 · function

```
FVectorFieldTextureAccessorImpl::FVectorFieldTextureAccessorImpl(const FVectorFieldTextureAccessorImpl & rhs)
```

AST · строки 300–303

```
301 Инициализирует — : Resource(rhs.Resource)
302 Пустое тело функции.
```

<a id="sym-1360267"></a>

## FVectorFieldTextureAccessor::FVectorFieldTextureAccessor

Source/Runtime/Engine/Private/VectorField.cpp, строка 308 · function

```
FVectorFieldTextureAccessor::FVectorFieldTextureAccessor(UVectorField * InVectorField)
```

AST · строки 308–315

```
309 Инициализирует — : Impl(nullptr)
311 Если (UVectorFieldStatic* VectorFieldStatic = Cast<UVectorFieldStatic>(InVectorField))
313   Записывает в Impl значение MakeUnique<FVectorFieldTextureAccessorImpl>(VectorFieldStatic->Resource)
```

<a id="sym-1360268"></a>

## FVectorFieldTextureAccessor::FVectorFieldTextureAccessor

Source/Runtime/Engine/Private/VectorField.cpp, строка 317 · function

```
FVectorFieldTextureAccessor::FVectorFieldTextureAccessor(const FVectorFieldTextureAccessor & rhs)
```

AST · строки 317–324

```
318 Инициализирует — : Impl(nullptr)
320 Если (rhs.Impl)
322   Записывает в Impl значение MakeUnique<FVectorFieldTextureAccessorImpl>(rhs.Impl->Resource)
```

<a id="sym-1360269"></a>

## FVectorFieldTextureAccessor::~FVectorFieldTextureAccessor

Source/Runtime/Engine/Private/VectorField.cpp, строка 326 · function

```
FVectorFieldTextureAccessor::~FVectorFieldTextureAccessor()
```

AST · строки 326–329

```
327 Пустое тело функции.
```

<a id="sym-1360270"></a>

## FVectorFieldTextureAccessor::GetTexture

Source/Runtime/Engine/Private/VectorField.cpp, строка 331 · function

```
FRHITexture * FVectorFieldTextureAccessor::GetTexture() const
```

AST · строки 331–339

```
333 Если (Impl && Impl->Resource && Impl->Resource->VolumeTextureRHI)
335   Возвращает Impl->Resource->VolumeTextureRHI
338 Возвращает GBlackVolumeTexture->TextureRHI
```

<a id="sym-1360271"></a>

## UVectorFieldStatic::SetCPUAccessEnabled

Source/Runtime/Engine/Private/VectorField.cpp, строка 342 · function

```
void UVectorFieldStatic::SetCPUAccessEnabled()
```

AST · строки 342–346

```
344 Записывает в bAllowCPUAccess значение true
345 Вызывает UpdateCPUData(true)
```

<a id="sym-1360272"></a>

## UVectorFieldStatic::UpdateCPUData

Source/Runtime/Engine/Private/VectorField.cpp, строка 349 · function

```
void UVectorFieldStatic::UpdateCPUData(bool bDiscardData)
```

AST с фрагментами · строки 349–420

```
351 Если (bAllowCPUAccess)
356   Объявляет — FFloat16Color *Ptr = nullptr;
357   Вызывает SourceData.GetCopy((void**)&Ptr, bDiscardData)
360   Если (!ensure(Ptr))
362     Вызывает UE_LOGF(LogVectorField, Error, "Vector field data is not loaded.")
363     Завершает вызов без значения
367   Если (!ensure(SourceData.GetBulkDataSize() == (SizeX*SizeY*SizeZ) * sizeof(FFloat16Color)))
369     Вызывает UE_LOG(LogVectorField, Error, TEXT("Vector field bulk data size is different than expected. Expected %d bytes, got %" INT64_FMT "."), SizeX*SizeY*SizeZ, SourceData.GetBulkDataSize())
370     Вызывает FMemory::Free(Ptr)
371     Завершает вызов без значения
375   Если (bDiscardData && SourceData.IsBulkDataLoaded())
381     Вызывает UE_LOGF(LogVectorField, Warning, "SourceData.GetCopy() is supposed to unload the data after copying, but it is still loaded.")
384   Объявляет — const size_t SampleCount = SizeX * SizeY * SizeZ;
386   Объявляет — FMemoryWriter Ar(CPUData);
388   Ветка препроцессора — #if VECTOR_FIELD_DATA_AS_HALF
390     Объявляет — constexpr int32 SampleTypeSize = sizeof(FFloat16) * 3;
391     Объявляет — constexpr int32 SampleReadSize = sizeof(FFloat16) * 4;
392     Вызывает CPUData.Reset((SampleCount * SampleTypeSize) - SampleTypeSize + SampleReadSize)
394     Цикл — for (size_t SampleIt = 0; SampleIt < SampleCount; ++SampleIt)
396       Операция — Ar << Ptr[SampleIt].R
397       Операция — Ar << Ptr[SampleIt].G
398       Операция — Ar << Ptr[SampleIt].B
400     Ветка препроцессора — #else
402       Объявляет — constexpr int32 SampleTypeSize = sizeof(FVector3f);
403       Объявляет — constexpr int32 SampleReadSize = sizeof(FVector4f);
404       Вызывает CPUData.Reset((SampleCount * SampleTypeSize) - SampleTypeSize + SampleReadSize)
406       Цикл — for (size_t SampleIt = 0; SampleIt < SampleCount; ++SampleIt)
408         Объявляет — FVector3f Value(Ptr[SampleIt].R.GetFloat(), Ptr[SampleIt].G.GetFloat(), Ptr[SampleIt].B.GetFloat());
409         Операция — Ar << Value
413   Вызывает FMemory::Free(Ptr)
415 Иначе
418   Вызывает CPUData.Empty()
```

<a id="sym-1360273"></a>

## UVectorFieldStatic::FilteredSample

Source/Runtime/Engine/Private/VectorField.cpp, строка 422 · function

```
FVector UVectorFieldStatic::FilteredSample(const FVector & SamplePosition,const FVector & TilingAxes) const
```

AST · строки 422–477

```
424 Вызывает check(bAllowCPUAccess)
426 Объявляет — static auto FVectorClamp = [](const FVector& v, const FVector& a, const FVector& b) { return FVector(FMath::Clamp(v.X, a.X, b.X), FMath::Clamp(v.Y, a.Y, b.Y), FMath::Clamp(v.Z, a.Z, b.Z)); };
432 Объявляет — static auto FVectorFloor = [](const FVector& v) { return FVector(FGenericPlatformMath::FloorToDouble(v.X), FGenericPlatformMath::FloorToDouble(v.Y), FGenericPlatformMath::FloorToDouble(v.Z)); };
438 Объявляет — const FVector Size(SizeX, SizeY, SizeZ);
441 Объявляет — FVector Index0 = FVectorFloor(SamplePosition);
442 Объявляет — FVector Index1 = Index0 + FVector::OneVector;
445 Объявляет — FVector Fraction = SamplePosition - Index0;
447 Записывает в Index0 значение Index0 - TilingAxes * FVectorFloor(Index0 / Size) * Size
448 Записывает в Index1 значение Index1 - TilingAxes * FVectorFloor(Index1 / Size) * Size
450 Записывает в Index0 значение FVectorClamp(Index0, FVector::ZeroVector, Size - FVector::OneVector)
451 Записывает в Index1 значение FVectorClamp(Index1, FVector::ZeroVector, Size - FVector::OneVector)
456 Объявляет — FVector V000 = SampleInternal(int32(Index0.X + SizeX * Index0.Y + SizeX * SizeY * Index0.Z));
457 Объявляет — FVector V100 = SampleInternal(int32(Index1.X + SizeX * Index0.Y + SizeX * SizeY * Index0.Z));
458 Объявляет — FVector V010 = SampleInternal(int32(Index0.X + SizeX * Index1.Y + SizeX * SizeY * Index0.Z));
459 Объявляет — FVector V110 = SampleInternal(int32(Index1.X + SizeX * Index1.Y + SizeX * SizeY * Index0.Z));
460 Объявляет — FVector V001 = SampleInternal(int32(Index0.X + SizeX * Index0.Y + SizeX * SizeY * Index1.Z));
461 Объявляет — FVector V101 = SampleInternal(int32(Index1.X + SizeX * Index0.Y + SizeX * SizeY * Index1.Z));
462 Объявляет — FVector V011 = SampleInternal(int32(Index0.X + SizeX * Index1.Y + SizeX * SizeY * Index1.Z));
463 Объявляет — FVector V111 = SampleInternal(int32(Index1.X + SizeX * Index1.Y + SizeX * SizeY * Index1.Z));
466 Объявляет — FVector V00 = FMath::Lerp(V000, V100, Fraction.X);
467 Объявляет — FVector V01 = FMath::Lerp(V001, V101, Fraction.X);
468 Объявляет — FVector V10 = FMath::Lerp(V010, V110, Fraction.X);
469 Объявляет — FVector V11 = FMath::Lerp(V011, V111, Fraction.X);
472 Объявляет — FVector V0 = FMath::Lerp(V00, V10, Fraction.Y);
473 Объявляет — FVector V1 = FMath::Lerp(V01, V11, Fraction.Y);
476 Возвращает FMath::Lerp(V0, V1, Fraction.Z)
```

<a id="sym-1360274"></a>

## UVectorFieldStatic::FilteredSample::__anon15baf0af0302

Source/Runtime/Engine/Private/VectorField.cpp, строка 426 · function

```
UVectorFieldStatic::FilteredSample::__anon15baf0af0302(const FVector& v, const FVector& a, const FVector& b)
```

Лямбда AST · строки 426–430

```
426 Захват лямбды — []
427 Возвращает FVector(FMath::Clamp(v.X, a.X, b.X), FMath::Clamp(v.Y, a.Y, b.Y), FMath::Clamp(v.Z, a.Z, b.Z))
```

<a id="sym-1360275"></a>

## UVectorFieldStatic::FilteredSample::__anon15baf0af0402

Source/Runtime/Engine/Private/VectorField.cpp, строка 432 · function

```
UVectorFieldStatic::FilteredSample::__anon15baf0af0402(const FVector& v)
```

Лямбда AST · строки 432–436

```
432 Захват лямбды — []
433 Возвращает FVector(FGenericPlatformMath::FloorToDouble(v.X), FGenericPlatformMath::FloorToDouble(v.Y), FGenericPlatformMath::FloorToDouble(v.Z))
```

<a id="sym-1360276"></a>

## UVectorFieldStatic::Sample

Source/Runtime/Engine/Private/VectorField.cpp, строка 479 · function

```
FVector UVectorFieldStatic::Sample(const FIntVector & SamplePosition) const
```

AST · строки 479–489

```
481 Вызывает check(bAllowCPUAccess)
483 Объявляет — const int32 SampleX = FMath::Clamp(SamplePosition.X, 0, SizeX - 1);
484 Объявляет — const int32 SampleY = FMath::Clamp(SamplePosition.Y, 0, SizeY - 1);
485 Объявляет — const int32 SampleZ = FMath::Clamp(SamplePosition.Z, 0, SizeZ - 1);
486 Объявляет — const int32 SampleIndex = SampleX + SizeX * (SampleY + SampleZ * SizeY);
488 Возвращает SampleInternal(SampleIndex)
```

<a id="sym-1360277"></a>

## SampleInternalData

Source/Runtime/Engine/Private/VectorField.cpp, строка 491 · function

```
FVector SampleInternalData(TConstArrayView<FFloat16> Samples,int32 SampleIndex)
```

AST · строки 491–504

```
493 Объявляет — constexpr int32 ComponentCount = 3;
494 Объявляет — const int32 SampleOffset = SampleIndex * ComponentCount;
495 Объявляет — const FFloat16* HalfData = Samples.GetData();
496 Если (SampleOffset >= 0 && SampleOffset + ComponentCount <= Samples.Num())
498   Обновляет HalfData операцией += с SampleOffset
501 Объявляет — FVector4f Result;
502 Вызывает FPlatformMath::VectorLoadHalf(reinterpret_cast<float*>(&Result), reinterpret_cast<const uint16*>(HalfData))
503 Возвращает FVector(Result.X, Result.Y, Result.Z)
```

<a id="sym-1360278"></a>

## SampleInternalData

Source/Runtime/Engine/Private/VectorField.cpp, строка 506 · function

```
FVector SampleInternalData(TConstArrayView<float> Samples,int32 SampleIndex)
```

AST · строки 506–516

```
508 Объявляет — constexpr int32 ComponentCount = 3;
509 Объявляет — const int32 SampleOffset = SampleIndex * ComponentCount;
510 Объявляет — const float* FloatData = Samples.GetData();
511 Если (SampleOffset >= 0 && SampleOffset + ComponentCount <= Samples.Num())
513   Обновляет FloatData операцией += с SampleOffset
515 Возвращает FVector(FloatData[0], FloatData[1], FloatData[2])
```

<a id="sym-1360279"></a>

## UVectorFieldStatic::SampleInternal

Source/Runtime/Engine/Private/VectorField.cpp, строка 518 · function

```
FVector UVectorFieldStatic::SampleInternal(int32 SampleIndex) const
```

AST · строки 518–522

```
520 Вызывает check(bAllowCPUAccess)
521 Возвращает SampleInternalData(ReadCPUData(), SampleIndex)
```

<a id="sym-1360280"></a>

## UVectorFieldStatic::GetVolumeTextureRef

Source/Runtime/Engine/Private/VectorField.cpp, строка 524 · function

```
FRHITexture * UVectorFieldStatic::GetVolumeTextureRef()
```

AST · строки 524–535

```
526 Если (Resource)
528   Возвращает Resource->VolumeTextureRHI
530 Иначе
533   Возвращает GBlackVolumeTexture->TextureRHI
```

<a id="sym-1360281"></a>

## UVectorFieldStatic::ReleaseResource

Source/Runtime/Engine/Private/VectorField.cpp, строка 537 · function

```
void UVectorFieldStatic::ReleaseResource()
```

AST · строки 537–551

```
539 Если (Resource)
541   Объявляет — FVectorFieldResource* InResource = Resource;
542   Вызывает ENQUEUE_RENDER_COMMAND(ReleaseVectorFieldCommand)( [InResource](FRHICommandList& RHICmdList) { InResource->ReleaseResource(); // Decrement the refcount and possibly delete (see refs from FVectorFieldInstance). InResource->Release(); })
549   Записывает в Resource значение nullptr
```

<a id="sym-1360282"></a>

## UVectorFieldStatic::ReleaseResource::__anon15baf0af0502

Source/Runtime/Engine/Private/VectorField.cpp, строка 544 · function

```
UVectorFieldStatic::ReleaseResource::__anon15baf0af0502(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 544–548

```
543 Захват лямбды — [InResource]
545 Вызывает InResource->ReleaseResource()
547 Вызывает InResource->Release()
```

<a id="sym-1360283"></a>

## UVectorFieldStatic::Serialize

Source/Runtime/Engine/Private/VectorField.cpp, строка 553 · function

```
void UVectorFieldStatic::Serialize(FArchive & Ar)
```

AST · строки 553–564

```
555 Вызывает Super::Serialize(Ar)
558 Если (Ar.IsCooking())
560   Вызывает SourceData.SetBulkDataFlags(BULKDATA_ForceInlinePayload | BULKDATA_SingleUse)
563 Вызывает SourceData.Serialize(Ar, this, INDEX_NONE, false)
```

<a id="sym-1360284"></a>

## UVectorFieldStatic::PostLoad

Source/Runtime/Engine/Private/VectorField.cpp, строка 566 · function

```
void UVectorFieldStatic::PostLoad()
```

AST · строки 566–583

```
568 Вызывает Super::PostLoad()
570 Если ( !IsTemplate() )
572   Вызывает InitResource()
575 Ветка препроцессора — #if WITH_EDITORONLY_DATA
576   Если (!SourceFilePath_DEPRECATED.IsEmpty() && AssetImportData)
578     Объявляет — FAssetImportInfo Info;
579     Вызывает Info.Insert(FAssetImportInfo::FSourceFile(SourceFilePath_DEPRECATED))
580     Записывает в AssetImportData->SourceData значение MoveTemp(Info)
```

<a id="sym-1360285"></a>

## UVectorFieldStatic::BeginDestroy

Source/Runtime/Engine/Private/VectorField.cpp, строка 585 · function

```
void UVectorFieldStatic::BeginDestroy()
```

AST · строки 585–589

```
587 Вызывает ReleaseResource()
588 Вызывает Super::BeginDestroy()
```

<a id="sym-1360286"></a>

## UVectorFieldStatic::GetResourceSizeEx

Source/Runtime/Engine/Private/VectorField.cpp, строка 591 · function

```
void UVectorFieldStatic::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 591–604

```
593 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
595 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(CPUData.GetAllocatedSize())
596 Если (SourceData.IsBulkDataLoaded())
598   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(SourceData.GetBulkDataSize())
600 Если (Resource)
602   Вызывает ((const FVectorFieldStaticResource*)Resource)->GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-1360287"></a>

## UVectorFieldStatic::PostEditChangeProperty

Source/Runtime/Engine/Private/VectorField.cpp, строка 607 · function

```
void UVectorFieldStatic::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 607–611

```
609 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
610 Вызывает UpdateResource()
```

<a id="sym-1360288"></a>

## UVectorFieldStatic::GetAssetRegistryTags

Source/Runtime/Engine/Private/VectorField.cpp, строка 615 · function

```
void UVectorFieldStatic::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 615–620

```
617 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
618 Вызывает Super::GetAssetRegistryTags(OutTags)
619 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1360289"></a>

## UVectorFieldStatic::GetAssetRegistryTags

Source/Runtime/Engine/Private/VectorField.cpp, строка 622 · function

```
void UVectorFieldStatic::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 622–630

```
624 Если (AssetImportData)
626   Вызывает Context.AddTag( FAssetRegistryTag(SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden) )
629 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-1360290"></a>

## UVectorFieldStatic::PostInitProperties

Source/Runtime/Engine/Private/VectorField.cpp, строка 632 · function

```
void UVectorFieldStatic::PostInitProperties()
```

AST · строки 632–640

```
634 Если (!HasAnyFlags(RF_ClassDefaultObject))
636   Записывает в AssetImportData значение NewObject<UAssetImportData>(this, TEXT("AssetImportData"))
639 Вызывает Super::PostInitProperties()
```

<a id="sym-1360291"></a>

## FVectorFieldCollectorResources::FVectorFieldCollectorResources

Source/Runtime/Engine/Private/VectorField.cpp, строка 646 · function

```
FVectorFieldCollectorResources::FVectorFieldCollectorResources(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 646–647

```
647 Инициализирует — : VisualizationVertexFactory(InFeatureLevel)
647 Пустое тело функции.
```

<a id="sym-1360292"></a>

## FVectorFieldCollectorResources::~FVectorFieldCollectorResources

Source/Runtime/Engine/Private/VectorField.cpp, строка 651 · function

```
FVectorFieldCollectorResources::~FVectorFieldCollectorResources()
```

Передаёт управление VisualizationVertexFactory.ReleaseResource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 651–654

```
653 Вызывает VisualizationVertexFactory.ReleaseResource()
```

<a id="sym-1360293"></a>

## FVectorFieldSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/VectorField.cpp, строка 664 · function

```
SIZE_T FVectorFieldSceneProxy::GetTypeHash() const
```

AST · строки 664–668

```
666 Объявляет — static size_t UniquePointer;
667 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1360294"></a>

## FVectorFieldSceneProxy::FVectorFieldSceneProxy

Source/Runtime/Engine/Private/VectorField.cpp, строка 671 · function

```
FVectorFieldSceneProxy::FVectorFieldSceneProxy(UVectorFieldComponent * VectorFieldComponent)
```

AST · строки 671–679

```
672 Инициализирует — : FPrimitiveSceneProxy(VectorFieldComponent) , VisualizationVertexFactory(GetScene().GetFeatureLevel())
675 Записывает в bWillEverBeLit значение false
676 Записывает в VectorFieldInstance значение VectorFieldComponent->VectorFieldInstance
677 Вызывает check(VectorFieldInstance->Resource)
678 Вызывает check(VectorFieldInstance)
```

<a id="sym-1360295"></a>

## FVectorFieldSceneProxy::~FVectorFieldSceneProxy

Source/Runtime/Engine/Private/VectorField.cpp, строка 682 · function

```
FVectorFieldSceneProxy::~FVectorFieldSceneProxy()
```

Передаёт управление VisualizationVertexFactory.ReleaseResource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 682–685

```
684 Вызывает VisualizationVertexFactory.ReleaseResource()
```

<a id="sym-1360296"></a>

## FVectorFieldSceneProxy::CreateRenderThreadResources

Source/Runtime/Engine/Private/VectorField.cpp, строка 692 · function

```
void FVectorFieldSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

Передаёт управление VisualizationVertexFactory.InitResource с аргументами RHICmdList. Сам вызов записан как отдельная инструкция.

AST · строки 692–695

```
694 Вызывает VisualizationVertexFactory.InitResource(RHICmdList)
```

<a id="sym-1360297"></a>

## FVectorFieldSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Private/VectorField.cpp, строка 697 · function

```
void FVectorFieldSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 697–719

```
699 Вызывает QUICK_SCOPE_CYCLE_COUNTER( STAT_VectorFieldSceneProxy_GetDynamicMeshElements )
701 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
703   Если (VisibilityMap & (1 << ViewIndex))
705     Объявляет — const FSceneView* View = Views[ViewIndex];
706     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
707     Вызывает DrawVectorFieldBounds(PDI, View, VectorFieldInstance)
710     Если (IsSelected() || View->Family->EngineShowFlags.VectorFields)
712       Объявляет — FVectorFieldCollectorResources& CollectorResources = Collector.AllocateOneFrameResource<FVectorFieldCollectorResources>(View->GetFeatureLevel());
713       Вызывает CollectorResources.VisualizationVertexFactory.InitResource(Collector.GetRHICommandList())
715       Вызывает GetVectorFieldMesh(&CollectorResources.VisualizationVertexFactory, VectorFieldInstance, ViewIndex, Collector)
```

<a id="sym-1360298"></a>

## FVectorFieldSceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/VectorField.cpp, строка 724 · function

```
FPrimitiveViewRelevance FVectorFieldSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 724–731

```
726 Объявляет — FPrimitiveViewRelevance Result;
727 Записывает в Result.bDrawRelevance значение IsShown(View)
728 Записывает в Result.bDynamicRelevance значение true
729 Записывает в Result.bOpaque значение true
730 Возвращает Result
```

<a id="sym-1360299"></a>

## FVectorFieldSceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Private/VectorField.cpp, строка 736 · function

```
uint32 FVectorFieldSceneProxy::GetMemoryFootprint() const
```

AST · строки 736–739

```
738 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-1360300"></a>

## UVectorFieldComponent::UVectorFieldComponent

Source/Runtime/Engine/Private/VectorField.cpp, строка 752 · function

```
UVectorFieldComponent::UVectorFieldComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 752–758

```
753 Инициализирует — : Super(ObjectInitializer)
755 Вызывает SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
756 Записывает в bHiddenInGame значение true
757 Записывает в Intensity значение 1.0f
```

<a id="sym-1360301"></a>

## UVectorFieldComponent::CreateSceneProxy

Source/Runtime/Engine/Private/VectorField.cpp, строка 761 · function

```
FPrimitiveSceneProxy * UVectorFieldComponent::CreateSceneProxy()
```

AST · строки 761–769

```
763 Объявляет — FPrimitiveSceneProxy* Proxy = NULL;
764 Если (VectorFieldInstance)
766   Записывает в Proxy значение new FVectorFieldSceneProxy(this)
768 Возвращает Proxy
```

<a id="sym-1360302"></a>

## UVectorFieldComponent::CalcBounds

Source/Runtime/Engine/Private/VectorField.cpp, строка 771 · function

```
FBoxSphereBounds UVectorFieldComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 771–785

```
773 Объявляет — FBoxSphereBounds NewBounds;
774 Записывает в NewBounds.Origin значение FVector(0.0f)
775 Записывает в NewBounds.BoxExtent значение FVector(0.0f)
776 Записывает в NewBounds.SphereRadius значение 0.0f
778 Если ( VectorField )
780   Вызывает VectorField->Bounds.GetCenterAndExtents( NewBounds.Origin, NewBounds.BoxExtent )
781   Записывает в NewBounds.SphereRadius значение NewBounds.BoxExtent.Size()
784 Возвращает NewBounds.TransformBy( LocalToWorld )
```

<a id="sym-1360303"></a>

## UVectorFieldComponent::GetUsedMaterials

Source/Runtime/Engine/Private/VectorField.cpp, строка 787 · function

```
void UVectorFieldComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

AST · строки 787–793

```
789 Если (GEngine->LevelColorationUnlitMaterial != nullptr)
791   Вызывает OutMaterials.Add(GEngine->LevelColorationUnlitMaterial)
```

<a id="sym-1360304"></a>

## UVectorFieldComponent::OnRegister

Source/Runtime/Engine/Private/VectorField.cpp, строка 795 · function

```
void UVectorFieldComponent::OnRegister()
```

AST · строки 795–823

```
797 Вызывает Super::OnRegister()
799 Если (VectorField)
801   Если (bPreviewVectorField)
803     Объявляет — FVectorFieldInstance* Instance = new FVectorFieldInstance();
804     Вызывает VectorField->InitInstance(Instance, /*bPreviewInstance=*/ true)
805     Вызывает Instance->UpdateTransforms(GetComponentTransform().ToMatrixWithScale())
806     Записывает в VectorFieldInstance значение Instance
808   Иначе
810     Объявляет — UWorld* World = GetWorld();
811     Если (World && World->Scene && World->Scene->GetFXSystem())
814       Вызывает check(FXSystem == NULL)
815       Записывает в FXSystem значение World->Scene->GetFXSystem()
816       Вызывает check(FXSystem != NULL)
819       Вызывает FXSystem->AddVectorField(this)
```

<a id="sym-1360305"></a>

## UVectorFieldComponent::OnUnregister

Source/Runtime/Engine/Private/VectorField.cpp, строка 826 · function

```
void UVectorFieldComponent::OnUnregister()
```

AST · строки 826–849

```
828 Если (bPreviewVectorField)
830   Если (VectorFieldInstance)
832     Объявляет — FVectorFieldInstance* InVectorFieldInstance = VectorFieldInstance;
833     Вызывает ENQUEUE_RENDER_COMMAND(FDestroyVectorFieldInstanceCommand)( [InVectorFieldInstance](FRHICommandList& RHICmdList) { delete InVectorFieldInstance; })
838     Записывает в VectorFieldInstance значение nullptr
841 Иначе
841   Если (VectorFieldInstance)
843     Вызывает check(FXSystem != NULL)
845     Вызывает FXSystem->RemoveVectorField(this)
847 Записывает в FXSystem значение NULL
848 Вызывает Super::OnUnregister()
```

<a id="sym-1360306"></a>

## UVectorFieldComponent::OnUnregister::__anon15baf0af0602

Source/Runtime/Engine/Private/VectorField.cpp, строка 835 · function

```
UVectorFieldComponent::OnUnregister::__anon15baf0af0602(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 835–837

```
834 Захват лямбды — [InVectorFieldInstance]
836 Операция — delete InVectorFieldInstance
```

<a id="sym-1360307"></a>

## UVectorFieldComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Private/VectorField.cpp, строка 852 · function

```
void UVectorFieldComponent::SendRenderTransform_Concurrent()
```

AST · строки 852–859

```
854 Вызывает Super::SendRenderTransform_Concurrent()
855 Если (FXSystem)
857   Вызывает FXSystem->UpdateVectorField(this)
```

<a id="sym-1360308"></a>

## UVectorFieldComponent::SetIntensity

Source/Runtime/Engine/Private/VectorField.cpp, строка 862 · function

```
void UVectorFieldComponent::SetIntensity(float NewIntensity)
```

AST · строки 862–869

```
864 Записывает в Intensity значение NewIntensity
865 Если (FXSystem)
867   Вызывает FXSystem->UpdateVectorField(this)
```

<a id="sym-1360309"></a>

## UVectorFieldComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/VectorField.cpp, строка 873 · function

```
void UVectorFieldComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 873–883

```
875 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
876 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == TEXT("VectorField"))
878   Если (VectorField && !VectorField->IsA(UVectorFieldStatic::StaticClass()))
880     Записывает в VectorField значение NULL
```

<a id="sym-1360310"></a>

## SHADER_PARAMETER

Source/Runtime/Engine/Private/VectorField.cpp, строка 896 · prototype

```
FCompositeAnimatedVectorFieldUniformParameters, SHADER_PARAMETER(FVector4f,FrameA)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1360311"></a>

## FCompositeAnimatedVectorFieldCS::DECLARE_SHADER_TYPE

Source/Runtime/Engine/Private/VectorField.cpp, строка 917 · prototype

```
FCompositeAnimatedVectorFieldCS::DECLARE_SHADER_TYPE(FCompositeAnimatedVectorFieldCS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1360312"></a>

## FCompositeAnimatedVectorFieldCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/VectorField.cpp, строка 920 · function

```
bool FCompositeAnimatedVectorFieldCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 920–923

```
922 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1360313"></a>

## FCompositeAnimatedVectorFieldCS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/VectorField.cpp, строка 925 · function

```
void FCompositeAnimatedVectorFieldCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 925–932

```
927 Вызывает FGlobalShader::ModifyCompilationEnvironment( Parameters, OutEnvironment )
928 Вызывает OutEnvironment.SetDefine( TEXT("THREADS_X"), THREADS_PER_AXIS )
929 Вызывает OutEnvironment.SetDefine( TEXT("THREADS_Y"), THREADS_PER_AXIS )
930 Вызывает OutEnvironment.SetDefine( TEXT("THREADS_Z"), THREADS_PER_AXIS )
931 Вызывает OutEnvironment.SetDefine( TEXT("COMPOSITE_ANIMATED"), 1 )
```

<a id="sym-1360314"></a>

## FCompositeAnimatedVectorFieldCS::FCompositeAnimatedVectorFieldCS

Source/Runtime/Engine/Private/VectorField.cpp, строка 935 · function

```
FCompositeAnimatedVectorFieldCS::FCompositeAnimatedVectorFieldCS()
```

AST · строки 935–937

```
936 Пустое тело функции.
```

<a id="sym-1360315"></a>

## FCompositeAnimatedVectorFieldCS::FCompositeAnimatedVectorFieldCS

Source/Runtime/Engine/Private/VectorField.cpp, строка 940 · function

```
FCompositeAnimatedVectorFieldCS::FCompositeAnimatedVectorFieldCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 940–949

```
941 Инициализирует — : FGlobalShader(Initializer)
943 Вызывает AtlasTexture.Bind( Initializer.ParameterMap, TEXT("AtlasTexture") )
944 Вызывает AtlasTextureSampler.Bind( Initializer.ParameterMap, TEXT("AtlasTextureSampler") )
945 Вызывает NoiseVolumeTexture.Bind( Initializer.ParameterMap, TEXT("NoiseVolumeTexture") )
946 Вызывает NoiseVolumeTextureSampler.Bind( Initializer.ParameterMap, TEXT("NoiseVolumeTextureSampler") )
947 Вызывает OutVolumeTexture.Bind( Initializer.ParameterMap, TEXT("OutVolumeTexture") )
948 Вызывает OutVolumeTextureSampler.Bind( Initializer.ParameterMap, TEXT("OutVolumeTextureSampler") )
```

<a id="sym-1360316"></a>

## FCompositeAnimatedVectorFieldCS::SetParameters

Source/Runtime/Engine/Private/VectorField.cpp, строка 951 · function

```
void FCompositeAnimatedVectorFieldCS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FCompositeAnimatedVectorFieldUniformBufferRef & UniformBuffer,FRHIUnorderedAccessView * VolumeTextureUAV,FRHITexture * AtlasTextureRHI,FRHITexture * NoiseVolumeTextureRHI)
```

AST · строки 951–965

```
958 Вызывает SetUniformBufferParameter(BatchedParameters, GetUniformBufferParameter<FCompositeAnimatedVectorFieldUniformParameters>(), UniformBuffer)
960 Объявляет — FRHISamplerState* SamplerStateLinear = TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI();
962 Вызывает SetUAVParameter(BatchedParameters, OutVolumeTexture, VolumeTextureUAV)
963 Вызывает SetTextureParameter(BatchedParameters, AtlasTexture, AtlasTextureSampler, SamplerStateLinear, AtlasTextureRHI)
964 Вызывает SetTextureParameter(BatchedParameters, NoiseVolumeTexture, NoiseVolumeTextureSampler, SamplerStateLinear, NoiseVolumeTextureRHI)
```

<a id="sym-1360317"></a>

## FCompositeAnimatedVectorFieldCS::UnsetParameters

Source/Runtime/Engine/Private/VectorField.cpp, строка 967 · function

```
void FCompositeAnimatedVectorFieldCS::UnsetParameters(FRHIBatchedShaderUnbinds & BatchedUnbinds)
```

Передаёт управление UnsetUAVParameter с аргументами BatchedUnbinds, OutVolumeTexture. Сам вызов записан как отдельная инструкция.

AST · строки 967–970

```
969 Вызывает UnsetUAVParameter(BatchedUnbinds, OutVolumeTexture)
```

<a id="sym-1360318"></a>

## FCompositeAnimatedVectorFieldCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/VectorField.cpp, строка 974 · prototype

```
FCompositeAnimatedVectorFieldCS::LAYOUT_FIELD(FShaderResourceParameter,AtlasTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Vector field volume textures to composite.
```

<a id="sym-1360319"></a>

## FCompositeAnimatedVectorFieldCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/VectorField.cpp, строка 975 · prototype

```
FCompositeAnimatedVectorFieldCS::LAYOUT_FIELD(FShaderResourceParameter,AtlasTextureSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1360320"></a>

## FCompositeAnimatedVectorFieldCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/VectorField.cpp, строка 977 · prototype

```
FCompositeAnimatedVectorFieldCS::LAYOUT_FIELD(FShaderResourceParameter,NoiseVolumeTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Volume texture to sample as noise.
```

<a id="sym-1360321"></a>

## FCompositeAnimatedVectorFieldCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/VectorField.cpp, строка 978 · prototype

```
FCompositeAnimatedVectorFieldCS::LAYOUT_FIELD(FShaderResourceParameter,NoiseVolumeTextureSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1360322"></a>

## FCompositeAnimatedVectorFieldCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/VectorField.cpp, строка 980 · prototype

```
FCompositeAnimatedVectorFieldCS::LAYOUT_FIELD(FShaderResourceParameter,OutVolumeTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The global vector field volume texture to write to.
```

<a id="sym-1360323"></a>

## FCompositeAnimatedVectorFieldCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/VectorField.cpp, строка 981 · prototype

```
FCompositeAnimatedVectorFieldCS::LAYOUT_FIELD(FShaderResourceParameter,OutVolumeTextureSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1360324"></a>

## FVectorFieldAnimatedResource::FVectorFieldAnimatedResource

Source/Runtime/Engine/Private/VectorField.cpp, строка 1010 · function

```
FVectorFieldAnimatedResource::FVectorFieldAnimatedResource(UVectorFieldAnimated * InVectorField)
```

AST · строки 1010–1019

```
1011 Инициализирует — : AnimatedVectorField(InVectorField) , FrameTime(0.0f)
1014 Записывает в SizeX значение InVectorField->VolumeSizeX
1015 Записывает в SizeY значение InVectorField->VolumeSizeY
1016 Записывает в SizeZ значение InVectorField->VolumeSizeZ
1017 Записывает в Intensity значение InVectorField->Intensity
1018 Записывает в LocalBounds значение InVectorField->Bounds
```

<a id="sym-1360325"></a>

## FVectorFieldAnimatedResource::InitRHI

Source/Runtime/Engine/Private/VectorField.cpp, строка 1024 · function

```
void FVectorFieldAnimatedResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST с фрагментами · строки 1024–1050

```
1026 Если (GSupportsTexture3D)
1028   Вызывает check(SizeX > 0)
1029   Вызывает check(SizeY > 0)
1030   Вызывает check(SizeZ > 0)
1031   Вызывает UE_LOG(LogVectorField,Verbose,TEXT("InitRHI for 0x%016" PTRINT_x_FMT " %dx%dx%d"),(PTRINT)this,SizeX,SizeY,SizeZ)
1033   Объявляет — ETextureCreateFlags TexCreateFlags = TexCreate_None;
1034   Если (GetFeatureLevel() >= ERHIFeatureLevel::SM5)
1036     Записывает в TexCreateFlags значение TexCreate_ShaderResource | TexCreate_UAV
1039   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create3D(TEXT("FVectorFieldAnimatedResource"), SizeX, SizeY, SizeZ, PF_FloatRGBA) .SetFlags(TexCreateFlags);
1043   Записывает в VolumeTextureRHI значение RHICmdList.CreateTexture(Desc)
1045   Если (GetFeatureLevel() >= ERHIFeatureLevel::SM5)
1047     Записывает в VolumeTextureUAV значение RHICmdList.CreateUnorderedAccessView(VolumeTextureRHI, FRHIViewDesc::CreateTextureUAV().SetDimensionFromTexture(VolumeTextureRHI))
```

<a id="sym-1360326"></a>

## FVectorFieldAnimatedResource::ReleaseRHI

Source/Runtime/Engine/Private/VectorField.cpp, строка 1055 · function

```
void FVectorFieldAnimatedResource::ReleaseRHI()
```

AST · строки 1055–1059

```
1057 Вызывает VolumeTextureUAV.SafeRelease()
1058 Вызывает FVectorFieldResource::ReleaseRHI()
```

<a id="sym-1360327"></a>

## FVectorFieldAnimatedResource::Update

Source/Runtime/Engine/Private/VectorField.cpp, строка 1065 · function

```
void FVectorFieldAnimatedResource::Update(FRHICommandListImmediate & RHICmdList,float DeltaSeconds)
```

AST · строки 1065–1143

```
1067 Вызывает check(IsInRenderingThread())
1069 Если (GetFeatureLevel() >= ERHIFeatureLevel::SM5 && AnimatedVectorField && AnimatedVectorField->Texture && AnimatedVectorField->Texture->GetResource())
1071   Вызывает SCOPED_DRAW_EVENT(RHICmdList, AnimateVectorField)
1074   Обновляет FrameTime операцией += с AnimatedVectorField->FramesPerSecond * DeltaSeconds
1077   Объявляет — const int32 FrameA_Unclamped = FMath::TruncToInt(FrameTime);
1078   Объявляет — const int32 FrameA = AnimatedVectorField->bLoop ? (FrameA_Unclamped % AnimatedVectorField->FrameCount) : FMath::Min<int32>(FrameA_Unclamped, AnimatedVectorField->FrameCount - 1);
1081   Объявляет — const int32 FrameA_X = FrameA % AnimatedVectorField->SubImagesX;
1082   Объявляет — const int32 FrameA_Y = FrameA / AnimatedVectorField->SubImagesX;
1084   Объявляет — const int32 FrameB_Unclamped = FrameA + 1;
1085   Объявляет — const int32 FrameB = AnimatedVectorField->bLoop ? (FrameB_Unclamped % AnimatedVectorField->FrameCount) : FMath::Min<int32>(FrameB_Unclamped, AnimatedVectorField->FrameCount - 1);
1088   Объявляет — const int32 FrameB_X = FrameB % AnimatedVectorField->SubImagesX;
1089   Объявляет — const int32 FrameB_Y = FrameB / AnimatedVectorField->SubImagesX;
1091   Объявляет — FCompositeAnimatedVectorFieldUniformParameters Parameters;
1092   Объявляет — const FVector2D AtlasScale( 1.0f / AnimatedVectorField->SubImagesX, 1.0f / AnimatedVectorField->SubImagesY);
1095   Записывает в Parameters.FrameA значение FVector4f( AtlasScale.X, AtlasScale.Y, FrameA_X * AtlasScale.X, FrameA_Y * AtlasScale.Y )
1100   Записывает в Parameters.FrameB значение FVector4f( AtlasScale.X, AtlasScale.Y, FrameB_X * AtlasScale.X, FrameB_Y * AtlasScale.Y )
1105   Записывает в Parameters.VoxelSize значение FVector3f(1.0f / SizeX, 1.0f / SizeY, 1.0f / SizeZ)
1106   Записывает в Parameters.FrameLerp значение FMath::Fractional(FrameTime)
1107   Записывает в Parameters.NoiseScale значение AnimatedVectorField->NoiseScale
1108   Записывает в Parameters.NoiseMax значение AnimatedVectorField->NoiseMax
1109   Записывает в Parameters.Op значение (uint32)AnimatedVectorField->ConstructionOp
1111   Объявляет — FCompositeAnimatedVectorFieldUniformBufferRef UniformBuffer = FCompositeAnimatedVectorFieldUniformBufferRef::CreateUniformBufferImmediate(Parameters, UniformBuffer_SingleDraw);
1114   Объявляет — TShaderMapRef<FCompositeAnimatedVectorFieldCS> CompositeCS(GetGlobalShaderMap(GetFeatureLevel()));
1115   Объявляет — FRHITexture* NoiseVolumeTextureRHI = GBlackVolumeTexture->TextureRHI;
1116   Если (AnimatedVectorField->NoiseField && AnimatedVectorField->NoiseField->Resource)
1118     Записывает в NoiseVolumeTextureRHI значение AnimatedVectorField->NoiseField->Resource->VolumeTextureRHI
1121   Вызывает RHICmdList.Transition(FRHITransitionInfo(VolumeTextureUAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
1122   Вызывает SetComputePipelineState(RHICmdList, CompositeCS.GetComputeShader())
1124   Вызывает SetShaderParametersLegacyCS( RHICmdList, CompositeCS, UniformBuffer, VolumeTextureUAV, AnimatedVectorField->Texture->GetResource()->TextureRHI, NoiseVolumeTextureRHI)
1132   Вызывает DispatchComputeShader( RHICmdList, CompositeCS.GetShader(), SizeX / THREADS_PER_AXIS, SizeY / THREADS_PER_AXIS, SizeZ / THREADS_PER_AXIS )
1139   Вызывает UnsetShaderParametersLegacyCS(RHICmdList, CompositeCS)
1141   Вызывает RHICmdList.Transition(FRHITransitionInfo(VolumeTextureUAV, ERHIAccess::UAVCompute, ERHIAccess::SRVMask))
```

<a id="sym-1360328"></a>

## FVectorFieldAnimatedResource::ResetVectorField

Source/Runtime/Engine/Private/VectorField.cpp, строка 1148 · function

```
void FVectorFieldAnimatedResource::ResetVectorField()
```

Выполняет присваивание FrameTime из 0.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1148–1151

```
1150 Записывает в FrameTime значение 0.0f
```

<a id="sym-1360329"></a>

## UVectorFieldAnimated::UVectorFieldAnimated

Source/Runtime/Engine/Private/VectorField.cpp, строка 1154 · function

```
UVectorFieldAnimated::UVectorFieldAnimated(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1154–1163

```
1155 Инициализирует — : Super(ObjectInitializer)
1157 Записывает в VolumeSizeX значение 16
1158 Записывает в VolumeSizeY значение 16
1159 Записывает в VolumeSizeZ значение 16
1160 Записывает в Bounds.Min значение FVector(-0.5f, -0.5f, -0.5f)
1161 Записывает в Bounds.Max значение FVector(0.5, 0.5, 0.5)
```

<a id="sym-1360330"></a>

## UVectorFieldAnimated::InitInstance

Source/Runtime/Engine/Private/VectorField.cpp, строка 1166 · function

```
void UVectorFieldAnimated::InitInstance(FVectorFieldInstance * Instance,bool bPreviewInstance)
```

AST · строки 1166–1177

```
1168 Если (FApp::CanEverRender())
1170   Объявляет — FVectorFieldAnimatedResource* Resource = new FVectorFieldAnimatedResource(this);
1171   Если (!bPreviewInstance)
1173     Вызывает BeginInitResource(Resource)
1175   Вызывает Instance->Init(Resource, /*bInstanced=*/ true)
```

<a id="sym-1360331"></a>

## ClampVolumeSize

Source/Runtime/Engine/Private/VectorField.cpp, строка 1179 · function

```
int32 ClampVolumeSize(int32 InVolumeSize)
```

AST · строки 1179–1184

```
1181 Объявляет — const int32 ClampedVolumeSize = FMath::Clamp<int32>(1 << FMath::CeilLogTwo(InVolumeSize), MIN_ANIMATED_VECTOR_FIELD_SIZE, MAX_ANIMATED_VECTOR_FIELD_SIZE);
1183 Возвращает ClampedVolumeSize
```

<a id="sym-1360332"></a>

## UVectorFieldAnimated::PostEditChangeProperty

Source/Runtime/Engine/Private/VectorField.cpp, строка 1187 · function

```
void UVectorFieldAnimated::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1187–1203

```
1189 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1190 Записывает в VolumeSizeX значение ClampVolumeSize(VolumeSizeX)
1191 Записывает в VolumeSizeY значение ClampVolumeSize(VolumeSizeY)
1192 Записывает в VolumeSizeZ значение ClampVolumeSize(VolumeSizeZ)
1193 Записывает в SubImagesX значение FMath::Max<int32>(SubImagesX, 1)
1194 Записывает в SubImagesY значение FMath::Max<int32>(SubImagesY, 1)
1195 Записывает в FrameCount значение FMath::Max<int32>(FrameCount, 0)
1199 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == TEXT("VolumeSize"))
1201   Объявляет — FGlobalComponentReregisterContext ReregisterComponents;
```

<a id="sym-1360333"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Private/VectorField.h, строка 32 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVectorField,VECTOR_FIELD_LOG_VERBOSITY,VECTOR_FIELD_LOG_VERBOSITY)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1360334"></a>

## FVectorFieldResource::FVectorFieldResource

Source/Runtime/Engine/Private/VectorField.h, строка 55 · prototype

```
FVectorFieldResource::FVectorFieldResource()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1360335"></a>

## FVectorFieldResource::ReleaseRHI

Source/Runtime/Engine/Private/VectorField.h, строка 60 · prototype

```
void FVectorFieldResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360248)

Комментарий исходника

```
Release RHI resources.
```

<a id="sym-1360336"></a>

## FVectorFieldResource::Update

Source/Runtime/Engine/Private/VectorField.h, строка 66 · function

```
void FVectorFieldResource::Update(FRHICommandListImmediate & RHICmdList,float DeltaSeconds)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1360337"></a>

## FVectorFieldResource::ResetVectorField

Source/Runtime/Engine/Private/VectorField.h, строка 71 · function

```
void FVectorFieldResource::ResetVectorField()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1360338"></a>

## FVectorFieldResource::AddRef

Source/Runtime/Engine/Private/VectorField.h, строка 75 · function

```
uint32 FVectorFieldResource::AddRef() const
```

AST · строки 75–78

```
77 Возвращает (uint32)NumRefs.Increment()
```

<a id="sym-1360339"></a>

## FVectorFieldResource::Release

Source/Runtime/Engine/Private/VectorField.h, строка 80 · function

```
uint32 FVectorFieldResource::Release() const
```

AST · строки 80–88

```
82 Объявляет — uint32 NewValue = (uint32)NumRefs.Decrement();
83 Если (NewValue == 0)
85   Операция — delete this
87 Возвращает NewValue
```

<a id="sym-1360340"></a>

## FVectorFieldResource::~FVectorFieldResource

Source/Runtime/Engine/Private/VectorField.h, строка 92 · prototype

```
FVectorFieldResource::~FVectorFieldResource()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360247)

<a id="sym-1360341"></a>

## FVectorFieldInstance::FVectorFieldInstance

Source/Runtime/Engine/Private/VectorField.h, строка 131 · function

```
FVectorFieldInstance::FVectorFieldInstance()
```

AST · строки 131–145

```
132 Инициализирует — : Resource(NULL) , VolumeToWorldNoScale(FMatrix::Identity) , WorldToVolume(FMatrix::Identity) , VolumeToWorld(FMatrix::Identity) , Tightness(0.0f) , Intensity(0.0f) , Index(INDEX_NONE) , bTileX(false) , bTileY(false) , bTileZ(false) , bUseFixDT(false) , bInstancedResource(false)
144 Пустое тело функции.
```

<a id="sym-1360342"></a>

## FVectorFieldInstance::~FVectorFieldInstance

Source/Runtime/Engine/Private/VectorField.h, строка 148 · prototype

```
FVectorFieldInstance::~FVectorFieldInstance()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360249)

Комментарий исходника

```
Destructor.
```

<a id="sym-1360343"></a>

## FVectorFieldInstance::Init

Source/Runtime/Engine/Private/VectorField.h, строка 155 · prototype

```
void FVectorFieldInstance::Init(FVectorFieldResource * InResource,bool bInstanced)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360251)

Комментарий исходника

```
Initializes the instance for the given resource.
@param InResource - The resource to be used by this instance.
@param bInstanced - true if the resource is instanced and ownership is being transferred.
```

<a id="sym-1360344"></a>

## FVectorFieldInstance::UpdateTransforms

Source/Runtime/Engine/Private/VectorField.h, строка 161 · prototype

```
void FVectorFieldInstance::UpdateTransforms(const FMatrix & LocalToWorld)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360252)

Комментарий исходника

```
Update the transforms for this vector field instance.
@param LocalToWorld - Transform from local space to world space.
```

<a id="sym-1360345"></a>

## FVectorFieldVisualizationVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Private/VectorFieldVisualization.cpp, строка 32 · prototype

```
FVectorFieldVisualizationVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT(FVectorFieldVisualizationVertexFactoryShaderParameters,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1360346"></a>

## FVectorFieldVisualizationVertexFactoryShaderParameters::Bind

Source/Runtime/Engine/Private/VectorFieldVisualization.cpp, строка 34 · function

```
void FVectorFieldVisualizationVertexFactoryShaderParameters::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 34–38

```
36 Вызывает VectorFieldTexture.Bind(ParameterMap, TEXT("VectorFieldTexture"))
37 Вызывает VectorFieldTextureSampler.Bind(ParameterMap, TEXT("VectorFieldTextureSampler"))
```

<a id="sym-1360347"></a>

## FVectorFieldVisualizationVertexFactoryShaderParameters::GetElementShaderBindings

Source/Runtime/Engine/Private/VectorFieldVisualization.cpp, строка 40 · prototype

```
void FVectorFieldVisualizationVertexFactoryShaderParameters::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

[Разбор связанной реализации](symbols-1361.md#sym-1360357)

<a id="sym-1360348"></a>

## FVectorFieldVisualizationVertexFactoryShaderParameters::LAYOUT_FIELD

Source/Runtime/Engine/Private/VectorFieldVisualization.cpp, строка 54 · prototype

```
FVectorFieldVisualizationVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderResourceParameter,VectorFieldTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The vector field texture parameter.
```

<a id="sym-1360349"></a>

## FVectorFieldVisualizationVertexFactoryShaderParameters::LAYOUT_FIELD

Source/Runtime/Engine/Private/VectorFieldVisualization.cpp, строка 55 · prototype

```
FVectorFieldVisualizationVertexFactoryShaderParameters::LAYOUT_FIELD(FShaderResourceParameter,VectorFieldTextureSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1360350"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/Engine/Private/VectorFieldVisualization.cpp, строка 58 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FVectorFieldVisualizationVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1360351"></a>

## FVectorFieldVisualizationVertexDeclaration::InitRHI

Source/Runtime/Engine/Private/VectorFieldVisualization.cpp, строка 69 · function

```
void FVectorFieldVisualizationVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 69–74

```
71 Объявляет — FVertexDeclarationElementList Elements;
72 Вызывает Elements.Add(FVertexElement(0, 0, VET_Float4, 0, sizeof(FVector4f)))
73 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1360352"></a>

## FVectorFieldVisualizationVertexDeclaration::ReleaseRHI

Source/Runtime/Engine/Private/VectorFieldVisualization.cpp, строка 76 · function

```
void FVectorFieldVisualizationVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1360353"></a>

## FDummyVertexBuffer::InitRHI

Source/Runtime/Engine/Private/VectorFieldVisualization.cpp, строка 97 · function

```
void FDummyVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 97–100

```
99 Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("FDummyVertexBuffer"), BUF_Static, MakeConstArrayView(GDummyVertexBufferData))
```

<a id="sym-1360354"></a>

## FVectorFieldVisualizationVertexFactory::InitRHI

Source/Runtime/Engine/Private/VectorFieldVisualization.cpp, строка 107 · function

```
void FVectorFieldVisualizationVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 107–123

```
109 Объявляет — FVertexStream Stream;
112 Вызывает check( Streams.Num() == 0 )
115 Записывает в Stream.VertexBuffer значение &GDummyVertexBuffer
116 Записывает в Stream.Stride значение sizeof(FVector4f)
117 Записывает в Stream.Offset значение 0
118 Вызывает Streams.Add(Stream)
121 Вызывает check( IsValidRef(GVectorFieldVisualizationVertexDeclaration.VertexDeclarationRHI) )
122 Вызывает SetDeclaration( GVectorFieldVisualizationVertexDeclaration.VertexDeclarationRHI )
```

<a id="sym-1360355"></a>

## FVectorFieldVisualizationVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Private/VectorFieldVisualization.cpp, строка 128 · function

```
bool FVectorFieldVisualizationVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

AST · строки 128–134

```
131 Возвращает Parameters.MaterialParameters.bIsSpecialEngineMaterial && SupportsGPUParticles(Parameters.Platform) && (IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) || IsPCPlatform(Parameters.Platform))
```

<a id="sym-1360356"></a>

## FVectorFieldVisualizationVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/VectorFieldVisualization.cpp, строка 139 · function

```
void FVectorFieldVisualizationVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FVertexFactory::ModifyCompilationEnvironment с аргументами Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает FVertexFactory::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1360357"></a>

## FVectorFieldVisualizationVertexFactoryShaderParameters::GetElementShaderBindings

Source/Runtime/Engine/Private/VectorFieldVisualization.cpp, строка 153 · function

```
void FVectorFieldVisualizationVertexFactoryShaderParameters::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * InVertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 153–172

```
164 Объявляет — FVectorFieldVisualizationVertexFactory* VertexFactory = (FVectorFieldVisualizationVertexFactory*)InVertexFactory;
165 Объявляет — const FVectorFieldVisualizationUserData* UserData = reinterpret_cast<const FVectorFieldVisualizationUserData*>(BatchElement.UserData);
166 Если (UserData)
168   Объявляет — FRHISamplerState* SamplerStatePoint = TStaticSamplerState<SF_Point>::GetRHI();
169   Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FVectorFieldVisualizationParameters>(), UserData->UniformBuffer)
170   Вызывает ShaderBindings.AddTexture(VectorFieldTexture, VectorFieldTextureSampler, SamplerStatePoint, UserData->VectorFieldTextureRHI)
```

<a id="sym-1360358"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/VectorFieldVisualization.cpp, строка 174 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FVectorFieldVisualizationVertexFactory,SF_Vertex,FVectorFieldVisualizationVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-1360359"></a>

## DrawVectorFieldBounds

Source/Runtime/Engine/Private/VectorFieldVisualization.cpp, строка 191 · function

```
void DrawVectorFieldBounds(FPrimitiveDrawInterface * PDI,const FSceneView * View,FVectorFieldInstance * VectorFieldInstance)
```

AST · строки 191–227

```
196 Объявляет — FVector Corners[8];
197 Объявляет — FVectorFieldResource* Resource = VectorFieldInstance->Resource;
198 Объявляет — const FVector HalfVoxelOffset( 0.5f / Resource->SizeX, 0.5f / Resource->SizeY, 0.5f / Resource->SizeZ);
200 Объявляет — const FVector LocalMin = -HalfVoxelOffset;
201 Объявляет — const FVector LocalMax = FVector(1.0f) + HalfVoxelOffset;
202 Объявляет — const FMatrix& VolumeToWorld = VectorFieldInstance->VolumeToWorld;
203 Объявляет — const FLinearColor LineColor(1.0f,0.5f,0.0f,1.0f);
204 Объявляет — const ESceneDepthPriorityGroup LineDPG = SDPG_World;
207 Записывает в Corners[0] значение VolumeToWorld.TransformPosition(FVector(LocalMin.X, LocalMin.Y, LocalMin.Z))
208 Записывает в Corners[1] значение VolumeToWorld.TransformPosition(FVector(LocalMax.X, LocalMin.Y, LocalMin.Z))
209 Записывает в Corners[2] значение VolumeToWorld.TransformPosition(FVector(LocalMax.X, LocalMax.Y, LocalMin.Z))
210 Записывает в Corners[3] значение VolumeToWorld.TransformPosition(FVector(LocalMin.X, LocalMax.Y, LocalMin.Z))
211 Записывает в Corners[4] значение VolumeToWorld.TransformPosition(FVector(LocalMin.X, LocalMin.Y, LocalMax.Z))
212 Записывает в Corners[5] значение VolumeToWorld.TransformPosition(FVector(LocalMax.X, LocalMin.Y, LocalMax.Z))
213 Записывает в Corners[6] значение VolumeToWorld.TransformPosition(FVector(LocalMax.X, LocalMax.Y, LocalMax.Z))
214 Записывает в Corners[7] значение VolumeToWorld.TransformPosition(FVector(LocalMin.X, LocalMax.Y, LocalMax.Z))
217 Цикл — for ( int32 Index = 0; Index < 4; ++Index )
219   Объявляет — const int32 NextIndex = (Index + 1) & 0x3;
221   Вызывает PDI->DrawLine(Corners[Index], Corners[NextIndex], LineColor, LineDPG)
223   Вызывает PDI->DrawLine(Corners[Index+4], Corners[NextIndex+4], LineColor, LineDPG)
225   Вызывает PDI->DrawLine(Corners[Index], Corners[Index+4], LineColor, LineDPG)
```

<a id="sym-1360360"></a>

## GetVectorFieldMesh

Source/Runtime/Engine/Private/VectorFieldVisualization.cpp, строка 229 · function

```
void GetVectorFieldMesh(FVectorFieldVisualizationVertexFactory * VertexFactory,FVectorFieldInstance * VectorFieldInstance,int32 ViewIndex,FMeshElementCollector & Collector)
```

AST · строки 229–282

```
235 Объявляет — FVectorFieldResource* Resource = VectorFieldInstance->Resource.GetReference();
237 Если (Resource && IsValidRef(Resource->VolumeTextureRHI))
239   Объявляет — FColoredMaterialRenderProxy* VisualizationMaterial = new FColoredMaterialRenderProxy( GEngine->LevelColorationUnlitMaterial->GetRenderProxy(), FLinearColor::Red );
244   Вызывает Collector.RegisterOneFrameMaterialProxy(VisualizationMaterial)
247   Объявляет — const FDFVector3 VolumeToWorldOriginDF(VectorFieldInstance->VolumeToWorld.GetOrigin());
248   Объявляет — const FDFMatrix VolumeToWorldDF = FDFMatrix::MakeToRelativeWorldMatrix(VolumeToWorldOriginDF.High, VectorFieldInstance->VolumeToWorld);
250   Объявляет — FVectorFieldVisualizationParameters UniformParameters;
251   Записывает в UniformParameters.VolumeToWorldHigh значение VolumeToWorldDF.PostTranslation
252   Записывает в UniformParameters.RelativeVolumeToWorld значение VolumeToWorldDF.M
253   Записывает в UniformParameters.VolumeToWorldNoScale значение FMatrix44f(VectorFieldInstance->VolumeToWorldNoScale)
254   Записывает в UniformParameters.VoxelSize значение FVector3f( 1.0f / Resource->SizeX, 1.0f / Resource->SizeY, 1.0f / Resource->SizeZ )
255   Записывает в UniformParameters.Scale значение VectorFieldInstance->Intensity * Resource->Intensity
257   Объявляет — FVectorFieldVisualizationUserData* UserData = &Collector.AllocateOneFrameResource<FVectorFieldVisualizationUserData>();
258   Записывает в UserData->UniformBuffer значение FVectorFieldVisualizationBufferRef::CreateUniformBufferImmediate(UniformParameters, UniformBuffer_SingleFrame)
259   Записывает в UserData->VectorFieldTextureRHI значение Resource->VolumeTextureRHI
262   Объявляет — FMeshBatch& MeshBatch = Collector.AllocateMesh();
263   Записывает в MeshBatch.CastShadow значение false
264   Записывает в MeshBatch.bUseAsOccluder значение false
265   Записывает в MeshBatch.VertexFactory значение VertexFactory
266   Записывает в MeshBatch.MaterialRenderProxy значение VisualizationMaterial
267   Записывает в MeshBatch.Type значение PT_LineList
270   Объявляет — FMeshBatchElement& MeshElement = MeshBatch.Elements[0];
271   Записывает в MeshElement.NumPrimitives значение 1
272   Записывает в MeshElement.NumInstances значение Resource->SizeX * Resource->SizeY * Resource->SizeZ
273   Записывает в MeshElement.FirstIndex значение 0
274   Записывает в MeshElement.MinVertexIndex значение 0
275   Записывает в MeshElement.MaxVertexIndex значение 1
276   Записывает в MeshElement.PrimitiveUniformBuffer значение GIdentityPrimitiveUniformBuffer.GetUniformBufferRHI()
277   Записывает в MeshElement.UserData значение UserData
279   Записывает в MeshBatch.bCanApplyViewModeOverrides значение false
280   Вызывает Collector.AddMesh(ViewIndex, MeshBatch)
```

<a id="sym-1360361"></a>

## FVectorFieldVisualizationVertexFactory::DECLARE_VERTEX_FACTORY_TYPE

Source/Runtime/Engine/Private/VectorFieldVisualization.h, строка 53 · prototype

```
FVectorFieldVisualizationVertexFactory::DECLARE_VERTEX_FACTORY_TYPE(FVectorFieldVisualizationVertexFactory)
```

[Одноимённые определения макроса](macros.md#macro-385)

<a id="sym-1360362"></a>

## FVectorFieldVisualizationVertexFactory::FVectorFieldVisualizationVertexFactory

Source/Runtime/Engine/Private/VectorFieldVisualization.h, строка 56 · function

```
FVectorFieldVisualizationVertexFactory::FVectorFieldVisualizationVertexFactory(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 56–59

```
57 Инициализирует — : FVertexFactory(InFeatureLevel)
58 Пустое тело функции.
```

<a id="sym-1360363"></a>

## FVectorFieldVisualizationVertexFactory::InitRHI

Source/Runtime/Engine/Private/VectorFieldVisualization.h, строка 64 · prototype

```
void FVectorFieldVisualizationVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360354)

Комментарий исходника

```
Constructs render resources for this vertex factory.
```

<a id="sym-1360364"></a>

## FVectorFieldVisualizationVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Private/VectorFieldVisualization.h, строка 69 · prototype

```
bool FVectorFieldVisualizationVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360355)

Комментарий исходника

```
Should we cache the material's shadertype on this platform with this vertex factory?
```

<a id="sym-1360365"></a>

## FVectorFieldVisualizationVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/VectorFieldVisualization.h, строка 74 · prototype

```
void FVectorFieldVisualizationVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360356)

Комментарий исходника

```
Can be overridden by FVertexFactory subclasses to modify their compile environment just before compilation occurs.
```

<a id="sym-1360366"></a>

## DrawVectorFieldBounds

Source/Runtime/Engine/Private/VectorFieldVisualization.h, строка 87 · prototype

```
void DrawVectorFieldBounds(FPrimitiveDrawInterface * PDI,const FSceneView * View,FVectorFieldInstance * VectorFieldInstance)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360359)

Комментарий исходника

```
Draw the bounds for a vector field instance.
@param PDI - The primitive drawing interface with which to draw.
@param View - The view in which to draw.
@param VectorFieldInstance - The vector field instance to draw.
```

<a id="sym-1360367"></a>

## GetVectorFieldMesh

Source/Runtime/Engine/Private/VectorFieldVisualization.h, строка 92 · prototype

```
void GetVectorFieldMesh(FVectorFieldVisualizationVertexFactory * VertexFactory,FVectorFieldInstance * VectorFieldInstance,int32 ViewIndex,FMeshElementCollector & Collector)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360360)

<a id="sym-1360368"></a>

## AVectorFieldVolume::AVectorFieldVolume

Source/Runtime/Engine/Private/VectorFieldVolume.cpp, строка 12 · function

```
AVectorFieldVolume::AVectorFieldVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–47

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в VectorFieldComponent значение CreateDefaultSubobject<UVectorFieldComponent>(TEXT("VectorFieldComponent0"))
16 Записывает в RootComponent значение VectorFieldComponent
18 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19   Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
21   Если (!IsRunningCommandlet() && (SpriteComponent != nullptr))
24     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> EffectsTextureObject; FName ID_Effects; FText NAME_Effects; FConstructorStatics() : EffectsTextureObject(TEXT("/Engine/EditorResources/S_VectorFieldVol")) , ID_Effects(TEXT("Effects")) , NAME_Effects(NSLOCTEXT("SpriteCategory", "Effects", "Effects")) { } }
36     Объявляет — static FConstructorStatics ConstructorStatics;
38     Записывает в SpriteComponent->Sprite значение ConstructorStatics.EffectsTextureObject.Get()
39     Записывает в SpriteComponent->bIsScreenSizeScaled значение true
40     Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID_Effects
41     Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Effects
42     Вызывает SpriteComponent->SetUsingAbsoluteScale(true)
43     Вызывает SpriteComponent->SetupAttachment(VectorFieldComponent)
44     Записывает в SpriteComponent->bReceivesDecals значение false
```

<a id="sym-1360369"></a>

## AVectorFieldVolume::AVectorFieldVolume::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/VectorFieldVolume.cpp, строка 29 · function

```
AVectorFieldVolume::AVectorFieldVolume::FConstructorStatics::FConstructorStatics()
```

AST · строки 29–34

```
30 Инициализирует — : EffectsTextureObject(TEXT("/Engine/EditorResources/S_VectorFieldVol")) , ID_Effects(TEXT("Effects")) , NAME_Effects(NSLOCTEXT("SpriteCategory", "Effects", "Effects"))
33 Пустое тело функции.
```

<a id="sym-1360370"></a>

## UTireType::UTireType

Source/Runtime/Engine/Private/Vehicles/TireType.cpp, строка 7 · function

```
UTireType::UTireType(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–12

```
8 Инициализирует — : Super(ObjectInitializer)
11 Записывает в FrictionScale значение 1.0f
```

<a id="sym-1360371"></a>

## FillViewModeDisplayNames

Source/Runtime/Engine/Private/ViewModeNames.cpp, строка 10 · function

```
TArray<FText> FillViewModeDisplayNames()
```

AST с фрагментами · строки 10–256

```
13 Объявляет — TArray<FText> ViewModeDisplayNames;
14 Вызывает ViewModeDisplayNames.Reserve(VMI_Unknown)
16 Цикл — for (int32 Index = 0; Index < VMI_Unknown + 1; ++Index)
18   Объявляет — const EViewModeIndex ViewModeIndex = (EViewModeIndex)Index;
21   Если (ViewModeIndex == VMI_BrushWireframe)
23     Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_BrushWireframe", "Wireframe only"))
26   Иначе
26     Если (ViewModeIndex == VMI_Wireframe)
28       Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_Wireframe", "CSG Wireframe"))
31     Иначе
31       Если (ViewModeIndex == VMI_Unlit)
33         Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_Unlit", "Unlit"))
36       Иначе
36         Если (ViewModeIndex == VMI_Lit)
38           Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_Lit", "Lit"))
40         Иначе
40           Если (ViewModeIndex == VMI_Lit_DetailLighting)
42             Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_Lit_DetailLighting", "Detail Lighting"))
44   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS else if (ViewModeIndex == VMI_Lit_Wireframe)
47   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_Lit_Wireframe", "Lit Wireframe"))
49   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Lit wo/ materials else if (ViewModeIndex == VMI_LightingOnly)
53   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_LightingOnly", "Lighting Only"))
56   Объявляет — else if (ViewModeIndex == VMI_LightComplexity)
58   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_LightComplexity", "Light Complexity"))
61   Объявляет — else if (ViewModeIndex == VMI_ShaderComplexity)
63   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_ShaderComplexity", "Shader Complexity"))
66   Объявляет — else if (ViewModeIndex == VMI_LightmapDensity)
68   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_LightmapDensity", "Lightmap Density"))
71   Объявляет — else if (ViewModeIndex == VMI_LitLightmapDensity)
73   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_LitLightmapDensity", "Lit Lightmap Density"))
75   Объявляет — else if (ViewModeIndex == VMI_ReflectionOverride)
77   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_ReflectionOverride", "Reflections"))
79   Объявляет — else if (ViewModeIndex == VMI_VisualizeBuffer)
81   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_VisualizeBuffer", "Buffer Visualization"))
86   Объявляет — else if (ViewModeIndex == VMI_StationaryLightOverlap)
88   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_StationaryLightOverlap", "Stationary Light Overlap"))
91   Объявляет — else if (ViewModeIndex == VMI_CollisionPawn)
93   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_CollisionPawn", "Player Collision"))
95   Объявляет — else if (ViewModeIndex == VMI_CollisionVisibility)
97   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_CollisionVisibility", "Visibility Collision"))
101   Объявляет — else if (ViewModeIndex == VMI_LODColoration)
103   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_LODColoration", "Mesh LOD Coloration"))
106   Объявляет — else if (ViewModeIndex == VMI_QuadOverdraw)
108   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_QuadOverdraw", "Quad Overdraw"))
111   Объявляет — else if (ViewModeIndex == VMI_PrimitiveDistanceAccuracy)
113   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_PrimitiveDistanceAccuracy", "Primitive Distance"))
116   Объявляет — else if (ViewModeIndex == VMI_MeshUVDensityAccuracy)
118   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_MeshUVDensityAccuracy", "Mesh UV Density"))
121   Объявляет — else if (ViewModeIndex == VMI_ShaderComplexityWithQuadOverdraw)
123   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_ShaderComplexityWithQuadOverdraw", "Shader Complexity & Quads"))
126   Объявляет — else if (ViewModeIndex == VMI_HLODColoration)
128   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_HLODColoration", "Hierarchical LOD Coloration"))
131   Объявляет — else if (ViewModeIndex == VMI_GroupLODColoration)
133   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_GroupLODColoration", "Group LOD Coloration"))
136   Объявляет — else if (ViewModeIndex == VMI_MaterialTextureScaleAccuracy)
138   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_MaterialTextureScaleAccuracy", "Material Texture Scales"))
141   Объявляет — else if (ViewModeIndex == VMI_RequiredTextureResolution)
143   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_RequiredTextureResolution", "Required Texture Resolution"))
146   Объявляет — else if (ViewModeIndex == VMI_VisualizeGPUSkinCache)
148   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_VisualizeGPUSkinCache", "GPU Skin Cache"))
150   Объявляет — else if (ViewModeIndex == VMI_LWCComplexity)
152   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_VisualizeLWCComplexity", "Material LWC Function Usage"))
158   Объявляет — else if (ViewModeIndex == VMI_PathTracing)
160   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_PathTracing", "Path Tracing"))
163   Объявляет — else if (ViewModeIndex == VMI_RayTracingDebug)
165   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_RayTracingDebug", "Ray Tracing Debug"))
168   Объявляет — else if (ViewModeIndex == VMI_VisualizeNanite)
170   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_VisualizeNanite", "Nanite Visualization"))
173   Объявляет — else if (ViewModeIndex == VMI_VisualizeVirtualTexture)
175   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_VisualizeVirtualTexture", "Virtual Texture Visualization"))
178   Объявляет — else if (ViewModeIndex == VMI_VisualizeLumen)
180   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_VisualizeLumen", "Lumen Visualization"))
183   Объявляет — else if (ViewModeIndex == VMI_VisualizeMegaLights)
185   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_VisualizeMegaLights", "MegaLights Visualization"))
188   Объявляет — else if (ViewModeIndex == VMI_VisualizeVirtualShadowMap)
190   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_VisualizeVirtualShadowMap", "Virtual Shadow Map Visualization"))
192   Объявляет — else if (ViewModeIndex == VMI_ShadowCasters)
194   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_ShadowCasters", "VSM Shadow Casters"))
197   Объявляет — else if (ViewModeIndex == VMI_VisualizeActorColoration)
199   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_VisualizeActorColoration", "Actor Coloration Visualization"))
203   Объявляет — else if (ViewModeIndex == VMI_Clay)
205   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI__Clay", "Clay"))
207   Объявляет — else if (ViewModeIndex == VMI_Zebra)
209   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI__Zebra", "Zebra"))
211   Объявляет — else if (ViewModeIndex == VMI_FrontBackFace)
213   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI__FrontBackFace", "Front/Back Face"))
215   Объявляет — else if (ViewModeIndex == VMI_RandomColor)
217   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI__RandomColor", "Random Color"))
221   Объявляет — else if (ViewModeIndex == VMI_StreamingTextureDeficit)
223   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_StreamingTextureDeficit", "Streaming Texture Deficit"))
225   Объявляет — else if (ViewModeIndex == VMI_StreamingTextureResidency)
227   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_StreamingTextureResidency", "Streaming Texture Residency"))
229   Объявляет — else if (ViewModeIndex == VMI_StreamingMeshLODDeficit)
231   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_StreamingMeshLODDeficit", "Streaming Mesh LOD Deficit"))
233   Объявляет — else if (ViewModeIndex == VMI_StreamingMeshLODResidency)
235   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_StreamingMeshLODResidency", "Streaming Mesh LOD Residency"))
239   Объявляет — else if (ViewModeIndex == VMI_Max)
241   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_Max", "Max EViewModeIndex value"))
244   Объявляет — else if (ViewModeIndex == VMI_Unknown)
246   Вызывает ViewModeDisplayNames.Emplace(LOCTEXT("UViewModeUtils_VMI_Unknown", "Unknown EViewModeIndex value"))
249   Операция — else { ViewModeDisplayNames.Emplace(FText::GetEmpty())
```

<a id="sym-1360372"></a>

## UViewModeUtils::GetViewModeDisplayName

Source/Runtime/Engine/Private/ViewModeNames.cpp, строка 260 · function

```
FText UViewModeUtils::GetViewModeDisplayName(const EViewModeIndex ViewModeIndex)
```

AST · строки 260–265

```
262 Объявляет — const FText ViewModeName = GViewModeDisplayNames[ViewModeIndex];
263 Вызывает ensureMsgf(!ViewModeName.IsEmpty(), TEXT("Used an unknown value of EViewModeIndex (with value %d). Consider adding this new value in FillViewModeDisplayNames()"), ViewModeIndex)
264 Возвращает ViewModeName
```

<a id="sym-1360373"></a>

## GetViewModeIconName

Source/Runtime/Engine/Private/ViewModeNames.cpp, строка 268 · function

```
FName GetViewModeIconName(const EViewModeIndex InViewMode)
```

AST с фрагментами · строки 268–432

```
270 Объявляет — static FName WireframeIcon("EditorViewport.WireframeMode");
271 Объявляет — static FName UnlitIcon("EditorViewport.UnlitMode");
272 Объявляет — static FName LitIcon("EditorViewport.LitMode");
273 Объявляет — static FName DetailLightingIcon("EditorViewport.DetailLightingMode");
274 Объявляет — static FName LitWireframeIcon("EditorViewport.LitWireframeMode");
275 Объявляет — static FName LightingOnlyIcon("EditorViewport.LightingOnlyMode");
276 Объявляет — static FName LightComplexityIcon("EditorViewport.LightComplexityMode");
277 Объявляет — static FName ShaderComplexityIcon("EditorViewport.ShaderComplexityMode");
278 Объявляет — static FName LightmapDensityIcon("EditorViewport.LightmapDensityMode");
279 Объявляет — static FName ReflectionOverrideIcon("EditorViewport.ReflectionOverrideMode");
280 Объявляет — static FName VisualizeBufferIcon("EditorViewport.VisualizeBufferMode");
281 Объявляет — static FName VisualizeNaniteIcon("EditorViewport.VisualizeNaniteMode");
282 Объявляет — static FName VisualizeLumenIcon("EditorViewport.VisualizeLumenMode");
283 Объявляет — static FName VisualizeMegaLightsIcon("EditorViewport.VisualizeMegaLightsMode");
284 Объявляет — static FName VisualizeSubstrateIcon("EditorViewport.VisualizeSubstrateMode");
285 Объявляет — static FName VisualizeGroomIcon("EditorViewport.VisualizeGroomMode");
286 Объявляет — static FName VisualizeVirtualShadowMapIcon("EditorViewport.VisualizeVirtualShadowMapMode");
287 Объявляет — static FName StationaryLightOverlapIcon("EditorViewport.StationaryLightOverlapMode");
288 Объявляет — static FName CollisionPawnIcon("EditorViewport.CollisionPawn");
289 Объявляет — static FName CollisionVisibilityIcon("EditorViewport.CollisionVisibility");
290 Объявляет — static FName LODIcon("EditorViewport.LOD");
291 Объявляет — static FName QuadOverdrawIcon("EditorViewport.QuadOverdrawMode");
292 Объявляет — static FName TexStreamAccPrimitiveDistanceIcon("EditorViewport.TexStreamAccPrimitiveDistanceMode");
293 Объявляет — static FName TexStreamAccMeshUVDensityIcon("EditorViewport.TexStreamAccMeshUVDensityMode");
294 Объявляет — static FName ShaderComplexityWithQuadOverdrawIcon("EditorViewport.ShaderComplexityWithQuadOverdrawMode");
295 Объявляет — static FName TexStreamAccMaterialTextureScaleIcon("EditorViewport.TexStreamAccMaterialTextureScaleMode");
296 Объявляет — static FName RequiredTextureResolutionIcon("EditorViewport.RequiredTextureResolutionMode");
297 Объявляет — static FName VisualizeGPUSkinCacheIcon("EditorViewport.VisualizeGPUSkinCacheMode");
298 Объявляет — static FName LWCComplexityIcon("EditorViewport.LWCComplexityMode");
299 Объявляет — static FName PathTracingIcon("EditorViewport.PathTracingMode");
300 Объявляет — static FName RayTracingDebugIcon("EditorViewport.RayTracingDebugMode");
301 Объявляет — static FName VisualizeVirtualTextureIcon("EditorViewport.VisualizeVirtualTextureMode");
302 Объявляет — static FName VisualizeActorColorationIcon("EditorViewport.VisualizeActorColorationMode");
303 Объявляет — static FName GeometryInspectionIcon("EditorViewport.GeometryInspection");
305 Объявляет — FName Icon = NAME_None;
307 Выбор ветви — switch (InViewMode)
309   Ветка VMI_BrushWireframe
310   Ветка VMI_Wireframe
311     Записывает в Icon значение WireframeIcon
312     Выходит из ближайшего цикла или switch — break;
313   Ветка VMI_Unlit
314     Записывает в Icon значение UnlitIcon
315     Выходит из ближайшего цикла или switch — break;
316   Ветка VMI_Lit
317     Записывает в Icon значение LitIcon
318     Выходит из ближайшего цикла или switch — break;
319   Ветка VMI_Lit_DetailLighting
320     Записывает в Icon значение DetailLightingIcon
321     Выходит из ближайшего цикла или switch — break;
322   Ветка VMI_LightingOnly
323     Записывает в Icon значение LightingOnlyIcon
324     Выходит из ближайшего цикла или switch — break;
325   Ветка VMI_LightComplexity
326     Записывает в Icon значение LightComplexityIcon
327     Выходит из ближайшего цикла или switch — break;
328   Ветка VMI_ShaderComplexity
329     Записывает в Icon значение ShaderComplexityIcon
330     Выходит из ближайшего цикла или switch — break;
331   Ветка VMI_LightmapDensity
332   Ветка VMI_LitLightmapDensity
333     Записывает в Icon значение LightmapDensityIcon
334     Выходит из ближайшего цикла или switch — break;
335   Ветка VMI_ReflectionOverride
336     Записывает в Icon значение ReflectionOverrideIcon
337     Выходит из ближайшего цикла или switch — break;
338   Ветка VMI_VisualizeBuffer
339     Записывает в Icon значение VisualizeBufferIcon
340     Выходит из ближайшего цикла или switch — break;
341   Ветка VMI_StationaryLightOverlap
342     Записывает в Icon значение StationaryLightOverlapIcon
343     Выходит из ближайшего цикла или switch — break;
344   Ветка VMI_CollisionPawn
345     Записывает в Icon значение CollisionPawnIcon
346     Выходит из ближайшего цикла или switch — break;
347   Ветка VMI_CollisionVisibility
348     Записывает в Icon значение CollisionVisibilityIcon
349     Выходит из ближайшего цикла или switch — break;
350   Ветка VMI_LODColoration
351   Ветка VMI_HLODColoration
352   Ветка VMI_GroupLODColoration
353   Ветка VMI_StreamingTextureDeficit
354   Ветка VMI_StreamingTextureResidency
355   Ветка VMI_StreamingMeshLODDeficit
356   Ветка VMI_StreamingMeshLODResidency
357     Записывает в Icon значение LODIcon
358     Выходит из ближайшего цикла или switch — break;
359   Ветка VMI_QuadOverdraw
360     Записывает в Icon значение QuadOverdrawIcon
361     Выходит из ближайшего цикла или switch — break;
362   Ветка VMI_PrimitiveDistanceAccuracy
363     Записывает в Icon значение TexStreamAccPrimitiveDistanceIcon
364     Выходит из ближайшего цикла или switch — break;
365   Ветка VMI_MeshUVDensityAccuracy
366     Записывает в Icon значение TexStreamAccMeshUVDensityIcon
367     Выходит из ближайшего цикла или switch — break;
368   Ветка VMI_ShaderComplexityWithQuadOverdraw
369     Записывает в Icon значение ShaderComplexityWithQuadOverdrawIcon
370     Выходит из ближайшего цикла или switch — break;
371   Ветка VMI_MaterialTextureScaleAccuracy
372     Записывает в Icon значение TexStreamAccMaterialTextureScaleIcon
373     Выходит из ближайшего цикла или switch — break;
374   Ветка VMI_RequiredTextureResolution
375     Записывает в Icon значение RequiredTextureResolutionIcon
376     Выходит из ближайшего цикла или switch — break;
377   Ветка VMI_PathTracing
378     Записывает в Icon значение PathTracingIcon
379     Выходит из ближайшего цикла или switch — break;
380   Ветка VMI_RayTracingDebug
381     Записывает в Icon значение RayTracingDebugIcon
382     Выходит из ближайшего цикла или switch — break;
383   Ветка VMI_VisualizeNanite
384     Записывает в Icon значение VisualizeNaniteIcon
385     Выходит из ближайшего цикла или switch — break;
386   Ветка VMI_VisualizeVirtualTexture
387     Записывает в Icon значение VisualizeVirtualTextureIcon
388     Выходит из ближайшего цикла или switch — break;
389   Ветка VMI_VisualizeLumen
390     Записывает в Icon значение VisualizeLumenIcon
391     Выходит из ближайшего цикла или switch — break;
392   Ветка VMI_VisualizeMegaLights
393     Записывает в Icon значение VisualizeMegaLightsIcon
394     Выходит из ближайшего цикла или switch — break;
395   Ветка VMI_VisualizeVirtualShadowMap
396   Ветка VMI_ShadowCasters
397     Записывает в Icon значение VisualizeVirtualShadowMapIcon
398     Выходит из ближайшего цикла или switch — break;
399   Ветка VMI_VisualizeGPUSkinCache
400     Записывает в Icon значение VisualizeGPUSkinCacheIcon
401     Выходит из ближайшего цикла или switch — break;
402   Ветка VMI_VisualizeSubstrate
403     Записывает в Icon значение VisualizeSubstrateIcon
404     Выходит из ближайшего цикла или switch — break;
405   Ветка VMI_VisualizeGroom
406     Записывает в Icon значение VisualizeGroomIcon
407     Выходит из ближайшего цикла или switch — break;
408   Ветка VMI_LWCComplexity
409     Записывает в Icon значение LWCComplexityIcon
410     Выходит из ближайшего цикла или switch — break;
411     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS case VMI_Lit_Wireframe: Icon = LitWireframeIcon;
414     Выходит из ближайшего цикла или switch — break;
415     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS case VMI_VisualizeActorColoration: Icon = VisualizeActorColorationIcon;
418     Выходит из ближайшего цикла или switch — break;
419   Ветка VMI_Max
420     Выходит из ближайшего цикла или switch — break;
421   Ветка VMI_Clay
422   Ветка VMI_Zebra
423   Ветка VMI_FrontBackFace
424   Ветка VMI_RandomColor
425     Записывает в Icon значение GeometryInspectionIcon
426     Выходит из ближайшего цикла или switch — break;
427   Ветка VMI_Unknown
428     Выходит из ближайшего цикла или switch — break;
431 Возвращает Icon
```

<a id="sym-1360374"></a>

## FillViewModeDisplayIcons

Source/Runtime/Engine/Private/ViewModeNames.cpp, строка 434 · function

```
TArray<const FSlateBrush * > FillViewModeDisplayIcons()
```

AST · строки 434–449

```
437 Объявляет — TArray<const FSlateBrush*> ViewModeDisplayIcons;
438 Вызывает ViewModeDisplayIcons.Reserve(VMI_Unknown)
441 Цикл — for (int32 Index = 0; Index < VMI_Unknown + 1; ++Index)
443   Объявляет — const EViewModeIndex ViewModeIndex = (EViewModeIndex)Index;
445   Вызывает ViewModeDisplayIcons.Emplace(FAppStyle::Get().GetBrush(GetViewModeIconName(ViewModeIndex)))
448 Возвращает ViewModeDisplayIcons
```

<a id="sym-1360375"></a>

## UViewModeUtils::GetViewModeDisplayIcon

Source/Runtime/Engine/Private/ViewModeNames.cpp, строка 453 · function

```
const FSlateBrush * UViewModeUtils::GetViewModeDisplayIcon(const EViewModeIndex ViewModeIndex)
```

AST · строки 453–463

```
455 Объявляет — static bool IconsInitialized = false;
456 Если (!IconsInitialized)
458   Записывает в GViewModeDisplayIcons значение FillViewModeDisplayIcons()
459   Записывает в IconsInitialized значение true
462 Возвращает GViewModeDisplayIcons[ViewModeIndex]
```

<a id="sym-1360376"></a>

## UViewModeUtils::GetViewModeDisplaySlateIcon

Source/Runtime/Engine/Private/ViewModeNames.cpp, строка 465 · function

```
FSlateIcon UViewModeUtils::GetViewModeDisplaySlateIcon(const EViewModeIndex InViewModeIndex)
```

AST · строки 465–468

```
467 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), GetViewModeIconName(InViewModeIndex))
```

<a id="sym-1360377"></a>

## FVirtualShadowMapVisualizationData::Initialize

Source/Runtime/Engine/Private/VirtualShadowMapVisualizationData.cpp, строка 11 · function

```
void FVirtualShadowMapVisualizationData::Initialize()
```

AST · строки 11–105

```
13 Если (!bIsInitialized)
16   Вызывает AddVisualizationMode( TEXT("mask"), LOCTEXT("ShadowMask", "Shadow Mask"), LOCTEXT("ShadowMaskDesc", "The final shadow mask that is used by shading"), FModeType::Standard, VIRTUAL_SHADOW_MAP_VISUALIZE_SHADOW_FACTOR)
23   Вызывает AddVisualizationMode( TEXT("mip"), LOCTEXT("ClipmapOrMip", "Clipmap/Mip Level"), LOCTEXT("ClipmapOrMipDesc", "The chosen clipmap (for directional lights) or mip (for local lights) level"), FModeType::Standard, VIRTUAL_SHADOW_MAP_VISUALIZE_CLIPMAP_OR_MIP)
30   Вызывает AddVisualizationMode( TEXT("vpage"), LOCTEXT("VirtualPage", "Virtual Page"), LOCTEXT("VirtualPageDesc", "Visualization of the virtual page address"), FModeType::Standard, VIRTUAL_SHADOW_MAP_VISUALIZE_VIRTUAL_PAGE)
37   Вызывает AddVisualizationMode( TEXT("cache"), LOCTEXT("CachedPage", "Cached Page"), LOCTEXT("CachedPageDesc", "Cached pages are tinted green, uncached are red. Pages where only the static page is cached (dynamic uncached) are blue."), FModeType::Standard, VIRTUAL_SHADOW_MAP_VISUALIZE_CACHED_PAGE)
44   Вызывает AddVisualizationMode( TEXT("naniteoverdraw"), LOCTEXT("NaniteOverdraw", "Nanite Overdraw"), LOCTEXT("NaniteOverdrawDesc", "Nanite overdraw into mapped pages"), FModeType::Standard, VIRTUAL_SHADOW_MAP_VISUALIZE_NANITE_OVERDRAW)
51   Вызывает AddVisualizationMode( TEXT("casters"), LOCTEXT("ShadowCasters", "Shadow Casters"), LOCTEXT("ShadowCastersDesc", "Visualize objects that cast shadows, and which type of shadow map they invalidate."), FModeType::Standard, VIRTUAL_SHADOW_MAP_VISUALIZE_SHADOW_CASTERS, VMI_ShadowCasters)
59   Вызывает AddVisualizationMode( TEXT("raycount"), LOCTEXT("SMRTRayCount", "SMRT Ray Count"), LOCTEXT("SMRTRayCountDesc", "Rays evaluated per pixel: red is more, green is fewer. Penumbra regions require more rays and are more expensive."), FModeType::Advanced, VIRTUAL_SHADOW_MAP_VISUALIZE_SMRT_RAY_COUNT)
66   Вызывает AddVisualizationMode( TEXT("dirty"), LOCTEXT("DirtyPage", "Dirty Page"), LOCTEXT("DirtyPageDebugDesc", "Show the pages marked as dirty."), FModeType::Advanced, VIRTUAL_SHADOW_MAP_VISUALIZE_DIRTY_PAGE)
73   Вызывает AddVisualizationMode( TEXT("invalid"), LOCTEXT("InvalidPage", "GPU Invalidated Page"), LOCTEXT("InvalidPageDebugDesc", "Show the pages marked for GPU-driven invalidation (World Position Offset)."), FModeType::Advanced, VIRTUAL_SHADOW_MAP_VISUALIZE_GPU_INVALIDATED_PAGE)
80   Вызывает AddVisualizationMode( TEXT("merged"), LOCTEXT("MergedPage", "Merged Page"), LOCTEXT("MergedPageDebugDesc", "Show the pages that were merged."), FModeType::Advanced, VIRTUAL_SHADOW_MAP_VISUALIZE_MERGED_PAGE)
87   Вызывает AddVisualizationMode( TEXT("debug"), LOCTEXT("GeneralDebug", "General Debug"), LOCTEXT("GeneralDebugDesc", "General-purpose debug for use during shader development"), FModeType::Advanced, VIRTUAL_SHADOW_MAP_VISUALIZE_GENERAL_DEBUG)
94   Вызывает AddVisualizationMode( TEXT("clipmapvirtual"), LOCTEXT("ClipmapVirtualSpace", "Clipmap Virtual Address Space"), LOCTEXT("ClipmapVirtualSpaceDesc", "Visualization of the clipmap virtual address space and mapped pages"), FModeType::Advanced, VIRTUAL_SHADOW_MAP_VISUALIZE_CLIPMAP_VIRTUAL_SPACE)
101   Вызывает ConfigureConsoleCommand()
103   Записывает в bIsInitialized значение true
```

<a id="sym-1360378"></a>

## FVirtualShadowMapVisualizationData::ConfigureConsoleCommand

Source/Runtime/Engine/Private/VirtualShadowMapVisualizationData.cpp, строка 107 · function

```
void FVirtualShadowMapVisualizationData::ConfigureConsoleCommand()
```

AST · строки 107–145

```
109 Объявляет — FString AvailableVisualizationModes;
110 Цикл — for (TModeMap::TConstIterator It = ModeMap.CreateConstIterator(); It; ++It)
112   Объявляет — const FModeRecord& Record = It.Value();
113   Обновляет AvailableVisualizationModes операцией += с FString("\n  ")
114   Обновляет AvailableVisualizationModes операцией += с Record.ModeString
117 Записывает в ConsoleDocumentationVisualizationMode значение TEXT("When the viewport view-mode is set to 'Virtual Shadow Map Visualization', this command specifies which of the various channels to display. Values entered other than the allowed values shown below will be ignored.")
118 Обновляет ConsoleDocumentationVisualizationMode операцией += с AvailableVisualizationModes
120 Вызывает IConsoleManager::Get().RegisterConsoleVariable( GetVisualizeConsoleCommandName(), TEXT(""), *ConsoleDocumentationVisualizationMode, ECVF_Cheat)
126 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("r.Shadow.Virtual.Visualize.NextLight"), TEXT("Set `r.Shadow.Virtual.Visualize.LightName` to the next light."), FConsoleCommandWithArgsAndOutputDeviceDelegate::CreateLambda( [this](const TArray<FString>& Arguments, FOutputDevice& Output) { SelectAdjacentVisualizeLight = 1; }), ECVF_Cheat)
136 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("r.Shadow.Virtual.Visualize.PrevLight"), TEXT("Set `r.Shadow.Virtual.Visualize.LightName` to the previous light."), FConsoleCommandWithArgsAndOutputDeviceDelegate::CreateLambda( [this](const TArray<FString>& Arguments, FOutputDevice& Output) { SelectAdjacentVisualizeLight = -1; }), ECVF_Cheat)
```

<a id="sym-1360379"></a>

## FVirtualShadowMapVisualizationData::ConfigureConsoleCommand::__anon59c5504f0102

Source/Runtime/Engine/Private/VirtualShadowMapVisualizationData.cpp, строка 131 · function

```
FVirtualShadowMapVisualizationData::ConfigureConsoleCommand::__anon59c5504f0102(const TArray<FString>& Arguments, FOutputDevice& Output)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [this]
132 Записывает в SelectAdjacentVisualizeLight значение 1
```

<a id="sym-1360380"></a>

## FVirtualShadowMapVisualizationData::ConfigureConsoleCommand::__anon59c5504f0202

Source/Runtime/Engine/Private/VirtualShadowMapVisualizationData.cpp, строка 141 · function

```
FVirtualShadowMapVisualizationData::ConfigureConsoleCommand::__anon59c5504f0202(const TArray<FString>& Arguments, FOutputDevice& Output)
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — [this]
142 Записывает в SelectAdjacentVisualizeLight значение -1
```

<a id="sym-1360381"></a>

## FVirtualShadowMapVisualizationData::SetActiveMode

Source/Runtime/Engine/Private/VirtualShadowMapVisualizationData.cpp, строка 147 · function

```
void FVirtualShadowMapVisualizationData::SetActiveMode(int32 ModeID,const FName & ModeName)
```

AST · строки 147–151

```
149 Записывает в ActiveVisualizationModeID значение ModeID
150 Записывает в ActiveVisualizationModeName значение ModeName
```

<a id="sym-1360382"></a>

## FVirtualShadowMapVisualizationData::IsActive

Source/Runtime/Engine/Private/VirtualShadowMapVisualizationData.cpp, строка 153 · function

```
bool FVirtualShadowMapVisualizationData::IsActive() const
```

AST · строки 153–166

```
155 Если (!IsInitialized())
157   Возвращает false
160 Если (GetActiveModeID() == INDEX_NONE)
162   Возвращает false
165 Возвращает true
```

<a id="sym-1360383"></a>

## FVirtualShadowMapVisualizationData::Update

Source/Runtime/Engine/Private/VirtualShadowMapVisualizationData.cpp, строка 168 · function

```
bool FVirtualShadowMapVisualizationData::Update(const FName & InViewMode)
```

AST · строки 168–220

```
170 Объявляет — bool bForceShowFlag = false;
172 Если (!IsInitialized())
174   Возвращает false
177 Вызывает SetActiveMode(INDEX_NONE, NAME_None)
181 Объявляет — static IConsoleVariable* ICVarVisualize = IConsoleManager::Get().FindConsoleVariable(GetVisualizeConsoleCommandName());
182 Если (ICVarVisualize)
184   Объявляет — const FString ConsoleVisualizationMode = ICVarVisualize->GetString();
185   Если (!ConsoleVisualizationMode.IsEmpty())
187     Если (ConsoleVisualizationMode == TEXT("off") || ConsoleVisualizationMode == TEXT("none"))
191     Иначе
193       Объявляет — const FName ModeName = FName(*ConsoleVisualizationMode);
194       Объявляет — const int32 ModeID = GetModeID(ModeName);
195       Если (ModeID == INDEX_NONE)
197         Вызывает UE_LOGF(LogVirtualShadowMapVisualization, Warning, "Unknown virtual shadow map visualization mode '%ls'", *ConsoleVisualizationMode)
199       Иначе
201         Вызывает SetActiveMode(ModeID, ModeName)
202         Записывает в bForceShowFlag значение true
210 Если (ActiveVisualizationModeID == INDEX_NONE && InViewMode != NAME_None)
212   Объявляет — const int32 ModeID = GetModeID(InViewMode);
213   Если (ModeID != INDEX_NONE)
215     Вызывает SetActiveMode(ModeID, InViewMode)
219 Возвращает bForceShowFlag
```

<a id="sym-1360384"></a>

## FVirtualShadowMapVisualizationData::AddVisualizationMode

Source/Runtime/Engine/Private/VirtualShadowMapVisualizationData.cpp, строка 222 · function

```
void FVirtualShadowMapVisualizationData::AddVisualizationMode(const TCHAR * ModeString,const FText & ModeText,const FText & ModeDesc,const FModeType ModeType,int32 ModeID,EViewModeIndex ViewModeIndex)
```

AST · строки 222–241

```
231 Объявляет — const FName ModeName = FName(ModeString);
233 Объявляет — FModeRecord& Record = ModeMap.Emplace(ModeName);
234 Записывает в Record.ModeString значение FString(ModeString)
235 Записывает в Record.ModeName значение ModeName
236 Записывает в Record.ModeText значение ModeText
237 Записывает в Record.ModeDesc значение ModeDesc
238 Записывает в Record.ModeType значение ModeType
239 Записывает в Record.ModeID значение ModeID
240 Записывает в Record.ViewModeIndex значение ViewModeIndex
```

<a id="sym-1360385"></a>

## FVirtualShadowMapVisualizationData::GetModeDisplayName

Source/Runtime/Engine/Private/VirtualShadowMapVisualizationData.cpp, строка 243 · function

```
FText FVirtualShadowMapVisualizationData::GetModeDisplayName(const FName & InModeName) const
```

AST · строки 243–253

```
245 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
247   Возвращает Record->ModeText
249 Иначе
251   Возвращает FText::GetEmpty()
```

<a id="sym-1360386"></a>

## FVirtualShadowMapVisualizationData::GetViewModeIndexForVisualization

Source/Runtime/Engine/Private/VirtualShadowMapVisualizationData.cpp, строка 255 · function

```
EViewModeIndex FVirtualShadowMapVisualizationData::GetViewModeIndexForVisualization(const FName & InModeName) const
```

AST · строки 255–265

```
257 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
259   Возвращает Record->ViewModeIndex
261 Иначе
263   Возвращает VMI_VisualizeVirtualShadowMap
```

<a id="sym-1360387"></a>

## FVirtualShadowMapVisualizationData::IsVSMViewMode

Source/Runtime/Engine/Private/VirtualShadowMapVisualizationData.cpp, строка 267 · function

```
bool FVirtualShadowMapVisualizationData::IsVSMViewMode(EViewModeIndex ViewModeIndex) const
```

AST · строки 267–271

```
269 Возвращает ViewModeIndex == VMI_VisualizeVirtualShadowMap || ViewModeIndex == VMI_ShadowCasters
```

<a id="sym-1360388"></a>

## FVirtualShadowMapVisualizationData::GetModeID

Source/Runtime/Engine/Private/VirtualShadowMapVisualizationData.cpp, строка 273 · function

```
int32 FVirtualShadowMapVisualizationData::GetModeID(const FName & InModeName) const
```

AST · строки 273–283

```
275 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
277   Возвращает Record->ModeID
279 Иначе
281   Возвращает INDEX_NONE
```

<a id="sym-1360389"></a>

## GetVirtualShadowMapVisualizationData

Source/Runtime/Engine/Private/VirtualShadowMapVisualizationData.cpp, строка 285 · function

```
FVirtualShadowMapVisualizationData & GetVirtualShadowMapVisualizationData()
```

Границы Ctags · строки 285–293

```
287 Если (!GVirtualShadowMapVisualizationData.IsInitialized())
289   Вызывает GVirtualShadowMapVisualizationData.Initialize()
292 Возвращает GVirtualShadowMapVisualizationData
```

<a id="sym-1360390"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogVirtualTextureCollection,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1360391"></a>

## DecodeBlockAddress

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 92 · function

```
FUintVector2 DecodeBlockAddress(uint32 vAddress)
```

AST · строки 92–95

```
94 Возвращает FUintVector2(FMath::ReverseMortonCode2_64(vAddress), FMath::ReverseMortonCode2_64(vAddress >> 1))
```

<a id="sym-1360392"></a>

## EncodeBlockAddress

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 97 · function

```
uint32 EncodeBlockAddress(const FUintVector2 & Addr)
```

AST · строки 97–100

```
99 Возвращает FMath::MortonCode2_64(Addr.X) | (FMath::MortonCode2_64(Addr.Y) << 1)
```

<a id="sym-1360393"></a>

## GetTextureObjectResource2D

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 102 · function

```
FTexture2DResource * GetTextureObjectResource2D(UTexture * Texture)
```

AST · строки 102–106

```
104 Объявляет — FTextureResource* Resource = Texture ? Texture->GetResource() : nullptr;
105 Возвращает Resource ? Resource->GetTexture2DResource() : nullptr
```

<a id="sym-1360394"></a>

## TryPackTextureCollectionAtlas

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 108 · function

```
bool TryPackTextureCollectionAtlas(TArrayView<const FTextureCollectionPackEntry> Entries,uint32 SquareSize,FTextureCollectionPackResult & Result)
```

AST · строки 108–234

```
111 Объявляет — const uint32 MasksPerRow = (SquareSize + 63) / 64;
113 Объявляет — TArray<uint64> Occupancy;
114 Вызывает Occupancy.SetNumZeroed(SquareSize * MasksPerRow)
116 Перебор — for (const FTextureCollectionPackEntry& Entry : Entries)
118   Объявляет — bool bAllocated = false;
121   Если (Entry.SquareSize <= 64)
124     Объявляет — uint64 AlignMask = 0;
125     Цикл — for (uint32 BitOffset = 0; BitOffset + Entry.SquareSize <= 64; BitOffset += Entry.SquareSize)
127       Обновляет AlignMask операцией |= с (1ull << BitOffset)
130     Объявляет — const uint64 OccupancyMask = (Entry.SquareSize < 64) ? ((1ull << Entry.SquareSize) - 1) : ~0ull;
133     Цикл — for (uint32 MaskRow = 0; MaskRow <= SquareSize - Entry.SquareSize && !bAllocated; MaskRow += Entry.SquareSize)
135       Цикл — for (uint32 MaskColumn = 0; MaskColumn < MasksPerRow && !bAllocated; MaskColumn++)
137         Объявляет — uint64 CombinedMask = 0;
140         Цикл — for (uint32 EntryRow = 0; EntryRow < Entry.SquareSize; EntryRow++)
142           Обновляет CombinedMask операцией |= с Occupancy[(MaskRow + EntryRow) * MasksPerRow + MaskColumn]
146         Объявляет — uint64 FreeMask = ~CombinedMask;
147         Цикл — for (uint32 Shift = 1; Shift < Entry.SquareSize; Shift <<= 1)
149           Обновляет FreeMask операцией &= с (FreeMask >> Shift)
153         Обновляет FreeMask операцией &= с AlignMask
156         Если (FreeMask != 0)
158           Объявляет — const uint32 MaskPosition = FMath::CountTrailingZeros64(FreeMask);
159           Объявляет — const uint32 BlockX = MaskColumn * 64 + MaskPosition;
162           Если (BlockX + Entry.SquareSize <= SquareSize)
165             Цикл — for (uint32 EntryRow = 0; EntryRow < Entry.SquareSize; EntryRow++)
167               Обновляет Occupancy[(MaskRow + EntryRow) * MasksPerRow + MaskColumn] операцией |= с (OccupancyMask << MaskPosition)
170             Записывает в Result.Coordinates[Entry.TextureIndex] значение FUintVector2(BlockX, MaskRow)
171             Записывает в Result.AllocationSizes[Entry.TextureIndex] значение Entry.SquareSize
172             Записывает в bAllocated значение true
178   Иначе
181     Объявляет — const uint32 EntryRowMaskCount = Entry.SquareSize / 64;
183     Цикл — for (uint32 MaskRow = 0; MaskRow <= SquareSize - Entry.SquareSize && !bAllocated; MaskRow += Entry.SquareSize)
185       Цикл — for (uint32 MaskColumn = 0; MaskColumn + EntryRowMaskCount <= MasksPerRow && !bAllocated; MaskColumn += EntryRowMaskCount)
187         Объявляет — bool bFree = true;
190         Цикл — for (uint32 EntryRow = 0; EntryRow < Entry.SquareSize && bFree; EntryRow++)
192           Объявляет — const uint32 RowBase = (MaskRow + EntryRow) * MasksPerRow;
193           Цикл — for (uint32 MaskIndex = 0; MaskIndex < EntryRowMaskCount && bFree; MaskIndex++)
196             Если (Occupancy[RowBase + MaskColumn + MaskIndex] != 0)
198               Записывает в bFree значение false
204         Если (bFree)
206           Объявляет — const uint32 BlockX = MaskColumn * 64;
209           Цикл — for (uint32 EntryRow = 0; EntryRow < Entry.SquareSize; EntryRow++)
211             Объявляет — const uint32 RowBase = (MaskRow + EntryRow) * MasksPerRow;
212             Цикл — for (uint32 MaskIndex = 0; MaskIndex < EntryRowMaskCount; MaskIndex++)
214               Записывает в Occupancy[RowBase + MaskColumn + MaskIndex] значение ~0ull
218           Записывает в Result.Coordinates[Entry.TextureIndex] значение FUintVector2(BlockX, MaskRow)
219           Записывает в Result.AllocationSizes[Entry.TextureIndex] значение Entry.SquareSize
220           Записывает в bAllocated значение true
227   Если (!bAllocated)
229     Возвращает false
233 Возвращает true
```

<a id="sym-1360395"></a>

## PackTextureCollectionAtlas

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 236 · function

```
FTextureCollectionPackResult PackTextureCollectionAtlas(TArrayView<const FTextureCollectionPackEntry> Entries,int32 NumTextures)
```

AST · строки 236–280

```
238 Объявляет — FTextureCollectionPackResult Result;
239 Вызывает Result.Coordinates.SetNumZeroed(NumTextures)
240 Вызывает Result.AllocationSizes.SetNumZeroed(NumTextures)
241 Записывает в Result.BlockCount значение FUintVector2(1, 1)
243 Если (Entries.IsEmpty())
245   Возвращает Result
249 Объявляет — uint32 TotalArea = 0;
250 Перебор — for (const FTextureCollectionPackEntry& Entry : Entries)
252   Обновляет TotalArea операцией += с Entry.SquareSize * Entry.SquareSize
255 Объявляет — uint32 SquareAtlasSize = FMath::Max(1u, FMath::RoundUpToPowerOfTwo(FMath::CeilToInt32(FMath::Sqrt(static_cast<float>(TotalArea)))));
258 Объявляет — constexpr uint32 MaxAtlasSquareSize = 0xFFF;
261 Цикл с условием — while (!TryPackTextureCollectionAtlas(Entries, SquareAtlasSize, Result))
263   Обновляет SquareAtlasSize операцией *= с 2
265   Если (SquareAtlasSize > MaxAtlasSquareSize)
267     Вызывает UE_LOGF(LogVirtualTextureCollection, Error, "Atlas packing failed: %d entries exceed maximum atlas size (%u)", Entries.Num(), MaxAtlasSquareSize)
268     Возвращает Result
273 Перебор — for (const FTextureCollectionPackEntry& Entry : Entries)
275   Записывает в Result.BlockCount.X значение FMath::Max(Result.BlockCount.X, Result.Coordinates[Entry.TextureIndex].X + Entry.SquareSize)
276   Записывает в Result.BlockCount.Y значение FMath::Max(Result.BlockCount.Y, Result.Coordinates[Entry.TextureIndex].Y + Entry.SquareSize)
279 Возвращает Result
```

<a id="sym-1360396"></a>

## FTextureCollectionVirtualAdapterFinalizer::FTextureCollectionVirtualAdapterFinalizer

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 286 · function

```
FTextureCollectionVirtualAdapterFinalizer::FTextureCollectionVirtualAdapterFinalizer(const FVTProducerDescription & ProducerDesc)
```

AST · строки 286–289

```
286 Инициализирует — : ProducerDesc(ProducerDesc)
287 Пустое тело функции.
```

<a id="sym-1360397"></a>

## FTextureCollectionVirtualAdapterFinalizer::~FTextureCollectionVirtualAdapterFinalizer

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 291 · prototype

```
FTextureCollectionVirtualAdapterFinalizer::~FTextureCollectionVirtualAdapterFinalizer()
```

Явное объявление · строки 291–291

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1360398"></a>

## FTextureCollectionVirtualAdapterFinalizer::RenderFinalize

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 293 · function

```
void FTextureCollectionVirtualAdapterFinalizer::RenderFinalize(FRDGBuilder & GraphBuilder,ISceneRenderer * SceneRenderingContext)
```

AST · строки 293–299

```
295 Перебор — for (IVirtualTextureFinalizer* PendingFinalizer : PendingFinalizers)
297   Вызывает PendingFinalizer->RenderFinalize(GraphBuilder, SceneRenderingContext)
```

<a id="sym-1360399"></a>

## FTextureCollectionVirtualAdapterFinalizer::Finalize

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 301 · function

```
void FTextureCollectionVirtualAdapterFinalizer::Finalize(FRDGBuilder & GraphBuilder)
```

AST · строки 301–467

```
304 Перебор — for (IVirtualTextureFinalizer* PendingFinalizer : PendingFinalizers)
306   Вызывает PendingFinalizer->Finalize(GraphBuilder)
310 Перебор — for (const FTextureCollectionPendingAdapterTile& PendingTile : PendingTiles)
312   Объявляет — const FPooledRenderTargetDesc TargetDesc = PendingTile.Target.PooledRenderTarget->GetDesc();
313   Объявляет — const bool bTargetIsCompressed = IsBlockCompressedFormat(TargetDesc.Format);
316   Объявляет — const int32 TileSize = ProducerDesc.TileSize + 2 * ProducerDesc.TileBorderSize;
317   Объявляет — const FIntPoint DestinationPos(PendingTile.Target.pPageLocation.X * TileSize, PendingTile.Target.pPageLocation.Y * TileSize);
318   Объявляет — const FIntRect DestRect(DestinationPos, DestinationPos + FIntPoint(TileSize, TileSize));
321   Объявляет — const bool bAliasTo64bit = ProducerDesc.LayerFormat[0] == PF_DXT1 || ProducerDesc.LayerFormat[0] == PF_BC4;
322   Объявляет — const EPixelFormat AliasFormat = bAliasTo64bit ? PF_R32G32_UINT : PF_R32G32B32A32_UINT;
325   Объявляет — const bool bWriteToPhysical = !bTargetIsCompressed || GRHISupportsUAVFormatAliasing;
327   Объявляет — FRDGTextureRef CurrentOutput;
328   Если (bWriteToPhysical)
330     Записывает в CurrentOutput значение GraphBuilder.RegisterExternalTexture(PendingTile.Target.PooledRenderTarget, ERDGTextureFlags::None)
332   Иначе
334     Записывает в CurrentOutput значение GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D( FIntPoint(TileSize >> 2, TileSize >> 2), AliasFormat, FClearValueBinding::None, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::UAV ), TEXT("IntermediateTarget"))
343   Объявляет — int32 CompressionDim = 0;
344   Если (IsBlockCompressedFormat(CurrentOutput->Desc.Format))
346     Записывает в CompressionDim значение FCopyCompressCS::GetCompressionPermutation(CurrentOutput->Desc.Format)
349   Объявляет — FCopyCompressCS::FPermutationDomain PermutationVector;
350   Вызывает PermutationVector.Set<FCopyCompressCS::FSourceTextureSelector>(true)
351   Вызывает PermutationVector.Set<FCopyCompressCS::FDestSrgb>(ProducerDesc.bIsLayerSRGB[0])
352   Вызывает PermutationVector.Set<FCopyCompressCS::FCompressionFormatDim>(CompressionDim)
353   Объявляет — TShaderMapRef<FCopyCompressCS> Shader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
355   Объявляет — FCopyCompressCS::FParameters* Parameters = GraphBuilder.AllocParameters<FCopyCompressCS::FParameters>();
356   Записывает в Parameters->TextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
357   Записывает в Parameters->DestTexture значение GraphBuilder.CreateUAV(CurrentOutput)
358   Записывает в Parameters->DestCompressTexture_64bit значение bAliasTo64bit ? GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CurrentOutput, 0, PF_R32G32_UINT)) : nullptr
359   Записывает в Parameters->DestCompressTexture_128bit значение bAliasTo64bit ? nullptr : GraphBuilder.CreateUAV(FRDGTextureUAVDesc(CurrentOutput, 0, PF_R32G32B32A32_UINT))
360   Записывает в Parameters->TexelOffsets значение FVector2f(1.0f, 0.5f)
361   Записывает в Parameters->DestRect значение FIntVector4(DestRect.Min.X, DestRect.Min.Y, DestRect.Max.X, DestRect.Max.Y)
364   Если (PendingTile.PooledVirtualRenderTarget)
367     Записывает в Parameters->SourceTextureA значение GraphBuilder.RHICmdList.CreateShaderResourceView( PendingTile.PooledVirtualRenderTarget->GetRHI(), FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(PendingTile.PooledVirtualRenderTarget->GetRHI()) )
374     Записывает в Parameters->SourceUV значение FVector2f(0, 0)
375     Записывает в Parameters->TexelSize значение FVector2f(1.0f / PendingTile.PooledVirtualRenderTarget->GetDesc().Extent.X, 1.0f / PendingTile.PooledVirtualRenderTarget->GetDesc().Extent.Y)
377   Иначе
380     Объявляет — FTexture2DResource* Resource = GetTextureObjectResource2D(PendingTile.Entry.PhysicalTexture);
381     Если (!Resource)
383       Переходит к следующей итерации — continue;
386     Объявляет — FTextureRHIRef TextureRHI = Resource->GetTextureRHI();
387     Если (!ensure(TextureRHI.IsValid()))
389       Переходит к следующей итерации — continue;
393     Записывает в Parameters->SourceTextureA значение GraphBuilder.RHICmdList.CreateShaderResourceView( TextureRHI, FRHIViewDesc::CreateTextureSRV() .SetDimensionFromTexture(TextureRHI) .SetMipRange(FMath::Clamp(static_cast<int32>(PendingTile.Level) - static_cast<int32>(Resource->GetCurrentFirstMip()), 0, Resource->GetCurrentMipCount() - 1), 1) )
401     Объявляет — const float X = static_cast<float>(FMath::ReverseMortonCode2_64(PendingTile.Address));
402     Объявляет — const float Y = static_cast<float>(FMath::ReverseMortonCode2_64(PendingTile.Address >> 1));
403     Объявляет — const float DivisorX = static_cast<float>(PendingTile.Entry.BlockCount.X) / static_cast<float>(1 << PendingTile.Level);
404     Объявляет — const float DivisorY = static_cast<float>(PendingTile.Entry.BlockCount.Y) / static_cast<float>(1 << PendingTile.Level);
407     Объявляет — const FVector2f UV(X / DivisorX, Y / DivisorY);
408     Объявляет — const FVector2f UVSize(1.0f / DivisorX, 1.0f / DivisorY);
409     Объявляет — const FVector2f UVBorder = UVSize * (static_cast<float>(ProducerDesc.TileBorderSize) / static_cast<float>(ProducerDesc.TileSize));
410     Объявляет — const FBox2f UVRect(UV - UVBorder, UV + UVSize + UVBorder);
413     Записывает в Parameters->SourceUV значение UVRect.Min
414     Записывает в Parameters->TexelSize значение (UVRect.Max - UVRect.Min) / FVector2f(DestRect.Width(), DestRect.Height())
417   Объявляет — FIntPoint ThreadCount = FIntPoint(DestRect.Width(), DestRect.Height());
420   Если (bTargetIsCompressed)
422     Обновляет ThreadCount операцией /= с 4
423     Обновляет Parameters->DestRect операцией /= с 4
424     Записывает в Parameters->TexelOffsets значение FVector2f(4.0f, 0.5f)
427   Вызывает ClearUnusedGraphResources(Shader, Parameters)
429   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("VirtualTextureCollectionAdapter"), Parameters, ERDGPassFlags::Compute, [Shader, Parameters, ThreadCount](FRDGAsyncTask, FRHIComputeCommandList& RHICmdList) { FComputeShaderUtils::Dispatch(RHICmdList, Shader, *Parameters, FComputeShaderUtils::GetGroupCount(ThreadCount, 8)); } )
439   Если (!bWriteToPhysical)
441     Объявляет — FRHICopyTextureInfo CopyInfo;
442     Записывает в CopyInfo.DestPosition значение FIntVector(DestRect.Min.X, DestRect.Min.Y, 0)
443     Записывает в CopyInfo.Size значение FIntVector(DestRect.Width(), DestRect.Height(), 0)
445     Если (bTargetIsCompressed)
447       Обновляет CopyInfo.Size операцией /= с 4
450     Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("VirtualTextureCollectionPhysicalBlit"), Parameters, ERDGPassFlags::Copy | ERDGPassFlags::NeverCull, [ CurrentOutput, DestTexture = PendingTile.Target.PooledRenderTarget->GetRHI(), CopyInfo ](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.CopyTexture(CurrentOutput->GetRHI(), DestTexture, CopyInfo); })
465 Вызывает PendingFinalizers.Empty()
466 Вызывает PendingTiles.Empty()
```

<a id="sym-1360400"></a>

## FTextureCollectionVirtualAdapterFinalizer::Finalize::__anon9b9c563c0102

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 434 · function

```
FTextureCollectionVirtualAdapterFinalizer::Finalize::__anon9b9c563c0102(FRDGAsyncTask, FRHIComputeCommandList& RHICmdList)
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — [Shader, Parameters, ThreadCount]
435 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, Shader, *Parameters, FComputeShaderUtils::GetGroupCount(ThreadCount, 8))
```

<a id="sym-1360401"></a>

## FTextureCollectionVirtualAdapterFinalizer::Finalize::__anon9b9c563c0202

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 459 · function

```
FTextureCollectionVirtualAdapterFinalizer::Finalize::__anon9b9c563c0202(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 459–461

```
454 Захват лямбды — [ CurrentOutput, DestTexture = PendingTile.Target.PooledRenderTarget->GetRHI(), CopyInfo ]
460 Вызывает RHICmdList.CopyTexture(CurrentOutput->GetRHI(), DestTexture, CopyInfo)
```

<a id="sym-1360402"></a>

## FTextureCollectionVirtualAdapterFinalizer::Add

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 469 · function

```
void FTextureCollectionVirtualAdapterFinalizer::Add(const FTextureCollectionPendingAdapterTile & Tile)
```

AST · строки 469–477

```
471 Если (Tile.VirtualFinalizer)
473   Вызывает PendingFinalizers.AddUnique(Tile.VirtualFinalizer)
476 Вызывает PendingTiles.Add(Tile)
```

<a id="sym-1360403"></a>

## FTextureCollectionVirtualRedirector::FTextureCollectionVirtualRedirector

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 490 · function

```
FTextureCollectionVirtualRedirector::FTextureCollectionVirtualRedirector(FTextureCollectionProducerData && Data,const FVTProducerDescription & ProducerDesc)
```

AST · строки 490–493

```
490 Инициализирует — : Data(MoveTemp(Data)), ProducerDesc(ProducerDesc), Finalizer(ProducerDesc)
491 Пустое тело функции.
```

<a id="sym-1360404"></a>

## FTextureCollectionVirtualRedirector::~FTextureCollectionVirtualRedirector

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 495 · prototype

```
FTextureCollectionVirtualRedirector::~FTextureCollectionVirtualRedirector()
```

Явное объявление · строки 495–495

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1360405"></a>

## FTextureCollectionVirtualRedirector::IsPageStreamed

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 497 · function

```
bool FTextureCollectionVirtualRedirector::IsPageStreamed(uint8 vLevel,uint32 vAddress) const
```

AST · строки 497–517

```
499 Объявляет — const FUintVector2 Address = DecodeBlockAddress(vAddress);
502 Объявляет — const int32 TextureIndex = Data.BlockVirtualPageTable[(Address.Y << vLevel) * Data.BlockCount.X + (Address.X << vLevel)];
503 Если (TextureIndex == INDEX_NONE)
505   Возвращает false
509 Объявляет — const FVirtualTextureCollectionResource::FTextureEntry& Texture = Data.Textures[TextureIndex];
510 Если (vLevel > Texture.MaxLevel)
512   Возвращает true
516 Возвращает !Texture.bRequiresAdapter
```

<a id="sym-1360406"></a>

## FTextureCollectionVirtualRedirector::RequestPageData

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 519 · function

```
FVTRequestPageResult FTextureCollectionVirtualRedirector::RequestPageData(FRHICommandListBase & RHICmdList,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,EVTRequestPagePriority Priority)
```

AST · строки 519–598

```
527 Объявляет — const FUintVector2 Address = DecodeBlockAddress(vAddress);
530 Объявляет — const int32 Index = Data.BlockVirtualPageTable[(Address.Y << vLevel) * Data.BlockCount.X + (Address.X << vLevel)];
531 Если (Index == INDEX_NONE)
533   Возвращает EVTRequestPageStatus::Invalid
537 Если (vLevel > Data.Textures[Index].MaxLevel)
539   Объявляет — FVTRequestPageResult Result = EVTRequestPageStatus::Available;
540   Возвращает Result
544 Объявляет — FUintVector2 BlockAddress = Data.BlockCoordinates[Index];
545 Обновляет BlockAddress.X операцией >>= с vLevel
546 Обновляет BlockAddress.Y операцией >>= с vLevel
548 Объявляет — FVTRequestPageResult Result = EVTRequestPageStatus::Saturated;
550 Объявляет — const FVirtualTextureCollectionResource::FTextureEntry& Texture = Data.Textures[Index];
551 Если (Texture.VirtualProducerHandle.IsValid())
554   Если (IVirtualTexture* VirtualTexture = GetRendererModule().FindProducer(Texture.VirtualProducerHandle))
556     Записывает в Result значение VirtualTexture->RequestPageData( RHICmdList, GetLocalProducerHandle(ProducerHandle, Index), LayerMask, vLevel, EncodeBlockAddress(Address - BlockAddress), Priority )
566 Иначе
566   Если (FTexture2DResource* Resource = GetTextureObjectResource2D(Texture.PhysicalTexture))
569     Объявляет — FStreamableRenderResourceState State = Resource->GetState();
570     Если (State.IsValid())
572       Если (vLevel >= State.MaxNumLODs)
576         Записывает в Result.Status значение EVTRequestPageStatus::Available
578       Иначе
581         Объявляет — bool bIsStreamedIn = vLevel >= State.ResidentFirstLODIdx();
582         Записывает в Result.Status значение bIsStreamedIn ? EVTRequestPageStatus::Available : EVTRequestPageStatus::Saturated
585     Иначе
588       Записывает в Result.Status значение EVTRequestPageStatus::Available
591   Иначе
594     Записывает в Result.Status значение EVTRequestPageStatus::Invalid
597 Возвращает Result
```

<a id="sym-1360407"></a>

## FTextureCollectionVirtualRedirector::ProducePageData

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 600 · function

```
IVirtualTextureFinalizer * FTextureCollectionVirtualRedirector::ProducePageData(FRHICommandListBase & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,EVTProducePageFlags Flags,const FVirtualTextureProducerHandle & ProducerHandle,uint8 LayerMask,uint8 vLevel,uint64 vAddress,uint64 RequestHandle,const FVTProduceTargetLayer * TargetLayers)
```

AST · строки 600–695

```
611 Объявляет — const FUintVector2 Address = DecodeBlockAddress(vAddress);
614 Объявляет — const int32 Index = Data.BlockVirtualPageTable[(Address.Y << vLevel) * Data.BlockCount.X + (Address.X << vLevel)];
615 Если (Index == INDEX_NONE)
617   Возвращает nullptr
621 Объявляет — const uint8 vLevelClamped = FMath::Min(vLevel, Data.Textures[Index].MaxLevel);
624 Объявляет — FUintVector2 BlockAddress = Data.BlockCoordinates[Index];
625 Обновляет BlockAddress.X операцией >>= с vLevelClamped
626 Обновляет BlockAddress.Y операцией >>= с vLevelClamped
629 Объявляет — FUintVector2 AddressClamped;
630 Записывает в AddressClamped.X значение Address.X << (vLevel - vLevelClamped)
631 Записывает в AddressClamped.Y значение Address.Y << (vLevel - vLevelClamped)
633 Объявляет — const FVirtualTextureCollectionResource::FTextureEntry& Texture = Data.Textures[Index];
636 Объявляет — FTextureCollectionPendingAdapterTile AdapterTile;
637 Записывает в AdapterTile.Entry значение Texture
638 Записывает в AdapterTile.Target значение *TargetLayers
639 Записывает в AdapterTile.Level значение vLevelClamped
640 Записывает в AdapterTile.Address значение EncodeBlockAddress(AddressClamped - BlockAddress)
643 Объявляет — FVTProduceTargetLayer RedirectedTarget = AdapterTile.Target;
645 Если (Texture.VirtualProducerHandle.IsValid())
648   Если (IVirtualTexture* VirtualTexture = GetRendererModule().FindProducer(Texture.VirtualProducerHandle))
651     Если (Texture.bRequiresAdapter)
653       Объявляет — const int32 TileExtent = ProducerDesc.TileSize + ProducerDesc.TileBorderSize * 2;
656       Вызывает GRenderTargetPool.FindFreeElement(RHICmdList, FPooledRenderTargetDesc::Create2DDesc( FIntPoint(TileExtent, TileExtent), Texture.Format, FClearValueBinding(FLinearColor::Black), TexCreate_None, TexCreate_ShaderResource, false ), AdapterTile.PooledVirtualRenderTarget, TEXT("VirtualRenderTarget"))
665       Вызывает RHICmdList.TransitionInternal(FRHITransitionInfo(AdapterTile.PooledVirtualRenderTarget->GetRHI(), ERHIAccess::Unknown, ERHIAccess::SRVMask))
667       Записывает в RedirectedTarget.PooledRenderTarget значение AdapterTile.PooledVirtualRenderTarget
668       Записывает в RedirectedTarget.pPageLocation значение FIntVector::ZeroValue
671     Записывает в AdapterTile.VirtualFinalizer значение VirtualTexture->ProducePageData( RHICmdList, FeatureLevel, Flags, GetLocalProducerHandle(ProducerHandle, Index), LayerMask, vLevelClamped, AdapterTile.Address, RequestHandle, &RedirectedTarget )
686 Если (!Texture.bRequiresAdapter)
688   Возвращает AdapterTile.VirtualFinalizer
693 Вызывает Finalizer.Add(AdapterTile)
694 Возвращает &Finalizer
```

<a id="sym-1360408"></a>

## FTextureCollectionVirtualRedirector::GetLocalProducerHandle

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 698 · function

```
FVirtualTextureProducerHandle FTextureCollectionVirtualRedirector::GetLocalProducerHandle(const FVirtualTextureProducerHandle & RedirectorHandle,uint32 Index)
```

AST · строки 698–705

```
702 Объявляет — FVirtualTextureProducerHandle LocalHandle = RedirectorHandle;
703 Обновляет LocalHandle.Magic операцией += с Index
704 Возвращает LocalHandle
```

<a id="sym-1360409"></a>

## GetResourcePixelFormat

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 715 · function

```
EPixelFormat GetResourcePixelFormat(FTextureResource * Resource)
```

AST · строки 715–728

```
717 Если (FVirtualTexture2DResource* VirtualResource = Resource->GetVirtualTexture2DResource())
719   Возвращает VirtualResource->GetFormat(0)
722 Если (FTexture2DResource* PhysicalResource = Resource->GetTexture2DResource())
724   Возвращает PhysicalResource->GetPixelFormat()
727 Возвращает PF_Unknown
```

<a id="sym-1360410"></a>

## FVirtualTextureCollectionResource::FVirtualTextureCollectionResource

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 730 · function

```
FVirtualTextureCollectionResource::FVirtualTextureCollectionResource(UVirtualTextureCollection * InParent)
```

AST · строки 730–763

```
730 Инициализирует — : FTextureCollectionResource(InParent)
732 Записывает в bIsBindless значение false
733 Записывает в Textures значение InParent->Textures
734 Записывает в bIsSRGB значение InParent->bIsSRGB
735 Записывает в bAllowFormatConversion значение InParent->bAllowFormatConversion
739 Вызывает BuildSettings.Init()
743 Если (Format == PF_Unknown)
745   Если (bAllowFormatConversion)
747     Вызывает FindConservativeFormat()
749   Иначе
751     Вызывает FindFirstFormat()
756 Если (Format == PF_BC7)
758   Записывает в bIsSRGB значение false
762 Записывает в InParent->RuntimePixelFormat значение Format
```

<a id="sym-1360411"></a>

## FVirtualTextureCollectionResource::ComputeLayout

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 765 · function

```
void FVirtualTextureCollectionResource::ComputeLayout(FTextureCollectionProducerData & Data)
```

AST · строки 765–795

```
767 Объявляет — TArray<FTextureCollectionPackEntry> Entries;
769 Цикл — for (int32 i = 0; i < Textures.Num(); i++)
771   Объявляет — FTextureResource* Resource = Textures[i] ? Textures[i]->GetResource() : nullptr;
772   Если (!Resource)
774     Переходит к следующей итерации — continue;
777   Объявляет — uint32 WidthInBlocks = FMath::RoundUpToPowerOfTwo(FMath::DivideAndRoundUp(Resource->GetSizeX(), static_cast<uint32>(BuildSettings.TileSize)));
778   Объявляет — uint32 HeightInBlocks = FMath::RoundUpToPowerOfTwo(FMath::DivideAndRoundUp(Resource->GetSizeY(), static_cast<uint32>(BuildSettings.TileSize)));
780   Объявляет — uint32 SquareSize = FMath::Max(WidthInBlocks, HeightInBlocks);
781   Вызывает Entries.Add({ i, SquareSize })
785 Вызывает Entries.Sort([](const FTextureCollectionPackEntry& A, const FTextureCollectionPackEntry& B) { return A.SquareSize > B.SquareSize; })
791 Объявляет — FTextureCollectionPackResult PackResult = PackTextureCollectionAtlas(Entries, Textures.Num());
792 Записывает в Data.BlockCoordinates значение MoveTemp(PackResult.Coordinates)
793 Записывает в Data.AllocationSizes значение MoveTemp(PackResult.AllocationSizes)
794 Записывает в Data.BlockCount значение PackResult.BlockCount
```

<a id="sym-1360412"></a>

## FVirtualTextureCollectionResource::ComputeLayout::__anon9b9c563c0302

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 786 · function

```
FVirtualTextureCollectionResource::ComputeLayout::__anon9b9c563c0302(const FTextureCollectionPackEntry& A, const FTextureCollectionPackEntry& B)
```

Лямбда AST · строки 786–788

```
785 Захват лямбды — []
787 Возвращает A.SquareSize > B.SquareSize
```

<a id="sym-1360413"></a>

## OnTextureCollectionVirtualTextureDestroyed

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 797 · function

```
void OnTextureCollectionVirtualTextureDestroyed(const FVirtualTextureProducerHandle & InHandle,void * Baton)
```

AST · строки 797–806

```
799 Объявляет — FTextureCollectionResource* Self = static_cast<FTextureCollectionResource*>(Baton);
802 Вызывает ENQUEUE_RENDER_COMMAND(Update)([Self](FRHICommandListImmediate& RHICmdList) { Self->InitRHI(RHICmdList); })
```

<a id="sym-1360414"></a>

## OnTextureCollectionVirtualTextureDestroyed::__anon9b9c563c0402

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 803 · function

```
OnTextureCollectionVirtualTextureDestroyed::__anon9b9c563c0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 803–805

```
802 Захват лямбды — [Self]
804 Вызывает Self->InitRHI(RHICmdList)
```

<a id="sym-1360415"></a>

## FVirtualTextureCollectionResource::CreateIndexTable

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 808 · function

```
void FVirtualTextureCollectionResource::CreateIndexTable(FTextureCollectionProducerData & Data)
```

AST · строки 808–835

```
810 Вызывает Data.BlockVirtualPageTable.Init(INDEX_NONE, Data.BlockCount.Y * Data.BlockCount.X)
813 Цикл — for (int32 TextureIndex = 0; TextureIndex < Textures.Num(); TextureIndex++)
815   Объявляет — const uint32 AllocationSize = Data.AllocationSizes[TextureIndex];
816   Если (AllocationSize == 0)
818     Переходит к следующей итерации — continue;
821   Объявляет — const FUintVector2 Offset = Data.BlockCoordinates[TextureIndex];
824   Цикл — for (uint32 Row = 0; Row < AllocationSize; Row++)
826     Объявляет — const uint32 RowOffset = (Offset.Y + Row) * Data.BlockCount.X + Offset.X;
828     Цикл — for (uint32 Column = 0; Column < AllocationSize; Column++)
830       Вызывает checkf(Data.BlockVirtualPageTable[RowOffset + Column] == INDEX_NONE, TEXT("Overlapping host index page table"))
831       Записывает в Data.BlockVirtualPageTable[RowOffset + Column] значение TextureIndex
```

<a id="sym-1360416"></a>

## FVirtualTextureCollectionResource::InitRHI

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 837 · function

```
void FVirtualTextureCollectionResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 837–1023

```
839 Записывает в PageTable значение nullptr
840 Записывает в PhysicalTextureSRV значение nullptr
842 Объявляет — FTextureCollectionProducerData ProducerData;
843 Вызывает ProducerData.Textures.SetNumZeroed(Textures.Num())
846 Вызывает ComputeLayout(ProducerData)
849 Вызывает CreateIndexTable(ProducerData)
852 Объявляет — uint32 MaxVirtualMipCount = 0;
854 Вызывает VirtualUniforms.SetNumZeroed(Textures.Num())
856 Цикл — for (int32 TextureIndex = 0; TextureIndex < Textures.Num(); TextureIndex++)
858   Объявляет — FTextureResource* Resource = Textures[TextureIndex] ? Textures[TextureIndex]->GetResource() : nullptr;
859   Если (!Resource)
861     Переходит к следующей итерации — continue;
864   Объявляет — FTextureEntry TextureEntry;
865   Если (FVirtualTexture2DResource* VirtualResource = Resource->GetVirtualTexture2DResource())
867     Если (VirtualResource->GetNumLayers() != 1)
869       Вызывает FormatCollectionError(TEXT("Multiple physical layers are not supported"), TextureIndex)
870       Переходит к следующей итерации — continue;
873     Записывает в TextureEntry.Format значение VirtualResource->GetFormat(0)
874     Если (TextureEntry.Format != Format)
876       Если (!bAllowFormatConversion)
878         Вызывает FormatCollectionError(TEXT("Mismatched format to collection"), TextureIndex)
879         Переходит к следующей итерации — continue;
882       Записывает в TextureEntry.bRequiresAdapter значение true
886     Записывает в TextureEntry.VirtualProducerHandle значение VirtualResource->GetProducerHandle()
889     Записывает в TextureEntry.BlockCount.X значение FMath::DivideAndRoundUp(VirtualResource->GetSizeX(), static_cast<uint32>(BuildSettings.TileSize))
890     Записывает в TextureEntry.BlockCount.Y значение FMath::DivideAndRoundUp(VirtualResource->GetSizeY(), static_cast<uint32>(BuildSettings.TileSize))
893     Вызывает GetRendererModule().AddVirtualTextureProducerDestroyedCallback( VirtualResource->GetProducerHandle(), &OnTextureCollectionVirtualTextureDestroyed, this )
899   Иначе
899     Если (FTexture2DResource* PhysicalResource = Resource->GetTexture2DResource())
901       Если (!bAllowFormatConversion)
903         Вызывает FormatCollectionError(TEXT("Non-virtual entries requires format conversion"), TextureIndex)
904         Переходит к следующей итерации — continue;
908       Записывает в TextureEntry.bRequiresAdapter значение true
909       Записывает в TextureEntry.PhysicalTexture значение Textures[TextureIndex]
910       Записывает в TextureEntry.Format значение PhysicalResource->GetPixelFormat()
913       Записывает в TextureEntry.BlockCount.X значение FMath::DivideAndRoundUp(PhysicalResource->GetSizeX(), static_cast<uint32>(BuildSettings.TileSize))
914       Записывает в TextureEntry.BlockCount.Y значение FMath::DivideAndRoundUp(PhysicalResource->GetSizeY(), static_cast<uint32>(BuildSettings.TileSize))
916     Иначе
918       Вызывает FormatCollectionError(TEXT("Invalid resource"), TextureIndex)
919       Переходит к следующей итерации — continue;
923   Объявляет — const uint32 AllocSize = ProducerData.AllocationSizes[TextureIndex];
924   Записывает в TextureEntry.MaxLevel значение static_cast<uint8>(AllocSize > 0 ? FMath::CeilLogTwo(AllocSize) : 0)
925   Записывает в MaxVirtualMipCount значение FMath::Max<uint32>(MaxVirtualMipCount, TextureEntry.MaxLevel)
928   Записывает в ProducerData.Textures[TextureIndex] значение TextureEntry
930   Объявляет — const uint32 BlockX = ProducerData.BlockCoordinates[TextureIndex].X;
931   Объявляет — const uint32 BlockY = ProducerData.BlockCoordinates[TextureIndex].Y;
932   Вызывает checkf(BlockX <= 0xFFFF, TEXT("BlockX (%u) exceeds 16-bit limit for texture [%d]"), BlockX, TextureIndex)
933   Вызывает checkf(BlockY <= 0xFFFF, TEXT("BlockY (%u) exceeds 16-bit limit for texture [%d]"), BlockY, TextureIndex)
934   Вызывает checkf(TextureEntry.BlockCount.X <= 0xFFF, TEXT("BlockWidth (%u) exceeds 12-bit limit for texture [%d]"), TextureEntry.BlockCount.X, TextureIndex)
935   Вызывает checkf(TextureEntry.BlockCount.Y <= 0xFFF, TEXT("BlockHeight (%u) exceeds 12-bit limit for texture [%d]"), TextureEntry.BlockCount.Y, TextureIndex)
936   Вызывает checkf(TextureEntry.MaxLevel <= 0xFF, TEXT("MaxLevel (%u) exceeds 8-bit limit for texture [%d]"), TextureEntry.MaxLevel, TextureIndex)
942   Объявляет — UE::HLSL::FIndirectVirtualTextureEntry& VirtualUniform = VirtualUniforms[TextureIndex];
943   Записывает в VirtualUniform.PackedCoordinateAndSize.X значение ProducerData.BlockCoordinates[TextureIndex].X
944   Обновляет VirtualUniform.PackedCoordinateAndSize.X операцией |= с ProducerData.BlockCoordinates[TextureIndex].Y << 16
945   Записывает в VirtualUniform.PackedCoordinateAndSize.Y значение (TextureEntry.BlockCount.X & 0xFFF)
946   Обновляет VirtualUniform.PackedCoordinateAndSize.Y операцией |= с (TextureEntry.BlockCount.Y & 0xFFF) << 12
947   Обновляет VirtualUniform.PackedCoordinateAndSize.Y операцией |= с static_cast<uint32>(TextureEntry.MaxLevel) << 24
951 Объявляет — FVTProducerDescription ProducerDesc;
952 Записывает в ProducerDesc.Name значение TEXT("TextureCollectionVirtualRedirector")
953 Записывает в ProducerDesc.FullNameHash значение GetTypeHash(ProducerDesc.Name)
954 Записывает в ProducerDesc.bContinuousUpdate значение false
955 Записывает в ProducerDesc.Dimensions значение 2
956 Записывает в ProducerDesc.TileSize значение BuildSettings.TileSize
957 Записывает в ProducerDesc.TileBorderSize значение BuildSettings.TileBorderSize
958 Записывает в ProducerDesc.BlockWidthInTiles значение ProducerData.BlockCount.X
959 Записывает в ProducerDesc.BlockHeightInTiles значение ProducerData.BlockCount.Y
960 Записывает в ProducerDesc.DepthInTiles значение 1u
961 Записывает в ProducerDesc.MaxLevel значение MaxVirtualMipCount
962 Записывает в ProducerDesc.NumTextureLayers значение 1
963 Записывает в ProducerDesc.NumPhysicalGroups значение 1
964 Записывает в ProducerDesc.Priority значение EVTProducerPriority::Normal
965 Записывает в ProducerDesc.LayerFormat[0] значение Format
966 Записывает в ProducerDesc.bIsLayerSRGB[0] значение bIsSRGB
969 Объявляет — FTextureCollectionVirtualRedirector* Producer = new FTextureCollectionVirtualRedirector(MoveTemp(ProducerData), ProducerDesc);
970 Записывает в ProducerHandle значение GetRendererModule().RegisterVirtualTextureProducer(RHICmdList, ProducerDesc, Producer)
973 Объявляет — FAllocatedVTDescription VTDesc;
974 Записывает в VTDesc.Dimensions значение 2
975 Записывает в VTDesc.NumTextureLayers значение 1
976 Записывает в VTDesc.TileSize значение BuildSettings.TileSize
977 Записывает в VTDesc.TileBorderSize значение BuildSettings.TileBorderSize
978 Записывает в VTDesc.bShareDuplicateLayers значение false
979 Записывает в VTDesc.ProducerHandle[0] значение ProducerHandle
980 Записывает в VTDesc.ProducerLayerIndex[0] значение 0
982 Записывает в AllocatedVT значение GetRendererModule().AllocateVirtualTexture(VTDesc)
983 Записывает в PhysicalTextureSRV значение AllocatedVT->GetPhysicalTextureSRV(0, bIsSRGB)
984 Записывает в PageTable значение AllocatedVT->GetPageTableTexture(0)
987 Вызывает GetRendererModule().AddVirtualTextureProducerDestroyedCallback( ProducerHandle, &OnTextureCollectionVirtualTextureDestroyed, this )
994 Если (!PageTable || !PhysicalTextureSRV)
996   Записывает в PageTable значение GBlackUintTexture->TextureRHI
997   Записывает в PhysicalTextureSRV значение GBlackTextureWithSRV->ShaderResourceViewRHI
1001 Если (VirtualUniforms.IsEmpty())
1003   Вызывает VirtualUniforms.AddZeroed()
1007 Записывает в VirtualCollectionRHI значение RHICmdList.CreateBuffer( FRHIBufferCreateDesc::Create( TEXT("TextureCollectionVirtualUniforms"), VirtualUniforms.NumBytes(), sizeof(FUintVector2), EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource ) .SetInitialState(ERHIAccess::SRVMask) .SetInitActionResourceArray(&VirtualUniforms) )
1019 Записывает в VirtualCollectionRHISRV значение RHICmdList.CreateShaderResourceView(VirtualCollectionRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32G32_UINT) )
```

<a id="sym-1360417"></a>

## FVirtualTextureCollectionResource::ReleaseRHI

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 1025 · function

```
void FVirtualTextureCollectionResource::ReleaseRHI()
```

AST · строки 1025–1036

```
1027 Если (AllocatedVT)
1029   Вызывает GetRendererModule().RemoveAllVirtualTextureProducerDestroyedCallbacks(this)
1030   Вызывает GetRendererModule().DestroyVirtualTexture(AllocatedVT)
1031   Вызывает GetRendererModule().ReleaseVirtualTextureProducer(ProducerHandle)
1032   Записывает в AllocatedVT значение nullptr
1035 Вызывает FTextureCollectionResource::ReleaseRHI()
```

<a id="sym-1360418"></a>

## GetBlockCompressionFormatPriority

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 1038 · function

```
int GetBlockCompressionFormatPriority(EPixelFormat Format)
```

AST · строки 1038–1061

```
1041 Объявляет — static EPixelFormat Ascending[] = { PF_BC4, // R8 PF_BC5, // R8G8 PF_BC6H, // R16G16B16 PF_DXT1, // R5G6B5A1 PF_DXT3, // R5G6B5A4 PF_DXT5, // R5G6B5A8 PF_BC7 // R8G8B8A8 (* variable) };
1051 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(Ascending); i++)
1053   Если (Ascending[i] == Format)
1055     Возвращает i
1059 Вызывает checkf(false, TEXT("Unexpected block compressed format"))
1060 Возвращает 0
```

<a id="sym-1360419"></a>

## GetBlockCompressionSourceFormat

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 1063 · function

```
EPixelFormat GetBlockCompressionSourceFormat(EPixelFormat Format)
```

AST · строки 1063–1085

```
1066 Выбор ветви — switch (Format)
1067   Ветка default
1068     Вызывает checkf(false, TEXT("Unexpected block compressed format"))
1069     Возвращает PF_R8G8B8A8
1070   Ветка PF_BC4
1071     Возвращает PF_R8
1072   Ветка PF_BC5
1073     Возвращает PF_R8G8
1074   Ветка PF_BC6H
1075     Возвращает PF_FloatRGB
1076   Ветка PF_DXT1
1077     Возвращает PF_B5G5R5A1_UNORM
1078   Ветка PF_DXT3
1079     Возвращает PF_R8G8B8A8
1080   Ветка PF_DXT5
1081     Возвращает PF_R8G8B8A8
1082   Ветка PF_BC7
1083     Возвращает PF_R8G8B8A8
1084 Операция — ;
```

<a id="sym-1360420"></a>

## FindConservativeSourceFormat

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 1087 · function

```
EPixelFormat FindConservativeSourceFormat(int32 SourceComponentCount,int32 SourceByteWidth)
```

AST · строки 1087–1114

```
1089 Объявляет — EPixelFormat CandidateFormat = PF_A32B32G32R32F;
1090 Объявляет — FPixelFormatInfo CandidateInfo = GPixelFormats[CandidateFormat];
1092 Перебор — for (const FPixelFormatInfo& PixelFormat : GPixelFormats)
1094   Если (!PixelFormat.Supported || IsBlockCompressedFormat(PixelFormat.UnrealFormat))
1096     Переходит к следующей итерации — continue;
1100   Если (PixelFormat.NumComponents < SourceComponentCount || PixelFormat.BlockBytes < SourceByteWidth)
1102     Переходит к следующей итерации — continue;
1106   Если (PixelFormat.NumComponents < CandidateInfo.NumComponents || PixelFormat.BlockBytes < CandidateInfo.BlockBytes)
1108     Записывает в CandidateFormat значение PixelFormat.UnrealFormat
1109     Записывает в CandidateInfo значение GPixelFormats[CandidateFormat]
1113 Возвращает CandidateFormat
```

<a id="sym-1360421"></a>

## FVirtualTextureCollectionResource::FindFirstFormat

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 1116 · function

```
void FVirtualTextureCollectionResource::FindFirstFormat()
```

AST · строки 1116–1139

```
1119 Перебор — for (UTexture* Texture : Textures)
1121   Объявляет — FTextureResource* Resource = Texture ? Texture->GetResource() : nullptr;
1122   Если (!Resource)
1124     Переходит к следующей итерации — continue;
1127   Объявляет — EPixelFormat TextureFormat = GetResourcePixelFormat(Resource);
1128   Если (TextureFormat != PF_Unknown)
1130     Записывает в Format значение TextureFormat
1131     Записывает в bIsSRGB значение Resource->bSRGB
1132     Завершает вызов без значения
1137 Записывает в Format значение PF_R8G8B8A8
1138 Записывает в bIsSRGB значение true
```

<a id="sym-1360422"></a>

## FVirtualTextureCollectionResource::FindConservativeFormat

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 1141 · function

```
void FVirtualTextureCollectionResource::FindConservativeFormat()
```

AST · строки 1141–1227

```
1143 Объявляет — EPixelFormat CandidateFormat = PF_Unknown;
1144 Объявляет — bool bAnyFormatSRGB = false;
1146 Объявляет — int32 SourceComponentCount = 0;
1147 Объявляет — int32 SourceByteWidth = 0;
1149 Перебор — for (UTexture* Texture : Textures)
1151   Объявляет — FTextureResource* Resource = Texture ? Texture->GetResource() : nullptr;
1152   Если (!Resource)
1154     Переходит к следующей итерации — continue;
1158   Обновляет bAnyFormatSRGB операцией |= с Resource->bSRGB
1160   Объявляет — EPixelFormat TextureFormat = GetResourcePixelFormat(Resource);
1161   Если (TextureFormat == PF_Unknown || TextureFormat == CandidateFormat)
1163     Переходит к следующей итерации — continue;
1167   Если (CandidateFormat == PF_Unknown)
1169     Записывает в CandidateFormat значение TextureFormat
1170     Переходит к следующей итерации — continue;
1173   Объявляет — const bool bIsCandidateBC = IsBlockCompressedFormat(CandidateFormat);
1174   Объявляет — const bool bIsTextureBC = IsBlockCompressedFormat(TextureFormat);
1177   Если (!bIsCandidateBC || !bIsTextureBC)
1180     Если (bIsCandidateBC)
1182       Записывает в CandidateFormat значение GetBlockCompressionSourceFormat(CandidateFormat)
1186     Если (bIsTextureBC)
1188       Записывает в TextureFormat значение GetBlockCompressionSourceFormat(TextureFormat)
1191     Объявляет — const FPixelFormatInfo& CandidateInfo = GPixelFormats[TextureFormat];
1192     Объявляет — const FPixelFormatInfo& TextureInfo = GPixelFormats[TextureFormat];
1195     Записывает в SourceComponentCount значение FMath::Max3(SourceComponentCount, TextureInfo.NumComponents, CandidateInfo.NumComponents)
1196     Записывает в SourceByteWidth значение FMath::Max3(SourceByteWidth, TextureInfo.BlockBytes, CandidateInfo.BlockBytes)
1198   Иначе
1201     Объявляет — int Priority = GetBlockCompressionFormatPriority(TextureFormat);
1202     Если (Priority > GetBlockCompressionFormatPriority(CandidateFormat))
1204       Записывает в CandidateFormat значение TextureFormat
1210 Если (SourceComponentCount)
1212   Записывает в Format значение FindConservativeSourceFormat(SourceComponentCount, SourceByteWidth)
1213   Записывает в bIsSRGB значение bAnyFormatSRGB
1214   Завершает вызов без значения
1218 Если (CandidateFormat == PF_Unknown)
1220   Записывает в Format значение PF_R8G8B8A8
1221   Записывает в bIsSRGB значение true
1222   Завершает вызов без значения
1225 Записывает в Format значение CandidateFormat
1226 Записывает в bIsSRGB значение bAnyFormatSRGB
```

<a id="sym-1360423"></a>

## FVirtualTextureCollectionResource::GetVirtualPackedUniform

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 1229 · function

```
UE::HLSL::FIndirectVirtualTextureUniform FVirtualTextureCollectionResource::GetVirtualPackedUniform() const
```

AST · строки 1229–1242

```
1231 Объявляет — UE::HLSL::FIndirectVirtualTextureUniform Out{};
1233 Если (!Textures.IsEmpty())
1235   Записывает в Out.UniformCountSub1 значение Textures.Num() - 1
1238 Вызывает AllocatedVT->GetPackedPageTableUniform(Out.PackedPageTableUniform)
1239 Вызывает AllocatedVT->GetPackedUniform(&Out.PackedUniform, 0)
1241 Возвращает Out
```

<a id="sym-1360424"></a>

## FVirtualTextureCollectionResource::FormatCollectionError

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 1244 · function

```
void FVirtualTextureCollectionResource::FormatCollectionError(const TCHAR * Reason,uint32 TextureIndex)
```

AST · строки 1244–1251

```
1246 Вызывает UE_LOGF( LogVirtualTextureCollection, Error, "Texture collection '%ls' received texture [%i] '%ls' - %ls", *CollectionName.ToString(), TextureIndex, *Textures[TextureIndex]->GetFName().ToString(), Reason )
```

<a id="sym-1360425"></a>

## UVirtualTextureCollection::ValidateVirtualCollection

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 1254 · function

```
void UVirtualTextureCollection::ValidateVirtualCollection()
```

AST · строки 1254–1296

```
1256 Объявляет — ETextureSourceFormat Format = TSF_Invalid;
1257 Объявляет — FTextureFormatSettings FormatSettings = {};
1259 Цикл — for (int32 TextureIndex = 0; TextureIndex < Textures.Num(); TextureIndex++)
1261   Объявляет — UTexture* Texture = Textures[TextureIndex];
1262   Если (!Texture)
1265     Переходит к следующей итерации — continue;
1268   Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(Texture);
1269   Если (!Texture2D)
1271     Вызывает FormatCollectionError(TEXT("Virtual collections only support 2d textures"), TextureIndex)
1272     Переходит к следующей итерации — continue;
1276   Если (bAllowFormatConversion)
1278     Переходит к следующей итерации — continue;
1283   Объявляет — FTextureFormatSettings TextureFormat;
1284   Вызывает Texture->GetLayerFormatSettings(0, TextureFormat)
1286   Если (Format == TSF_Invalid)
1288     Записывает в Format значение Texture->Source.GetFormat(0)
1289     Записывает в FormatSettings значение TextureFormat
1291   Иначе
1291     Если (Format != Texture->Source.GetFormat(0) || FormatSettings != TextureFormat)
1293       Вызывает FormatCollectionError(TEXT("Mismatched format settings, all textures in a (virtual) collection must share the same format settings"), TextureIndex)
```

<a id="sym-1360426"></a>

## UVirtualTextureCollection::FormatCollectionError

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 1298 · function

```
void UVirtualTextureCollection::FormatCollectionError(const TCHAR * Reason,uint32 TextureIndex)
```

AST · строки 1298–1305

```
1300 Вызывает UE_LOGF( LogVirtualTextureCollection, Error, "Texture collection '%ls' received texture [%i] '%ls' - %ls", *GetFName().ToString(), TextureIndex, *Textures[TextureIndex]->GetFName().ToString(), Reason )
```

<a id="sym-1360427"></a>

## UVirtualTextureCollection::PostEditChangeProperty

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 1309 · function

```
void UVirtualTextureCollection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1309–1313

```
1311 Вызывает UTextureCollection::PostEditChangeProperty(PropertyChangedEvent)
1312 Вызывает ValidateVirtualCollection()
```

<a id="sym-1360428"></a>

## UVirtualTextureCollection::BeginDestroy

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 1316 · function

```
void UVirtualTextureCollection::BeginDestroy()
```

AST · строки 1316–1320

```
1318 Вызывает ReleaseResource()
1319 Вызывает Super::BeginDestroy()
```

<a id="sym-1360429"></a>

## UVirtualTextureCollection::CreateResource

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 1322 · function

```
FTextureCollectionResource * UVirtualTextureCollection::CreateResource()
```

AST · строки 1322–1330

```
1325 Ветка препроцессора — #if WITH_EDITOR
1326   Вызывает FTextureCompilingManager::Get().FinishCompilation(Textures)
1329 Возвращает new FVirtualTextureCollectionResource(this)
```

<a id="sym-1360430"></a>

## __anon9b9c563c0502

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 1336 · function

```
__anon9b9c563c0502
```

Лямбда AST · строки 1336–1343

```
1335 Захват лямбды — []
1337 Вызывает UE_LOGF(LogVirtualTextureCollection, Display, "Recreating all virtual texture collections")
1339 Цикл — for (TObjectIterator<UVirtualTextureCollection> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
1341   Вызывает It->UpdateResource()
```

<a id="sym-1360431"></a>

## __anon9b9c563c0602

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 1350 · function

```
__anon9b9c563c0602
```

Лямбда AST · строки 1350–1484

```
1349 Захват лямбды — []
1351 Объявляет — const int32 PixelsPerBlock = 16;
1352 Объявляет — const FColor EmptyColor(32, 32, 32);
1353 Объявляет — const FColor GridColor(64, 64, 64);
1355 Цикл — for (TObjectIterator<UVirtualTextureCollection> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
1357   Объявляет — UVirtualTextureCollection* Collection = *It;
1358   Если (!Collection->GetResource())
1360     Переходит к следующей итерации — continue;
1364   Объявляет — FVirtualTextureBuildSettings BuildSettings;
1365   Вызывает BuildSettings.Init()
1368   Объявляет — TArray<FTextureCollectionPackEntry> Entries;
1369   Цикл — for (int32 TextureIndex = 0; TextureIndex < Collection->Textures.Num(); TextureIndex++)
1371     Объявляет — FTextureResource* TexResource = Collection->Textures[TextureIndex] ? Collection->Textures[TextureIndex]->GetResource() : nullptr;
1372     Если (!TexResource)
1374       Переходит к следующей итерации — continue;
1377     Объявляет — uint32 WidthInBlocks = FMath::RoundUpToPowerOfTwo(FMath::DivideAndRoundUp(TexResource->GetSizeX(), static_cast<uint32>(BuildSettings.TileSize)));
1378     Объявляет — uint32 HeightInBlocks = FMath::RoundUpToPowerOfTwo(FMath::DivideAndRoundUp(TexResource->GetSizeY(), static_cast<uint32>(BuildSettings.TileSize)));
1380     Объявляет — uint32 SquareSize = FMath::Max(WidthInBlocks, HeightInBlocks);
1381     Вызывает Entries.Add({ TextureIndex, SquareSize })
1385   Вызывает Entries.Sort([](const FTextureCollectionPackEntry& Lhs, const FTextureCollectionPackEntry& Rhs) { return Lhs.SquareSize > Rhs.SquareSize; })
1391   Объявляет — FTextureCollectionPackResult PackResult = PackTextureCollectionAtlas(Entries, Collection->Textures.Num());
1393   Объявляет — const int32 NumEntries = Entries.Num();
1396   Объявляет — const FString BaseDir = FPaths::ProjectSavedDir() / TEXT("VTC") / Collection->GetFName().ToString();
1397   Объявляет — const uint32 MaxLevel = FMath::CeilLogTwo(FMath::Max(PackResult.BlockCount.X, PackResult.BlockCount.Y));
1400   Цикл — for (uint32 Level = 0; Level <= MaxLevel; Level++)
1403     Объявляет — const uint32 LevelWidth = FMath::Max(1u, PackResult.BlockCount.X >> Level);
1404     Объявляет — const uint32 LevelHeight = FMath::Max(1u, PackResult.BlockCount.Y >> Level);
1407     Объявляет — const int32 ImageWidth = LevelWidth * PixelsPerBlock;
1408     Объявляет — const int32 ImageHeight = LevelHeight * PixelsPerBlock;
1410     Объявляет — FImage Image(ImageWidth, ImageHeight, ERawImageFormat::BGRA8, EGammaSpace::sRGB);
1411     Объявляет — TArrayView64<FColor> Pixels = Image.AsBGRA8();
1414     Цикл — for (int64 PixelIndex = 0; PixelIndex < Pixels.Num(); PixelIndex++)
1416       Записывает в Pixels[PixelIndex] значение EmptyColor
1420     Цикл — for (int32 EntryIndex = 0; EntryIndex < Entries.Num(); EntryIndex++)
1422       Объявляет — const FTextureCollectionPackEntry& Entry = Entries[EntryIndex];
1425       Объявляет — const FUintVector2& EntryCoord = PackResult.Coordinates[Entry.TextureIndex];
1428       Объявляет — const uint32 BlockX = EntryCoord.X >> Level;
1429       Объявляет — const uint32 BlockY = EntryCoord.Y >> Level;
1430       Объявляет — const uint32 BlockSpan = FMath::Max(1u, Entry.SquareSize >> Level);
1433       Объявляет — const uint8 Hue = NumEntries > 1 ? static_cast<uint8>(EntryIndex * 255 / (NumEntries - 1)) : 0;
1434       Объявляет — FColor Color = FLinearColor::MakeFromHSV8(Hue, 200, 220).ToFColor(true);
1437       Если (Level > FMath::CeilLogTwo(Entry.SquareSize))
1439         Обновляет Color.R операцией /= с 3
1440         Обновляет Color.G операцией /= с 3
1441         Обновляет Color.B операцией /= с 3
1445       Цикл — for (uint32 BlockRow = 0; BlockRow < BlockSpan; BlockRow++)
1447         Цикл — for (uint32 BlockColumn = 0; BlockColumn < BlockSpan; BlockColumn++)
1449           Объявляет — const int32 PixelStartX = (BlockX + BlockColumn) * PixelsPerBlock;
1450           Объявляет — const int32 PixelStartY = (BlockY + BlockRow) * PixelsPerBlock;
1452           Цикл — for (int32 Y = 0; Y < PixelsPerBlock; Y++)
1454             Цикл — for (int32 X = 0; X < PixelsPerBlock; X++)
1456               Объявляет — const int32 PixelX = PixelStartX + X;
1457               Объявляет — const int32 PixelY = PixelStartY + Y;
1459               Если (PixelX < ImageWidth && PixelY < ImageHeight)
1461                 Объявляет — const bool bBorder = (X == 0 || Y == 0);
1462                 Записывает в Pixels[PixelY * ImageWidth + PixelX] значение bBorder ? GridColor : Color
1471     Объявляет — const FString Filename = BaseDir / FString::Printf(TEXT("Mip%u_%ux%u.png"), Level, LevelWidth, LevelHeight);
1472     Вызывает FImageUtils::SaveImageByExtension(*Filename, Image)
1473     Вызывает UE_LOGF(LogVirtualTextureCollection, Display, "Dumped: %ls", *Filename)
1477   Вызывает UE_LOGF( LogVirtualTextureCollection, Display, "Dumped '%ls': %u textures, atlas %ux%u, %u mip levels to %ls", *Collection->GetFName().ToString(), Collection->Textures.Num(), PackResult.BlockCount.X, PackResult.BlockCount.Y, MaxLevel + 1, *BaseDir )
```

<a id="sym-1360432"></a>

## __anon9b9c563c0602::__anon9b9c563c0702

Source/Runtime/Engine/Private/VirtualTextureCollection.cpp, строка 1386 · function

```
__anon9b9c563c0602::__anon9b9c563c0702(const FTextureCollectionPackEntry& Lhs, const FTextureCollectionPackEntry& Rhs)
```

Лямбда AST · строки 1386–1388

```
1385 Захват лямбды — []
1387 Возвращает Lhs.SquareSize > Rhs.SquareSize
```

<a id="sym-1360433"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY(LogVisual)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1360434"></a>

## UE::VisualLogger::__anon26ad23af0102

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 41 · function

```
UE::VisualLogger::__anon26ad23af0102(FOutputDevice& OutputDevice)
```

Лямбда AST · строки 41–46

```
40 Захват лямбды — []
42 Вызывает GetMutableDefault<UVisualLoggerSettings>()->SetUseVerbosityFilterWhenRecording(true)
43 Вызывает check(FVisualLogger::bUseVerbosityFilterWhenRecording)
45 Вызывает OutputDevice.Log(ELogVerbosity::Log, TEXT("LogCategory verbosity based filtering is now 'ACTIVE'"))
```

<a id="sym-1360435"></a>

## UE::VisualLogger::__anon26ad23af0202

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 53 · function

```
UE::VisualLogger::__anon26ad23af0202(FOutputDevice& OutputDevice)
```

Лямбда AST · строки 53–58

```
52 Захват лямбды — []
54 Вызывает GetMutableDefault<UVisualLoggerSettings>()->SetUseVerbosityFilterWhenRecording(false)
55 Вызывает check(!FVisualLogger::bUseVerbosityFilterWhenRecording)
57 Вызывает OutputDevice.Log(ELogVerbosity::Log, TEXT("LogCategory verbosity based filtering is now 'INACTIVE'"))
```

<a id="sym-1360436"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 79 · prototype

```
DEFINE_STAT(STAT_VisualLog)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1360437"></a>

## CollapsedLogfV

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 83 · function

```
void CollapsedLogfV(const SerializeFuncType & SerializeFunc,const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,const TCHAR * Fmt,va_list Args)
```

AST · строки 83–92

```
85 Вызывает SCOPE_CYCLE_COUNTER(STAT_VisualLog)
87 Объявляет — FVisualLogEntry* CurrentEntry = nullptr;
88 Если (FVisualLogger::CheckVisualLogInputInternal(Object, CategoryName, Verbosity, /*OutWorld=*/ nullptr, &CurrentEntry))
90   Вызывает SerializeFunc(CurrentEntry, TStringBuilder<512>().AppendV(Fmt, Args).ToString())
```

<a id="sym-1360438"></a>

## CollapsedLogfV

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 95 · function

```
void CollapsedLogfV(const SerializeFuncType & SerializeFunc,const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,const TCHAR * Fmt,va_list Args)
```

AST · строки 95–107

```
97 Вызывает SCOPE_CYCLE_COUNTER(STAT_VisualLog)
99 Объявляет — FVisualLogEntry NewEntry;
100 Объявляет — FVisualLogger::FObjectNames Names;
101 Если (FVisualLogger::CreateEntryInternal(Object, NewEntry, Names))
103   Вызывает SerializeFunc(&NewEntry, TStringBuilder<512>().AppendV(Fmt, Args).ToString())
105   Вызывает FVisualLoggerTraceDevice::Get().Serialize(Object, Names.Name, Names.DisplayName, Names.ClassName, NewEntry)
```

<a id="sym-1360439"></a>

## FVisualLogger::CategorizedLogfImpl

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 117 · function

```
void FVisualLogger::CategorizedLogfImpl(const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,const TCHAR * Fmt,...)
```

AST с фрагментами · строки 117–122

```
119 Вызывает COLLAPSED_LOGF( CurrentEntry->AddText(Buffer, CategoryName, Verbosity); )
```

<a id="sym-1360440"></a>

## FVisualLogger::SegmentLogfImpl

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 124 · function

```
void FVisualLogger::SegmentLogfImpl(const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Start,const FVector & End,const FColor & Color,const uint16 Thickness,const TCHAR * Fmt,...)
```

AST с фрагментами · строки 124–129

```
126 Вызывает COLLAPSED_LOGF( CurrentEntry->AddSegment(Start, End, CategoryName, Verbosity, Color, Buffer, Thickness); )
```

<a id="sym-1360441"></a>

## FVisualLogger::ArrowLineLogfImpl

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 131 · function

```
void FVisualLogger::ArrowLineLogfImpl(const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Start,const FVector & End,const FColor & Color,const uint16 Mag,const TCHAR * Fmt,...)
```

AST с фрагментами · строки 131–136

```
133 Вызывает COLLAPSED_LOGF( CurrentEntry->AddArrow(Start, End, CategoryName, Verbosity, Color, Buffer, Mag); )
```

<a id="sym-1360442"></a>

## FVisualLogger::DiscLogfImpl

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 138 · function

```
void FVisualLogger::DiscLogfImpl(const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Center,const FVector & UpAxis,const float Radius,const FColor & Color,const uint16 Thickness,bool bWireframe,const TCHAR * Fmt,...)
```

AST с фрагментами · строки 138–143

```
140 Вызывает COLLAPSED_LOGF( CurrentEntry->AddCircle(Center, UpAxis, Radius, CategoryName, Verbosity, Color, Buffer, Thickness, bWireframe); )
```

<a id="sym-1360443"></a>

## FVisualLogger::LocationLogfImpl

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 145 · function

```
void FVisualLogger::LocationLogfImpl(const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Location,uint16 Thickness,const FColor & Color,const TCHAR * Fmt,...)
```

AST с фрагментами · строки 145–150

```
147 Вызывает COLLAPSED_LOGF( CurrentEntry->AddLocation(Location, CategoryName, Verbosity, Color, Buffer, Thickness); )
```

<a id="sym-1360444"></a>

## FVisualLogger::SphereLogfImpl

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 152 · function

```
void FVisualLogger::SphereLogfImpl(const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Center,float Radius,const FColor & Color,bool bWireframe,const TCHAR * Fmt,...)
```

AST с фрагментами · строки 152–157

```
154 Вызывает COLLAPSED_LOGF( CurrentEntry->AddSphere(Center, Radius, CategoryName, Verbosity, Color, Buffer, bWireframe); )
```

<a id="sym-1360445"></a>

## FVisualLogger::BoxLogfImpl

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 159 · function

```
void FVisualLogger::BoxLogfImpl(const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FBox & Box,const FMatrix & Matrix,const FColor & Color,bool bWireframe,const TCHAR * Fmt,...)
```

AST с фрагментами · строки 159–164

```
161 Вызывает COLLAPSED_LOGF( CurrentEntry->AddBox(Box, Matrix, CategoryName, Verbosity, Color, Buffer, /*Thickness = */0, bWireframe); )
```

<a id="sym-1360446"></a>

## FVisualLogger::ConeLogfImpl

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 166 · function

```
void FVisualLogger::ConeLogfImpl(const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Origin,const FVector & Direction,const float Length,const float Angle,const FColor & Color,bool bWireframe,const TCHAR * Fmt,...)
```

AST с фрагментами · строки 166–171

```
168 Вызывает COLLAPSED_LOGF( CurrentEntry->AddCone(Origin, Direction, Length, Angle, Angle, CategoryName, Verbosity, Color, Buffer, /*Thickness = */0, bWireframe); )
```

<a id="sym-1360447"></a>

## FVisualLogger::CylinderLogfImpl

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 173 · function

```
void FVisualLogger::CylinderLogfImpl(const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Start,const FVector & End,const float Radius,const FColor & Color,bool bWireframe,const TCHAR * Fmt,...)
```

AST с фрагментами · строки 173–178

```
175 Вызывает COLLAPSED_LOGF( CurrentEntry->AddCylinder(Start, End, Radius, CategoryName, Verbosity, Color, Buffer, /*Thickness = */0, bWireframe); )
```

<a id="sym-1360448"></a>

## FVisualLogger::CapsuleLogfImpl

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 180 · function

```
void FVisualLogger::CapsuleLogfImpl(const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Base,float HalfHeight,float Radius,const FQuat & Rotation,const FColor & Color,bool bWireframe,const TCHAR * Fmt,...)
```

AST с фрагментами · строки 180–185

```
182 Вызывает COLLAPSED_LOGF( CurrentEntry->AddCapsule(Base, HalfHeight, Radius, Rotation, CategoryName, Verbosity, Color, Buffer, bWireframe); )
```

<a id="sym-1360449"></a>

## FVisualLogger::PulledConvexLogfImpl

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 187 · function

```
void FVisualLogger::PulledConvexLogfImpl(const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,const TArray<FVector> & ConvexPoints,float MinZ,float MaxZ,const FColor & Color,const TCHAR * Fmt,...)
```

AST с фрагментами · строки 187–192

```
189 Вызывает COLLAPSED_LOGF( CurrentEntry->AddPulledConvex(ConvexPoints, MinZ, MaxZ, CategoryName, Verbosity, Color, Buffer); )
```

<a id="sym-1360450"></a>

## FVisualLogger::MeshLogfImpl

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 194 · function

```
void FVisualLogger::MeshLogfImpl(const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,const TArray<FVector> & Vertices,const TArray<int32> & Indices,const FColor & Color,const TCHAR * Fmt,...)
```

AST с фрагментами · строки 194–199

```
196 Вызывает COLLAPSED_LOGF( CurrentEntry->AddMesh(Vertices, Indices, CategoryName, Verbosity, Color, Buffer); )
```

<a id="sym-1360451"></a>

## FVisualLogger::ConvexLogfImpl

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 201 · function

```
void FVisualLogger::ConvexLogfImpl(const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,const TArray<FVector> & Points,const FColor & Color,const TCHAR * Fmt,...)
```

AST с фрагментами · строки 201–206

```
203 Вызывает COLLAPSED_LOGF( CurrentEntry->AddConvexElement(Points, CategoryName, Verbosity, Color, Buffer); )
```

<a id="sym-1360452"></a>

## FVisualLogger::HistogramDataLogfImpl

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 208 · function

```
void FVisualLogger::HistogramDataLogfImpl(const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,FName GraphName,FName DataName,const FVector2D & Data,const FColor & Color,const TCHAR * Fmt,...)
```

AST с фрагментами · строки 208–213

```
210 Вызывает COLLAPSED_LOGF( CurrentEntry->AddHistogramData(Data, CategoryName, Verbosity, GraphName, DataName); )
```

<a id="sym-1360453"></a>

## FVisualLogger::CoordinateSystemLogfImpl

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 215 · function

```
void FVisualLogger::CoordinateSystemLogfImpl(const UObject * Object,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FVector & AxisLoc,const FRotator & AxisRot,const float Scale,const FColor & Color,const uint16 Thickness,const TCHAR * Fmt,...)
```

AST с фрагментами · строки 215–220

```
217 Вызывает COLLAPSED_LOGF( CurrentEntry->AddCoordinateSystem(AxisLoc, AxisRot, Scale, CategoryName, Verbosity, Color, Buffer, Thickness); )
```

<a id="sym-1360454"></a>

## __anon26ad23af0311::GetWorldForVisualLogger

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 227 · function

```
UWorld * __anon26ad23af0311::GetWorldForVisualLogger(const UObject * Object)
```

AST · строки 227–253

```
229 Объявляет — UWorld* World = GEngine ? GEngine->GetWorldFromContextObject(Object, EGetWorldErrorMode::ReturnNull) : nullptr;
230 Ветка препроцессора — #if WITH_EDITOR
231   Объявляет — UEditorEngine *EEngine = Cast<UEditorEngine>(GEngine);
232   Если (GIsEditor && EEngine != nullptr && World == nullptr)
235     Записывает в World значение EEngine->PlayWorld != nullptr ? ToRawPtr(EEngine->PlayWorld) : (EEngine->GetWorldContexts().Num() > 0 ? EEngine->GetEditorWorldContext().World() : nullptr)
241 Если (!GIsEditor && World == nullptr && GEngine)
243   Записывает в World значение GEngine->GetWorld()
247 Если (World == nullptr)
249   Записывает в World значение GWorld
252 Возвращает World
```

<a id="sym-1360455"></a>

## FVisualLogger::CheckVisualLogInputInternal

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 262 · function

```
bool FVisualLogger::CheckVisualLogInputInternal(const UObject * Object,const FName & CategoryName,ELogVerbosity::Type,UWorld ** OutWorld,FVisualLogEntry ** OutCurrentEntry)
```

AST · строки 262–294

```
264 Если (IsRecording() == false || !Object || !GEngine || GEngine->bDisableAILogging || Object->HasAnyFlags(RF_ClassDefaultObject))
266   Возвращает false
269 Объявляет — FVisualLogger& VisualLogger = Get();
270 Если (VisualLogger.IsBlockedForAllCategories() && VisualLogger.IsCategoryAllowed(CategoryName) == false)
272   Возвращает false
275 Если (OutWorld)
277   Записывает в *OutWorld значение GetWorldForVisualLogger(Object)
278   Если (!ensure(*OutWorld != nullptr))
280     Возвращает false
284 Если (OutCurrentEntry)
286   Записывает в *OutCurrentEntry значение VisualLogger.GetEntryToWrite(Object, VisualLogger.GetTimeStampForObject(Object))
287   Если (*OutCurrentEntry == nullptr)
289     Возвращает false
293 Возвращает true
```

<a id="sym-1360456"></a>

## FVisualLogger::CreateEntryInternal

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 298 · function

```
bool FVisualLogger::CreateEntryInternal(const UObject * Object,FVisualLogEntry & OutEntry,FVisualLogger::FObjectNames & OutNames)
```

AST · строки 298–331

```
300 Если (IsRecording() == false || !Object || !GEngine || GEngine->bDisableAILogging || Object->HasAnyFlags(RF_ClassDefaultObject))
302   Возвращает false
305 Объявляет — FVisualLogger& VisualLogger = Get();
307 Объявляет — using namespace UE::VisLog::Private;
308 Объявляет — FVisualLogEntry NewEntry;
309 Вызывает NewEntry.InitializeEntry(VisualLogger.GetTimeStampForObject(Object))
311 Объявляет — FObjectNames* Names;
313 Объявляет — UE::TReadScopeLock Lock(VisualLogger.RedirectRWLock);
314 Записывает в Names значение VisualLogger.ObjectToNamesMap.Find(Object)
317 Если (Names == nullptr)
319   Объявляет — UE::TWriteScopeLock Lock(VisualLogger.RedirectRWLock);
320   Записывает в Names значение VisualLogger.ObjectToNamesMap.Find(Object)
321   Если (Names == nullptr)
323     Записывает в Names значение &VisualLogger.ObjectToNamesMap.Add(Object, VisualLogger.CreateObjectNames(Object))
327 Записывает в OutEntry значение MoveTemp(NewEntry)
328 Записывает в OutNames значение *Names
330 Возвращает true
```

<a id="sym-1360457"></a>

## FVisualLogger::GetTimeStampForObject

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 335 · function

```
double FVisualLogger::GetTimeStampForObject(const UObject * Object) const
```

AST · строки 335–364

```
339 Если (GetTimeStampFunc)
341   Возвращает GetTimeStampFunc(Object)
344 Ветка препроцессора — #if WITH_EDITOR
346   Если (GIsEditor)
348     Объявляет — using namespace UE::VisLog::Private;
350     Объявляет — double Expected = 0.0;
351     Вызывает EditorOnly::EditorBaseTimeStamp.compare_exchange_strong(Expected, FApp::GetCurrentTime())
353     Если (EditorOnly::EditorBaseTimeStamp > 0.0)
355       Возвращает FApp::GetCurrentTime() - EditorOnly::EditorBaseTimeStamp
361 Объявляет — const UWorld* WorldForTimeStamp = GetWorldForVisualLogger(Object);
363 Возвращает WorldForTimeStamp ? WorldForTimeStamp->TimeSeconds : 0.0
```

<a id="sym-1360458"></a>

## FVisualLogger::SetGetTimeStampFunc

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 366 · function

```
void FVisualLogger::SetGetTimeStampFunc(const TFunction<double (const UObject *)> Function)
```

Выполняет присваивание GetTimeStampFunc из Function. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 366–369

```
368 Записывает в GetTimeStampFunc значение Function
```

<a id="sym-1360459"></a>

## FVisualLogger::GetEntryToWrite

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 372 · function

```
FVisualLogEntry * FVisualLogger::GetEntryToWrite(const UObject * LogOwner,const FLogCategoryBase & LogCategory)
```

AST · строки 372–381

```
374 Объявляет — FVisualLogEntry* LogEntry;
375 Если (CheckVisualLogInputInternal(LogOwner, LogCategory.GetCategoryName(), ELogVerbosity::Log, /*OutWorld*/ nullptr, &LogEntry))
377   Возвращает LogEntry
380 Возвращает nullptr
```

<a id="sym-1360460"></a>

## FVisualLogger::AddClassToAllowList

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 383 · function

```
void FVisualLogger::AddClassToAllowList(UClass & InClass)
```

Передаёт управление ClassAllowList.AddUnique с аргументами &InClass. Сам вызов записан как отдельная инструкция.

AST · строки 383–386

```
385 Вызывает ClassAllowList.AddUnique(&InClass)
```

<a id="sym-1360461"></a>

## FVisualLogger::IsClassAllowed

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 388 · function

```
bool FVisualLogger::IsClassAllowed(const UClass & InClass) const
```

AST · строки 388–399

```
390 Перебор — for (const UClass* AllowedRoot : ClassAllowList)
392   Если (InClass.IsChildOf(AllowedRoot))
394     Возвращает true
398 Возвращает false
```

<a id="sym-1360462"></a>

## FVisualLogger::AddObjectToAllowList

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 401 · function

```
void FVisualLogger::AddObjectToAllowList(const UObject & InObject)
```

AST · строки 401–429

```
403 Объявляет — UE::TWriteScopeLock Lock(EntryRWLock);
404 Объявляет — bool bIsAlreadyInSet = false;
405 Вызывает ObjectAllowList.Add(&InObject, &bIsAlreadyInSet)
407 Если (!bIsAlreadyInSet)
410   Вызывает UE_MT_SCOPED_WRITE_ACCESS(CurrentEntryPerObject.EntriesAccessDetector)
411   Если (FVisualLogEntry* CurrentEntry = CurrentEntryPerObject.Find(&InObject))
413     Вызывает CurrentEntry->SetPassedObjectAllowList(true)
418   Вызывает UE_MT_SCOPED_READ_ACCESS(ThreadLocalMapListAccessDetector)
419   Перебор — for (FVisualLoggerObjectEntryMap* ThreadCurrentEntryMap : ThreadCurrentEntryMaps)
421     Вызывает checkf(ThreadCurrentEntryMap, TEXT("Unexpected null map entry pointer"))
422     Вызывает UE_MT_SCOPED_WRITE_ACCESS(ThreadCurrentEntryMap->EntriesAccessDetector)
423     Если (FVisualLogEntry* ThreadCurrentEntry = ThreadCurrentEntryMap->Find(&InObject))
425       Вызывает ThreadCurrentEntry->SetPassedObjectAllowList(true)
```

<a id="sym-1360463"></a>

## FVisualLogger::ClearObjectAllowList

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 431 · function

```
void FVisualLogger::ClearObjectAllowList()
```

AST · строки 431–458

```
433 Объявляет — UE::TWriteScopeLock Lock(EntryRWLock);
434 Перебор — for (FObjectKey It : ObjectAllowList)
437   Вызывает UE_MT_SCOPED_WRITE_ACCESS(CurrentEntryPerObject.EntriesAccessDetector)
438   Если (FVisualLogEntry* CurrentEntry = CurrentEntryPerObject.Find(It))
440     Вызывает CurrentEntry->SetPassedObjectAllowList(false)
445   Вызывает UE_MT_SCOPED_READ_ACCESS(ThreadLocalMapListAccessDetector)
446   Перебор — for (FVisualLoggerObjectEntryMap* ThreadCurrentEntryMap : ThreadCurrentEntryMaps)
448     Вызывает checkf(ThreadCurrentEntryMap, TEXT("Unexpected null map entry pointer"))
449     Вызывает UE_MT_SCOPED_WRITE_ACCESS(ThreadCurrentEntryMap->EntriesAccessDetector)
450     Если (FVisualLogEntry* ThreadCurrentEntry = ThreadCurrentEntryMap->Find(It))
452       Вызывает ThreadCurrentEntry->SetPassedObjectAllowList(false)
457 Вызывает ObjectAllowList.Empty()
```

<a id="sym-1360464"></a>

## FVisualLogger::IsObjectAllowed

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 460 · function

```
bool FVisualLogger::IsObjectAllowed(const UObject * InObject) const
```

Возвращает результат ObjectAllowList.Contains с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает ObjectAllowList.Contains(InObject)
```

<a id="sym-1360465"></a>

## FVisualLogger::GetLastEntryForObject

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 465 · function

```
FVisualLogEntry * FVisualLogger::GetLastEntryForObject(const UObject * Object)
```

AST · строки 465–474

```
467 Объявляет — FVisualLogEntry* FoundEntry = nullptr;
468 Вызывает ExecuteOnLastEntryForObject(Object, [&FoundEntry](FVisualLogEntry& LogEntry) { FoundEntry = &LogEntry; })
473 Возвращает FoundEntry
```

<a id="sym-1360466"></a>

## FVisualLogger::GetLastEntryForObject::__anon26ad23af0402

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 469 · function

```
FVisualLogger::GetLastEntryForObject::__anon26ad23af0402(FVisualLogEntry& LogEntry)
```

Лямбда AST · строки 469–471

```
468 Захват лямбды — [&FoundEntry]
470 Записывает в FoundEntry значение &LogEntry
```

<a id="sym-1360467"></a>

## FVisualLogger::ExecuteOnLastEntryForObject

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 476 · function

```
bool FVisualLogger::ExecuteOnLastEntryForObject(const UObject * Object,TFunctionRef<void (FVisualLogEntry &)> Function)
```

AST · строки 476–496

```
478 Объявляет — const UObject* LogOwner = nullptr;
480 Объявляет — UE::TReadScopeLock Lock(RedirectRWLock);
481 Записывает в LogOwner значение FindRedirectionInternal(Object)
484 Если (LogOwner != nullptr)
486   Объявляет — FVisualLoggerObjectEntryMap& ThreadCurrentEntryMap = GetThreadCurrentEntryMap();
487   Вызывает UE_MT_SCOPED_WRITE_ACCESS(ThreadCurrentEntryMap.EntriesAccessDetector)
488   Если (FVisualLogEntry* LogEntry = ThreadCurrentEntryMap.Find(LogOwner))
490     Вызывает Function(*LogEntry)
491     Возвращает true
495 Возвращает false
```

<a id="sym-1360468"></a>

## FVisualLogger::GetEntryToWrite

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 498 · function

```
FVisualLogEntry * FVisualLogger::GetEntryToWrite(const UObject * Object,const double TimeStamp,ECreateIfNeeded ShouldCreate)
```

AST · строки 498–572

```
500 Объявляет — const UObject* LogOwner = nullptr;
502 Объявляет — UE::TReadScopeLock Lock(RedirectRWLock);
503 Записывает в LogOwner значение FindRedirectionInternal(Object)
505 Если (LogOwner == nullptr)
507   Возвращает nullptr
510 Объявляет — FVisualLoggerObjectEntryMap& ThreadCurrentEntryPerObject = GetThreadCurrentEntryMap();
512 Вызывает UE_MT_SCOPED_WRITE_ACCESS(ThreadCurrentEntryPerObject.EntriesAccessDetector)
513 Объявляет — FVisualLogEntry* ThreadCurrentEntry = ThreadCurrentEntryPerObject.Find(LogOwner);
514 Объявляет — bool bInitializeEntry = false;
515 Если (ThreadCurrentEntry)
517   Если (ThreadCurrentEntry->ShouldLog(ShouldCreate))
519     Если (ThreadCurrentEntry->ShouldFlush(TimeStamp))
521       Объявляет — UE::TWriteScopeLock Lock(EntryRWLock);
522       Вызывает UE_MT_SCOPED_WRITE_ACCESS(CurrentEntryPerObject.EntriesAccessDetector)
523       Если (FVisualLogEntry* GlobalCurrentEntry = GetEntryToWriteInternal(LogOwner, ThreadCurrentEntry->TimeStamp, ShouldCreate))
525         Вызывает ThreadCurrentEntry->MoveTo(*GlobalCurrentEntry)
529     Записывает в bInitializeEntry значение !ThreadCurrentEntry->bIsInitialized
532 Иначе
536   Если (ShouldCreate != ECreateIfNeeded::Create)
538     Объявляет — UE::TReadScopeLock Lock(EntryRWLock);
539     Вызывает UE_MT_SCOPED_READ_ACCESS(CurrentEntryPerObject.EntriesAccessDetector)
540     Если (CurrentEntryPerObject.Find(LogOwner))
542       Записывает в ShouldCreate значение ECreateIfNeeded::Create
546   Если (ShouldCreate == ECreateIfNeeded::Create)
548     Записывает в ThreadCurrentEntry значение &ThreadCurrentEntryPerObject.Add(LogOwner)
550     Вызывает CalculateEntryAllowLogging(ThreadCurrentEntry, LogOwner, Object)
552     Записывает в bInitializeEntry значение ThreadCurrentEntry->bIsAllowedToLog
556 Если (bInitializeEntry)
558   Вызывает checkf(ThreadCurrentEntry != nullptr, TEXT("bInitializeEntry can only be true when CurrentEntry is valid."))
559   Вызывает ThreadCurrentEntry->InitializeEntry(TimeStamp)
562 Если (ThreadCurrentEntry != nullptr && ThreadCurrentEntry->bIsAllowedToLog)
564   Записывает в bIsFlushRequired значение true
566 Иначе
568   Записывает в ThreadCurrentEntry значение nullptr
571 Возвращает ThreadCurrentEntry
```

<a id="sym-1360469"></a>

## FVisualLogger::GetEntryToWriteInternal

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 574 · function

```
FVisualLogEntry * FVisualLogger::GetEntryToWriteInternal(const UObject * Object,const double TimeStamp,const ECreateIfNeeded ShouldCreate)
```

AST · строки 574–679

```
576 Объявляет — using namespace UE::VisLog::Private;
579 Объявляет — const UObject* LogOwner = Object;
580 Если (LogOwner == nullptr)
582   Возвращает nullptr
586 Объявляет — bool bInitializeEntry = false;
590 Объявляет — FVisualLogEntry* CurrentEntry = CurrentEntryPerObject.Find(LogOwner);
591 Если (CurrentEntry)
593   Если (CurrentEntry->ShouldLog(ShouldCreate))
595     Если (CurrentEntry->ShouldFlush(TimeStamp))
597       Вызывает FlushEntry(*CurrentEntry, LogOwner)
600     Записывает в bInitializeEntry значение !CurrentEntry->bIsInitialized
603 Иначе
603   Если (ShouldCreate == ECreateIfNeeded::Create)
606     Записывает в CurrentEntry значение &CurrentEntryPerObject.Add(LogOwner)
608     Вызывает ObjectToNamesMap.Add(LogOwner, CreateObjectNames(LogOwner))
609     Вызывает ObjectToWorldMap.Add(LogOwner, GetWorldForVisualLogger(LogOwner))
611     Вызывает CalculateEntryAllowLogging(CurrentEntry, LogOwner, Object)
613     Записывает в bInitializeEntry значение CurrentEntry->bIsAllowedToLog
616 Если (bInitializeEntry)
618   Вызывает checkf(CurrentEntry != nullptr, TEXT("bInitializeEntry can only be true when CurrentEntry is valid."))
619   Вызывает CurrentEntry->InitializeEntry(TimeStamp)
622   Если (const TWeakObjectPtr<const UWorld>* WorldWeakPtr = ObjectToWorldMap.Find(LogOwner))
624     Если (const UWorld* World = WorldWeakPtr->Get())
626       Записывает в CurrentEntry->WorldTimeStamp значение World->TimeSeconds
630   Если (const AActor* ObjectAsActor = Cast<AActor>(LogOwner))
632     Записывает в CurrentEntry->Location значение ObjectAsActor->GetActorLocation()
633     Записывает в CurrentEntry->bIsLocationValid значение true
635   Иначе
635     Если (const UActorComponent* ObjectAsActorComponent = Cast<UActorComponent>(LogOwner))
637       Если (const USceneComponent* ObjectAsSceneComponent = Cast<USceneComponent>(ObjectAsActorComponent))
639         Записывает в CurrentEntry->Location значение ObjectAsSceneComponent->GetComponentLocation()
640         Записывает в CurrentEntry->bIsLocationValid значение true
642       Иначе
642         Если (const AActor* ComponentOwner = ObjectAsActorComponent->GetOwner())
644           Записывает в CurrentEntry->Location значение ComponentOwner->GetActorLocation()
645           Записывает в CurrentEntry->bIsLocationValid значение true
649   Объявляет — UE::TReadScopeLock RedirectScopeLock(RedirectRWLock);
650   Объявляет — FOwnerToChildrenRedirectionMap& RedirectionMap = GetRedirectionMap(LogOwner);
651   Если (const IVisualLoggerDebugSnapshotInterface* DebugSnapshotInterface = Cast<const IVisualLoggerDebugSnapshotInterface>(LogOwner))
653     Вызывает DebugSnapshotInterface->GrabDebugSnapshot(CurrentEntry)
656   Объявляет — TArray<TWeakObjectPtr<const UObject>>* Children = RedirectionMap.Find(LogOwner);
657   Если (Children != nullptr)
659     Перебор — for (TWeakObjectPtr<const UObject>& Child : *Children)
661       Если (const IVisualLoggerDebugSnapshotInterface* DebugSnapshotInterface = Cast<const IVisualLoggerDebugSnapshotInterface>(Child.Get()))
663         Вызывает DebugSnapshotInterface->GrabDebugSnapshot(CurrentEntry)
669 Если (CurrentEntry != nullptr && CurrentEntry->bIsAllowedToLog)
671   Записывает в bIsFlushRequired значение true
673 Иначе
675   Записывает в CurrentEntry значение nullptr
678 Возвращает CurrentEntry
```

<a id="sym-1360470"></a>

## FVisualLogger::CalculateEntryAllowLogging

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 681 · function

```
void FVisualLogger::CalculateEntryAllowLogging(FVisualLogEntry * CurrentEntry,const UObject * LogOwner,const UObject * Object) const
```

AST · строки 681–688

```
685 Записывает в CurrentEntry->bPassedClassAllowList значение (ClassAllowList.Num() == 0) || IsClassAllowed(*LogOwner->GetClass()) || IsClassAllowed(*Object->GetClass())
686 Записывает в CurrentEntry->bPassedObjectAllowList значение IsObjectAllowed(LogOwner)
687 Вызывает CurrentEntry->UpdateAllowedToLog()
```

<a id="sym-1360471"></a>

## FVisualLogger::FlushThreadsEntries

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 690 · function

```
void FVisualLogger::FlushThreadsEntries()
```

AST · строки 690–710

```
692 Вызывает UE_MT_SCOPED_READ_ACCESS(ThreadLocalMapListAccessDetector)
693 Вызывает UE_MT_SCOPED_WRITE_ACCESS(CurrentEntryPerObject.EntriesAccessDetector)
694 Перебор — for (FVisualLoggerObjectEntryMap* ThreadCurrentEntryMap : ThreadCurrentEntryMaps)
696   Вызывает checkf(ThreadCurrentEntryMap, TEXT("Unexpected null map entry pointer"))
697   Вызывает UE_MT_SCOPED_READ_ACCESS(ThreadCurrentEntryMap->EntriesAccessDetector)
698   Перебор — for (auto& ThreadCurrentEntry : *ThreadCurrentEntryMap)
700     Если (ThreadCurrentEntry.Value.bIsInitialized)
702       Объявляет — const UObject* OwnerObject = ThreadCurrentEntry.Key.ResolveObjectPtrEvenIfGarbage();
703       Если (FVisualLogEntry* GlobalCurrentEntry = GetEntryToWriteInternal(OwnerObject, ThreadCurrentEntry.Value.TimeStamp, ECreateIfNeeded::Create))
705         Вызывает ThreadCurrentEntry.Value.MoveTo(*GlobalCurrentEntry)
```

<a id="sym-1360472"></a>

## FVisualLogger::Flush

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 712 · function

```
void FVisualLogger::Flush()
```

AST · строки 712–727

```
714 Объявляет — UE::TWriteScopeLock Lock(EntryRWLock);
716 Вызывает FlushThreadsEntries()
719 Вызывает UE_MT_SCOPED_WRITE_ACCESS(CurrentEntryPerObject.EntriesAccessDetector)
720 Перебор — for (auto &CurrentEntry : CurrentEntryPerObject)
722   Если (CurrentEntry.Value.bIsInitialized)
724     Вызывает FlushEntry(CurrentEntry.Value, CurrentEntry.Key)
```

<a id="sym-1360473"></a>

## FVisualLogger::FlushEntry

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 729 · function

```
void FVisualLogger::FlushEntry(FVisualLogEntry & Entry,const FObjectKey & ObjectKey)
```

AST · строки 729–740

```
731 Вызывает ensureMsgf(Entry.bIsInitialized, TEXT("FlushEntry should only be called with an initialized entry."))
733 Объявляет — const UObject* OwnerObject = ObjectKey.ResolveObjectPtrEvenIfGarbage();
734 Перебор — for (FVisualLogDevice* Device : OutputDevices)
736   Объявляет — const FObjectNames& Names = ObjectToNamesMap[ObjectKey];
737   Вызывает Device->Serialize(OwnerObject, Names.Name, Names.DisplayName, Names.ClassName, Entry)
739 Вызывает Entry.Reset()
```

<a id="sym-1360474"></a>

## FVisualLogger::GetThreadCurrentEntryMap

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 743 · function

```
FVisualLogger::FVisualLoggerObjectEntryMap & FVisualLogger::GetThreadCurrentEntryMap()
```

Границы Ctags · строки 743–754

```
745 Если (GThreadCurrentEntryPerObject == nullptr)
747   Записывает в GThreadCurrentEntryPerObject значение new FVisualLoggerObjectEntryMap()
748   Объявляет — UE::TWriteScopeLock Lock(EntryRWLock);
749   Вызывает UE_MT_SCOPED_WRITE_ACCESS(ThreadLocalMapListAccessDetector)
750   Вызывает ThreadCurrentEntryMaps.Add(GThreadCurrentEntryPerObject)
752 Вызывает checkf(GThreadCurrentEntryPerObject, TEXT("Unexpected null map entry pointer"))
753 Возвращает *GThreadCurrentEntryPerObject
```

<a id="sym-1360475"></a>

## FVisualLogger::EventLog

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 756 · function

```
void FVisualLogger::EventLog(const UObject * Object,const FName EventTag1,const FVisualLogEventBase & Event1,const FVisualLogEventBase & Event2,const FVisualLogEventBase & Event3,const FVisualLogEventBase & Event4,const FVisualLogEventBase & Event5,const FVisualLogEventBase & Event6)
```

AST · строки 756–760

```
758 Вызывает EventLog(Object, EventTag1, Event1, Event2, Event3, Event4, Event5)
759 Вызывает EventLog(Object, EventTag1, Event6)
```

<a id="sym-1360476"></a>

## FVisualLogger::EventLog

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 763 · function

```
void FVisualLogger::EventLog(const UObject * Object,const FName EventTag1,const FVisualLogEventBase & Event1,const FVisualLogEventBase & Event2,const FVisualLogEventBase & Event3,const FVisualLogEventBase & Event4,const FVisualLogEventBase & Event5)
```

AST · строки 763–767

```
765 Вызывает EventLog(Object, EventTag1, Event1, Event2, Event3, Event4)
766 Вызывает EventLog(Object, EventTag1, Event5)
```

<a id="sym-1360477"></a>

## FVisualLogger::EventLog

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 770 · function

```
void FVisualLogger::EventLog(const UObject * Object,const FName EventTag1,const FVisualLogEventBase & Event1,const FVisualLogEventBase & Event2,const FVisualLogEventBase & Event3,const FVisualLogEventBase & Event4)
```

AST · строки 770–774

```
772 Вызывает EventLog(Object, EventTag1, Event1, Event2, Event3)
773 Вызывает EventLog(Object, EventTag1, Event4)
```

<a id="sym-1360478"></a>

## FVisualLogger::EventLog

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 777 · function

```
void FVisualLogger::EventLog(const UObject * Object,const FName EventTag1,const FVisualLogEventBase & Event1,const FVisualLogEventBase & Event2,const FVisualLogEventBase & Event3)
```

AST · строки 777–781

```
779 Вызывает EventLog(Object, EventTag1, Event1, Event2)
780 Вызывает EventLog(Object, EventTag1, Event3)
```

<a id="sym-1360479"></a>

## FVisualLogger::EventLog

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 784 · function

```
void FVisualLogger::EventLog(const UObject * Object,const FName EventTag1,const FVisualLogEventBase & Event1,const FVisualLogEventBase & Event2)
```

AST · строки 784–788

```
786 Вызывает EventLog(Object, EventTag1, Event1)
787 Вызывает EventLog(Object, EventTag1, Event2)
```

<a id="sym-1360480"></a>

## FVisualLogger::EventLog

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 791 · function

```
void FVisualLogger::EventLog(const UObject * LogOwner,const FVisualLogEventBase & Event1,const FName EventTag1,const FName EventTag2,const FName EventTag3,const FName EventTag4,const FName EventTag5,const FName EventTag6)
```

Передаёт управление EventLog с аргументами LogOwner, EventTag1, Event1, EventTag2, EventTag3, EventTag4, EventTag5, EventTag6. Сам вызов записан как отдельная инструкция.

AST · строки 791–794

```
793 Вызывает EventLog(LogOwner, EventTag1, Event1, EventTag2, EventTag3, EventTag4, EventTag5, EventTag6)
```

<a id="sym-1360481"></a>

## FVisualLogger::EventLog

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 797 · function

```
void FVisualLogger::EventLog(const UObject * Object,const FName EventTag1,const FVisualLogEventBase & Event,const FName EventTag2,const FName EventTag3,const FName EventTag4,const FName EventTag5,const FName EventTag6)
```

AST · строки 797–825

```
799 Вызывает SCOPE_CYCLE_COUNTER(STAT_VisualLog)
800 Объявляет — UWorld *World = nullptr;
801 Объявляет — FVisualLogEntry *CurrentEntry = nullptr;
802 Объявляет — const FName CategoryName(*Event.Name);
803 Если (CheckVisualLogInputInternal(Object, CategoryName, ELogVerbosity::Log, &World, &CurrentEntry) == false)
805   Завершает вызов без значения
808 Объявляет — int32 Index = CurrentEntry->Events.Find(FVisualLogEvent(Event));
809 Если (Index != INDEX_NONE)
811   Операция — CurrentEntry->Events[Index].Counter++
813 Иначе
815   Записывает в Index значение CurrentEntry->AddEvent(Event)
818 Операция — CurrentEntry->Events[Index].EventTags.FindOrAdd(EventTag1)++
819 Операция — CurrentEntry->Events[Index].EventTags.FindOrAdd(EventTag2)++
820 Операция — CurrentEntry->Events[Index].EventTags.FindOrAdd(EventTag3)++
821 Операция — CurrentEntry->Events[Index].EventTags.FindOrAdd(EventTag4)++
822 Операция — CurrentEntry->Events[Index].EventTags.FindOrAdd(EventTag5)++
823 Операция — CurrentEntry->Events[Index].EventTags.FindOrAdd(EventTag6)++
824 Вызывает CurrentEntry->Events[Index].EventTags.Remove(NAME_None)
```

<a id="sym-1360482"></a>

## FVisualLogger::NavigationDataDump

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 827 · function

```
void FVisualLogger::NavigationDataDump(const UObject * Object,const FLogCategoryBase & Category,const ELogVerbosity::Type Verbosity,const FBox & Box)
```

AST · строки 827–830

```
829 Вызывает NavigationDataDump(Object, Category.GetCategoryName(), Verbosity, Box)
```

<a id="sym-1360483"></a>

## FVisualLogger::NavigationDataDump

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 832 · function

```
void FVisualLogger::NavigationDataDump(const UObject * Object,const FName & CategoryName,const ELogVerbosity::Type Verbosity,const FBox & Box)
```

AST · строки 832–845

```
834 Вызывает SCOPE_CYCLE_COUNTER(STAT_VisualLog)
836 Объявляет — UWorld* World = nullptr;
837 Объявляет — FVisualLogEntry* CurrentEntry = nullptr;
838 Если (CheckVisualLogInputInternal(Object, CategoryName, Verbosity, &World, &CurrentEntry) == false || CurrentEntry == nullptr)
841   Завершает вызов без значения
844 Вызывает NavigationDataDumpDelegate.Broadcast(Object, CategoryName, Verbosity, Box, *World, *CurrentEntry)
```

<a id="sym-1360484"></a>

## FVisualLogger::Get

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 848 · function

```
FVisualLogger & FVisualLogger::Get()
```

Границы Ctags · строки 848–852

```
850 Объявляет — static FVisualLogger GVisLog;
851 Возвращает GVisLog
```

<a id="sym-1360485"></a>

## FVisualLogger::FVisualLogger

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 854 · function

```
FVisualLogger::FVisualLogger()
```

AST · строки 854–914

```
856 Записывает в bForceUniqueLogNames значение true
858 Если (FParse::Param(FCommandLine::Get(), TEXT("EnableVisualLoggerTrace")))
860   Вызывает SetIsRecordingToTrace(true)
862 Иначе
864   Записывает в bIsRecordingToTrace значение false
867 Ветка препроцессора — #if UE_DEBUG_RECORDING_USING_VLOG
868   Записывает в bIsRecordingToFile значение false
869   Записывает в bIsFlushRequired значение false
871   Вызывает BlockAllCategories(false)
872   Вызывает AddDevice(&FVisualLoggerBinaryFileDevice::Get())
873   Вызывает SetIsRecording(GEngine ? !!GEngine->bEnableVisualLogRecordingOnStart : false)
874   Вызывает SetIsRecordingOnServer(false)
876   Если (FParse::Param(FCommandLine::Get(), TEXT("EnableAILogging")))
878     Вызывает SetIsRecording(true)
879     Вызывает SetIsRecordingToFile(true)
882   Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("VisualLogger"), 0.0f, [this](const float DeltaTime) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FVisualLogger_Tick); Tick(DeltaTime); return true; })
891   Ветка препроцессора — #if WITH_EDITOR
892     Записывает в PIEStartedHandle значение FEditorDelegates::StartPIE.AddLambda([this](bool bSimulating) { // Don't reset if we're not going to PIE in the same process if (TOptional<FRequestPlaySessionParams> PlaySessionRequest = GEditor->GetPlaySessionRequest()) { if (PlaySessionRequest->SessionDestination != EPlaySessionDestinationType::InProcess) { return; } } // We only want to do this if we are using unique log names, otherwise it makes more sense // to just continue logging at later timestamps on the same timeline as the previous one. if (bForceUniqueLogNames) { int32 OldUniqueNumber = UE::VisLog::Private::UniqueRunNumber; OnDataReset(); UE::VisLog::Private::UniqueRunNumber = OldUniqueNumber + 1; } })
```

<a id="sym-1360486"></a>

## FVisualLogger::FVisualLogger::__anon26ad23af0502

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 883 · function

```
FVisualLogger::FVisualLogger::__anon26ad23af0502(const float DeltaTime)
```

Лямбда AST · строки 883–889

```
882 Захват лямбды — [this]
884 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FVisualLogger_Tick)
886 Вызывает Tick(DeltaTime)
888 Возвращает true
```

<a id="sym-1360487"></a>

## FVisualLogger::FVisualLogger::__anon26ad23af0602

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 893 · function

```
FVisualLogger::FVisualLogger::__anon26ad23af0602(bool bSimulating)
```

Лямбда AST · строки 893–911

```
892 Захват лямбды — [this]
895 Если (TOptional<FRequestPlaySessionParams> PlaySessionRequest = GEditor->GetPlaySessionRequest())
897   Если (PlaySessionRequest->SessionDestination != EPlaySessionDestinationType::InProcess)
899     Завершает вызов без значения
905 Если (bForceUniqueLogNames)
907   Объявляет — int32 OldUniqueNumber = UE::VisLog::Private::UniqueRunNumber;
908   Вызывает OnDataReset()
909   Записывает в UE::VisLog::Private::UniqueRunNumber значение OldUniqueNumber + 1
```

<a id="sym-1360488"></a>

## FVisualLogger::SetIsRecording

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 916 · function

```
void FVisualLogger::SetIsRecording(const bool InIsRecording)
```

AST · строки 916–931

```
918 Ветка препроцессора — #if UE_DEBUG_RECORDING_USING_VLOG
919   Если (InIsRecording == false && InIsRecording != !!bIsRecording && FParse::Param(FCommandLine::Get(), TEXT("LogNavOctree")))
921     Вызывает NavigationDataDump(GetWorldForVisualLogger(nullptr), LogNavigation, ELogVerbosity::Log, FBox())
924   Если (IsRecordingToFile())
926     Вызывает SetIsRecordingToFile(false)
930 Записывает в bIsRecording значение InIsRecording
```

<a id="sym-1360489"></a>

## FVisualLogger::SetIsRecordingToTrace

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 933 · function

```
void FVisualLogger::SetIsRecordingToTrace(const bool InIsRecording)
```

AST · строки 933–957

```
935 Если (!bIsRecording && InIsRecording)
937   Вызывает SetIsRecording(true)
940 Объявляет — FVisualLoggerTraceDevice& Device = FVisualLoggerTraceDevice::Get();
941 Если (bIsRecordingToTrace && !InIsRecording)
943   Вызывает Device.StopRecordingToFile(0.0)
944   Ветка препроцессора — #if UE_DEBUG_RECORDING_USING_VLOG
945     Вызывает RemoveDevice(&Device)
948 Иначе
948   Если (!bIsRecordingToTrace && InIsRecording)
950     Вызывает Device.StartRecordingToFile(0.0)
951     Ветка препроцессора — #if UE_DEBUG_RECORDING_USING_VLOG
952       Вызывает AddDevice(&Device)
956 Записывает в bIsRecordingToTrace значение InIsRecording
```

<a id="sym-1360490"></a>

## FVisualLogger::SetUseUniqueNames

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 959 · function

```
void FVisualLogger::SetUseUniqueNames(const bool bEnable)
```

AST · строки 959–963

```
961 Записывает в bForceUniqueLogNames значение bEnable
962 Вызывает UE::VisLog::Private::UniqueLogPrefix.Empty()
```

<a id="sym-1360491"></a>

## FVisualLogger::Redirect

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 965 · function

```
void FVisualLogger::Redirect(const UObject * FromObject,const UObject * ToObject)
```

AST · строки 965–974

```
967 Объявляет — FVisualLogger& Logger = Get();
968 Объявляет — UObject* NewRedirection = nullptr;
970 Объявляет — UE::TWriteScopeLock Lock(Logger.RedirectRWLock);
971 Записывает в NewRedirection значение Logger.RedirectInternal(FromObject, ToObject)
973 Вызывает UE_CVLOG(FromObject != nullptr && NewRedirection != nullptr, FromObject, LogVisual, Log, TEXT("Redirected '%s' to '%s'"), *FromObject->GetName(), *NewRedirection->GetName())
```

<a id="sym-1360492"></a>

## FVisualLogger::RedirectInternal

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 976 · function

```
UObject * FVisualLogger::RedirectInternal(const UObject * FromObject,const UObject * ToObject)
```

AST · строки 976–1048

```
978 Если (FromObject == ToObject || FromObject == nullptr || ToObject == nullptr)
980   Возвращает nullptr
983 Объявляет — const TWeakObjectPtr<const UObject> FromWeakPtr(FromObject);
985 Объявляет — TWeakObjectPtr<const UObject>& WeakOwnerEntry = ChildToOwnerMap.FindOrAdd(FromObject);
987 Ветка препроцессора — #if UE_DEBUG_RECORDING_USING_VLOG
988   Объявляет — const UObject* DirectOwner = WeakOwnerEntry.Get();
989   Объявляет — const UObject* NewDirectOwner = ToObject;
990   Если (DirectOwner != ToObject)
992     Объявляет — FOwnerToChildrenRedirectionMap& OwnerToChildrenMap = GetRedirectionMap(FromObject);
993     Объявляет — const TArray<TWeakObjectPtr<const UObject>>* ObjectChildren = OwnerToChildrenMap.Find(FromObject);
997     Если (DirectOwner != nullptr)
999       Объявляет — const UObject* Owner = DirectOwner;
1000       Цикл с условием — while (Owner != nullptr)
1002         Если (TArray<TWeakObjectPtr<const UObject>>* DirectOwnerChildren = OwnerToChildrenMap.Find(Owner))
1004           Вызывает DirectOwnerChildren->RemoveSingleSwap(FromWeakPtr)
1005           Если (ObjectChildren != nullptr)
1007             Перебор — for (const TWeakObjectPtr<const UObject>& Child : *ObjectChildren)
1009               Вызывает DirectOwnerChildren->RemoveSingleSwap(Child)
1014         Объявляет — const TWeakObjectPtr<const UObject>* WeakOwner = ChildToOwnerMap.Find(Owner);
1015         Записывает в Owner значение WeakOwner ? WeakOwner->Get() : nullptr
1020     Объявляет — const UObject* Owner = NewDirectOwner;
1021     Цикл с условием — while (Owner != nullptr)
1023       Объявляет — TArray<TWeakObjectPtr<const UObject>>* OwnerChildren = OwnerToChildrenMap.Find(Owner);
1024       Если (OwnerChildren == nullptr)
1027         Записывает в OwnerChildren значение &OwnerToChildrenMap.Emplace(Owner)
1028         Записывает в ObjectChildren значение ObjectChildren ? OwnerToChildrenMap.Find(FromObject) : nullptr
1031       Вызывает check(OwnerChildren)
1032       Вызывает OwnerChildren->Add(FromWeakPtr)
1033       Если (ObjectChildren != nullptr)
1035         Вызывает OwnerChildren->Append(*ObjectChildren)
1038       Объявляет — const TWeakObjectPtr<const UObject>* WeakOwner = ChildToOwnerMap.Find(Owner);
1039       Записывает в Owner значение WeakOwner ? WeakOwner->Get() : nullptr
1044 Записывает в WeakOwnerEntry значение ToObject
1046 Объявляет — UObject* NewRedirection = FindRedirectionInternal(ToObject);
1047 Возвращает NewRedirection
```

<a id="sym-1360493"></a>

## FVisualLogger::FindRedirectionInternal

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 1050 · function

```
UObject * FVisualLogger::FindRedirectionInternal(const UObject * Object) const
```

AST · строки 1050–1074

```
1052 Объявляет — TWeakObjectPtr TargetWeakPtr(Object);
1053 Объявляет — const TWeakObjectPtr<const UObject>* Parent = &TargetWeakPtr;
1055 Цикл с условием — while (Parent)
1057   Записывает в Parent значение ChildToOwnerMap.Find(TargetWeakPtr.Get(/*bEvenIfPendingKill*/true))
1058   Если (Parent)
1060     Если (Parent->IsValid())
1062       Записывает в TargetWeakPtr значение *Parent
1064     Иначе
1066       Записывает в Parent значение nullptr
1067       Записывает в bContainsInvalidRedirects значение true
1072 Объявляет — const UObject* const Target = TargetWeakPtr.Get(/*bEvenIfPendingKill*/true);
1073 Возвращает const_cast<UObject*>(Target)
```

<a id="sym-1360494"></a>

## FVisualLogger::CreateObjectNames

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 1076 · function

```
FVisualLogger::FObjectNames FVisualLogger::CreateObjectNames(TNotNull<const UObject * > LogOwner)
```

AST · строки 1076–1101

```
1078 Если (bForceUniqueLogNames && UE::VisLog::Private::UniqueLogPrefix.IsEmpty())
1080   Записывает в UE::VisLog::Private::UniqueLogPrefix значение FString::Printf(TEXT("[%d] "), UE::VisLog::Private::UniqueRunNumber)
1083 Объявляет — const UWorld* World = GetWorldForVisualLogger(LogOwner);
1084 Объявляет — const bool bIsStandalone = (World == nullptr || World->GetNetMode() == NM_Standalone);
1089 Объявляет — const FName LogName(*FString::Printf(TEXT("%s%s%s"), *UE::VisLog::Private::UniqueLogPrefix, bIsStandalone ? TEXT("") : *FString::Printf(TEXT("(%s) "), *GetDebugStringForWorld(World)), *LogOwner->GetFullName()));
1094 Объявляет — const FName LogDisplayName(*FString::Printf(TEXT("%s%s%s%s"), *UE::VisLog::Private::UniqueLogPrefix, bIsStandalone ? TEXT("") : *FString::Printf(TEXT("(%s) "), *GetDebugStringForWorld(World)), *LogOwner->GetName(), bForceUniqueLogNames ? *FString::Printf(TEXT(" [%d]"), LogOwner->GetUniqueID()) : TEXT("")));
1100 Возвращает {.Name = LogName, .DisplayName = LogDisplayName, .ClassName = LogOwner->GetClass()->GetFName()}
```

<a id="sym-1360495"></a>

## FVisualLogger::Tick

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 1103 · function

```
void FVisualLogger::Tick(float DeltaTime)
```

AST · строки 1103–1118

```
1105 Ветка препроцессора — #if UE_DEBUG_RECORDING_USING_VLOG
1106   Если (bIsFlushRequired)
1108     Вызывает Flush()
1109     Записывает в bIsFlushRequired значение false
1113 Если (bContainsInvalidRedirects)
1115   Вызывает CleanupRedirects()
1116   Записывает в bContainsInvalidRedirects значение false
```

<a id="sym-1360496"></a>

## FVisualLogger::CleanupRedirects

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 1120 · function

```
void FVisualLogger::CleanupRedirects()
```

AST · строки 1120–1130

```
1122 Объявляет — UE::TWriteScopeLock Lock(RedirectRWLock);
1123 Цикл — for (auto It = ChildToOwnerMap.CreateIterator(); It; ++It)
1125   Если (!It.Value().IsValid())
1127     Вызывает It.RemoveCurrent()
```

<a id="sym-1360497"></a>

## FVisualLogger::TearDown

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 1134 · function

```
void FVisualLogger::TearDown()
```

AST · строки 1134–1143

```
1136 Ветка препроцессора — #if WITH_EDITOR
1137   Вызывает FEditorDelegates::StartPIE.Remove(PIEStartedHandle)
1140 Вызывает SetIsRecording(false)
1141 Вызывает SetIsRecordingToFile(false)
1142 Вызывает RemoveDevice(&FVisualLoggerBinaryFileDevice::Get())
```

<a id="sym-1360498"></a>

## FVisualLogger::OnDataReset

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 1145 · function

```
void FVisualLogger::OnDataReset()
```

AST · строки 1145–1165

```
1147 Объявляет — using namespace UE::VisLog::Private;
1149 Записывает в UniqueRunNumber значение 0
1150 Вызывает UniqueLogPrefix.Empty()
1152 Ветка препроцессора — #if WITH_EDITOR
1153   Объявляет — UEditorEngine* EditorEngine = GIsEditor ? Cast<UEditorEngine>(GEngine) : nullptr;
1154   Если (EditorEngine)
1156     Объявляет — const UWorld* EditorWorld = EditorEngine->GetEditorWorldContext().World();
1157     Если (EditorWorld)
1161       Записывает в EditorOnly::EditorBaseTimeStamp значение 0.0
```

<a id="sym-1360499"></a>

## FVisualLogger::FindRedirection

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 1167 · function

```
UObject * FVisualLogger::FindRedirection(const UObject * Object)
```

AST · строки 1167–1172

```
1169 Объявляет — FVisualLogger& Logger = Get();
1170 Объявляет — UE::TReadScopeLock Lock(Logger.RedirectRWLock);
1171 Возвращает Logger.FindRedirectionInternal(Object)
```

<a id="sym-1360500"></a>

## FVisualLogger::Cleanup

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 1174 · function

```
void FVisualLogger::Cleanup(UWorld * OldWorld,const bool bReleaseMemory)
```

AST · строки 1174–1266

```
1176 Объявляет — const bool WasRecordingToFile = IsRecordingToFile();
1177 Если (WasRecordingToFile)
1179   Вызывает SetIsRecordingToFile(false)
1182 Вызывает Flush()
1183 Перебор — for (FVisualLogDevice* Device : Get().OutputDevices)
1185   Вызывает Device->Cleanup(bReleaseMemory)
1188 Если (OldWorld != nullptr)
1191   Если (WorldToRedirectionMap.Remove(OldWorld))
1193     Если (WorldToRedirectionMap.Num() == 0)
1195       Вызывает WorldToRedirectionMap.Reset()
1196       Вызывает ObjectToWorldMap.Reset()
1197       Вызывает ChildToOwnerMap.Reset()
1199       Вызывает UE_MT_SCOPED_WRITE_ACCESS(CurrentEntryPerObject.EntriesAccessDetector)
1200       Вызывает CurrentEntryPerObject.Reset()
1202       Перебор — for (FVisualLoggerObjectEntryMap* ThreadCurrentEntryMap : ThreadCurrentEntryMaps)
1204         Вызывает checkf(ThreadCurrentEntryMap, TEXT("Unexpected null map entry pointer"))
1205         Вызывает UE_MT_SCOPED_WRITE_ACCESS(ThreadCurrentEntryMap->EntriesAccessDetector)
1206         Вызывает ThreadCurrentEntryMap->Reset()
1208       Вызывает ObjectToNamesMap.Reset()
1210     Иначе
1212       Вызывает UE_MT_SCOPED_WRITE_ACCESS(CurrentEntryPerObject.EntriesAccessDetector)
1213       Цикл — for (auto It = ObjectToWorldMap.CreateIterator(); It; ++It)
1215         Если (It.Value() == OldWorld)
1217           Объявляет — FObjectKey Obj = It.Key();
1218           Вызывает It.RemoveCurrent()
1219           Вызывает CurrentEntryPerObject.Remove(Obj)
1221           Перебор — for (FVisualLoggerObjectEntryMap* ThreadCurrentEntryMap : ThreadCurrentEntryMaps)
1223             Вызывает checkf(ThreadCurrentEntryMap, TEXT("Unexpected null map entry pointer"))
1224             Вызывает UE_MT_SCOPED_WRITE_ACCESS(ThreadCurrentEntryMap->EntriesAccessDetector)
1225             Вызывает ThreadCurrentEntryMap->Remove(Obj)
1227           Вызывает ObjectToNamesMap.Remove(Obj)
1231       Цикл — for (FChildToOwnerRedirectionMap::TIterator It = ChildToOwnerMap.CreateIterator(); It; ++It)
1233         Объявляет — UObject* Object = It->Key.ResolveObjectPtrEvenIfGarbage();
1234         Если (Object == nullptr || Object->GetWorld() == OldWorld)
1236           Вызывает It.RemoveCurrent()
1242 Иначе
1244   Вызывает WorldToRedirectionMap.Reset()
1245   Вызывает ObjectToWorldMap.Reset()
1246   Вызывает ChildToOwnerMap.Reset()
1248   Вызывает UE_MT_SCOPED_WRITE_ACCESS(CurrentEntryPerObject.EntriesAccessDetector)
1249   Вызывает CurrentEntryPerObject.Reset()
1251   Перебор — for (FVisualLoggerObjectEntryMap* ThreadCurrentEntryMap : ThreadCurrentEntryMaps)
1253     Вызывает checkf(ThreadCurrentEntryMap, TEXT("Unexpected null map entry pointer"))
1254     Вызывает UE_MT_SCOPED_WRITE_ACCESS(ThreadCurrentEntryMap->EntriesAccessDetector)
1255     Вызывает ThreadCurrentEntryMap->Reset()
1257   Вызывает ObjectToNamesMap.Reset()
1260 Вызывает LastUniqueIds.Reset()
1262 Если (WasRecordingToFile)
1264   Вызывает SetIsRecordingToFile(true)
```

<a id="sym-1360501"></a>

## FVisualLogger::GetUniqueId

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 1268 · function

```
int32 FVisualLogger::GetUniqueId(const double Timestamp)
```

AST · строки 1268–1271

```
1270 Возвращает LastUniqueIds.FindOrAdd(Timestamp)++
```

<a id="sym-1360502"></a>

## FVisualLogger::GetRedirectionMap

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 1273 · function

```
FVisualLogger::FOwnerToChildrenRedirectionMap & FVisualLogger::GetRedirectionMap(const UObject * InObject)
```

Границы Ctags · строки 1273–1287

```
1275 Объявляет — const UWorld* World = nullptr;
1276 Если (const TWeakObjectPtr<const UWorld>* Entry = Get().ObjectToWorldMap.Find(InObject))
1278   Записывает в World значение Entry->Get()
1281 Если (World == nullptr)
1283   Записывает в World значение GetWorldForVisualLogger(InObject)
1286 Возвращает WorldToRedirectionMap.FindOrAdd(World)
```

<a id="sym-1360503"></a>

## FVisualLogger::SetIsRecordingToFile

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 1289 · function

```
void FVisualLogger::SetIsRecordingToFile(const bool InIsRecording)
```

AST · строки 1289–1327

```
1291 Если (!bIsRecording && InIsRecording)
1293   Вызывает SetIsRecording(true)
1296 Объявляет — UWorld* World = GEngine ? GEngine->GetWorld() : nullptr;
1298 Объявляет — const FString BaseFileName = LogFileNameGetter.IsBound() ? LogFileNameGetter.Execute() : TEXT("VisualLog");
1299 Объявляет — const FString MapName = World ? World->GetMapName() : TEXT("");
1301 Объявляет — const FString OutputFileName = FString::Printf(TEXT("%s_%s"), *BaseFileName, *MapName);
1303 Если (bIsRecordingToFile && !InIsRecording)
1305   Перебор — for (FVisualLogDevice* Device : OutputDevices)
1307     Если (Device->HasFlags(EVisualLoggerDeviceFlags::CanSaveToFile))
1309       Вызывает Device->SetFileName(OutputFileName)
1310       Вызывает Device->StopRecordingToFile(World ? World->TimeSeconds : StartRecordingToFileTime)
1314 Иначе
1314   Если (!bIsRecordingToFile && InIsRecording)
1316     Записывает в StartRecordingToFileTime значение World ? World->TimeSeconds : 0
1317     Перебор — for (FVisualLogDevice* Device : OutputDevices)
1319       Если (Device->HasFlags(EVisualLoggerDeviceFlags::CanSaveToFile))
1321         Вызывает Device->StartRecordingToFile(StartRecordingToFileTime)
1326 Записывает в bIsRecordingToFile значение InIsRecording
```

<a id="sym-1360504"></a>

## FVisualLogger::DiscardRecordingToFile

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 1329 · function

```
void FVisualLogger::DiscardRecordingToFile()
```

AST · строки 1329–1343

```
1331 Если (bIsRecordingToFile)
1333   Перебор — for (FVisualLogDevice* Device : OutputDevices)
1335     Если (Device->HasFlags(EVisualLoggerDeviceFlags::CanSaveToFile))
1337       Вызывает Device->DiscardRecordingToFile()
1341   Записывает в bIsRecordingToFile значение false
```

<a id="sym-1360505"></a>

## FVisualLogger::IsCategoryLogged

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 1345 · function

```
bool FVisualLogger::IsCategoryLogged(const FLogCategoryBase & Category) const
```

AST · строки 1345–1359

```
1347 Если ((GEngine && GEngine->bDisableAILogging) || IsRecording() == false)
1349   Возвращает false
1352 Объявляет — const FName CategoryName = Category.GetCategoryName();
1353 Если (IsBlockedForAllCategories() && IsCategoryAllowed(CategoryName) == false)
1355   Возвращает false
1358 Возвращает true
```

<a id="sym-1360506"></a>

## FLogVisualizerExec::Exec_Dev

Source/Runtime/Engine/Private/VisualLogger/VisualLogger.cpp, строка 1372 · function

```
bool FLogVisualizerExec::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1372–1420

```
1374 Если (FParse::Command(&Cmd, TEXT("VISLOG")))
1376   Объявляет — const FString Command = FParse::Token(Cmd, /*UseEscape*/ false);
1377   Если (Command == TEXT("record"))
1379     Если (GIsEditor)
1381       Вызывает FVisualLogger::Get().SetIsRecording(true)
1383     Иначе
1385       Вызывает FVisualLogger::Get().SetIsRecordingToFile(true)
1387     Возвращает true
1389   Иначе
1389     Если (Command == TEXT("stop"))
1391       Если (GIsEditor)
1393         Вызывает FVisualLogger::Get().SetIsRecording(false)
1395       Иначе
1397         Вызывает FVisualLogger::Get().SetIsRecordingToFile(false)
1399       Возвращает true
1401     Иначе
1401       Если (Command == TEXT("disableallbut"))
1403         Объявляет — const FString Category = FParse::Token(Cmd, /*UseEscape*/ true);
1404         Вызывает FVisualLogger::Get().BlockAllCategories(true)
1405         Вызывает FVisualLogger::Get().AddCategoryToAllowList(*Category)
1406         Возвращает true
1408       Иначе
1408         Если (Command.IsEmpty() && FModuleManager::Get().LoadModulePtr<IModuleInterface>("LogVisualizer"))
1410           Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("VisualLogger"))
1411           Возвращает true
1414 Иначе
1414   Если (FParse::Command(&Cmd, TEXT("LogNavOctree")))
1416     Вызывает FVisualLogger::NavigationDataDump(GetWorldForVisualLogger(InWorld), LogNavigation, ELogVerbosity::Log, FBox())
1419 Возвращает false
```

<a id="sym-1360507"></a>

## __anon65eddb030111::GetSimpleEngineAutomationTestWorld

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerAutomationTests.cpp, строка 15 · function

```
UWorld * __anon65eddb030111::GetSimpleEngineAutomationTestWorld(const EAutomationTestFlags TestFlags)
```

AST · строки 15–32

```
18 Если (!(TestFlags & EAutomationTestFlags::EditorContext) && !(TestFlags & EAutomationTestFlags::ClientContext))
20   Возвращает nullptr
22 Если (GEngine->GetWorldContexts().Num() == 0)
24   Возвращает nullptr
26 Если (GEngine->GetWorldContexts()[0].WorldType != EWorldType::Game && GEngine->GetWorldContexts()[0].WorldType != EWorldType::Editor)
28   Возвращает nullptr
31 Возвращает GEngine->GetWorldContexts()[0].World()
```

<a id="sym-1360508"></a>

## UVisualLoggerAutomationTests::UVisualLoggerAutomationTests

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerAutomationTests.cpp, строка 35 · function

```
UVisualLoggerAutomationTests::UVisualLoggerAutomationTests(const FObjectInitializer & ObjectInitializer)
```

AST · строки 35–38

```
35 Инициализирует — : Super(ObjectInitializer)
36 Пустое тело функции.
```

<a id="sym-1360509"></a>

## FVisualLoggerTestDevice::FVisualLoggerTestDevice

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerAutomationTests.cpp, строка 45 · prototype

```
FVisualLoggerTestDevice::FVisualLoggerTestDevice()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360512)

<a id="sym-1360510"></a>

## FVisualLoggerTestDevice::Cleanup

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerAutomationTests.cpp, строка 46 · prototype

```
void FVisualLoggerTestDevice::Cleanup(bool bReleaseMemory=false)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360513)

<a id="sym-1360511"></a>

## FVisualLoggerTestDevice::Serialize

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerAutomationTests.cpp, строка 47 · prototype

```
void FVisualLoggerTestDevice::Serialize(const UObject * InLogOwner,const FName & InOwnerName,const FName & InOwnerDisplayName,const FName & InOwnerClassName,const FVisualLogEntry & InLogEntry)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360514)

<a id="sym-1360512"></a>

## FVisualLoggerTestDevice::FVisualLoggerTestDevice

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerAutomationTests.cpp, строка 53 · function

```
FVisualLoggerTestDevice::FVisualLoggerTestDevice()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает Cleanup()
```

<a id="sym-1360513"></a>

## FVisualLoggerTestDevice::Cleanup

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerAutomationTests.cpp, строка 58 · function

```
void FVisualLoggerTestDevice::Cleanup(bool bReleaseMemory)
```

AST · строки 58–62

```
60 Записывает в LastObject значение nullptr
61 Вызывает LastEntry.Reset()
```

<a id="sym-1360514"></a>

## FVisualLoggerTestDevice::Serialize

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerAutomationTests.cpp, строка 64 · function

```
void FVisualLoggerTestDevice::Serialize(const UObject * InLogOwner,const FName & InOwnerName,const FName & InOwnerDisplayName,const FName & InOwnerClassName,const FVisualLogEntry & InLogEntry)
```

AST · строки 64–68

```
66 Записывает в LastObject значение const_cast<class UObject*>(InLogOwner)
67 Записывает в LastEntry значение InLogEntry
```

<a id="sym-1360515"></a>

## FTestDeviceContext::FTestDeviceContext

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerAutomationTests.cpp, строка 81 · function

```
FTestDeviceContext::FTestDeviceContext()
```

AST · строки 81–91

```
83 Вызывает Device.Cleanup()
84 Вызывает FVisualLogger::Get().SetIsRecording(false)
85 Вызывает FVisualLogger::Get().Cleanup(nullptr)
86 Вызывает FVisualLogger::Get().AddDevice(&Device)
88 Записывает в EngineDisableAILoggingFlag значение GEngine->bDisableAILogging
89 Записывает в GEngine->bDisableAILogging значение false
```

<a id="sym-1360516"></a>

## FTestDeviceContext::~FTestDeviceContext

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerAutomationTests.cpp, строка 93 · function

```
FTestDeviceContext::~FTestDeviceContext()
```

AST · строки 93–101

```
95 Вызывает FVisualLogger::Get().SetIsRecording(false)
96 Вызывает FVisualLogger::Get().RemoveDevice(&Device)
97 Вызывает FVisualLogger::Get().Cleanup(nullptr)
98 Вызывает Device.Cleanup()
100 Записывает в GEngine->bDisableAILogging значение EngineDisableAILoggingFlag
```

<a id="sym-1360517"></a>

## FVisualLogTest::RunTest

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerAutomationTests.cpp, строка 115 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FVisualLogTest,"System.Engine.VisualLogger.Logging simple text",EAutomationTestFlags::ClientContext|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FVisualLogTest::RunTest(const FString & Parameters)
```

AST · строки 115–171

```
117 Объявляет — UWorld* World = GetSimpleEngineAutomationTestWorld(GetTestFlags());
118 Вызывает CHECK_NOT_NULL(World)
120 Объявляет — FTestDeviceContext<FVisualLoggerTestDevice> Context;
122 Вызывает FVisualLogger::Get().SetIsRecording(false)
123 Вызывает CHECK_FAIL(FVisualLogger::Get().IsRecording())
127 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogVisual, ELogVerbosity::Log)
129 Вызывает UE_VLOG(World, LogVisual, Log, TEXT("Simple text line to test vlog"))
130 Вызывает CHECK_SUCCESS(Context.Device.LastObject == nullptr)
131 Вызывает CHECK_SUCCESS(Context.Device.LastEntry.TimeStamp == -1)
133 Вызывает FVisualLogger::Get().SetIsRecording(true)
134 Вызывает CHECK_SUCCESS(FVisualLogger::Get().IsRecording())
137 Объявляет — const FString TextToLog = "Simple text line to test if UE_VLOG_UELOG works fine";
138 Объявляет — double CurrentTimestamp = FVisualLogger::Get().GetTimeStampForObject(World);
139 Вызывает UE_VLOG_UELOG(World, LogVisual, Log, TEXT("%s"), *TextToLog)
140 Вызывает CHECK_SUCCESS(Context.Device.LastObject != World)
141 Вызывает CHECK_SUCCESS(Context.Device.LastEntry.TimeStamp == -1)
142 Объявляет — FVisualLogEntry* CurrentEntry = FVisualLogger::Get().GetEntryToWrite(World, World->TimeSeconds, ECreateIfNeeded::DontCreate);
145 Вызывает CHECK_NOT_NULL(CurrentEntry)
146 Вызывает CHECK_SUCCESS(CurrentEntry->TimeStamp == CurrentTimestamp)
147 Вызывает CHECK_SUCCESS(CurrentEntry->LogLines.Num() == 1)
148 Вызывает CHECK_SUCCESS(CurrentEntry->LogLines[0].Category == LogVisual.GetCategoryName())
149 Вызывает CHECK_SUCCESS(CurrentEntry->LogLines[0].Line == TextToLog)
151 Объявляет — const double NewTimestamp = CurrentTimestamp + 0.1;
152 Объявляет — FVisualLogEntry* NewEntry = FVisualLogger::Get().GetEntryToWrite(World, NewTimestamp);
153 Вызывает FVisualLogger::Get().FlushThreadsEntries()
154 Записывает в CurrentEntry значение &Context.Device.LastEntry
155 Вызывает CHECK_NOT_NULL(CurrentEntry)
156 Вызывает CHECK_SUCCESS(CurrentEntry->TimeStamp == CurrentTimestamp)
157 Вызывает CHECK_SUCCESS(CurrentEntry->LogLines.Num() == 1)
158 Вызывает CHECK_SUCCESS(CurrentEntry->LogLines[0].Category == LogVisual.GetCategoryName())
159 Вызывает CHECK_SUCCESS(CurrentEntry->LogLines[0].Line == TextToLog)
161 Вызывает CHECK_NOT_NULL(NewEntry)
162 Вызывает CHECK_SUCCESS(NewEntry->TimeStamp - NewTimestamp <= UE_SMALL_NUMBER)
163 Вызывает CHECK_SUCCESS(NewEntry->LogLines.Num() == 0)
167 Вызывает FVisualLogger::Get().SetIsRecording(false)
168 Вызывает CHECK_FAIL(FVisualLogger::Get().IsRecording())
170 Возвращает true
```

<a id="sym-1360518"></a>

## FVisualLogSegmentsTest::RunTest

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerAutomationTests.cpp, строка 174 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FVisualLogSegmentsTest,"System.Engine.VisualLogger.Logging segment shape",EAutomationTestFlags::ClientContext|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FVisualLogSegmentsTest::RunTest(const FString & Parameters)
```

AST · строки 174–230

```
176 Объявляет — UWorld* World = GetSimpleEngineAutomationTestWorld(GetTestFlags());
177 Вызывает CHECK_NOT_NULL(World)
179 Объявляет — FTestDeviceContext<FVisualLoggerTestDevice> Context;
181 Вызывает FVisualLogger::Get().SetIsRecording(false)
182 Вызывает CHECK_FAIL(FVisualLogger::Get().IsRecording())
186 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogVisual, ELogVerbosity::Log)
188 Вызывает UE_VLOG_SEGMENT(World, LogVisual, Log, FVector(0, 0, 0), FVector(1, 0, 0), FColor::Red, TEXT("Simple segment log to test vlog"))
189 Вызывает CHECK_SUCCESS(Context.Device.LastObject == nullptr)
190 Вызывает CHECK_SUCCESS(Context.Device.LastEntry.TimeStamp == -1)
192 Вызывает FVisualLogger::Get().SetIsRecording(true)
193 Вызывает CHECK_SUCCESS(FVisualLogger::Get().IsRecording())
195 Объявляет — const FVector StartPoint(0, 0, 0);
196 Объявляет — const FVector EndPoint(1, 0, 0);
197 Вызывает UE_VLOG_SEGMENT(World, LogVisual, Log, StartPoint, EndPoint, FColor::Red, TEXT("Simple segment log to test vlog"))
198 Вызывает CHECK_SUCCESS(Context.Device.LastObject == nullptr)
199 Вызывает CHECK_SUCCESS(Context.Device.LastEntry.TimeStamp == -1)
200 Объявляет — FVisualLogEntry* CurrentEntry = FVisualLogger::Get().GetEntryToWrite(World, World->TimeSeconds, ECreateIfNeeded::DontCreate);
202 Объявляет — double CurrentTimestamp = FVisualLogger::Get().GetTimeStampForObject(World);
204 Вызывает CHECK_NOT_NULL(CurrentEntry)
205 Вызывает CHECK_SUCCESS(CurrentEntry->TimeStamp == CurrentTimestamp)
206 Вызывает CHECK_SUCCESS(CurrentEntry->ElementsToDraw.Num() == 1)
207 Вызывает CHECK_SUCCESS(CurrentEntry->ElementsToDraw[0].GetType() == EVisualLoggerShapeElement::Segment)
208 Вызывает CHECK_SUCCESS(CurrentEntry->ElementsToDraw[0].Points.Num() == 2)
209 Вызывает CHECK_SUCCESS(CurrentEntry->ElementsToDraw[0].Points[0] == StartPoint)
210 Вызывает CHECK_SUCCESS(CurrentEntry->ElementsToDraw[0].Points[1] == EndPoint)
212 Объявляет — const double NewTimestamp = CurrentTimestamp + 0.1;
213 Объявляет — FVisualLogEntry* NewEntry = FVisualLogger::Get().GetEntryToWrite(World, NewTimestamp);
214 Вызывает FVisualLogger::Get().FlushThreadsEntries()
215 Записывает в CurrentEntry значение &Context.Device.LastEntry
216 Вызывает CHECK_NOT_NULL(CurrentEntry)
217 Вызывает CHECK_SUCCESS(CurrentEntry->TimeStamp == CurrentTimestamp)
218 Вызывает CHECK_SUCCESS(CurrentEntry->ElementsToDraw.Num() == 1)
219 Вызывает CHECK_SUCCESS(CurrentEntry->ElementsToDraw[0].GetType() == EVisualLoggerShapeElement::Segment)
220 Вызывает CHECK_SUCCESS(CurrentEntry->ElementsToDraw[0].Points.Num() == 2)
221 Вызывает CHECK_SUCCESS(CurrentEntry->ElementsToDraw[0].Points[0] == StartPoint)
222 Вызывает CHECK_SUCCESS(CurrentEntry->ElementsToDraw[0].Points[1] == EndPoint)
224 Вызывает CHECK_NOT_NULL(NewEntry)
225 Вызывает CHECK_SUCCESS(NewEntry->TimeStamp - NewTimestamp <= UE_SMALL_NUMBER)
226 Вызывает CHECK_SUCCESS(NewEntry->ElementsToDraw.Num() == 0)
229 Возвращает true
```

<a id="sym-1360519"></a>

## FVisualLogEventsTest::RunTest

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerAutomationTests.cpp, строка 239 · function

```
FVisualLogEventsTest::RunTest(const FString & Parameters)
```

AST · строки 239–349

```
241 Объявляет — UWorld* World = GetSimpleEngineAutomationTestWorld(GetTestFlags());
242 Вызывает CHECK_NOT_NULL(World)
244 Объявляет — FTestDeviceContext<FVisualLoggerTestDevice> Context;
245 Вызывает FVisualLogger::Get().SetIsRecording(true)
247 Вызывает CHECK_SUCCESS(EventTest.Name == TEXT("EventTest"))
248 Вызывает CHECK_SUCCESS(EventTest.FriendlyDesc == TEXT("Simple event for vlog tests"))
250 Вызывает CHECK_SUCCESS(EventTest2.Name == TEXT("EventTest2"))
251 Вызывает CHECK_SUCCESS(EventTest2.FriendlyDesc == TEXT("Second simple event for vlog tests"))
253 Вызывает CHECK_SUCCESS(EventTest3.Name == TEXT("EventTest3"))
254 Вызывает CHECK_SUCCESS(EventTest3.FriendlyDesc == TEXT("Third simple event for vlog tests"))
256 Объявляет — double CurrentTimestamp = FVisualLogger::Get().GetTimeStampForObject(World);
257 Объявляет — FVisualLogEntry* CurrentEntry = FVisualLogger::Get().GetEntryToWrite(World, CurrentTimestamp, ECreateIfNeeded::DontCreate);
258 Вызывает CHECK_SUCCESS(CurrentEntry == nullptr)
260 Вызывает UE_VLOG_EVENTS(World, NAME_None, EventTest)
261 Записывает в CurrentEntry значение FVisualLogger::Get().GetEntryToWrite(World, CurrentTimestamp, ECreateIfNeeded::DontCreate)
262 Вызывает CHECK_NOT_NULL(CurrentEntry)
263 Вызывает CHECK_SUCCESS(CurrentEntry->TimeStamp == CurrentTimestamp)
264 Вызывает CHECK_SUCCESS(CurrentEntry->Events.Num() == 1)
265 Вызывает CHECK_SUCCESS(CurrentEntry->Events[0].Name == TEXT("EventTest"))
267 Вызывает UE_VLOG_EVENTS(World, NAME_None, EventTest, EventTest2)
268 Вызывает CHECK_NOT_NULL(CurrentEntry)
269 Вызывает CHECK_SUCCESS(CurrentEntry->TimeStamp == CurrentTimestamp)
270 Вызывает CHECK_SUCCESS(CurrentEntry->Events.Num() == 2)
271 Вызывает CHECK_SUCCESS(CurrentEntry->Events[0].Counter == 2)
272 Вызывает CHECK_SUCCESS(CurrentEntry->Events[0].Name == TEXT("EventTest"))
273 Вызывает CHECK_SUCCESS(CurrentEntry->Events[1].Counter == 1)
274 Вызывает CHECK_SUCCESS(CurrentEntry->Events[1].Name == TEXT("EventTest2"))
276 Записывает в CurrentTimestamp значение FVisualLogger::Get().GetTimeStampForObject(World)
277 Вызывает UE_VLOG_EVENTS(World, NAME_None, EventTest, EventTest2, EventTest3)
280 Вызывает CHECK_NOT_NULL(CurrentEntry)
281 Вызывает CHECK_SUCCESS(CurrentEntry->TimeStamp == CurrentTimestamp)
282 Вызывает CHECK_SUCCESS(CurrentEntry->Events.Num() == 3)
283 Вызывает CHECK_SUCCESS(CurrentEntry->Events[0].Counter == 3)
284 Вызывает CHECK_SUCCESS(CurrentEntry->Events[0].Name == TEXT("EventTest"))
285 Вызывает CHECK_SUCCESS(CurrentEntry->Events[1].Counter == 2)
286 Вызывает CHECK_SUCCESS(CurrentEntry->Events[1].Name == TEXT("EventTest2"))
287 Вызывает CHECK_SUCCESS(CurrentEntry->Events[2].Counter == 1)
288 Вызывает CHECK_SUCCESS(CurrentEntry->Events[2].Name == TEXT("EventTest3"))
290 Вызывает CHECK_SUCCESS(CurrentEntry->Events[0].UserFriendlyDesc == TEXT("Simple event for vlog tests"))
291 Вызывает CHECK_SUCCESS(CurrentEntry->Events[1].UserFriendlyDesc == TEXT("Second simple event for vlog tests"))
292 Вызывает CHECK_SUCCESS(CurrentEntry->Events[2].UserFriendlyDesc == TEXT("Third simple event for vlog tests"))
297 Объявляет — const double NewTimestamp = CurrentTimestamp + 0.1;
298 Объявляет — FVisualLogEntry* NewEntry = FVisualLogger::Get().GetEntryToWrite(World, NewTimestamp);
299 Вызывает FVisualLogger::Get().FlushThreadsEntries()
300 Записывает в CurrentEntry значение &Context.Device.LastEntry
301 Вызывает CHECK_NOT_NULL(CurrentEntry)
302 Вызывает CHECK_SUCCESS(CurrentEntry->TimeStamp == CurrentTimestamp)
303 Вызывает CHECK_SUCCESS(CurrentEntry->Events.Num() == 3)
304 Вызывает CHECK_SUCCESS(CurrentEntry->Events[0].Counter == 3)
305 Вызывает CHECK_SUCCESS(CurrentEntry->Events[0].Name == TEXT("EventTest"))
306 Вызывает CHECK_SUCCESS(CurrentEntry->Events[1].Counter == 2)
307 Вызывает CHECK_SUCCESS(CurrentEntry->Events[1].Name == TEXT("EventTest2"))
308 Вызывает CHECK_SUCCESS(CurrentEntry->Events[2].Counter == 1)
309 Вызывает CHECK_SUCCESS(CurrentEntry->Events[2].Name == TEXT("EventTest3"))
311 Вызывает CHECK_SUCCESS(CurrentEntry->Events[0].UserFriendlyDesc == TEXT("Simple event for vlog tests"))
312 Вызывает CHECK_SUCCESS(CurrentEntry->Events[1].UserFriendlyDesc == TEXT("Second simple event for vlog tests"))
313 Вызывает CHECK_SUCCESS(CurrentEntry->Events[2].UserFriendlyDesc == TEXT("Third simple event for vlog tests"))
315 Вызывает CHECK_NOT_NULL(NewEntry)
316 Вызывает CHECK_SUCCESS(NewEntry->TimeStamp - NewTimestamp <= UE_SMALL_NUMBER)
317 Вызывает CHECK_SUCCESS(NewEntry->Events.Num() == 0)
320 Объявляет — const FName EventTag1 = "ATLAS_C_0";
321 Объявляет — const FName EventTag2 = "ATLAS_C_1";
322 Объявляет — const FName EventTag3 = "ATLAS_C_2";
324 Записывает в CurrentTimestamp значение World->TimeSeconds + 0.2
325 Записывает в CurrentEntry значение FVisualLogger::Get().GetEntryToWrite(World, CurrentTimestamp)
326 Вызывает UE_VLOG_EVENT_WITH_DATA(World, EventTest, EventTag1)
327 Вызывает CHECK_NOT_NULL(CurrentEntry)
328 Вызывает CHECK_SUCCESS(CurrentEntry->TimeStamp == CurrentTimestamp)
329 Вызывает CHECK_SUCCESS(CurrentEntry->Events.Num() == 1)
330 Вызывает CHECK_SUCCESS(CurrentEntry->Events[0].Name == TEXT("EventTest"))
331 Вызывает CHECK_SUCCESS(CurrentEntry->Events[0].EventTags.Num() == 1)
332 Вызывает CHECK_SUCCESS(CurrentEntry->Events[0].EventTags[EventTag1] == 1)
334 Записывает в CurrentTimestamp значение World->TimeSeconds + 0.3
335 Записывает в CurrentEntry значение FVisualLogger::Get().GetEntryToWrite(World, CurrentTimestamp)
336 Вызывает UE_VLOG_EVENT_WITH_DATA(World, EventTest, EventTag1, EventTag2, EventTag3)
337 Вызывает UE_VLOG_EVENT_WITH_DATA(World, EventTest, EventTag3)
338 Вызывает CHECK_NOT_NULL(CurrentEntry)
339 Вызывает CHECK_SUCCESS(CurrentEntry->TimeStamp == CurrentTimestamp)
340 Вызывает CHECK_SUCCESS(CurrentEntry->Events.Num() == 1)
341 Вызывает CHECK_SUCCESS(CurrentEntry->Events[0].Name == TEXT("EventTest"))
342 Вызывает CHECK_SUCCESS(CurrentEntry->Events[0].EventTags.Num() == 3)
343 Вызывает CHECK_SUCCESS(CurrentEntry->Events[0].EventTags[EventTag1] == 1)
344 Вызывает CHECK_SUCCESS(CurrentEntry->Events[0].EventTags[EventTag2] == 1)
345 Вызывает CHECK_SUCCESS(CurrentEntry->Events[0].EventTags[EventTag3] == 2)
348 Возвращает true
```

<a id="sym-1360520"></a>

## FVisualLogRedirectionsCleanupTest::RunTest

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerAutomationTests.cpp, строка 352 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FVisualLogRedirectionsCleanupTest,"System.Engine.VisualLogger.Redirections.Cleanup",EAutomationTestFlags::ClientContext|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FVisualLogRedirectionsCleanupTest::RunTest(const FString & Parameters)
```

AST · строки 352–378

```
354 Объявляет — UWorld* World = GetSimpleEngineAutomationTestWorld(GetTestFlags());
355 Вызывает CHECK_NOT_NULL(World)
357 Объявляет — FVisualLogger& Logger = FVisualLogger::Get();
358 Вызывает Logger.Cleanup(World)
359 Объявляет — FVisualLogger::FOwnerToChildrenRedirectionMap& RedirectionMap = Logger.GetRedirectionMap(World);
360 Вызывает CHECK_SUCCESS(RedirectionMap.Num() == 0)
362 Объявляет — const UObject* ObjA = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjA"), RF_Transient);
363 Объявляет — const UObject* ObjB = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjB"), RF_Transient);
364 Объявляет — const UObject* ObjC = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjC"), RF_Transient);
366 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjB, ObjA)
367 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjC, ObjB)
369 Вызывает CHECK_SUCCESS(RedirectionMap.Num() == 2)
370 Вызывает CHECK_NOT_NULL(RedirectionMap.Find(ObjA))
371 Вызывает CHECK_NOT_NULL(RedirectionMap.Find(ObjB))
372 Вызывает CHECK_SUCCESS(RedirectionMap.Find(ObjC) == nullptr)
374 Вызывает Logger.Cleanup(World)
375 Вызывает CHECK_SUCCESS(RedirectionMap.Num() == 0)
377 Возвращает true
```

<a id="sym-1360521"></a>

## FVisualLogRedirectionsMultipleChildrenTest::RunTest

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerAutomationTests.cpp, строка 381 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FVisualLogRedirectionsMultipleChildrenTest,"System.Engine.VisualLogger.Redirections.MultipleChildren",EAutomationTestFlags::ClientContext|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FVisualLogRedirectionsMultipleChildrenTest::RunTest(const FString & Parameters)
```

AST · строки 381–427

```
383 Объявляет — UWorld* World = GetSimpleEngineAutomationTestWorld(GetTestFlags());
384 Вызывает CHECK_NOT_NULL(World)
386 Объявляет — FVisualLogger& Logger = FVisualLogger::Get();
387 Вызывает Logger.Cleanup(World)
388 Объявляет — FVisualLogger::FOwnerToChildrenRedirectionMap& RedirectionMap = Logger.GetRedirectionMap(World);
389 Вызывает CHECK_SUCCESS(RedirectionMap.Num() == 0)
391 Объявляет — const UObject* ObjA = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjA"), RF_Transient);
392 Объявляет — const UObject* ObjB = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjB"), RF_Transient);
393 Объявляет — const UObject* ObjC = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjC"), RF_Transient);
394 Объявляет — const UObject* ObjD = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjD"), RF_Transient);
396 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjB, ObjA)
399 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfA = RedirectionMap.Find(ObjA);
400 Вызывает CHECK_NOT_NULL(ChildrenOfA)
401 Вызывает CHECK_SUCCESS(ChildrenOfA->Num() == 1)
402 Вызывает CHECK_SUCCESS(Logger.FindRedirection(ObjB) == ObjA)
405 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjC, ObjA)
409 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfA = RedirectionMap.Find(ObjA);
410 Вызывает CHECK_NOT_NULL(ChildrenOfA)
411 Вызывает CHECK_SUCCESS(ChildrenOfA->Num() == 2)
412 Вызывает CHECK_SUCCESS(Logger.FindRedirection(ObjC) == ObjA)
415 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjD, ObjA)
420 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfA = RedirectionMap.Find(ObjA);
421 Вызывает CHECK_NOT_NULL(ChildrenOfA)
422 Вызывает CHECK_SUCCESS(ChildrenOfA->Num() == 3)
423 Вызывает CHECK_SUCCESS(Logger.FindRedirection(ObjD) == ObjA)
426 Возвращает true
```

<a id="sym-1360522"></a>

## FVisualLogRedirectionsCreationOrderTest::RunTest

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerAutomationTests.cpp, строка 430 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FVisualLogRedirectionsCreationOrderTest,"System.Engine.VisualLogger.Redirections.CreationOrder",EAutomationTestFlags::ClientContext|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FVisualLogRedirectionsCreationOrderTest::RunTest(const FString & Parameters)
```

AST · строки 430–491

```
432 Объявляет — UWorld* World = GetSimpleEngineAutomationTestWorld(GetTestFlags());
433 Вызывает CHECK_NOT_NULL(World)
435 Объявляет — FVisualLogger& Logger = FVisualLogger::Get();
436 Вызывает Logger.Cleanup(World)
437 Объявляет — FVisualLogger::FOwnerToChildrenRedirectionMap& RedirectionMap = Logger.GetRedirectionMap(World);
438 Вызывает CHECK_SUCCESS(RedirectionMap.Num() == 0)
440 Объявляет — const UObject* ObjA = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjA"), RF_Transient);
441 Объявляет — const UObject* ObjB = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjB"), RF_Transient);
442 Объявляет — const UObject* ObjC = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjC"), RF_Transient);
443 Объявляет — const UObject* ObjD = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjD"), RF_Transient);
446 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjB, ObjA)
448 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjC, ObjB)
450 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjD, ObjC)
453 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfA = RedirectionMap.Find(ObjA);
454 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfB = RedirectionMap.Find(ObjB);
455 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfC = RedirectionMap.Find(ObjC);
456 Вызывает CHECK_NOT_NULL(ChildrenOfA)
457 Вызывает CHECK_NOT_NULL(ChildrenOfB)
458 Вызывает CHECK_NOT_NULL(ChildrenOfC)
459 Вызывает CHECK_SUCCESS(ChildrenOfA->Num() == 3)
460 Вызывает CHECK_SUCCESS(ChildrenOfB->Num() == 2)
461 Вызывает CHECK_SUCCESS(ChildrenOfC->Num() == 1)
462 Вызывает CHECK_SUCCESS(Logger.FindRedirection(ObjB) == ObjA)
463 Вызывает CHECK_SUCCESS(Logger.FindRedirection(ObjC) == ObjA)
464 Вызывает CHECK_SUCCESS(Logger.FindRedirection(ObjD) == ObjA)
467 Вызывает Logger.Cleanup(World)
469 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjD, ObjC)
471 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjC, ObjB)
473 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjB, ObjA)
476 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfA = RedirectionMap.Find(ObjA);
477 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfB = RedirectionMap.Find(ObjB);
478 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfC = RedirectionMap.Find(ObjC);
479 Вызывает CHECK_NOT_NULL(ChildrenOfA)
480 Вызывает CHECK_NOT_NULL(ChildrenOfB)
481 Вызывает CHECK_NOT_NULL(ChildrenOfC)
482 Вызывает CHECK_SUCCESS(ChildrenOfA->Num() == 3)
483 Вызывает CHECK_SUCCESS(ChildrenOfB->Num() == 2)
484 Вызывает CHECK_SUCCESS(ChildrenOfC->Num() == 1)
485 Вызывает CHECK_SUCCESS(Logger.FindRedirection(ObjB) == ObjA)
486 Вызывает CHECK_SUCCESS(Logger.FindRedirection(ObjC) == ObjA)
487 Вызывает CHECK_SUCCESS(Logger.FindRedirection(ObjD) == ObjA)
490 Возвращает true
```

<a id="sym-1360523"></a>

## FVisualLogRedirectionsWithinHierarchyTest::RunTest

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerAutomationTests.cpp, строка 494 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FVisualLogRedirectionsWithinHierarchyTest,"System.Engine.VisualLogger.Redirections.WithinHierarchy",EAutomationTestFlags::ClientContext|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FVisualLogRedirectionsWithinHierarchyTest::RunTest(const FString & Parameters)
```

AST · строки 494–555

```
496 Объявляет — UWorld* World = GetSimpleEngineAutomationTestWorld(GetTestFlags());
497 Вызывает CHECK_NOT_NULL(World)
499 Объявляет — FVisualLogger& Logger = FVisualLogger::Get();
500 Вызывает Logger.Cleanup(World)
501 Объявляет — FVisualLogger::FOwnerToChildrenRedirectionMap& RedirectionMap = Logger.GetRedirectionMap(World);
502 Вызывает CHECK_SUCCESS(RedirectionMap.Num() == 0)
504 Объявляет — const UObject* ObjA = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjA"), RF_Transient);
505 Объявляет — const UObject* ObjB = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjB"), RF_Transient);
506 Объявляет — const UObject* ObjC = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjC"), RF_Transient);
507 Объявляет — const UObject* ObjD = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjD"), RF_Transient);
508 Объявляет — const UObject* ObjE = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjE"), RF_Transient);
510 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjE, ObjD)
511 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjD, ObjB)
512 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjB, ObjA)
513 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjC, ObjA)
517 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfA = RedirectionMap.Find(ObjA);
518 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfB = RedirectionMap.Find(ObjB);
519 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfD = RedirectionMap.Find(ObjD);
520 Вызывает CHECK_NOT_NULL(ChildrenOfA)
521 Вызывает CHECK_NOT_NULL(ChildrenOfB)
522 Вызывает CHECK_NOT_NULL(ChildrenOfD)
523 Вызывает CHECK_SUCCESS(ChildrenOfA->Num() == 4)
524 Вызывает CHECK_SUCCESS(ChildrenOfB->Num() == 2)
525 Вызывает CHECK_SUCCESS(ChildrenOfD->Num() == 1)
526 Вызывает CHECK_SUCCESS(Logger.FindRedirection(ObjB) == ObjA)
527 Вызывает CHECK_SUCCESS(Logger.FindRedirection(ObjC) == ObjA)
528 Вызывает CHECK_SUCCESS(Logger.FindRedirection(ObjD) == ObjA)
529 Вызывает CHECK_SUCCESS(Logger.FindRedirection(ObjE) == ObjA)
532 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjD, ObjC)
536 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfA = RedirectionMap.Find(ObjA);
537 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfB = RedirectionMap.Find(ObjB);
538 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfC = RedirectionMap.Find(ObjC);
539 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfD = RedirectionMap.Find(ObjD);
540 Вызывает CHECK_NOT_NULL(ChildrenOfA)
541 Вызывает CHECK_NOT_NULL(ChildrenOfB)
542 Вызывает CHECK_NOT_NULL(ChildrenOfC)
543 Вызывает CHECK_NOT_NULL(ChildrenOfD)
544 Вызывает CHECK_SUCCESS(ChildrenOfA->Num() == 4)
545 Вызывает CHECK_SUCCESS(ChildrenOfB->Num() == 0)
546 Вызывает CHECK_SUCCESS(ChildrenOfC->Num() == 2)
547 Вызывает CHECK_SUCCESS(ChildrenOfD->Num() == 1)
548 Вызывает CHECK_SUCCESS(Logger.FindRedirection(ObjB) == ObjA)
549 Вызывает CHECK_SUCCESS(Logger.FindRedirection(ObjC) == ObjA)
550 Вызывает CHECK_SUCCESS(Logger.FindRedirection(ObjD) == ObjA)
551 Вызывает CHECK_SUCCESS(Logger.FindRedirection(ObjE) == ObjA)
554 Возвращает true
```

<a id="sym-1360524"></a>

## FVisualLogRedirectionsDeepHierarchyToNewParentTest::RunTest

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerAutomationTests.cpp, строка 558 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FVisualLogRedirectionsDeepHierarchyToNewParentTest,"System.Engine.VisualLogger.Redirections.DeepHierarchyToNewParent",EAutomationTestFlags::ClientContext|EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FVisualLogRedirectionsDeepHierarchyToNewParentTest::RunTest(const FString & Parameters)
```

AST · строки 558–615

```
560 Объявляет — UWorld* World = GetSimpleEngineAutomationTestWorld(GetTestFlags());
561 Вызывает CHECK_NOT_NULL(World)
563 Объявляет — FVisualLogger& Logger = FVisualLogger::Get();
564 Вызывает Logger.Cleanup(World)
565 Объявляет — FVisualLogger::FOwnerToChildrenRedirectionMap& RedirectionMap = Logger.GetRedirectionMap(World);
567 Объявляет — const UObject* ObjA = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjA"), RF_Transient);
568 Объявляет — const UObject* ObjB = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjB"), RF_Transient);
569 Объявляет — const UObject* ObjC = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjC"), RF_Transient);
570 Объявляет — const UObject* ObjD = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjD"), RF_Transient);
571 Объявляет — const UObject* ObjE = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjE"), RF_Transient);
572 Объявляет — const UObject* ObjF = NewObject<AActor>(World->GetCurrentLevel(), TEXT("VLogTestObjF"), RF_Transient);
574 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjB, ObjA)
575 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjC, ObjB)
576 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjD, ObjC)
577 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjE, ObjD)
580 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfA = RedirectionMap.Find(ObjA);
581 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfB = RedirectionMap.Find(ObjB);
582 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfC = RedirectionMap.Find(ObjC);
583 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfD = RedirectionMap.Find(ObjD);
584 Вызывает CHECK_NOT_NULL(ChildrenOfA)
585 Вызывает CHECK_NOT_NULL(ChildrenOfB)
586 Вызывает CHECK_NOT_NULL(ChildrenOfC)
587 Вызывает CHECK_NOT_NULL(ChildrenOfD)
588 Вызывает CHECK_SUCCESS(ChildrenOfA->Num() == 4)
589 Вызывает CHECK_SUCCESS(ChildrenOfB->Num() == 3)
590 Вызывает CHECK_SUCCESS(ChildrenOfC->Num() == 2)
591 Вызывает CHECK_SUCCESS(ChildrenOfD->Num() == 1)
594 Вызывает REDIRECT_OBJECT_TO_VLOG(ObjB, ObjF)
597 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfA = RedirectionMap.Find(ObjA);
598 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfB = RedirectionMap.Find(ObjB);
599 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfC = RedirectionMap.Find(ObjC);
600 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfD = RedirectionMap.Find(ObjD);
601 Объявляет — TArray<TWeakObjectPtr<const UObject>>* ChildrenOfF = RedirectionMap.Find(ObjF);
602 Вызывает CHECK_NOT_NULL(ChildrenOfA)
603 Вызывает CHECK_NOT_NULL(ChildrenOfB)
604 Вызывает CHECK_NOT_NULL(ChildrenOfC)
605 Вызывает CHECK_NOT_NULL(ChildrenOfD)
606 Вызывает CHECK_NOT_NULL(ChildrenOfF)
607 Вызывает CHECK_SUCCESS(ChildrenOfA->Num() == 0)
608 Вызывает CHECK_SUCCESS(ChildrenOfF->Num() == 4)
609 Вызывает CHECK_SUCCESS(ChildrenOfB->Num() == 3)
610 Вызывает CHECK_SUCCESS(ChildrenOfC->Num() == 2)
611 Вызывает CHECK_SUCCESS(ChildrenOfD->Num() == 1)
614 Возвращает true
```

<a id="sym-1360525"></a>

## FVisualLoggerBinaryFileDevice::FVisualLoggerBinaryFileDevice

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerBinaryFileDevice.cpp, строка 10 · function

```
FVisualLoggerBinaryFileDevice::FVisualLoggerBinaryFileDevice()
```

AST · строки 10–22

```
11 Инициализирует — : FileArchive(nullptr)
13 Вызывает Cleanup()
15 Объявляет — bool DefaultFrameCacheLenght = 0;
16 Вызывает GConfig->GetBool(TEXT("VisualLogger"), TEXT("FrameCacheLenght"), DefaultFrameCacheLenght, GEngineIni)
17 Записывает в FrameCacheLenght значение DefaultFrameCacheLenght
19 Объявляет — bool UseCompression = false;
20 Вызывает GConfig->GetBool(TEXT("VisualLogger"), TEXT("UseCompression"), UseCompression, GEngineIni)
21 Записывает в bUseCompression значение UseCompression
```

<a id="sym-1360526"></a>

## FVisualLoggerBinaryFileDevice::Cleanup

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerBinaryFileDevice.cpp, строка 24 · function

```
void FVisualLoggerBinaryFileDevice::Cleanup(bool bReleaseMemory)
```

AST · строки 24–27

```
25 Пустое тело функции.
```

<a id="sym-1360527"></a>

## FVisualLoggerBinaryFileDevice::StartRecordingToFile

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerBinaryFileDevice.cpp, строка 29 · function

```
void FVisualLoggerBinaryFileDevice::StartRecordingToFile(double TimeStamp)
```

AST · строки 29–45

```
31 Если (FileArchive != nullptr)
33   Завершает вызов без значения
37 Записывает в SessionGUID значение FGuid::NewGuid()
39 Записывает в StartRecordingTime значение TimeStamp
40 Записывает в LastLogTimeStamp значение StartRecordingTime
41 Записывает в TempFileName значение FVisualLoggerHelpers::GenerateTemporaryFilename(VISLOG_FILENAME_EXT)
43 Объявляет — const FString FullFilename = FPaths::Combine(*FPaths::ProjectLogDir(), *TempFileName);
44 Записывает в FileArchive значение IFileManager::Get().CreateFileWriter(*FullFilename)
```

<a id="sym-1360528"></a>

## FVisualLoggerBinaryFileDevice::StopRecordingToFile

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerBinaryFileDevice.cpp, строка 47 · function

```
void FVisualLoggerBinaryFileDevice::StopRecordingToFile(double TimeStamp)
```

AST · строки 47–82

```
49 Если (FileArchive == nullptr)
51   Завершает вызов без значения
54 Объявляет — const int32 NumEntries = FrameCache.Num();
55 Если (NumEntries> 0)
57   Вызывает FVisualLoggerHelpers::Serialize(*FileArchive, FrameCache)
58   Вызывает FrameCache.Reset()
61 Объявляет — const int64 TotalSize = FileArchive->TotalSize();
62 Вызывает FileArchive->Close()
63 Операция — delete FileArchive
64 Записывает в FileArchive значение nullptr
66 Объявляет — const FString TempFullFilename = FPaths::Combine(*FPaths::ProjectLogDir(), *TempFileName);
67 Объявляет — const FString NewFileName = FString::Printf(TEXT("%u_%s"), GetShortSessionID(), *FVisualLoggerHelpers::GenerateFilename(TempFileName, FileName, StartRecordingTime, LastLogTimeStamp));
68 Объявляет — const FString NewFullFileName = FPaths::Combine(*FPaths::ProjectLogDir(), *NewFileName);
70 Если (TotalSize > 0)
73   Вызывает IFileManager::Get().Move(*NewFullFileName, *TempFullFilename, true)
75   Вызывает UE_LOGF(LogVisual, Display, "Vislog file saved: %ls", *NewFullFileName)
77 Иначе
80   Вызывает IFileManager::Get().Delete(*TempFullFilename, false, true, true)
```

<a id="sym-1360529"></a>

## FVisualLoggerBinaryFileDevice::DiscardRecordingToFile

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerBinaryFileDevice.cpp, строка 84 · function

```
void FVisualLoggerBinaryFileDevice::DiscardRecordingToFile()
```

AST · строки 84–95

```
86 Если (FileArchive)
88   Вызывает FileArchive->Close()
89   Операция — delete FileArchive
90   Записывает в FileArchive значение nullptr
92   Объявляет — const FString TempFullFilename = FPaths::Combine(*FPaths::ProjectLogDir(), *TempFileName);
93   Вызывает IFileManager::Get().Delete(*TempFullFilename, false, true, true)
```

<a id="sym-1360530"></a>

## FVisualLoggerBinaryFileDevice::SetFileName

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerBinaryFileDevice.cpp, строка 97 · function

```
void FVisualLoggerBinaryFileDevice::SetFileName(const FString & InFileName)
```

Выполняет присваивание FileName из InFileName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–100

```
99 Записывает в FileName значение InFileName
```

<a id="sym-1360531"></a>

## FVisualLoggerBinaryFileDevice::Serialize

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerBinaryFileDevice.cpp, строка 102 · function

```
void FVisualLoggerBinaryFileDevice::Serialize(const UObject * InLogOwner,const FName & InOwnerName,const FName & InOwnerDisplayName,const FName & InOwnerClassName,const FVisualLogEntry & InLogEntry)
```

AST · строки 102–116

```
104 Если (FileArchive)
106   Объявляет — const int32 NumEntries = FrameCache.Num();
107   Если (NumEntries> 0 && LastLogTimeStamp + FrameCacheLenght <= InLogEntry.TimeStamp)
109     Вызывает FVisualLoggerHelpers::Serialize(*FileArchive, FrameCache)
110     Вызывает FrameCache.Reset()
111     Записывает в LastLogTimeStamp значение InLogEntry.TimeStamp
114   Вызывает FrameCache.Add(FVisualLogEntryItem(InOwnerName, InOwnerDisplayName, InOwnerClassName, InLogEntry))
```

<a id="sym-1360532"></a>

## AVisualLoggerFilterVolume::AVisualLoggerFilterVolume

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerFilterVolume.cpp, строка 7 · function

```
AVisualLoggerFilterVolume::AVisualLoggerFilterVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–12

```
9 Записывает в PrimaryActorTick.bCanEverTick значение false
10 Записывает в PrimaryActorTick.bStartWithTickEnabled значение false
11 Записывает в bIsEditorOnlyActor значение true
```

<a id="sym-1360533"></a>

## UVisualLoggerKismetLibrary::RedirectVislog

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerKismetLibrary.cpp, строка 19 · function

```
void UVisualLoggerKismetLibrary::RedirectVislog(UObject * SourceOwner,UObject * DestinationOwner)
```

AST · строки 19–25

```
21 Если (SourceOwner && DestinationOwner)
23   Вызывает REDIRECT_OBJECT_TO_VLOG(SourceOwner, DestinationOwner)
```

<a id="sym-1360534"></a>

## UVisualLoggerKismetLibrary::EnableRecording

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerKismetLibrary.cpp, строка 27 · function

```
void UVisualLoggerKismetLibrary::EnableRecording(bool bEnabled)
```

AST · строки 27–32

```
29 Ветка препроцессора — #if UE_DEBUG_RECORDING_ENABLED
30   Вызывает FVisualLogger::Get().SetIsRecording(bEnabled)
```

<a id="sym-1360535"></a>

## UVisualLoggerKismetLibrary::LogText

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerKismetLibrary.cpp, строка 34 · function

```
void UVisualLoggerKismetLibrary::LogText(UObject * WorldContextObject,FString Text,FName CategoryName,bool bAddToMessageLog)
```

AST · строки 34–44

```
36 Ветка препроцессора — #if UE_DEBUG_RECORDING_ENABLED
37   Вызывает FVisualLogger::CategorizedLogf(WorldContextObject, CategoryName, DefaultVerbosity , TEXT("%s"), *Text)
40 Если (bAddToMessageLog)
42   Вызывает VLOG_BP_LIBRARY_ADD_TO_LOG(CategoryName, TEXT("LogText: '%s'"), *Text)
```

<a id="sym-1360536"></a>

## UVisualLoggerKismetLibrary::LogLocation

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerKismetLibrary.cpp, строка 46 · function

```
void UVisualLoggerKismetLibrary::LogLocation(UObject * WorldContextObject,FVector Location,FString Text,FLinearColor ObjectColor,float Radius,FName CategoryName,bool bAddToMessageLog)
```

AST · строки 46–56

```
48 Ветка препроцессора — #if UE_DEBUG_RECORDING_ENABLED
49   Вызывает FVisualLogger::LocationLogf(WorldContextObject, CategoryName, DefaultVerbosity , Location, static_cast<uint16>(Radius), ObjectColor.ToFColor(true), TEXT("%s"), *Text)
52 Если (bAddToMessageLog)
54   Вызывает VLOG_BP_LIBRARY_ADD_TO_LOG(CategoryName, TEXT("LogLocation: '%s' - Location: (%s)"), *Text, *Location.ToString())
```

<a id="sym-1360537"></a>

## UVisualLoggerKismetLibrary::LogSphere

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerKismetLibrary.cpp, строка 58 · function

```
void UVisualLoggerKismetLibrary::LogSphere(UObject * WorldContextObject,FVector Center,float Radius,FString Text,FLinearColor ObjectColor,FName CategoryName,bool bAddToMessageLog,bool bWireframe)
```

AST · строки 58–68

```
60 Ветка препроцессора — #if UE_DEBUG_RECORDING_ENABLED
61   Вызывает FVisualLogger::SphereLogf(WorldContextObject, CategoryName, DefaultVerbosity , Center, Radius, ObjectColor.ToFColor(true), bWireframe, TEXT("%s"), *Text)
64 Если (bAddToMessageLog)
66   Вызывает VLOG_BP_LIBRARY_ADD_TO_LOG(CategoryName, TEXT("LogSphere: '%s' - Center: (%s) | Radius: %f"), *Text, *Center.ToString(), Radius)
```

<a id="sym-1360538"></a>

## UVisualLoggerKismetLibrary::LogCone

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerKismetLibrary.cpp, строка 70 · function

```
void UVisualLoggerKismetLibrary::LogCone(UObject * WorldContextObject,FVector Origin,FVector Direction,float Length,float Angle,FString Text,FLinearColor ObjectColor,FName CategoryName,bool bAddToMessageLog,bool bWireframe)
```

AST · строки 70–80

```
72 Ветка препроцессора — #if UE_DEBUG_RECORDING_ENABLED
73   Вызывает FVisualLogger::ConeLogf(WorldContextObject, CategoryName, DefaultVerbosity , Origin, Direction, Length, Angle, ObjectColor.ToFColor(true), bWireframe, TEXT("%s"), *Text)
76 Если (bAddToMessageLog)
78   Вызывает VLOG_BP_LIBRARY_ADD_TO_LOG(CategoryName, TEXT("LogCone: '%s' - Origin: (%s) | Direction: (%s) | Length: %f | Angle: %f"), *Text, *Origin.ToString(), *Direction.ToString(), Length, Angle)
```

<a id="sym-1360539"></a>

## UVisualLoggerKismetLibrary::LogCylinder

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerKismetLibrary.cpp, строка 82 · function

```
void UVisualLoggerKismetLibrary::LogCylinder(UObject * WorldContextObject,FVector Start,FVector End,float Radius,FString Text,FLinearColor ObjectColor,FName CategoryName,bool bAddToMessageLog,bool bWireframe)
```

AST · строки 82–91

```
84 Ветка препроцессора — #if UE_DEBUG_RECORDING_ENABLED
85   Вызывает FVisualLogger::CylinderLogf(WorldContextObject, CategoryName, DefaultVerbosity, Start, End, Radius, ObjectColor.ToFColor(true), bWireframe, TEXT("%s"), *Text)
87 Если (bAddToMessageLog)
89   Вызывает VLOG_BP_LIBRARY_ADD_TO_LOG(CategoryName, TEXT("LogCylinder: '%s' - Start: (%s) | End: (%s) | Radius: %f"), *Text, *Start.ToString(), *End.ToString(), Radius)
```

<a id="sym-1360540"></a>

## UVisualLoggerKismetLibrary::LogCapsule

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerKismetLibrary.cpp, строка 93 · function

```
void UVisualLoggerKismetLibrary::LogCapsule(UObject * WorldContextObject,FVector Base,float HalfHeight,float Radius,FQuat Rotation,FString Text,FLinearColor ObjectColor,FName CategoryName,bool bAddToMessageLog,bool bWireframe)
```

AST · строки 93–103

```
95 Ветка препроцессора — #if UE_DEBUG_RECORDING_ENABLED
96   Вызывает FVisualLogger::CapsuleLogf(WorldContextObject, CategoryName, DefaultVerbosity , Base, HalfHeight, Radius, Rotation, ObjectColor.ToFColor(true), bWireframe, TEXT("%s"), *Text)
99 Если (bAddToMessageLog)
101   Вызывает VLOG_BP_LIBRARY_ADD_TO_LOG(CategoryName, TEXT("LogCapsule: '%s' - Base: (%s) | HalfHeight: %f | Radius: %f | Rotation: (%s)"), *Text, *Base.ToString(), HalfHeight, Radius, *Rotation.ToString())
```

<a id="sym-1360541"></a>

## UVisualLoggerKismetLibrary::LogBox

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerKismetLibrary.cpp, строка 105 · function

```
void UVisualLoggerKismetLibrary::LogBox(UObject * WorldContextObject,FBox Box,FString Text,FLinearColor ObjectColor,FName CategoryName,bool bAddToMessageLog,bool bWireframe)
```

AST · строки 105–115

```
107 Ветка препроцессора — #if UE_DEBUG_RECORDING_ENABLED
108   Вызывает FVisualLogger::BoxLogf(WorldContextObject, CategoryName, DefaultVerbosity , Box, FMatrix::Identity, ObjectColor.ToFColor(true), bWireframe, TEXT("%s"), *Text)
111 Если (bAddToMessageLog)
113   Вызывает VLOG_BP_LIBRARY_ADD_TO_LOG(CategoryName, TEXT("LogBox: '%s' - BoxMin: (%s) | BoxMax: (%s)"), *Text, *Box.Min.ToString(), *Box.Max.ToString())
```

<a id="sym-1360542"></a>

## UVisualLoggerKismetLibrary::LogOrientedBox

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerKismetLibrary.cpp, строка 117 · function

```
void UVisualLoggerKismetLibrary::LogOrientedBox(UObject * WorldContextObject,FBox Box,FTransform Transform,FString Text,FLinearColor ObjectColor,FName CategoryName,bool bAddToMessageLog,bool bWireframe)
```

AST · строки 117–127

```
119 Ветка препроцессора — #if UE_DEBUG_RECORDING_ENABLED
120   Вызывает FVisualLogger::BoxLogf(WorldContextObject, CategoryName, DefaultVerbosity , Box, Transform.ToMatrixWithScale(), ObjectColor.ToFColor(true), bWireframe, TEXT("%s"), *Text)
123 Если (bAddToMessageLog)
125   Вызывает VLOG_BP_LIBRARY_ADD_TO_LOG(CategoryName, TEXT("LogOrientedBox: '%s' - BoxMin: (%s) | BoxMax: (%s) | Transform: (%s)"), *Text, *Box.Min.ToString(), *Box.Max.ToString(), *Transform.ToString())
```

<a id="sym-1360543"></a>

## UVisualLoggerKismetLibrary::LogArrow

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerKismetLibrary.cpp, строка 129 · function

```
void UVisualLoggerKismetLibrary::LogArrow(UObject * WorldContextObject,const FVector SegmentStart,const FVector SegmentEnd,FString Text,FLinearColor ObjectColor,FName CategoryName,bool bAddToMessageLog,float ArrowHeadSize)
```

AST · строки 129–138

```
131 Ветка препроцессора — #if UE_DEBUG_RECORDING_ENABLED
132   Вызывает FVisualLogger::ArrowLineLogf(WorldContextObject, CategoryName, DefaultVerbosity, SegmentStart, SegmentEnd, ObjectColor.ToFColor(true), ArrowHeadSize, TEXT("%s"), *Text)
134 Если (bAddToMessageLog)
136   Вызывает VLOG_BP_LIBRARY_ADD_TO_LOG(CategoryName, TEXT("LogArrow: '%s' - SegmentStart: (%s) | SegmentEnd:(%s)"), *Text, *SegmentStart.ToString(), *SegmentStart.ToString())
```

<a id="sym-1360544"></a>

## UVisualLoggerKismetLibrary::LogCircle

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerKismetLibrary.cpp, строка 140 · function

```
void UVisualLoggerKismetLibrary::LogCircle(UObject * WorldContextObject,FVector Center,FVector UpAxis,float Radius,FString Text,FLinearColor ObjectColor,const float Thickness,FName CategoryName,bool bAddToMessageLog,bool bWireframe)
```

AST · строки 140–149

```
142 Ветка препроцессора — #if UE_DEBUG_RECORDING_ENABLED
143   Вызывает FVisualLogger::DiscLogf(WorldContextObject, CategoryName, DefaultVerbosity, Center, UpAxis, Radius, ObjectColor.ToFColor(true), static_cast<uint16>(Thickness), bWireframe, TEXT("%s"), *Text)
145 Если (bAddToMessageLog)
147   Вызывает VLOG_BP_LIBRARY_ADD_TO_LOG(CategoryName, TEXT("LogCircle: '%s' - Center: (%s) | UpAxis: (%s) | Radius: %f") , *Text, *Center.ToString(), *UpAxis.ToString(), Radius)
```

<a id="sym-1360545"></a>

## UVisualLoggerKismetLibrary::LogSegment

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerKismetLibrary.cpp, строка 151 · function

```
void UVisualLoggerKismetLibrary::LogSegment(UObject * WorldContextObject,const FVector SegmentStart,const FVector SegmentEnd,FString Text,FLinearColor ObjectColor,const float Thickness,FName CategoryName,bool bAddToMessageLog)
```

AST · строки 151–161

```
153 Ветка препроцессора — #if UE_DEBUG_RECORDING_ENABLED
154   Вызывает FVisualLogger::SegmentLogf(WorldContextObject, CategoryName, DefaultVerbosity, SegmentStart, SegmentEnd, ObjectColor.ToFColor(true), static_cast<uint16>(Thickness), TEXT("%s"), *Text)
156 Если (bAddToMessageLog)
158   Вызывает VLOG_BP_LIBRARY_ADD_TO_LOG(CategoryName, TEXT("LogSegment: '%s' - SegmentStart: (%s) | SegmentEnd: (%s)") , *Text, *SegmentStart.ToString(), *SegmentStart.ToString())
```

<a id="sym-1360546"></a>

## UVisualLoggerSettings::SetUseVerbosityFilterWhenRecording

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerSettings.cpp, строка 8 · function

```
void UVisualLoggerSettings::SetUseVerbosityFilterWhenRecording(const bool bEnable)
```

AST · строки 8–12

```
10 Записывает в bUseVerbosityFilterWhenRecording значение bEnable
11 Записывает в FVisualLogger::bUseVerbosityFilterWhenRecording значение bUseVerbosityFilterWhenRecording
```

<a id="sym-1360547"></a>

## UVisualLoggerSettings::PostInitProperties

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerSettings.cpp, строка 14 · function

```
void UVisualLoggerSettings::PostInitProperties()
```

AST · строки 14–19

```
16 Вызывает Super::PostInitProperties()
18 Записывает в FVisualLogger::bUseVerbosityFilterWhenRecording значение bUseVerbosityFilterWhenRecording
```

<a id="sym-1360548"></a>

## UVisualLoggerSettings::PostEditChangeProperty

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerSettings.cpp, строка 22 · function

```
void UVisualLoggerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 22–33

```
24 Объявляет — static const FName NAME_UseVerbosityFilterWhenRecording = GET_MEMBER_NAME_CHECKED(UVisualLoggerSettings, bUseVerbosityFilterWhenRecording);
26 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
28 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == NAME_UseVerbosityFilterWhenRecording)
31   Вызывает SetUseVerbosityFilterWhenRecording(bUseVerbosityFilterWhenRecording)
```

<a id="sym-1360549"></a>

## UE_TRACE_MINIMAL_EVENT_BEGIN

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTraceDevice.cpp, строка 14 · function

```
UE_TRACE_MINIMAL_EVENT_BEGIN(VisualLogger,VisualLogEntryHeader)
```

Границы Ctags · строки 14–34

```
32 Объявляет — static FVisualLoggerTraceDevice GDevice;
33 Возвращает GDevice
```

<a id="sym-1360550"></a>

## FVisualLoggerTraceDevice::FVisualLoggerTraceDevice

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTraceDevice.cpp, строка 36 · function

```
FVisualLoggerTraceDevice::FVisualLoggerTraceDevice()
```

AST · строки 36–39

```
37 Пустое тело функции.
```

<a id="sym-1360551"></a>

## FVisualLoggerTraceDevice::Cleanup

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTraceDevice.cpp, строка 41 · function

```
void FVisualLoggerTraceDevice::Cleanup(bool bReleaseMemory)
```

AST · строки 41–44

```
42 Пустое тело функции.
```

<a id="sym-1360552"></a>

## FVisualLoggerTraceDevice::StartRecordingToFile

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTraceDevice.cpp, строка 46 · function

```
void FVisualLoggerTraceDevice::StartRecordingToFile(double TimeStamp)
```

AST · строки 46–51

```
48 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
49   Вызывает UE::Trace::ToggleChannel(TEXT("VisualLogger"), true)
```

<a id="sym-1360553"></a>

## FVisualLoggerTraceDevice::StopRecordingToFile

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTraceDevice.cpp, строка 53 · function

```
void FVisualLoggerTraceDevice::StopRecordingToFile(double TimeStamp)
```

AST · строки 53–58

```
55 Ветка препроцессора — #if UE_TRACE_MINIMAL_ENABLED
56   Вызывает UE::Trace::ToggleChannel(TEXT("VisualLogger"), false)
```

<a id="sym-1360554"></a>

## FVisualLoggerTraceDevice::DiscardRecordingToFile

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTraceDevice.cpp, строка 60 · function

```
void FVisualLoggerTraceDevice::DiscardRecordingToFile()
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1360555"></a>

## FVisualLoggerTraceDevice::SetFileName

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTraceDevice.cpp, строка 64 · function

```
void FVisualLoggerTraceDevice::SetFileName(const FString & InFileName)
```

AST · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-1360556"></a>

## FVisualLoggerTraceDevice::Serialize

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTraceDevice.cpp, строка 68 · function

```
void FVisualLoggerTraceDevice::Serialize(const UObject * InLogOwner,const FName & InOwnerName,const FName & InOwnerDisplayName,const FName & InOwnerClassName,const FVisualLogEntry & InLogEntry)
```

AST · строки 68–118

```
70 Ветка препроцессора — #if OBJECT_TRACE_ENABLED
71   Если (UE_TRACE_MINIMAL_CHANNELEXPR_IS_ENABLED(VisualLoggerChannel))
73     Вызывает TRACE_OBJECT(InLogOwner)
75     Объявляет — FBufferArchive Archive;
76     Вызывает Archive.Reserve(1024)
77     Вызывает Archive.UsingCustomVersion(EVisualLoggerVersion::GUID)
78     Вызывает Archive.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
79     Вызывает Archive.SetCustomVersion(FUE5MainStreamObjectVersion::GUID, FUE5MainStreamObjectVersion::LatestVersion, "UE5MainStreamObjectVersion")
81     Операция — Archive << const_cast<FVisualLogEntry&>(InLogEntry)
83     Объявляет — static std::atomic<uint32> EntryID = 0;
84     Объявляет — const uint32 ID = AutoRTFM::Open([&] { return EntryID.fetch_add(1); });
86     Объявляет — const uint32 DataSize = static_cast<uint32>(Archive.Num());
87     Объявляет — constexpr uint32 MaxChunkSize = TNumericLimits<uint16>::Max();
88     Объявляет — const uint16 ChunkNum = (DataSize + MaxChunkSize - 1) / MaxChunkSize;
90     Операция — UE_TRACE_MINIMAL_LOG(VisualLogger, VisualLogEntryHeader, VisualLoggerChannel) << VisualLogEntryHeader.ID(ID) << VisualLogEntryHeader.Cycle(FPlatformTime::Cycles64()) << VisualLogEntryHeader.RecordingTime(FObjectTrace::GetWorldElapsedTime(InLogOwner->GetWorld())) << VisualLogEntryHeader.OwnerID(FObjectTrace::GetObjectId(InLogOwner)) << VisualLogEntryHeader.TotalChunkNum(ChunkNum) << VisualLogEntryHeader.Size(DataSize)
98     Объявляет — uint32 RemainingSize = DataSize;
99     Цикл — for (uint32 Index = 0; Index < ChunkNum; ++Index)
101       Объявляет — const uint16 Size = static_cast<uint16>(FMath::Min(RemainingSize, MaxChunkSize));
102       Объявляет — uint8* ChunkData = Archive.GetData() + MaxChunkSize * Index;
104       Операция — UE_TRACE_MINIMAL_LOG(VisualLogger, VisualLogEntryChunk, VisualLoggerChannel) << VisualLogEntryChunk.ID(ID) << VisualLogEntryChunk.ChunkNum(Index) << VisualLogEntryChunk.Size(Size) << VisualLogEntryChunk.Data(ChunkData, Size)
110       Обновляет RemainingSize операцией -= с Size
113     Вызывает check(RemainingSize == 0)
117 Вызывает ImmediateRenderDelegate.ExecuteIfBound(InLogOwner, InLogEntry)
```

<a id="sym-1360557"></a>

## FVisualLoggerTraceDevice::Serialize::__anondbc1752e0102

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTraceDevice.cpp, строка 84 · function

```
FVisualLoggerTraceDevice::Serialize::__anondbc1752e0102
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [&]
84 Возвращает EntryID.fetch_add(1)
```

<a id="sym-1360558"></a>

## FVisualLoggerTraceDevice::HasFlags

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTraceDevice.cpp, строка 120 · function

```
bool FVisualLoggerTraceDevice::HasFlags(int32 InFlags) const
```

AST · строки 120–123

```
122 Возвращает !!(InFlags & (EVisualLoggerDeviceFlags::CanSaveToFile | EVisualLoggerDeviceFlags::StoreLogsLocally))
```

<a id="sym-1360559"></a>

## FVisualLogShapeElement::FVisualLogShapeElement

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 34 · function

```
FVisualLogShapeElement::FVisualLogShapeElement(const EVisualLoggerShapeElement InType)
```

AST · строки 34–37

```
35 Инициализирует — : Type(InType)
36 Пустое тело функции.
```

<a id="sym-1360560"></a>

## FVisualLogStatusCategory::GetDesc

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 42 · function

```
bool FVisualLogStatusCategory::GetDesc(int32 Index,FString & Key,FString & Value) const
```

AST · строки 42–56

```
44 Если (Data.IsValidIndex(Index))
46   Объявляет — int32 SplitIdx = INDEX_NONE;
47   Если (Data[Index].FindChar(TEXT('|'), SplitIdx))
49     Записывает в Key значение Data[Index].Left(SplitIdx)
50     Записывает в Value значение Data[Index].Mid(SplitIdx + 1)
51     Возвращает true
55 Возвращает false
```

<a id="sym-1360561"></a>

## FVisualLogEntry::InitializeEntry

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 61 · function

```
void FVisualLogEntry::InitializeEntry(const double InTimeStamp)
```

AST · строки 61–67

```
63 Вызывает Reset()
64 Записывает в TimeStamp значение InTimeStamp
65 Записывает в WorldTimeStamp значение InTimeStamp
66 Записывает в bIsInitialized значение true
```

<a id="sym-1360562"></a>

## FVisualLogEntry::Reset

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 69 · function

```
void FVisualLogEntry::Reset()
```

AST · строки 69–81

```
72 Объявляет — const bool bPrevPassedClassAllowList = bPassedClassAllowList;
73 Объявляет — const bool bPrevPassedObjectAllowList = bPassedObjectAllowList;
74 Объявляет — const bool bPrevIsAllowedToLog = bIsAllowedToLog;
76 Операция — new (this)FVisualLogEntry()
78 Записывает в bPassedClassAllowList значение bPrevPassedClassAllowList
79 Записывает в bPassedObjectAllowList значение bPrevPassedObjectAllowList
80 Записывает в bIsAllowedToLog значение bPrevIsAllowedToLog
```

<a id="sym-1360563"></a>

## FVisualLogEntry::SetPassedObjectAllowList

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 83 · function

```
void FVisualLogEntry::SetPassedObjectAllowList(const bool bPassed)
```

AST · строки 83–87

```
85 Записывает в bPassedObjectAllowList значение bPassed
86 Вызывает UpdateAllowedToLog()
```

<a id="sym-1360564"></a>

## FVisualLogEntry::UpdateAllowedToLog

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 89 · function

```
void FVisualLogEntry::UpdateAllowedToLog()
```

AST · строки 89–92

```
91 Записывает в bIsAllowedToLog значение bPassedClassAllowList || bPassedObjectAllowList
```

<a id="sym-1360565"></a>

## FVisualLogEntry::AddEvent

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 94 · function

```
int32 FVisualLogEntry::AddEvent(const FVisualLogEventBase & Event)
```

Возвращает результат Events.Add с аргументами Event. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает Events.Add(Event)
```

<a id="sym-1360566"></a>

## AppendMoveArray

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 100 · function

```
void AppendMoveArray(TArray<T> & DestArray,TArray<T> & SourceArray)
```

AST · строки 100–112

```
102 Если (DestArray.IsEmpty())
105   Записывает в DestArray значение MoveTemp(SourceArray)
107 Иначе
110   Вызывает DestArray.Append(MoveTemp(SourceArray))
```

<a id="sym-1360567"></a>

## FVisualLogEntry::MoveTo

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 114 · function

```
void FVisualLogEntry::MoveTo(FVisualLogEntry & Other)
```

AST · строки 114–129

```
116 Вызывает ensureMsgf(bIsInitialized && Other.bIsInitialized, TEXT("Both entries need to be initialized to move to the other"))
117 Вызывает ensureMsgf(TimeStamp == Other.TimeStamp, TEXT("Can only move similar entries"))
118 Вызывает ensureMsgf(bPassedClassAllowList == Other.bPassedClassAllowList, TEXT("Can only move similar entries"))
119 Вызывает ensureMsgf(bPassedObjectAllowList == Other.bPassedObjectAllowList, TEXT("Can only move similar entries"))
120 Вызывает ensureMsgf(bIsAllowedToLog == Other.bIsAllowedToLog, TEXT("Can only move similar entries"))
122 Вызывает AppendMoveArray(Other.Events, Events)
123 Вызывает AppendMoveArray(Other.LogLines, LogLines)
124 Вызывает AppendMoveArray(Other.Status, Status)
125 Вызывает AppendMoveArray(Other.ElementsToDraw, ElementsToDraw)
126 Вызывает AppendMoveArray(Other.HistogramSamples, HistogramSamples)
127 Вызывает AppendMoveArray(Other.DataBlocks, DataBlocks)
128 Вызывает Reset()
```

<a id="sym-1360568"></a>

## FVisualLogEntry::AddText

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 131 · function

```
void FVisualLogEntry::AddText(const FString & TextLine,const FName & CategoryName,ELogVerbosity::Type Verbosity)
```

AST · строки 131–134

```
133 Вызывает LogLines.Add(FVisualLogLine(CategoryName, Verbosity, TextLine))
```

<a id="sym-1360569"></a>

## FVisualLogEntry::AddElement

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 136 · function

```
void FVisualLogEntry::AddElement(const FVisualLogShapeElement & Element)
```

Передаёт управление ElementsToDraw.Add с аргументами Element. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает ElementsToDraw.Add(Element)
```

<a id="sym-1360570"></a>

## FVisualLogEntry::AddPath

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 141 · function

```
void FVisualLogEntry::AddPath(const TArray<FVector> & Points,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color,const FString & Description,uint16 Thickness)
```

AST · строки 141–148

```
143 Объявляет — FVisualLogShapeElement Element(Description, Color, Thickness, CategoryName);
144 Записывает в Element.Points значение Points
145 Записывает в Element.Type значение EVisualLoggerShapeElement::Path
146 Записывает в Element.Verbosity значение Verbosity
147 Вызывает ElementsToDraw.Add(Element)
```

<a id="sym-1360571"></a>

## FVisualLogEntry::AddLocation

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 150 · function

```
void FVisualLogEntry::AddLocation(const FVector & Point,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color,const FString & Description,uint16 Thickness)
```

AST · строки 150–157

```
152 Объявляет — FVisualLogShapeElement Element(Description, Color, Thickness, CategoryName);
153 Вызывает Element.Points.Add(Point)
154 Записывает в Element.Type значение EVisualLoggerShapeElement::SinglePoint
155 Записывает в Element.Verbosity значение Verbosity
156 Вызывает ElementsToDraw.Add(Element)
```

<a id="sym-1360572"></a>

## FVisualLogEntry::AddSphere

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 159 · function

```
void FVisualLogEntry::AddSphere(const FVector & Center,float Radius,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color,const FString & Description,bool bInUseWires)
```

AST · строки 159–166

```
161 Объявляет — FVisualLogShapeElement Element(Description, Color, Radius, CategoryName);
162 Вызывает Element.Points.Add(Center)
163 Записывает в Element.Type значение bInUseWires ? EVisualLoggerShapeElement::WireSphere : EVisualLoggerShapeElement::Sphere
164 Записывает в Element.Verbosity значение Verbosity
165 Вызывает ElementsToDraw.Add(Element)
```

<a id="sym-1360573"></a>

## FVisualLogEntry::AddSegment

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 168 · function

```
void FVisualLogEntry::AddSegment(const FVector & Start,const FVector & End,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color,const FString & Description,uint16 Thickness)
```

AST · строки 168–177

```
170 Объявляет — FVisualLogShapeElement Element(Description, Color, Thickness, CategoryName);
171 Вызывает Element.Points.Reserve(2)
172 Вызывает Element.Points.Add(Start)
173 Вызывает Element.Points.Add(End)
174 Записывает в Element.Type значение EVisualLoggerShapeElement::Segment
175 Записывает в Element.Verbosity значение Verbosity
176 Вызывает ElementsToDraw.Add(Element)
```

<a id="sym-1360574"></a>

## FVisualLogEntry::AddArrow

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 179 · function

```
void FVisualLogEntry::AddArrow(const FVector & Start,const FVector & End,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color,const FString & Description,const uint16 Mag)
```

AST · строки 179–191

```
181 Объявляет — FVisualLogShapeElement Element(EVisualLoggerShapeElement::Arrow);
182 Записывает в Element.Category значение CategoryName
183 Вызывает Element.SetColor(Color)
184 Записывает в Element.Description значение Description
185 Вызывает Element.Points.Reserve(2)
186 Вызывает Element.Points.Add(Start)
187 Вызывает Element.Points.Add(End)
188 Записывает в Element.Verbosity значение Verbosity
189 Записывает в Element.Mag значение Mag
190 Вызывает ElementsToDraw.Add(Element)
```

<a id="sym-1360575"></a>

## FVisualLogEntry::AddCircle

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 193 · function

```
void FVisualLogEntry::AddCircle(const FVector & Center,const FVector & UpAxis,const float Radius,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color,const FString & Description,const uint16 Thickness,bool bInUseWires)
```

AST · строки 193–207

```
195 Объявляет — FVisualLogShapeElement Element(EVisualLoggerShapeElement::Circle);
196 Записывает в Element.Category значение CategoryName
197 Вызывает Element.SetColor(Color)
198 Записывает в Element.Thickness значение Thickness
199 Записывает в Element.Description значение Description
200 Вызывает Element.Points.Reserve(3)
201 Вызывает Element.Points.Add(Center)
202 Вызывает Element.Points.Add(UpAxis)
203 Вызывает Element.Points.Add(FVector(Radius, 0., 0.))
204 Записывает в Element.Type значение bInUseWires ? EVisualLoggerShapeElement::WireCircle : EVisualLoggerShapeElement::Circle
205 Записывает в Element.Verbosity значение Verbosity
206 Вызывает ElementsToDraw.Add(Element)
```

<a id="sym-1360576"></a>

## FVisualLogEntry::AddBox

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 209 · function

```
void FVisualLogEntry::AddBox(const FBox & Box,const FMatrix & Matrix,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color,const FString & Description,uint16 Thickness,bool bInUseWires)
```

AST · строки 209–219

```
211 Объявляет — FVisualLogShapeElement Element(Description, Color, Thickness, CategoryName);
212 Вызывает Element.Points.Reserve(2)
213 Вызывает Element.Points.Add(Box.Min)
214 Вызывает Element.Points.Add(Box.Max)
215 Записывает в Element.Type значение bInUseWires ? EVisualLoggerShapeElement::WireBox : EVisualLoggerShapeElement::Box
216 Записывает в Element.Verbosity значение Verbosity
217 Записывает в Element.TransformationMatrix значение Matrix
218 Вызывает ElementsToDraw.Add(Element)
```

<a id="sym-1360577"></a>

## FVisualLogEntry::AddBoxes

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 221 · function

```
void FVisualLogEntry::AddBoxes(const TArray<FBox> & Boxes,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color)
```

AST · строки 221–233

```
223 Объявляет — FVisualLogShapeElement& Element = ElementsToDraw[ElementsToDraw.Add(FVisualLogShapeElement(EVisualLoggerShapeElement::Box))];
224 Записывает в Element.Category значение CategoryName
225 Записывает в Element.Verbosity значение Verbosity
226 Вызывает Element.Points.Reserve(2 * Boxes.Num())
227 Перебор — for (const FBox& Box : Boxes)
229   Вызывает Element.Points.Add(Box.Min)
230   Вызывает Element.Points.Add(Box.Max)
232 Записывает в Element.Verbosity значение Verbosity
```

<a id="sym-1360578"></a>

## FVisualLogEntry::AddCone

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 235 · function

```
void FVisualLogEntry::AddCone(const FVector & Origin,const FVector & Direction,float Length,float AngleWidth,float AngleHeight,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color,const FString & Description,uint16 Thickness,bool bInUseWires)
```

AST · строки 235–245

```
237 Объявляет — FVisualLogShapeElement Element(Description, Color, Thickness, CategoryName);
238 Вызывает Element.Points.Reserve(3)
239 Вызывает Element.Points.Add(Origin)
240 Вызывает Element.Points.Add(Direction)
241 Вызывает Element.Points.Add(FVector(Length, AngleWidth, AngleHeight))
242 Записывает в Element.Type значение bInUseWires ? EVisualLoggerShapeElement::WireCone : EVisualLoggerShapeElement::Cone
243 Записывает в Element.Verbosity значение Verbosity
244 Вызывает ElementsToDraw.Add(Element)
```

<a id="sym-1360579"></a>

## FVisualLogEntry::AddCylinder

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 247 · function

```
void FVisualLogEntry::AddCylinder(const FVector & Start,const FVector & End,float Radius,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color,const FString & Description,uint16 Thickness,bool bInUseWires)
```

AST · строки 247–257

```
249 Объявляет — FVisualLogShapeElement Element(Description, Color, Thickness, CategoryName);
250 Вызывает Element.Points.Reserve(3)
251 Вызывает Element.Points.Add(Start)
252 Вызывает Element.Points.Add(End)
253 Вызывает Element.Points.Add(FVector(Radius, Thickness, 0))
254 Записывает в Element.Type значение bInUseWires ? EVisualLoggerShapeElement::WireCylinder : EVisualLoggerShapeElement::Cylinder
255 Записывает в Element.Verbosity значение Verbosity
256 Вызывает ElementsToDraw.Add(Element)
```

<a id="sym-1360580"></a>

## FVisualLogEntry::AddCapsule

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 259 · function

```
void FVisualLogEntry::AddCapsule(const FVector & Base,float HalfHeight,float Radius,const FQuat & Rotation,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color,const FString & Description,bool bInUseWires)
```

AST · строки 259–269

```
261 Объявляет — FVisualLogShapeElement Element(Description, Color, 0, CategoryName);
262 Вызывает Element.Points.Reserve(3)
263 Вызывает Element.Points.Add(Base)
264 Вызывает Element.Points.Add(FVector(HalfHeight, Radius, Rotation.X))
265 Вызывает Element.Points.Add(FVector(Rotation.Y, Rotation.Z, Rotation.W))
266 Записывает в Element.Type значение bInUseWires ? EVisualLoggerShapeElement::WireCapsule : EVisualLoggerShapeElement::Capsule
267 Записывает в Element.Verbosity значение Verbosity
268 Вызывает ElementsToDraw.Add(Element)
```

<a id="sym-1360581"></a>

## FVisualLogEntry::AddPulledConvex

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 271 · function

```
void FVisualLogEntry::AddPulledConvex(const TArray<FVector> & ConvexPoints,FVector::FReal MinZ,FVector::FReal MaxZ,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color,const FString & Description)
```

AST · строки 271–280

```
273 Объявляет — FVisualLogShapeElement Element(Description, Color, 0, CategoryName);
274 Вызывает Element.Points.Reserve(1 + ConvexPoints.Num())
275 Вызывает Element.Points.Add(FVector(MinZ, MaxZ, 0.))
276 Вызывает Element.Points.Append(ConvexPoints)
277 Записывает в Element.Type значение EVisualLoggerShapeElement::NavAreaMesh
278 Записывает в Element.Verbosity значение Verbosity
279 Вызывает ElementsToDraw.Add(Element)
```

<a id="sym-1360582"></a>

## FVisualLogEntry::AddMesh

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 282 · function

```
void FVisualLogEntry::AddMesh(const TArray<FVector> & Vertices,const TArray<int32> & Indices,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color,const FString & Description)
```

AST · строки 282–300

```
284 Объявляет — FVisualLogShapeElement Element(Description, Color, 0, CategoryName);
285 Объявляет — uint32 FacesNum = Indices.Num() / 3;
286 Вызывает Element.Points.Reserve(1 + Vertices.Num() + FacesNum)
287 Вызывает Element.Points.Add(FVector(Vertices.Num(), FacesNum, 0))
288 Вызывает Element.Points.Append(Vertices)
289 Объявляет — TArray<FVector> Faces;
290 Вызывает Faces.Reserve(FacesNum)
291 Цикл — for (int32 i = 0; i < Indices.Num(); i += 3)
293   Вызывает Faces.Add(FVector(Indices[i + 0], Indices[i + 1], Indices[i + 2]))
295 Вызывает Element.Points.Append(Faces)
297 Записывает в Element.Type значение EVisualLoggerShapeElement::Mesh
298 Записывает в Element.Verbosity значение Verbosity
299 Вызывает ElementsToDraw.Add(Element)
```

<a id="sym-1360583"></a>

## FVisualLogEntry::AddConvexElement

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 302 · function

```
void FVisualLogEntry::AddConvexElement(const TArray<FVector> & Points,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color,const FString & Description)
```

AST · строки 302–309

```
304 Объявляет — FVisualLogShapeElement Element(Description, Color, 0, CategoryName);
305 Записывает в Element.Points значение Points
306 Записывает в Element.Verbosity значение Verbosity
307 Записывает в Element.Type значение EVisualLoggerShapeElement::Polygon
308 Вызывает ElementsToDraw.Add(Element)
```

<a id="sym-1360584"></a>

## FVisualLogEntry::AddHistogramData

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 311 · function

```
void FVisualLogEntry::AddHistogramData(const FVector2D & DataSample,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FName & GraphName,const FName & DataName)
```

AST · строки 311–321

```
313 Объявляет — FVisualLogHistogramSample Sample;
314 Записывает в Sample.Category значение CategoryName
315 Записывает в Sample.GraphName значение GraphName
316 Записывает в Sample.DataName значение DataName
317 Записывает в Sample.SampleValue значение DataSample
318 Записывает в Sample.Verbosity значение Verbosity
320 Вызывает HistogramSamples.Add(Sample)
```

<a id="sym-1360585"></a>

## FVisualLogEntry::AddCoordinateSystem

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 323 · function

```
void FVisualLogEntry::AddCoordinateSystem(const FVector & AxisLoc,const FRotator & AxisRot,const float Scale,const FName & CategoryName,ELogVerbosity::Type Verbosity,const FColor & Color,const FString & Description,uint16 Thickness)
```

AST · строки 323–334

```
325 Объявляет — FVisualLogShapeElement Element(Description, Color, Thickness, CategoryName);
326 Записывает в Element.Type значение EVisualLoggerShapeElement::CoordinateSystem
327 Записывает в Element.Verbosity значение Verbosity
328 Вызывает Element.Points.Reserve(3)
329 Вызывает Element.Points.Add(AxisLoc)
330 Вызывает Element.Points.Add(AxisRot.Vector())
331 Вызывает Element.Points.Add(FVector(Scale, 0., 0.))
333 Вызывает ElementsToDraw.Add(Element)
```

<a id="sym-1360586"></a>

## FVisualLogEntry::AddDataBlock

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 336 · function

```
FVisualLogDataBlock & FVisualLogEntry::AddDataBlock(const FString & TagName,const TArray<uint8> & BlobDataArray,const FName & CategoryName,ELogVerbosity::Type Verbosity)
```

Границы Ctags · строки 336–346

```
338 Объявляет — FVisualLogDataBlock DataBlock;
339 Записывает в DataBlock.Category значение CategoryName
340 Записывает в DataBlock.TagName значение *TagName
341 Записывает в DataBlock.Data значение BlobDataArray
342 Записывает в DataBlock.Verbosity значение Verbosity
344 Объявляет — const int32 Index = DataBlocks.Add(DataBlock);
345 Возвращает DataBlocks[Index]
```

<a id="sym-1360587"></a>

## operator <<

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 349 · function

```
FArchive & operator <<(FArchive & Ar,FVisualLogDataBlock & Data)
```

Границы Ctags · строки 349–362

```
355 Вызывает FVisualLoggerHelpers::Serialize(Ar, Data.TagName)
356 Вызывает FVisualLoggerHelpers::Serialize(Ar, Data.Category)
357 Операция — Ar << Data.Verbosity
358 Операция — Ar << Data.Data
359 Операция — Ar << Data.UniqueId
361 Возвращает Ar
```

<a id="sym-1360588"></a>

## operator <<

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 364 · function

```
FArchive & operator <<(FArchive & Ar,FVisualLogHistogramSample & Sample)
```

Границы Ctags · строки 364–389

```
370 Вызывает FVisualLoggerHelpers::Serialize(Ar, Sample.Category)
371 Вызывает FVisualLoggerHelpers::Serialize(Ar, Sample.GraphName)
372 Вызывает FVisualLoggerHelpers::Serialize(Ar, Sample.DataName)
373 Операция — Ar << Sample.Verbosity
375 Если (Ar.CustomVer(EVisualLoggerVersion::GUID) >= EVisualLoggerVersion::LargeWorldCoordinatesAndLocationValidityFlag)
377   Операция — Ar << Sample.SampleValue
379 Иначе
381   Объявляет — FVector2f SampleValueFlt;
382   Операция — Ar << SampleValueFlt
383   Записывает в Sample.SampleValue значение FVector2D(SampleValueFlt)
386 Операция — Ar << Sample.UniqueId
388 Возвращает Ar
```

<a id="sym-1360589"></a>

## operator <<

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 391 · function

```
FArchive & operator <<(FArchive & Ar,EVisualLoggerShapeElement & Shape)
```

Границы Ctags · строки 391–406

```
397 Объявляет — uint8 ShapeAsInt = (uint8)Shape;
398 Операция — Ar << ShapeAsInt
400 Если (Ar.IsLoading())
402   Записывает в Shape значение (EVisualLoggerShapeElement)ShapeAsInt
405 Возвращает Ar
```

<a id="sym-1360590"></a>

## operator <<

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 408 · function

```
FArchive & operator <<(FArchive & Ar,FVisualLogShapeElement & Element)
```

Границы Ctags · строки 408–456

```
414 Вызывает FVisualLoggerHelpers::Serialize(Ar, Element.Category)
415 Операция — Ar << Element.Description
416 Операция — Ar << Element.Verbosity
417 Объявляет — const int32 VLogsVer = Ar.CustomVer(EVisualLoggerVersion::GUID);
419 Объявляет — const bool bUseLargeWorldCoordinates = (VLogsVer >= EVisualLoggerVersion::LargeWorldCoordinatesAndLocationValidityFlag);
421 Если (VLogsVer >= EVisualLoggerVersion::TransformationForShapes)
423   Если (bUseLargeWorldCoordinates)
425     Операция — Ar << Element.TransformationMatrix
427   Иначе
429     Объявляет — FMatrix44f TransformationMatrixFlt;
430     Операция — Ar << TransformationMatrixFlt
431     Записывает в Element.TransformationMatrix значение FMatrix(TransformationMatrixFlt)
435 Если (bUseLargeWorldCoordinates)
437   Операция — Ar << Element.Points
439 Иначе
441   Объявляет — TArray<FVector3f> FltPoints;
442   Операция — Ar << FltPoints
443   Вызывает Element.Points.Reserve(FltPoints.Num())
444   Перебор — for (FVector3f Point : FltPoints)
446     Вызывает Element.Points.Emplace(Point)
450 Операция — Ar << Element.UniqueId
451 Операция — Ar << Element.Type
452 Операция — Ar << Element.Color
453 Операция — Ar << Element.Thickness
455 Возвращает Ar
```

<a id="sym-1360591"></a>

## operator <<

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 458 · function

```
FArchive & operator <<(FArchive & Ar,FVisualLogEvent & Event)
```

Границы Ctags · строки 458–495

```
464 Операция — Ar << Event.Name
465 Операция — Ar << Event.UserFriendlyDesc
466 Операция — Ar << Event.Verbosity
468 Объявляет — int32 NumberOfTags = Event.EventTags.Num();
469 Операция — Ar << NumberOfTags
470 Если (Ar.IsLoading())
472   Цикл — for (int32 Index = 0; Index < NumberOfTags; ++Index)
474     Объявляет — FName Key = NAME_None;
475     Объявляет — int32 Value = 0;
476     Вызывает FVisualLoggerHelpers::Serialize(Ar, Key)
477     Операция — Ar << Value
478     Вызывает Event.EventTags.Add(Key, Value)
481 Иначе
483   Перебор — for (auto& CurrentTag : Event.EventTags)
485     Вызывает FVisualLoggerHelpers::Serialize(Ar, CurrentTag.Key)
486     Операция — Ar << CurrentTag.Value
490 Операция — Ar << Event.Counter
491 Операция — Ar << Event.UserData
492 Вызывает FVisualLoggerHelpers::Serialize(Ar, Event.TagName)
494 Возвращает Ar
```

<a id="sym-1360592"></a>

## operator <<

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 497 · function

```
FArchive & operator <<(FArchive & Ar,FVisualLogLine & LogLine)
```

Границы Ctags · строки 497–519

```
503 Объявляет — const int32 VLogsStreamObjectVer = Ar.CustomVer(FUE5MainStreamObjectVersion::GUID);
505 Вызывает FVisualLoggerHelpers::Serialize(Ar, LogLine.Category)
506 Вызывает FVisualLoggerHelpers::Serialize(Ar, LogLine.TagName)
507 Операция — Ar << LogLine.Verbosity
508 Операция — Ar << LogLine.UniqueId
509 Операция — Ar << LogLine.UserData
511 Если (VLogsStreamObjectVer > FUE5MainStreamObjectVersion::VisualLoggerAddedSeparateWorldTime)
513   Операция — Ar << LogLine.Color
514   Операция — Ar << LogLine.bMonospace
517 Операция — Ar << LogLine.Line
518 Возвращает Ar
```

<a id="sym-1360593"></a>

## operator <<

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 521 · function

```
FArchive & operator <<(FArchive & Ar,FVisualLogStatusCategory & Status)
```

Границы Ctags · строки 521–553

```
527 Операция — Ar << Status.Category
528 Операция — Ar << Status.Data
530 Объявляет — const int32 VLogsVer = Ar.CustomVer(EVisualLoggerVersion::GUID);
531 Если (VLogsVer >= EVisualLoggerVersion::StatusCategoryWithChildren)
533   Объявляет — int32 NumChildren = Status.Children.Num();
534   Операция — Ar << NumChildren
535   Если (Ar.IsLoading())
537     Цикл — for (int32 Index = 0; Index < NumChildren; ++Index)
539       Объявляет — FVisualLogStatusCategory CurrentChild;
540       Операция — Ar << CurrentChild
541       Вызывает Status.Children.Add(CurrentChild)
544   Иначе
546     Перебор — for (auto& CurrentChild : Status.Children)
548       Операция — Ar << CurrentChild
552 Возвращает Ar
```

<a id="sym-1360594"></a>

## operator <<

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 555 · function

```
FArchive & operator <<(FArchive & Ar,FVisualLogEntry & LogEntry)
```

Границы Ctags · строки 555–611

```
561 Объявляет — const int32 VLogsOldVer = Ar.CustomVer(EVisualLoggerVersion::GUID);
562 Объявляет — const int32 VLogsStreamObjectVer = Ar.CustomVer(FUE5MainStreamObjectVersion::GUID);
564 Если (VLogsStreamObjectVer >= FUE5MainStreamObjectVersion::VisualLoggerTimeStampAsDouble)
566   Операция — Ar << LogEntry.TimeStamp
568 Иначе
570   Объявляет — float TimeStampFlt = static_cast<float>(LogEntry.TimeStamp);
571   Операция — Ar << TimeStampFlt
572   Записывает в LogEntry.TimeStamp значение TimeStampFlt
575 Если (VLogsStreamObjectVer < FUE5MainStreamObjectVersion::VisualLoggerAddedSeparateWorldTime)
577   Записывает в LogEntry.WorldTimeStamp значение LogEntry.TimeStamp
579 Иначе
581   Операция — Ar << LogEntry.WorldTimeStamp
584 Если (VLogsOldVer >= EVisualLoggerVersion::LargeWorldCoordinatesAndLocationValidityFlag)
586   Операция — Ar << LogEntry.Location
588   Объявляет — uint8 bTempIsLocationValid = (LogEntry.bIsLocationValid != 0);
589   Вызывает Ar.SerializeBits(&bTempIsLocationValid, 1)
590   Записывает в LogEntry.bIsLocationValid значение bTempIsLocationValid != 0
592 Иначе
594   Объявляет — FVector3f LocationFlt(LogEntry.Location);
595   Операция — Ar << LocationFlt
596   Записывает в LogEntry.Location значение FVector(LocationFlt)
599 Операция — Ar << LogEntry.LogLines
600 Операция — Ar << LogEntry.Status
601 Операция — Ar << LogEntry.Events
602 Операция — Ar << LogEntry.ElementsToDraw
603 Операция — Ar << LogEntry.DataBlocks
605 Если (VLogsOldVer > EVisualLoggerVersion::Initial)
607   Операция — Ar << LogEntry.HistogramSamples
610 Возвращает Ar
```

<a id="sym-1360595"></a>

## operator <<

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 613 · function

```
FArchive & operator <<(FArchive & Ar,FVisualLogDevice::FVisualLogEntryItem & FrameCacheItem)
```

Границы Ctags · строки 613–641

```
619 Объявляет — const int32 VLogsVer = Ar.CustomVer(EVisualLoggerVersion::GUID);
620 Объявляет — const int32 FortniteMainLogsVer = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
622 Вызывает FVisualLoggerHelpers::Serialize(Ar, FrameCacheItem.OwnerName)
623 Если (FortniteMainLogsVer >= FFortniteMainBranchObjectVersion::VisualLoggerSupportDisplayName)
625   Вызывает FVisualLoggerHelpers::Serialize(Ar, FrameCacheItem.OwnerDisplayName)
627 Иначе
627   Если (Ar.IsLoading())
630     Записывает в FrameCacheItem.OwnerDisplayName значение FrameCacheItem.OwnerName
633 Если (VLogsVer >= EVisualLoggerVersion::AddedOwnerClassName)
635   Вызывает FVisualLoggerHelpers::Serialize(Ar, FrameCacheItem.OwnerClassName)
638 Операция — Ar << FrameCacheItem.Entry
640 Возвращает Ar
```

<a id="sym-1360596"></a>

## FVisualLoggerHelpers::Serialize

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 643 · function

```
FArchive & FVisualLoggerHelpers::Serialize(FArchive & Ar,FName & Name)
```

Границы Ctags · строки 643–658

```
646 Если (Ar.IsLoading())
648   Объявляет — FString StringName;
649   Операция — Ar << StringName
650   Записывает в Name значение FName(*StringName)
652 Иначе
654   Объявляет — FString StringName = Name.ToString();
655   Операция — Ar << StringName
657 Возвращает Ar
```

<a id="sym-1360597"></a>

## FVisualLoggerHelpers::GenerateTemporaryFilename

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 661 · function

```
FString FVisualLoggerHelpers::GenerateTemporaryFilename(const FString & FileExt)
```

AST · строки 661–664

```
663 Возвращает FString::Printf(TEXT("VTEMP_%s.%s"), *FDateTime::Now().ToString(), *FileExt)
```

<a id="sym-1360598"></a>

## FVisualLoggerHelpers::GenerateFilename

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 666 · function

```
FString FVisualLoggerHelpers::GenerateFilename(const FString & TempFileName,const FString & Prefix,double StartRecordingTime,double EndTimeStamp)
```

AST с фрагментами · строки 666–671

```
668 Объявляет — const FString FullFilename = FString::Printf(TEXT("%s_%s"), *Prefix, *TempFileName);
669 Объявляет — const FString TimeFrameString = FString::Printf(TEXT("%" INT64_FMT "-%" INT64_FMT "_"), FMath::TruncToInt(StartRecordingTime), FMath::TruncToInt(EndTimeStamp));
670 Возвращает FullFilename.Replace(TEXT("VTEMP_"), *TimeFrameString, ESearchCase::CaseSensitive)
```

<a id="sym-1360599"></a>

## FVisualLoggerHelpers::Serialize

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 677 · function

```
FArchive & FVisualLoggerHelpers::Serialize(FArchive & Ar,TArray<FVisualLogDevice::FVisualLogEntryItem> & RecordedLogs)
```

Границы Ctags · строки 677–743

```
684 Вызывает Ar.UsingCustomVersion(EVisualLoggerVersion::GUID)
685 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
686 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
688 Если (Ar.IsLoading())
690   Объявляет — TArray<FVisualLogDevice::FVisualLogEntryItem> CurrentFrame;
691   Цикл с условием — while (Ar.AtEnd() == false)
693     Объявляет — int32 FrameTag = VISUAL_LOGGER_MAGIC_NUMBER_LATEST;
694     Операция — Ar << FrameTag
695     Если (FrameTag != DEPRECATED_VISUAL_LOGGER_MAGIC_NUMBER && FrameTag != VISUAL_LOGGER_MAGIC_NUMBER_OLD_CUSTOM_VERSION && FrameTag != VISUAL_LOGGER_MAGIC_NUMBER_CUSTOM_VERSION_CONTAINER)
697       Выходит из ближайшего цикла или switch — break;
700     Если (FrameTag == VISUAL_LOGGER_MAGIC_NUMBER_CUSTOM_VERSION_CONTAINER)
702       Объявляет — FCustomVersionContainer CustomVersions;
703       Вызывает CustomVersions.Serialize(Ar)
704       Вызывает Ar.SetCustomVersions(CustomVersions)
706     Иначе
709       Вызывает Ar.SetCustomVersion(FUE5MainStreamObjectVersion::GUID, FUE5MainStreamObjectVersion::BeforeCustomVersionWasAdded, TEXT("VisualLogger"))
710       Вызывает Ar.SetCustomVersion(FFortniteMainBranchObjectVersion::GUID, FFortniteMainBranchObjectVersion::BeforeCustomVersionWasAdded, TEXT("VisualLogger"))
712       Если (FrameTag == VISUAL_LOGGER_MAGIC_NUMBER_OLD_CUSTOM_VERSION)
714         Объявляет — int32 ArchiveOldVer = -1;
715         Операция — Ar << ArchiveOldVer
716         Вызывает check(ArchiveOldVer >= 0)
718         Вызывает Ar.SetCustomVersion(EVisualLoggerVersion::GUID, ArchiveOldVer, TEXT("VisualLogger"))
720       Иначе
722         Вызывает Ar.SetCustomVersion(EVisualLoggerVersion::GUID, EVisualLoggerVersion::Initial, TEXT("VisualLogger"))
726     Операция — Ar << CurrentFrame
727     Вызывает RecordedLogs.Append(CurrentFrame)
728     Вызывает CurrentFrame.Reset()
731 Иначе
733   Объявляет — int32 FrameTag = VISUAL_LOGGER_MAGIC_NUMBER_LATEST;
734   Операция — Ar << FrameTag
736   Объявляет — FCustomVersionContainer CustomVersions = Ar.GetCustomVersions();
737   Вызывает CustomVersions.Serialize(Ar)
739   Операция — Ar << RecordedLogs
742 Возвращает Ar
```

<a id="sym-1360600"></a>

## FVisualLoggerHelpers::GetCategories

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 747 · function

```
void FVisualLoggerHelpers::GetCategories(const FVisualLogEntry & EntryItem,TArray<FVisualLoggerCategoryVerbosityPair> & OutCategories)
```

AST · строки 747–773

```
749 Перебор — for (const auto& Element : EntryItem.Events)
751   Вызывает OutCategories.AddUnique(FVisualLoggerCategoryVerbosityPair(*Element.Name, Element.Verbosity))
754 Перебор — for (const auto& Element : EntryItem.LogLines)
756   Вызывает OutCategories.AddUnique(FVisualLoggerCategoryVerbosityPair(Element.Category, Element.Verbosity))
759 Перебор — for (const auto& Element : EntryItem.ElementsToDraw)
761   Вызывает OutCategories.AddUnique(FVisualLoggerCategoryVerbosityPair(Element.Category, Element.Verbosity))
764 Перебор — for (const auto& Element : EntryItem.HistogramSamples)
766   Вызывает OutCategories.AddUnique(FVisualLoggerCategoryVerbosityPair(Element.Category, Element.Verbosity))
769 Перебор — for (const auto& Element : EntryItem.DataBlocks)
771   Вызывает OutCategories.AddUnique(FVisualLoggerCategoryVerbosityPair(Element.Category, Element.Verbosity))
```

<a id="sym-1360601"></a>

## FVisualLoggerHelpers::GetHistogramCategories

Source/Runtime/Engine/Private/VisualLogger/VisualLoggerTypes.cpp, строка 775 · function

```
void FVisualLoggerHelpers::GetHistogramCategories(const FVisualLogEntry & EntryItem,TMap<FString,TArray<FString>> & OutCategories)
```

AST · строки 775–785

```
777 Перебор — for (const auto& CurrentSample : EntryItem.HistogramSamples)
779   Объявляет — auto& DataNames = OutCategories.FindOrAdd(CurrentSample.GraphName.ToString());
780   Если (DataNames.Find(CurrentSample.DataName.ToString()) == INDEX_NONE)
782     Вызывает DataNames.AddUnique(CurrentSample.DataName.ToString())
```

<a id="sym-1360602"></a>

## UVoiceChannel::CleanUp

Source/Runtime/Engine/Private/VoiceChannel.cpp, строка 16 · function

```
bool UVoiceChannel::CleanUp(const bool bForDestroy,EChannelCloseReason CloseReason)
```

AST · строки 16–22

```
19 Вызывает VoicePackets.Empty()
21 Возвращает Super::CleanUp( bForDestroy, CloseReason )
```

<a id="sym-1360603"></a>

## UVoiceChannel::ReceivedBunch

Source/Runtime/Engine/Private/VoiceChannel.cpp, строка 29 · function

```
void UVoiceChannel::ReceivedBunch(FInBunch & Bunch)
```

AST · строки 29–58

```
31 Если (Connection->Driver && Connection->Driver->World)
33   Цикл с условием — while (!Bunch.AtEnd())
36     Объявляет — TSharedPtr<FVoicePacket> VoicePacket = UOnlineEngineInterface::Get()->SerializeRemotePacket(Connection->Driver->World, Connection, Bunch);
37     Если (VoicePacket.IsValid())
39       Если (Connection->Driver->ServerConnection == NULL)
42         Вызывает Connection->Driver->ReplicateVoicePacket(VoicePacket, Connection)
44       Ветка препроцессора — #if STATS
46         Операция — Connection->Driver->VoicePacketsRecv++
47         Обновляет Connection->Driver->VoiceBytesRecv операцией += с VoicePacket->GetBufferSize()
50     Иначе
53       Вызывает Bunch.SetError()
54       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1360604"></a>

## UVoiceChannel::Tick

Source/Runtime/Engine/Private/VoiceChannel.cpp, строка 63 · function

```
void UVoiceChannel::Tick()
```

AST · строки 63–137

```
65 Объявляет — const bool bHandshakeCompleted = Connection->PlayerController && Connection->PlayerController->MuteList.bHasVoiceHandshakeCompleted;
68 Если (bHandshakeCompleted)
71   Объявляет — int32 Index;
72   Цикл — for (Index = 0; Index < VoicePackets.Num(); Index++)
74     Если (!Connection->IsNetReady())
77       Вызывает UE_LOGF(LogNet, Warning, "Network saturated")
78       Выходит из ближайшего цикла или switch — break;
81     Объявляет — FOutBunch Bunch(this, 0);
83     Объявляет — TSharedPtr<FVoicePacket> Packet = VoicePackets[Index];
86     Записывает в Bunch.bReliable значение OpenAcked == false || Packet->IsReliable()
89     Вызывает Packet->Serialize(Bunch)
91     Ветка препроцессора — #if STATS
93       Операция — Connection->Driver->VoicePacketsSent++
94       Обновляет Connection->Driver->VoiceBytesSent операцией += с Packet->GetBufferSize()
97     Если (Bunch.IsError() == false)
100       Вызывает SendBunch(&Bunch, 1)
102     Иначе
105       Вызывает UE_LOGF(LogNet, Warning, "Bunch error")
106       Выходит из ближайшего цикла или switch — break;
110   Если (Index >= VoicePackets.Num())
113     Вызывает VoicePackets.Empty()
115   Иначе
115     Если (Index > 0)
118       Вызывает VoicePackets.RemoveAt(0,Index)
124 Объявляет — int32 PacketLoss = 0;
125 Цикл — for (int32 i = VoicePackets.Num() - 1; i >= 0; i--)
127   Если (!VoicePackets[i]->IsReliable())
129     Вызывает VoicePackets.RemoveAt(i,EAllowShrinking::No)
130     Операция — PacketLoss++
133 Если (bHandshakeCompleted && PacketLoss > 0)
135   Вызывает UE_LOGF(LogNet, Log, "Dropped %d packets due to congestion in the voicechannel", PacketLoss)
```

<a id="sym-1360605"></a>

## UVoiceChannel::AddVoicePacket

Source/Runtime/Engine/Private/VoiceChannel.cpp, строка 144 · function

```
void UVoiceChannel::AddVoicePacket(TSharedPtr<FVoicePacket> VoicePacket)
```

AST · строки 144–156

```
146 Если (VoicePacket.IsValid())
148   Вызывает VoicePackets.Add(VoicePacket)
150   Вызывает UE_LOGF(LogNet, VeryVerbose, "AddVoicePacket: %ls [%ls] to=%ls from=%ls", *Connection->PlayerId.ToDebugString(), *Connection->Driver->GetDescription(), *Connection->LowLevelDescribe(), *VoicePacket->GetSender()->ToDebugString())
```

<a id="sym-1360606"></a>

## UVOIPStatics::GetVoiceSampleRate

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 83 · function

```
int32 UVOIPStatics::GetVoiceSampleRate()
```

AST · строки 83–121

```
85 Ветка препроцессора — #if PLATFORM_UNIX
86   Возвращает PLATFORM_LINUX ? 16000 : 48000
87   Ветка препроцессора — #elif USE_DEFAULT_VOICE_SAMPLE_RATE
88     Возвращает (int32) 16000
89     Ветка препроцессора — #else
90       Объявляет — static bool bRetrievedSampleRate = false;
91       Объявляет — static int32 SampleRate = 0;
93       Если (bRetrievedSampleRate)
95         Возвращает SampleRate
98       Объявляет — static FString DesiredSampleRateStr;
100       Если (GConfig->GetString(TEXT("/Script/Engine.AudioSettings"), TEXT("VoiPSampleRate"), DesiredSampleRateStr, GEngineIni))
102         Если (DesiredSampleRateStr.Equals(TEXT("Low16000Hz")))
104           Записывает в SampleRate значение (int32)EVoiceSampleRate::Low16000Hz
106         Иначе
106           Если (DesiredSampleRateStr.Equals(TEXT("Normal24000Hz")))
108             Записывает в SampleRate значение (int32)EVoiceSampleRate::Normal24000Hz
111         Если (SampleRate > 0)
113           Записывает в bRetrievedSampleRate значение true
114           Возвращает SampleRate
119       Возвращает SampleRate = (int32) EVoiceSampleRate::Low16000Hz
```

<a id="sym-1360607"></a>

## UVOIPStatics::GetVoiceNumChannels

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 123 · function

```
int32 UVOIPStatics::GetVoiceNumChannels()
```

AST · строки 123–126

```
125 Возвращает FMath::Clamp<int32>(NumVoiceChannelsCvar, 1, 2)
```

<a id="sym-1360608"></a>

## UVOIPStatics::GetMaxVoiceDataSize

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 128 · function

```
uint32 UVOIPStatics::GetMaxVoiceDataSize()
```

AST · строки 128–149

```
130 Объявляет — int32 SampleRate = GetVoiceSampleRate();
133 Выбор ветви — switch (SampleRate)
135   Ветка 24000
137     Возвращает 14 * 1024 * GetVoiceNumChannels()
139   Ветка 48000
141     Возвращает 32 * 1024 * GetVoiceNumChannels()
143   Ветка default
144   Ветка 16000
146     Возвращает 8 * 1024 * GetVoiceNumChannels()
```

<a id="sym-1360609"></a>

## UVOIPStatics::GetMaxUncompressedVoiceDataSizePerChannel

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 151 · function

```
uint32 UVOIPStatics::GetMaxUncompressedVoiceDataSizePerChannel()
```

AST · строки 151–158

```
157 Возвращает GetVoiceSampleRate() * sizeof(uint16) * GetVoiceNumChannels() + 1024 * GetVoiceNumChannels()
```

<a id="sym-1360610"></a>

## UVOIPStatics::GetMaxCompressedVoiceDataSize

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 160 · function

```
uint32 UVOIPStatics::GetMaxCompressedVoiceDataSize()
```

AST · строки 160–181

```
162 Объявляет — int32 SampleRate = GetVoiceSampleRate();
165 Выбор ветви — switch (SampleRate)
167   Ветка 24000
169     Возвращает 2 * 1024 * GetVoiceNumChannels()
171   Ветка 48000
173     Возвращает 4 * 1024 * GetVoiceNumChannels()
175   Ветка default
176   Ветка 16000
178     Возвращает 1 * 1024 * GetVoiceNumChannels()
```

<a id="sym-1360611"></a>

## UVOIPStatics::GetRemoteTalkerTimeoutDuration

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 183 · function

```
float UVOIPStatics::GetRemoteTalkerTimeoutDuration()
```

AST · строки 183–186

```
185 Возвращает 1.0f
```

<a id="sym-1360612"></a>

## UVOIPStatics::GetAudioEncodingHint

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 188 · function

```
EAudioEncodeHint UVOIPStatics::GetAudioEncodingHint()
```

AST · строки 188–192

```
191 Возвращает EAudioEncodeHint::VoiceEncode_Voice
```

<a id="sym-1360613"></a>

## UVOIPStatics::GetBufferingDelay

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 194 · function

```
float UVOIPStatics::GetBufferingDelay()
```

AST · строки 194–197

```
196 Возвращает JitterBufferDelayCvar
```

<a id="sym-1360614"></a>

## UVOIPStatics::GetVoiceNoiseGateLevel

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 199 · function

```
float UVOIPStatics::GetVoiceNoiseGateLevel()
```

AST · строки 199–202

```
201 Возвращает MicNoiseGateThresholdCvar
```

<a id="sym-1360615"></a>

## UVOIPStatics::GetNumBufferedPackets

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 204 · function

```
int32 UVOIPStatics::GetNumBufferedPackets()
```

AST · строки 204–210

```
208 Объявляет — static int32 NumBufferedPackets = (GetBufferingDelay() * GetVoiceSampleRate()) / (GetMaxVoiceDataSize() / sizeof(float)) + MicSilenceDetectionConfig::PacketBufferSlack;
209 Возвращает NumBufferedPackets
```

<a id="sym-1360616"></a>

## UVOIPStatics::GetPlayerStateFromUniqueNetId

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 212 · function

```
APlayerState * UVOIPStatics::GetPlayerStateFromUniqueNetId(UWorld * InWorld,const FUniqueNetIdWrapper & InPlayerId)
```

AST · строки 212–221

```
214 Объявляет — AGameStateBase* InBase = InWorld->GetGameState();
215 Если (InBase)
217   Возвращает InBase->GetPlayerStateFromUniqueNetId(InPlayerId)
220 Возвращает nullptr
```

<a id="sym-1360617"></a>

## UVOIPStatics::SetMicThreshold

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 223 · function

```
void UVOIPStatics::SetMicThreshold(float InThreshold)
```

AST · строки 223–228

```
225 Объявляет — static IConsoleVariable* SilenceDetectionCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("voice.SilenceDetectionThreshold"));
226 Вызывает check(SilenceDetectionCVar)
227 Вызывает SilenceDetectionCVar->Set(InThreshold, ECVF_SetByGameSetting)
```

<a id="sym-1360618"></a>

## UVOIPStatics::SetVOIPTalkerForPlayer

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 230 · function

```
void UVOIPStatics::SetVOIPTalkerForPlayer(const FUniqueNetIdWrapper & InPlayerId,UVOIPTalker * InTalker)
```

AST · строки 230–234

```
232 Вызывает VoiceTalkerMap.FindOrAdd(InPlayerId)
233 Записывает в VoiceTalkerMap[InPlayerId] значение InTalker
```

<a id="sym-1360619"></a>

## UVOIPStatics::GetVOIPTalkerForPlayer

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 236 · function

```
UVOIPTalker * UVOIPStatics::GetVOIPTalkerForPlayer(const FUniqueNetIdWrapper & InUniqueId,FVoiceSettings & OutSettings,UWorld * InWorld,APlayerState ** OutPlayerState)
```

AST · строки 236–256

```
238 Объявляет — UVOIPTalker** FoundTalker = nullptr;
240 Если (InWorld != nullptr && OutPlayerState != nullptr)
242   Записывает в *OutPlayerState значение GetPlayerStateFromUniqueNetId(InWorld, InUniqueId)
245 Записывает в FoundTalker значение VoiceTalkerMap.Find(InUniqueId)
247 Если (FoundTalker != nullptr)
249   Записывает в OutSettings значение (*FoundTalker)->Settings
250   Возвращает *FoundTalker
252 Иначе
254   Возвращает nullptr
```

<a id="sym-1360620"></a>

## UVOIPStatics::GetVOIPTalkerForPlayer

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 258 · function

```
UVOIPTalker * UVOIPStatics::GetVOIPTalkerForPlayer(const FUniqueNetIdWrapper & InPlayerId)
```

AST · строки 258–270

```
260 Объявляет — UVOIPTalker** FoundTalker = VoiceTalkerMap.Find(InPlayerId);
262 Если (FoundTalker)
264   Возвращает *FoundTalker
266 Иначе
268   Возвращает nullptr
```

<a id="sym-1360621"></a>

## UVOIPStatics::IsVOIPTalkerStillAlive

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 272 · function

```
bool UVOIPStatics::IsVOIPTalkerStillAlive(UVOIPTalker * InTalker)
```

AST · строки 272–283

```
274 Перебор — for (auto& TalkerElement : VoiceTalkerMap)
276   Если (TalkerElement.Value == InTalker)
278     Возвращает true
282 Возвращает false
```

<a id="sym-1360622"></a>

## UVOIPStatics::ResetPlayerVoiceTalker

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 285 · function

```
void UVOIPStatics::ResetPlayerVoiceTalker(APlayerState * InPlayerState)
```

AST · строки 285–291

```
287 Если (InPlayerState && InPlayerState->GetUniqueId().IsValid())
289   Вызывает VoiceTalkerMap.Remove(InPlayerState->GetUniqueId())
```

<a id="sym-1360623"></a>

## UVOIPStatics::ResetPlayerVoiceTalker

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 293 · function

```
void UVOIPStatics::ResetPlayerVoiceTalker(const FUniqueNetIdWrapper & InPlayerId)
```

Передаёт управление VoiceTalkerMap.Remove с аргументами InPlayerId. Сам вызов записан как отдельная инструкция.

AST · строки 293–296

```
295 Вызывает VoiceTalkerMap.Remove(InPlayerId)
```

<a id="sym-1360624"></a>

## UVOIPStatics::ClearAllSettings

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 298 · function

```
void UVOIPStatics::ClearAllSettings()
```

Передаёт управление VoiceTalkerMap.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает VoiceTalkerMap.Empty()
```

<a id="sym-1360625"></a>

## UVOIPTalker::UVOIPTalker

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 303 · function

```
UVOIPTalker::UVOIPTalker(const FObjectInitializer & ObjectInitializer)
```

AST · строки 303–308

```
304 Инициализирует — : PlayerId() , CachedVolumeLevel(0.0f) , bIsRegistered(false)
307 Пустое тело функции.
```

<a id="sym-1360626"></a>

## UVOIPTalker::~UVOIPTalker

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 310 · function

```
UVOIPTalker::~UVOIPTalker()
```

AST · строки 310–316

```
312 Если (bIsRegistered)
314   Вызывает UnregisterFromVoiceTalkerMap()
```

<a id="sym-1360627"></a>

## UVOIPTalker::CreateTalkerForPlayer

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 318 · function

```
UVOIPTalker * UVOIPTalker::CreateTalkerForPlayer(APlayerState * OwningState)
```

AST · строки 318–327

```
320 Объявляет — UVOIPTalker* NewTalker = NewObject<UVOIPTalker>();
321 Если (NewTalker != nullptr)
323   Вызывает NewTalker->RegisterWithPlayerState(OwningState)
326 Возвращает NewTalker
```

<a id="sym-1360628"></a>

## UVOIPTalker::RegisterWithPlayerState

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 329 · function

```
void UVOIPTalker::RegisterWithPlayerState(APlayerState * OwningState)
```

AST · строки 329–343

```
331 Вызывает checkf(OwningState != nullptr, TEXT("RegisterWithPlayerState called with null pointer to OwningState"))
332 Если (bIsRegistered)
334   Вызывает UnregisterFromVoiceTalkerMap()
337 Если (OwningState->GetUniqueId().IsValid())
339   Вызывает UVOIPStatics::SetVOIPTalkerForPlayer(OwningState->GetUniqueId(), this)
340   Записывает в PlayerId значение OwningState->GetUniqueId()
341   Записывает в bIsRegistered значение true
```

<a id="sym-1360629"></a>

## UVOIPTalker::OnAudioComponentEnvelopeValue

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 345 · function

```
void UVOIPTalker::OnAudioComponentEnvelopeValue(const UAudioComponent * InAudioComponent,const float EnvelopeValue)
```

Выполняет присваивание CachedVolumeLevel из EnvelopeValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 345–348

```
347 Записывает в CachedVolumeLevel значение EnvelopeValue
```

<a id="sym-1360630"></a>

## UVOIPTalker::OnComponentDestroyed

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 350 · function

```
void UVOIPTalker::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 350–356

```
352 Если (bIsRegistered)
354   Вызывает UnregisterFromVoiceTalkerMap()
```

<a id="sym-1360631"></a>

## UVOIPTalker::GetVoiceLevel

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 358 · function

```
float UVOIPTalker::GetVoiceLevel()
```

AST · строки 358–361

```
360 Возвращает CachedVolumeLevel
```

<a id="sym-1360632"></a>

## UVOIPTalker::BPOnTalkingBegin_Implementation

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 363 · function

```
void UVOIPTalker::BPOnTalkingBegin_Implementation(UAudioComponent * AudioComponent)
```

AST · строки 363–366

```
364 Пустое тело функции.
```

<a id="sym-1360633"></a>

## UVOIPTalker::BPOnTalkingEnd_Implementation

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 368 · function

```
void UVOIPTalker::BPOnTalkingEnd_Implementation()
```

AST · строки 368–371

```
369 Пустое тело функции.
```

<a id="sym-1360634"></a>

## UVOIPTalker::UnregisterFromVoiceTalkerMap

Source/Runtime/Engine/Private/VoiceConfig.cpp, строка 373 · function

```
void UVOIPTalker::UnregisterFromVoiceTalkerMap()
```

AST · строки 373–377

```
375 Вызывает UVOIPStatics::ResetPlayerVoiceTalker(PlayerId)
376 Записывает в bIsRegistered значение false
```

<a id="sym-1360635"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Volume.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogVolume)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1360636"></a>

## AVolume::AVolume

Source/Runtime/Engine/Private/Volume.cpp, строка 21 · function

```
AVolume::AVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–35

```
22 Инициализирует — : Super(ObjectInitializer)
24 Записывает в GetBrushComponent()->AlwaysLoadOnClient значение true
25 Записывает в GetBrushComponent()->AlwaysLoadOnServer значение true
26 Объявляет — static FName CollisionProfileName("OverlapAll");
27 Вызывает GetBrushComponent()->SetCollisionProfileName(CollisionProfileName)
28 Вызывает GetBrushComponent()->SetGenerateOverlapEvents(true)
29 Вызывает SetReplicatingMovement(false)
30 Ветка препроцессора — #if WITH_EDITORONLY_DATA
31   Записывает в bActorLabelEditable значение true
34 Вызывает SetCanBeDamaged(false)
```

<a id="sym-1360637"></a>

## AVolume::PostEditImport

Source/Runtime/Engine/Private/Volume.cpp, строка 39 · function

```
void AVolume::PostEditImport()
```

AST · строки 39–44

```
41 Вызывает Super::PostEditImport()
43 Вызывает OnVolumeShapeChanged.Broadcast(*this)
```

<a id="sym-1360638"></a>

## AVolume::PostEditChangeProperty

Source/Runtime/Engine/Private/Volume.cpp, строка 46 · function

```
void AVolume::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 46–59

```
48 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
50 Объявляет — static FName NAME_BrushBuilder("BrushBuilder");
54 Если ( PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive && ((GIsTransacting && !PropertyChangedEvent.MemberProperty) || (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetFName() == NAME_BrushBuilder)) )
57   Вызывает OnVolumeShapeChanged.Broadcast(*this)
```

<a id="sym-1360639"></a>

## AVolume::GetCustomIconName

Source/Runtime/Engine/Private/Volume.cpp, строка 61 · function

```
FName AVolume::GetCustomIconName() const
```

AST · строки 61–66

```
65 Возвращает NAME_None
```

<a id="sym-1360640"></a>

## AVolume::GetBounds

Source/Runtime/Engine/Private/Volume.cpp, строка 71 · function

```
FBoxSphereBounds AVolume::GetBounds() const
```

AST · строки 71–82

```
73 Если (GetBrushComponent())
75   Возвращает GetBrushComponent()->CalcBounds(GetBrushComponent()->GetComponentTransform())
77 Иначе
79   Вызывает UE_LOGF(LogVolume, Error, "AVolume::GetBounds : No BrushComponent")
80   Возвращает FBoxSphereBounds(ForceInitToZero)
```

<a id="sym-1360641"></a>

## AVolume::EncompassesPoint

Source/Runtime/Engine/Private/Volume.cpp, строка 84 · function

```
bool AVolume::EncompassesPoint(FVector Point,float SphereRadius,float * OutDistanceToPoint) const
```

AST · строки 84–117

```
86 Если (GetBrushComponent())
88   Ветка препроцессора — #if 1
89     Объявляет — FVector ClosestPoint;
90     Объявляет — float DistanceSqr;
92     Если (GetBrushComponent()->GetSquaredDistanceToCollision(Point, DistanceSqr, ClosestPoint) == false)
94       Если (OutDistanceToPoint)
96         Записывает в *OutDistanceToPoint значение -1.f
98       Возвращает false
100     Ветка препроцессора — #else
101       Объявляет — FBoxSphereBounds Bounds = GetBrushComponent()->CalcBounds(GetBrushComponent()->GetComponentTransform());
102       Объявляет — const float DistanceSqr = Bounds.GetBox().ComputeSquaredDistanceToPoint(Point);
105   Если (OutDistanceToPoint)
107     Записывает в *OutDistanceToPoint значение FMath::Sqrt(DistanceSqr)
110   Возвращает DistanceSqr >= 0.f && DistanceSqr <= FMath::Square(SphereRadius)
112 Иначе
114   Вызывает UE_LOGF(LogVolume, Log, "AVolume::EncompassesPoint : No BrushComponent on %ls", *GetActorNameOrLabel())
115   Возвращает false
```

<a id="sym-1360642"></a>

## AVolume::IsLevelBoundsRelevant

Source/Runtime/Engine/Private/Volume.cpp, строка 119 · function

```
bool AVolume::IsLevelBoundsRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–122

```
121 Возвращает false
```

<a id="sym-1360643"></a>

## AVolume::IsStaticBrush

Source/Runtime/Engine/Private/Volume.cpp, строка 124 · function

```
bool AVolume::IsStaticBrush() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–127

```
126 Возвращает false
```

<a id="sym-1360644"></a>

## AVolume::IsVolumeBrush

Source/Runtime/Engine/Private/Volume.cpp, строка 129 · function

```
bool AVolume::IsVolumeBrush() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–132

```
131 Возвращает true
```

<a id="sym-1360645"></a>

## FWriteToSliceVS::FWriteToSliceVS

Source/Runtime/Engine/Private/VolumeRendering.cpp, строка 12 · prototype

```
FWriteToSliceVS::FWriteToSliceVS()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1360646"></a>

## FWriteToSliceVS::FWriteToSliceVS

Source/Runtime/Engine/Private/VolumeRendering.cpp, строка 14 · function

```
FWriteToSliceVS::FWriteToSliceVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 14–19

```
15 Инициализирует — : FGlobalShader(Initializer)
17 Вызывает UVScaleBias.Bind(Initializer.ParameterMap, TEXT("UVScaleBias"))
18 Вызывает MinZ.Bind(Initializer.ParameterMap, TEXT("MinZ"))
```

<a id="sym-1360647"></a>

## FWriteToSliceVS::ShouldCompilePermutation

Source/Runtime/Engine/Private/VolumeRendering.cpp, строка 21 · function

```
bool FWriteToSliceVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1360648"></a>

## FWriteToSliceVS::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/VolumeRendering.cpp, строка 26 · function

```
void FWriteToSliceVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 26–33

```
28 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
29 Если (RHISupportsGeometryShaders(Parameters.Platform))
31   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_VertexToGeometryShader)
```

<a id="sym-1360649"></a>

## FWriteToSliceGS::FWriteToSliceGS

Source/Runtime/Engine/Private/VolumeRendering.cpp, строка 38 · prototype

```
FWriteToSliceGS::FWriteToSliceGS()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1360650"></a>

## FWriteToSliceGS::FWriteToSliceGS

Source/Runtime/Engine/Private/VolumeRendering.cpp, строка 40 · function

```
FWriteToSliceGS::FWriteToSliceGS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 40–44

```
41 Инициализирует — : FGlobalShader(Initializer)
43 Вызывает MinZ.Bind(Initializer.ParameterMap, TEXT("MinZ"))
```

<a id="sym-1360651"></a>

## FWriteToSliceGS::ShouldCompilePermutation

Source/Runtime/Engine/Private/VolumeRendering.cpp, строка 46 · function

```
bool FWriteToSliceGS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 46–49

```
48 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) && RHISupportsGeometryShaders(Parameters.Platform)
```

<a id="sym-1360652"></a>

## FVolumeRasterizeVertexBuffer::InitRHI

Source/Runtime/Engine/Private/VolumeRendering.cpp, строка 53 · function

```
void FVolumeRasterizeVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 53–74

```
56 Объявляет — const uint32 Size = 4 * sizeof(FScreenVertex);
58 Объявляет — const FRHIBufferCreateDesc Desc = FRHIBufferCreateDesc::CreateVertex<FScreenVertex>(TEXT("FVolumeRasterizeVertexBuffer"), 4) .AddUsage(BUF_Static) .SetInitialState(ERHIAccess::VertexOrIndexBuffer) .SetInitActionInitializer();
64 Объявляет — TRHIBufferInitializer<FScreenVertex> Initializer = RHICmdList.CreateBufferInitializer(Desc);
68 Записывает в Initializer[0] значение FScreenVertex { FVector2f( 1, -GProjectionSignY), FVector2f(1, 1) }
69 Записывает в Initializer[1] значение FScreenVertex { FVector2f( 1, GProjectionSignY), FVector2f(1, 0) }
70 Записывает в Initializer[2] значение FScreenVertex { FVector2f(-1, -GProjectionSignY), FVector2f(0, 1) }
71 Записывает в Initializer[3] значение FScreenVertex { FVector2f(-1, GProjectionSignY), FVector2f(0, 0) }
73 Записывает в VertexBufferRHI значение Initializer.Finalize()
```

<a id="sym-1360653"></a>

## RasterizeToVolumeTexture

Source/Runtime/Engine/Private/VolumeRendering.cpp, строка 79 · function

```
void RasterizeToVolumeTexture(FRHICommandList & RHICmdList,FVolumeBounds VolumeBounds)
```

AST · строки 79–87

```
82 Вызывает RHICmdList.SetViewport(VolumeBounds.MinX, VolumeBounds.MinY, 0, VolumeBounds.MaxX, VolumeBounds.MaxY, 0)
83 Вызывает RHICmdList.SetStreamSource(0, GVolumeRasterizeVertexBuffer.VertexBufferRHI, 0)
84 Объявляет — const int32 NumInstances = VolumeBounds.MaxZ - VolumeBounds.MinZ;
86 Вызывает RHICmdList.DrawPrimitive(0, 2, NumInstances)
```

<a id="sym-1360654"></a>

## CheckedNonNegativeProduct

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 49 · function

```
int32 CheckedNonNegativeProduct(int32 A,int32 B)
```

AST · строки 49–53

```
51 Объявляет — FGuardedInt32 Product = FGuardedInt32(A) * FGuardedInt32(B);
52 Возвращает Product.Get(0)
```

<a id="sym-1360655"></a>

## UVolumeTexture::CreateTransient

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 59 · function

```
UVolumeTexture * UVolumeTexture::CreateTransient(int32 InSizeX,int32 InSizeY,int32 InSizeZ,EPixelFormat InFormat,const FName InName)
```

AST · строки 59–94

```
61 Объявляет — UVolumeTexture* NewTexture = nullptr;
62 Если (InSizeX > 0 && InSizeY > 0 && InSizeZ > 0 && (InSizeX % GPixelFormats[InFormat].BlockSizeX) == 0 && (InSizeY % GPixelFormats[InFormat].BlockSizeY) == 0)
66   Записывает в NewTexture значение NewObject<UVolumeTexture>( GetTransientPackage(), InName, RF_Transient )
72   Вызывает NewTexture->SetPlatformData(new FTexturePlatformData())
73   Записывает в NewTexture->GetPlatformData()->SizeX значение InSizeX
74   Записывает в NewTexture->GetPlatformData()->SizeY значение InSizeY
75   Вызывает NewTexture->GetPlatformData()->SetNumSlices(InSizeZ)
76   Записывает в NewTexture->GetPlatformData()->PixelFormat значение InFormat
77   Записывает в NewTexture->bNotOfflineProcessed значение true
80   Объявляет — int32 NumBlocksX = InSizeX / GPixelFormats[InFormat].BlockSizeX;
81   Объявляет — int32 NumBlocksY = InSizeY / GPixelFormats[InFormat].BlockSizeY;
82   Объявляет — int32 NumBlocksZ = InSizeZ / GPixelFormats[InFormat].BlockSizeZ;
83   Объявляет — FTexture2DMipMap* Mip = new FTexture2DMipMap(InSizeX, InSizeY, InSizeZ);
84   Вызывает NewTexture->GetPlatformData()->Mips.Add(Mip)
85   Вызывает Mip->BulkData.Lock(LOCK_READ_WRITE)
86   Вызывает Mip->BulkData.Realloc((int64)GPixelFormats[InFormat].BlockBytes * NumBlocksX * NumBlocksY * NumBlocksZ)
87   Вызывает Mip->BulkData.Unlock()
89 Иначе
91   Вызывает UE_LOGF(LogTexture, Warning, "Invalid parameters specified for UVolumeTexture::CreateTransient()")
93 Возвращает NewTexture
```

<a id="sym-1360656"></a>

## GetDefaultVolumeTexture

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 99 · function

```
UVolumeTexture * GetDefaultVolumeTexture(const UVolumeTexture * Texture)
```

AST · строки 99–107

```
101 Объявляет — static TStrongObjectPtr<UVolumeTexture> CheckerboardTexture;
102 Если (!CheckerboardTexture.IsValid())
104   Вызывает CheckerboardTexture.Reset(FImageUtils::CreateCheckerboardVolumeTexture(FColor(200, 200, 200, 128), FColor(128, 128, 128, 128)))
106 Возвращает CheckerboardTexture.Get()
```

<a id="sym-1360657"></a>

## UVolumeTexture::UVolumeTexture

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 109 · function

```
UVolumeTexture::UVolumeTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 109–114

```
110 Инициализирует — : Super(ObjectInitializer) , PrivatePlatformData(nullptr)
113 Записывает в SRGB значение true
```

<a id="sym-1360658"></a>

## UVolumeTexture::GetRunningPlatformData

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 116 · function

```
FTexturePlatformData ** UVolumeTexture::GetRunningPlatformData()
```

Применяет унарный оператор & к PrivatePlatformData и возвращает результат.

AST · строки 116–120

```
119 Возвращает &PrivatePlatformData
```

<a id="sym-1360659"></a>

## UVolumeTexture::SetPlatformData

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 122 · function

```
void UVolumeTexture::SetPlatformData(FTexturePlatformData * InPlatformData)
```

AST · строки 122–131

```
124 Если (PrivatePlatformData)
126   Вызывает ReleaseResource()
127   Операция — delete PrivatePlatformData
130 Записывает в PrivatePlatformData значение InPlatformData
```

<a id="sym-1360660"></a>

## UVolumeTexture::GetPlatformData

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 136 · function

```
const FTexturePlatformData * UVolumeTexture::GetPlatformData() const
```

AST · строки 136–154

```
138 Ветка препроцессора — #if WITH_EDITOR
139   Если (PrivatePlatformData && !PrivatePlatformData->IsAsyncWorkComplete())
141     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVolumeTexture::GetPlatformDataStall)
142     Вызывает UE_LOGF(LogTexture, Log, "Call to GetPlatformData() is forcing a wait on data that is not yet ready.")
144     Объявляет — FText Msg = FText::Format(LOCTEXT("WaitOnTextureCompilation", "Waiting on texture compilation {0} ..."), FText::FromString(GetName()));
145     Объявляет — FScopedSlowTask Progress(1.f, Msg, true);
146     Вызывает Progress.MakeDialog(true)
147     Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
148     Вызывает PrivatePlatformData->FinishCache()
149     Вызывает AsyncCompilationHelpers::SaveStallStack(FPlatformTime::Cycles64() - StartTime)
153 Возвращает PrivatePlatformData
```

<a id="sym-1360661"></a>

## UVolumeTexture::GetPlatformData

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 156 · function

```
FTexturePlatformData * UVolumeTexture::GetPlatformData()
```

AST · строки 156–161

```
159 Объявляет — const UVolumeTexture* ConstThis = this;
160 Возвращает const_cast<FTexturePlatformData*>(ConstThis->GetPlatformData())
```

<a id="sym-1360662"></a>

## UVolumeTexture::UpdateSourceFromSourceTexture

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 163 · function

```
bool UVolumeTexture::UpdateSourceFromSourceTexture()
```

AST · строки 163–243

```
165 Объявляет — bool bSourceValid = false;
167 Ветка препроцессора — #if WITH_EDITOR
169   Вызывает Modify(true)
171   Если (Source2DTexture && Source2DTileSizeX > 0 && Source2DTileSizeY > 0 && Source2DTexture->Source.IsValid())
173     Объявляет — FTextureSource& InitialSource = Source2DTexture->Source;
174     Объявляет — const int32 Num2DTileX = InitialSource.GetSizeX() / Source2DTileSizeX;
175     Объявляет — const int32 Num2DTileY = InitialSource.GetSizeY() / Source2DTileSizeY;
176     Объявляет — const int32 TileSizeZ = FMath::Min<int32>(Num2DTileX * Num2DTileY, MAX_VOLUME_TEXTURE_DEPTH);
177     Если (TileSizeZ > 0)
179       Объявляет — const int32 FormatDataSize = InitialSource.GetBytesPerPixel();
183       Объявляет — const int32 AllocationSize = CheckedNonNegativeProduct( CheckedNonNegativeProduct(Source2DTileSizeX, Source2DTileSizeY), CheckedNonNegativeProduct(TileSizeZ, FormatDataSize));
187       Если (AllocationSize > 0)
189         Объявляет — TArray64<uint8> Ref2DData;
190         Если (InitialSource.GetMipData(Ref2DData, 0))
192           Объявляет — uint8* NewData = (uint8*)FMemory::Malloc(AllocationSize);
193           Объявляет — uint8* CurPos = NewData;
195           Цикл — for (int32 PosZ = 0; PosZ < TileSizeZ; ++PosZ)
197             Объявляет — const int32 RefTile2DPosX = (PosZ % Num2DTileX) * Source2DTileSizeX;
198             Объявляет — const int32 RefTile2DPosY = ((PosZ / Num2DTileX) % Num2DTileY) * Source2DTileSizeY;
200             Цикл — for (int32 PosY = 0; PosY < Source2DTileSizeY; ++PosY)
202               Объявляет — const int32 Ref2DPosY = RefTile2DPosY + PosY;
204               Цикл — for (int32 PosX = 0; PosX < Source2DTileSizeX; ++PosX)
206                 Объявляет — const int32 Ref2DPosX = RefTile2DPosX + PosX;
207                 Объявляет — const int32 RefPos = Ref2DPosX + Ref2DPosY * InitialSource.GetSizeX();
208                 Вызывает FMemory::Memcpy(CurPos, Ref2DData.GetData() + RefPos * FormatDataSize, FormatDataSize)
209                 Обновляет CurPos операцией += с FormatDataSize
214           Вызывает Source.Init(Source2DTileSizeX, Source2DTileSizeY, TileSizeZ, 1, InitialSource.GetFormat(), NewData)
215           Записывает в bSourceValid значение true
217           Вызывает FMemory::Free(NewData)
223   Если (bSourceValid)
225     Вызывает SetLightingGuid()
227   Иначе
229     Записывает в Source значение FTextureSource()
230     Вызывает Source.SetOwner(this)
233     Если (GetPlatformData())
235       Вызывает SetPlatformData(new FTexturePlatformData())
239   Вызывает ValidateSettingsAfterImportOrEdit()
242 Возвращает bSourceValid
```

<a id="sym-1360663"></a>

## UVolumeTexture::UpdateSourceFromFunction

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 245 · function

```
bool UVolumeTexture::UpdateSourceFromFunction(TFunction<void (int32,int32,int32,void *)> Func,int32 SizeX,int32 SizeY,int32 SizeZ,ETextureSourceFormat Format)
```

AST · строки 245–300

```
247 Объявляет — bool bSourceValid = false;
249 Ветка препроцессора — #if WITH_EDITOR
250   Если (SizeX <= 0 || SizeY <= 0 || SizeZ <= 0)
252     Вызывает UE_LOGF(LogTexture, Warning, "%ls UpdateSourceFromFunction size in x,y, and z must be greater than zero", *GetFullName())
253     Возвращает false
256   Вызывает PreEditChange(nullptr)
258   Записывает в Source2DTexture значение nullptr
259   Объявляет — const int64 FormatDataSize = ERawImageFormat::GetBytesPerPixel(FImageCoreUtils::ConvertToRawImageFormat(Format));
262   Объявляет — uint8* const NewData = (uint8*)FMemory::Malloc(SizeX * SizeY * SizeZ * FormatDataSize);
263   Объявляет — uint8* DataPtr = NewData;
267   Объявляет — uint64 PixelDataScratch[4];
270   Цикл — for (int32 PosZ = 0; PosZ < SizeZ; ++PosZ)
272     Цикл — for (int32 PosY = 0; PosY < SizeY; ++PosY)
274       Цикл — for (int32 PosX = 0; PosX < SizeX; ++PosX)
278         Вызывает Func(PosX, PosY, PosZ, PixelDataScratch)
280         Вызывает memcpy(DataPtr,PixelDataScratch,FormatDataSize)
281         Обновляет DataPtr операцией += с FormatDataSize
287   Вызывает Source.Init(SizeX, SizeY, SizeZ, 1, Format, NewData)
290   Вызывает FMemory::Free(NewData)
292   Вызывает SetLightingGuid()
294   Вызывает PostEditChange()
296   Записывает в bSourceValid значение true
299 Возвращает bSourceValid
```

<a id="sym-1360664"></a>

## UVolumeTexture::Serialize

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 302 · function

```
void UVolumeTexture::Serialize(FArchive & Ar)
```

AST · строки 302–316

```
304 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("UVolumeTexture::Serialize"), STAT_VolumeTexture_Serialize, STATGROUP_LoadTime)
306 Вызывает Super::Serialize(Ar)
308 Объявляет — FStripDataFlags StripFlags(Ar);
309 Объявляет — bool bCooked = Ar.IsCooking();
310 Операция — Ar << bCooked
312 Если (bCooked || Ar.IsCooking())
314   Вызывает SerializeCookedPlatformData(Ar)
```

<a id="sym-1360665"></a>

## UVolumeTexture::PostLoad

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 318 · function

```
void UVolumeTexture::PostLoad()
```

AST · строки 318–336

```
320 Ветка препроцессора — #if WITH_EDITOR
322   Если (FApp::CanEverRender())
324     Если (FTextureCompilingManager::Get().IsAsyncCompilationAllowed(this))
326       Вызывает BeginCachePlatformData()
328     Иначе
330       Вызывает FinishCachePlatformData()
335 Вызывает Super::PostLoad()
```

<a id="sym-1360666"></a>

## UVolumeTexture::GetAssetRegistryTags

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 338 · function

```
void UVolumeTexture::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 338–343

```
340 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
341 Вызывает Super::GetAssetRegistryTags(OutTags)
342 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1360667"></a>

## UVolumeTexture::GetAssetRegistryTags

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 345 · function

```
void UVolumeTexture::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 345–362

```
347 Ветка препроцессора — #if WITH_EDITOR
348   Объявляет — int32 SizeX = Source.GetSizeX();
349   Объявляет — int32 SizeY = Source.GetSizeY();
350   Объявляет — int32 SizeZ = Source.GetNumSlices();
351   Ветка препроцессора — #else
352     Объявляет — int32 SizeX = 0;
353     Объявляет — int32 SizeY = 0;
354     Объявляет — int32 SizeZ = 0;
357 Объявляет — const FString Dimensions = FString::Printf(TEXT("%dx%dx%d"), SizeX, SizeY, SizeZ);
358 Вызывает Context.AddTag( FAssetRegistryTag("Dimensions", Dimensions, FAssetRegistryTag::TT_Dimensional) )
359 Вызывает Context.AddTag( FAssetRegistryTag("Format", GPixelFormats[GetPixelFormat()].Name, FAssetRegistryTag::TT_Alphabetical) )
361 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-1360668"></a>

## UVolumeTexture::UpdateResourceWithParams

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 364 · function

```
void UVolumeTexture::UpdateResourceWithParams(EUpdateResourceFlags InFlags)
```

AST · строки 364–380

```
366 Ветка препроцессора — #if WITH_EDITOR
367   Объявляет — bool bAsyncFlags = false;
369   Если (!EnumHasAnyFlags(InFlags, EUpdateResourceFlags::Synchronous) && FTextureCompilingManager::Get().IsAsyncCompilationAllowed(this))
372     Записывает в bAsyncFlags значение true
375   Вызывает CachePlatformData(bAsyncFlags, bAsyncFlags, bAsyncFlags, nullptr, EnumHasAnyFlags(InFlags, EUpdateResourceFlags::ForceRebuild))
379 Вызывает Super::UpdateResourceWithParams(InFlags)
```

<a id="sym-1360669"></a>

## UVolumeTexture::GetDesc

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 382 · function

```
FString UVolumeTexture::GetDesc()
```

AST · строки 382–390

```
384 Возвращает FString::Printf(TEXT("Volume: %dx%dx%d [%s]"), GetSizeX(), GetSizeY(), GetSizeZ(), GPixelFormats[GetPixelFormat()].Name )
```

<a id="sym-1360670"></a>

## UVolumeTexture::CalcTextureMemorySize

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 392 · function

```
uint32 UVolumeTexture::CalcTextureMemorySize(int32 MipCount) const
```

AST · строки 392–426

```
394 Ветка препроцессора — #if WITH_EDITOR
395   Если (IsDefaultTexture())
397     Возвращает GetDefaultVolumeTexture(this)->CalcTextureMemorySize(MipCount)
401 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[GetPixelFormat()];
403 Объявляет — uint32 Size = 0;
404 Если (FormatInfo.Supported && GetPlatformData())
406   Объявляет — const EPixelFormat Format = GetPixelFormat();
407   Если (Format != PF_Unknown)
409     Объявляет — const ETextureCreateFlags Flags = (SRGB ? TexCreate_SRGB : TexCreate_None) | (bNotOfflineProcessed ? TexCreate_None : TexCreate_OfflineProcessed) | (bNoTiling ? TexCreate_NoTiling : TexCreate_None);
411     Объявляет — uint32 SizeX = 0;
412     Объявляет — uint32 SizeY = 0;
413     Объявляет — uint32 SizeZ = 0;
414     Вызывает CalcMipMapExtent3D(GetSizeX(), GetSizeY(), GetSizeZ(), Format, FMath::Max<int32>(0, GetNumMips() - MipCount), SizeX, SizeY, SizeZ)
416     Объявляет — const FRHITextureDesc Desc = FRHITextureCreateDesc::Create3D(TEXT("Temp"), SizeX, SizeY, SizeZ, Format) .SetNumMips(FMath::Max(1, MipCount)) .SetFlags(Flags) .SetExtData(GetPlatformData()->GetExtData());
422     Записывает в Size значение RHICalcTexturePlatformSize(Desc).Size
425 Возвращает Size
```

<a id="sym-1360671"></a>

## UVolumeTexture::CalcTextureMemorySizeEnum

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 428 · function

```
uint32 UVolumeTexture::CalcTextureMemorySizeEnum(ETextureMipCount Enum) const
```

AST · строки 428–438

```
430 Если ( Enum == TMC_ResidentMips || Enum == TMC_AllMipsBiased )
432   Возвращает CalcTextureMemorySize(GetNumMips() - GetCachedLODBias())
434 Иначе
436   Возвращает CalcTextureMemorySize(GetNumMips())
```

<a id="sym-1360672"></a>

## UVolumeTexture::GetSizeX

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 445 · function

```
int32 UVolumeTexture::GetSizeX() const
```

AST · строки 445–458

```
447 Если (PrivatePlatformData)
449   Ветка препроцессора — #if WITH_EDITOR
450     Если (IsDefaultTexture())
452       Возвращает GetDefaultVolumeTexture(this)->GetSizeX()
455   Возвращает PrivatePlatformData->SizeX
457 Возвращает 0
```

<a id="sym-1360673"></a>

## UVolumeTexture::GetSizeY

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 460 · function

```
int32 UVolumeTexture::GetSizeY() const
```

AST · строки 460–473

```
462 Если (PrivatePlatformData)
464   Ветка препроцессора — #if WITH_EDITOR
465     Если (IsDefaultTexture())
467       Возвращает GetDefaultVolumeTexture(this)->GetSizeY()
470   Возвращает PrivatePlatformData->SizeY
472 Возвращает 0
```

<a id="sym-1360674"></a>

## UVolumeTexture::GetSizeZ

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 475 · function

```
int32 UVolumeTexture::GetSizeZ() const
```

AST · строки 475–488

```
477 Если (PrivatePlatformData)
479   Ветка препроцессора — #if WITH_EDITOR
480     Если (IsDefaultTexture())
482       Возвращает GetDefaultVolumeTexture(this)->GetSizeZ()
485   Возвращает PrivatePlatformData->GetNumSlices()
487 Возвращает 0
```

<a id="sym-1360675"></a>

## UVolumeTexture::GetNumMips

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 490 · function

```
int32 UVolumeTexture::GetNumMips() const
```

AST · строки 490–503

```
492 Если (PrivatePlatformData)
494   Ветка препроцессора — #if WITH_EDITOR
495     Если (IsDefaultTexture())
497       Возвращает GetDefaultVolumeTexture(this)->GetNumMips()
500   Возвращает PrivatePlatformData->Mips.Num()
502 Возвращает 0
```

<a id="sym-1360676"></a>

## UVolumeTexture::GetPixelFormat

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 505 · function

```
EPixelFormat UVolumeTexture::GetPixelFormat() const
```

AST · строки 505–518

```
507 Если (PrivatePlatformData)
509   Ветка препроцессора — #if WITH_EDITOR
510     Если (IsDefaultTexture())
512       Возвращает GetDefaultVolumeTexture(this)->GetPixelFormat()
515   Возвращает PrivatePlatformData->PixelFormat
517 Возвращает PF_Unknown
```

<a id="sym-1360677"></a>

## UVolumeTexture::CreateResource

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 520 · function

```
FTextureResource * UVolumeTexture::CreateResource()
```

AST · строки 520–560

```
522 Ветка препроцессора — #if WITH_EDITOR
523   Если (PrivatePlatformData)
525     Если (PrivatePlatformData->IsAsyncWorkComplete())
529       Вызывает PrivatePlatformData->FinishCache()
531     Иначе
533       Вызывает FTextureCompilingManager::Get().AddTextures({ this })
534       Вызывает UnlinkStreaming()
535       Возвращает new FTexture3DResource(this, (const FTexture3DResource*)GetDefaultVolumeTexture(this)->GetResource())
540 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[GetPixelFormat()];
541 Объявляет — const bool bFormatIsSupported = FormatInfo.Supported;
543 Если (GetNumMips() > 0 && GSupportsTexture3D && bFormatIsSupported)
545   Возвращает new FTexture3DResource(this, GetResourcePostInitState(GetPlatformData(), GSupportsVolumeTextureStreaming))
547 Иначе
547   Если (GetNumMips() == 0)
549     Вызывает UE_LOGF(LogTexture, Warning, "%ls contains no miplevels! Please delete.", *GetFullName())
551   Иначе
551     Если (!GSupportsTexture3D)
553       Вызывает UE_LOGF(LogTexture, Warning, "%ls cannot be created, rhi does not support 3d textures.", *GetFullName())
555     Иначе
555       Если (!bFormatIsSupported)
557         Вызывает UE_LOGF(LogTexture, Warning, "%ls cannot be created, rhi does not support format %ls.", *GetFullName(), FormatInfo.Name)
559 Возвращает nullptr
```

<a id="sym-1360678"></a>

## UVolumeTexture::GetResourceSizeEx

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 562 · function

```
void UVolumeTexture::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 562–566

```
564 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
565 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(CalcTextureMemorySizeEnum(TMC_ResidentMips))
```

<a id="sym-1360679"></a>

## UVolumeTexture::IsDefaultTexture

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 570 · function

```
bool UVolumeTexture::IsDefaultTexture() const
```

AST · строки 570–573

```
572 Возвращает (PrivatePlatformData && !PrivatePlatformData->IsAsyncWorkComplete()) || (GetResource() && GetResource()->IsProxy())
```

<a id="sym-1360680"></a>

## UVolumeTexture::SetDefaultSource2DTileSize

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 575 · function

```
void UVolumeTexture::SetDefaultSource2DTileSize()
```

AST · строки 575–593

```
577 Записывает в Source2DTileSizeX значение 0
578 Записывает в Source2DTileSizeY значение 0
580 Если (Source2DTexture && Source2DTexture->Source.IsValid())
582   Объявляет — const int32 SourceSizeX = Source2DTexture->Source.GetSizeX();
583   Объявляет — const int32 SourceSizeY = Source2DTexture->Source.GetSizeY();
584   Если (SourceSizeX > 0 && SourceSizeY > 0)
586     Объявляет — const int32 NumPixels = SourceSizeX * SourceSizeY;
587     Объявляет — const int32 TileSize = FMath::Max(1, FMath::RoundToInt(FMath::Pow((float)NumPixels, 1.f / 3.f)));
588     Объявляет — const int32 NumTilesBySide = FMath::Max(1, FMath::RoundToInt(FMath::Sqrt((float)(SourceSizeX / TileSize) * (SourceSizeY / TileSize))));
589     Записывает в Source2DTileSizeX значение SourceSizeX / NumTilesBySide
590     Записывает в Source2DTileSizeY значение SourceSizeY / NumTilesBySide
```

<a id="sym-1360681"></a>

## UVolumeTexture::PostEditChangeProperty

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 595 · function

```
void UVolumeTexture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 595–625

```
597 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
598 Если (PropertyChangedEvent.Property)
600   Объявляет — static const FName SourceTextureName("Source2DTexture");
601   Объявляет — static const FName TileSizeXName("Source2DTileSizeX");
602   Объявляет — static const FName TileSizeYName("Source2DTileSizeY");
604   Объявляет — const FName PropertyName = PropertyChangedEvent.Property->GetFName();
607   Если (PropertyName == SourceTextureName)
609     Вызывает SetDefaultSource2DTileSize()
612   Если (PropertyName == SourceTextureName || PropertyName == TileSizeXName || PropertyName == TileSizeYName)
614     Вызывает UpdateSourceFromSourceTexture()
617   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UVolumeTexture, AddressMode))
619     Вызывает NotifyMaterials()
623 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1360682"></a>

## UVolumeTexture::GetMaximumDimension

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 628 · function

```
uint32 UVolumeTexture::GetMaximumDimension() const
```

AST · строки 628–631

```
630 Возвращает GMaxVolumeTextureDimensions
```

<a id="sym-1360683"></a>

## UVolumeTexture::StreamOut

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 635 · function

```
bool UVolumeTexture::StreamOut(int32 NewMipCount)
```

AST · строки 635–649

```
637 Объявляет — FTexture3DResource* Texture3DResource = GetResource() ? GetResource()->GetTexture3DResource() : nullptr;
638 Если (!HasPendingInitOrStreaming() && CachedSRRState.StreamOut(NewMipCount) && ensure(Texture3DResource))
640   Объявляет — FTextureMipAllocator* MipAllocator = nullptr;
643   Записывает в MipAllocator значение new FVolumeTextureMipAllocator_Reallocate(this)
645   Записывает в PendingUpdate значение new FTextureStreamOut(this, MipAllocator)
646   Возвращает !PendingUpdate->IsCancelled()
648 Возвращает false
```

<a id="sym-1360684"></a>

## UVolumeTexture::StreamIn

Source/Runtime/Engine/Private/VolumeTexture.cpp, строка 651 · function

```
bool UVolumeTexture::StreamIn(int32 NewMipCount,bool bHighPrio)
```

AST с фрагментами · строки 651–691

```
653 Объявляет — FTexture3DResource* Texture3DResource = GetResource() ? GetResource()->GetTexture3DResource() : nullptr;
654 Если (!HasPendingInitOrStreaming() && CachedSRRState.StreamIn(NewMipCount) && ensure(Texture3DResource))
656   Объявляет — FTextureMipDataProvider* CustomMipDataProvider = nullptr;
657   Перебор — for (UAssetUserData* UserData : AssetUserData)
659     Объявляет — UTextureMipDataProviderFactory* CustomMipDataProviderFactory = Cast<UTextureMipDataProviderFactory>(UserData);
660     Если (CustomMipDataProviderFactory)
662       Записывает в CustomMipDataProvider значение CustomMipDataProviderFactory->AllocateMipDataProvider(this)
663       Если (CustomMipDataProvider)
665         Выходит из ближайшего цикла или switch — break;
670   Объявляет — FTextureMipAllocator* MipAllocator = nullptr;
671   Объявляет — FTextureMipDataProvider* DefaultMipDataProvider = nullptr;
673   Ветка препроцессора — #if WITH_EDITORONLY_DATA
674     Если (FPlatformProperties::HasEditorOnlyData() && !GetOutermost()->bIsCookedForEditor)
676       Записывает в DefaultMipDataProvider значение new FVolumeTextureMipDataProvider_DDC(this)
678     Фрагмент с неоднозначным синтаксисом — else
681   Записывает в DefaultMipDataProvider значение new FVolumeTextureMipDataProvider_IO(this, bHighPrio)
685   Записывает в MipAllocator значение new FVolumeTextureMipAllocator_Reallocate(this)
687   Записывает в PendingUpdate значение new FTextureStreamIn(this, MipAllocator, CustomMipDataProvider, DefaultMipDataProvider)
688   Возвращает !PendingUpdate->IsCancelled()
690 Возвращает false
```

<a id="sym-1360685"></a>

## FVolumetricCloudSceneProxy::FVolumetricCloudSceneProxy

Source/Runtime/Engine/Private/VolumetricCloudProxy.cpp, строка 12 · function

```
FVolumetricCloudSceneProxy::FVolumetricCloudSceneProxy(const UVolumetricCloudComponent * InComponent)
```

AST · строки 12–38

```
13 Инициализирует — : LayerBottomAltitudeKm(InComponent->LayerBottomAltitude) , LayerHeightKm(InComponent->LayerHeight) , TracingStartMaxDistance(InComponent->TracingStartMaxDistance) , TracingStartDistanceFromCamera(InComponent->TracingStartDistanceFromCamera) , TracingMaxDistanceMode(uint8(InComponent->TracingMaxDistanceMode)) , TracingMaxDistance(InComponent->TracingMaxDistance) , PlanetRadiusKm(InComponent->PlanetRadius) , GroundAlbedo(InComponent->GroundAlbedo) , bUsePerSampleAtmosphericLightTransmittance(InComponent->bUsePerSampleAtmosphericLightTransmittance) , bHoldout(InComponent->bHoldout) , bRenderInMainPass(InComponent->bRenderInMainPass) , bVisibleInRealTimeSkyCaptures(InComponent->bVisibleInRealTimeSkyCaptures) , SkyLightCloudBottomOcclusion(InComponent->SkyLightCloudBottomOcclusion) , ViewSampleCountScale(InComponent->ViewSampleCountScale) , ReflectionViewSampleCountScale(InComponent->ReflectionViewSampleCountScaleValue) , ShadowViewSampleCountScale(InComponent->ShadowViewSampleCountScale) , ShadowReflectionViewSampleCountScale(InComponent->ShadowReflectionViewSampleCountScaleValue) , ShadowTracingDistance(InComponent->ShadowTracingDistance) , StopTracingTransmittanceThreshold(InComponent->StopTracingTransmittanceThreshold) , AerialPespectiveMieScatteringStartDistance(InComponent->AerialPespectiveMieScatteringStartDistance) , AerialPespectiveMieScatteringFadeDistance(InComponent->AerialPespectiveMieScatteringFadeDistance) , AerialPespectiveRayleighScatteringStartDistance(InComponent->AerialPespectiveRayleighScatteringStartDistance) , AerialPespectiveRayleighScatteringFadeDistance(InComponent->AerialPespectiveRayleighScatteringFadeDistance) , CloudVolumeMaterial(InComponent->GetMaterial())
37 Пустое тело функции.
```

<a id="sym-1360686"></a>

## FVolumetricCloudSceneProxy::~FVolumetricCloudSceneProxy

Source/Runtime/Engine/Private/VolumetricCloudProxy.cpp, строка 40 · function

```
FVolumetricCloudSceneProxy::~FVolumetricCloudSceneProxy()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1360687"></a>

## AVolumetricLightmapDensityVolume::AVolumetricLightmapDensityVolume

Source/Runtime/Engine/Private/VolumetricLightmapDensityVolume.cpp, строка 11 · function

```
AVolumetricLightmapDensityVolume::AVolumetricLightmapDensityVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–23

```
12 Инициализирует — : Super(ObjectInitializer)
14 Вызывает GetBrushComponent()->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
16 Записывает в bColored значение true
17 Записывает в BrushColor.R значение 155
18 Записывает в BrushColor.G значение 185
19 Записывает в BrushColor.B значение 25
20 Записывает в BrushColor.A значение 255
22 Записывает в AllowedMipLevelRange значение FInt32Interval(1, 3)
```

<a id="sym-1360688"></a>

## IMPLEMENT_ABSTRACT_TYPE_LAYOUT

Source/Runtime/Engine/Private/WeightedRandomSampler.cpp, строка 6 · prototype

```
IMPLEMENT_ABSTRACT_TYPE_LAYOUT(FWeightedRandomSampler)
```

[Одноимённые определения макроса](macros.md#macro-627)

<a id="sym-1360689"></a>

## FWeightedRandomSampler::FWeightedRandomSampler

Source/Runtime/Engine/Private/WeightedRandomSampler.cpp, строка 8 · function

```
FWeightedRandomSampler::FWeightedRandomSampler()
```

AST · строки 8–12

```
9 Инициализирует — : TotalWeight(0.0f)
10 Пустое тело функции.
```

<a id="sym-1360690"></a>

## FWeightedRandomSampler::~FWeightedRandomSampler

Source/Runtime/Engine/Private/WeightedRandomSampler.cpp, строка 14 · prototype

```
FWeightedRandomSampler::~FWeightedRandomSampler()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1360691"></a>

## FWeightedRandomSampler::Initialize

Source/Runtime/Engine/Private/WeightedRandomSampler.cpp, строка 16 · function

```
void FWeightedRandomSampler::Initialize()
```

AST · строки 16–79

```
19 Объявляет — TArray<float> P;
20 Записывает в TotalWeight значение GetWeights(P)
22 Объявляет — int32 NumElements = P.Num();
23 Объявляет — TArray<int32> Small;
24 Объявляет — TArray<int32> Large;
25 Вызывает Small.Reserve(NumElements)
26 Вызывает Large.Reserve(NumElements)
28 Вызывает Prob.SetNumUninitialized(NumElements)
29 Вызывает Alias.SetNumUninitialized(NumElements)
32 Объявляет — float Scale = TotalWeight ? (NumElements / TotalWeight) : 0.0f;
33 Цикл — for (int32 i = NumElements - 1; i >= 0; --i)
35   Обновляет P[i] операцией *= с Scale
36   Вызывает check(P[i] >= 0.0f && P[i] <= (float)NumElements)
37   Если (P[i] < 1)
39     Вызывает Small.Add(i)
41   Иначе
43     Вызывает Large.Add(i)
47 Цикл с условием — while (Small.Num() && Large.Num())
49   Объявляет — int32 SmallIdx = Small.Pop(EAllowShrinking::No);
50   Объявляет — int32 LargeIdx = Large.Pop(EAllowShrinking::No);
52   Записывает в Prob[SmallIdx] значение P[SmallIdx]
53   Записывает в Alias[SmallIdx] значение LargeIdx
55   Записывает в P[LargeIdx] значение (P[LargeIdx] + P[SmallIdx]) - 1
56   Если (P[LargeIdx] < 1.0f)
58     Вызывает Small.Add(LargeIdx)
60   Иначе
62     Вызывает Large.Add(LargeIdx)
67 Перебор — for (int32& LargeIdx : Large)
69   Записывает в Prob[LargeIdx] значение 1
70   Записывает в Alias[LargeIdx] значение LargeIdx
74 Перебор — for (int32& SmallIdx : Small)
76   Записывает в Prob[SmallIdx] значение 1
77   Записывает в Alias[SmallIdx] значение SmallIdx
```

<a id="sym-1360692"></a>

## FWeightedRandomSampler::Serialize

Source/Runtime/Engine/Private/WeightedRandomSampler.cpp, строка 81 · function

```
void FWeightedRandomSampler::Serialize(FArchive & Ar)
```

AST · строки 81–86

```
83 Операция — Ar << Prob
84 Операция — Ar << Alias
85 Операция — Ar << TotalWeight
```

<a id="sym-1360693"></a>

## AWindDirectionalSource::AWindDirectionalSource

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 16 · function

```
AWindDirectionalSource::AWindDirectionalSource(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–63

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в Component значение CreateDefaultSubobject<UWindDirectionalSourceComponent>(TEXT("WindDirectionalSourceComponent0"))
20 Записывает в RootComponent значение Component
22 Ветка препроцессора — #if WITH_EDITORONLY_DATA
23   Записывает в ArrowComponent значение CreateEditorOnlyDefaultSubobject<UArrowComponent>(TEXT("ArrowComponent0"))
25   Если (!IsRunningCommandlet())
28     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> SpriteTexture; FName ID_Wind; FText NAME_Wind; FConstructorStatics() : SpriteTexture(TEXT("/Engine/EditorResources/S_WindDirectional")) , ID_Wind(TEXT("Wind")) , NAME_Wind(NSLOCTEXT("SpriteCategory", "Wind", "Wind")) { } }
40     Объявляет — static FConstructorStatics ConstructorStatics;
42     Если (ArrowComponent)
44       Записывает в ArrowComponent->ArrowColor значение FColor(150, 200, 255)
45       Записывает в ArrowComponent->bTreatAsASprite значение true
46       Записывает в ArrowComponent->SpriteInfo.Category значение ConstructorStatics.ID_Wind
47       Записывает в ArrowComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Wind
48       Вызывает ArrowComponent->SetupAttachment(Component)
49       Записывает в ArrowComponent->bIsScreenSizeScaled значение true
50       Записывает в ArrowComponent->bUseInEditorScaling значение true
53     Если (UBillboardComponent* SpriteComp = GetSpriteComponent())
55       Записывает в SpriteComp->Sprite значение ConstructorStatics.SpriteTexture.Get()
56       Вызывает SpriteComp->SetRelativeScale3D(FVector(0.5f, 0.5f, 0.5f))
57       Записывает в SpriteComp->SpriteInfo.Category значение ConstructorStatics.ID_Wind
58       Записывает в SpriteComp->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Wind
59       Вызывает SpriteComp->SetupAttachment(Component)
```

<a id="sym-1360694"></a>

## AWindDirectionalSource::AWindDirectionalSource::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 33 · function

```
AWindDirectionalSource::AWindDirectionalSource::FConstructorStatics::FConstructorStatics()
```

AST · строки 33–38

```
34 Инициализирует — : SpriteTexture(TEXT("/Engine/EditorResources/S_WindDirectional")) , ID_Wind(TEXT("Wind")) , NAME_Wind(NSLOCTEXT("SpriteCategory", "Wind", "Wind"))
37 Пустое тело функции.
```

<a id="sym-1360695"></a>

## FWindData::PrepareForAccumulate

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 65 · function

```
void FWindData::PrepareForAccumulate()
```

AST · строки 65–68

```
67 Вызывает FMemory::Memset(this, 0, sizeof(FWindData))
```

<a id="sym-1360696"></a>

## FWindData::AddWeighted

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 70 · function

```
void FWindData::AddWeighted(const FWindData & InWindData,float Weight)
```

AST · строки 70–76

```
72 Обновляет Speed операцией += с InWindData.Speed * Weight
73 Обновляет MinGustAmt операцией += с InWindData.MinGustAmt * Weight
74 Обновляет MaxGustAmt операцией += с InWindData.MaxGustAmt * Weight
75 Обновляет Direction операцией += с InWindData.Direction * Weight
```

<a id="sym-1360697"></a>

## FWindData::NormalizeByTotalWeight

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 78 · function

```
void FWindData::NormalizeByTotalWeight(float TotalWeight)
```

AST · строки 78–88

```
80 Если (TotalWeight > 0.0f)
82   Обновляет Speed операцией /= с TotalWeight
83   Обновляет MinGustAmt операцией /= с TotalWeight
84   Обновляет MaxGustAmt операцией /= с TotalWeight
85   Обновляет Direction операцией /= с TotalWeight
86   Вызывает Direction.Normalize()
```

<a id="sym-1360698"></a>

## FWindSourceSceneProxy::GetWindParameters

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 90 · function

```
bool FWindSourceSceneProxy::GetWindParameters(const FVector & EvaluatePosition,FWindData & WindData,float & Weight) const
```

AST · строки 90–120

```
92 Если (bIsPointSource)
94   Объявляет — const float Distance = (Position - EvaluatePosition).Size();
95   Если (Distance <= Radius)
98     Объявляет — const float RadialFalloff = FMath::Max<FVector::FReal>(1.0f - ((EvaluatePosition - Position) / Radius).SizeSquared(), 0.0f);
101     Записывает в WindData.Direction значение (EvaluatePosition - Position) / Distance
102     Записывает в WindData.Speed значение Speed * RadialFalloff
103     Записывает в WindData.MinGustAmt значение MinGustAmt * RadialFalloff
104     Записывает в WindData.MaxGustAmt значение MaxGustAmt * RadialFalloff
106     Записывает в Weight значение (Radius - Distance) / Radius * Strength
107     Возвращает true
109   Записывает в Weight значение 0.f
110   Записывает в WindData значение FWindData()
111   Возвращает false
114 Записывает в Weight значение Strength
115 Записывает в WindData.Direction значение Direction
116 Записывает в WindData.Speed значение Speed
117 Записывает в WindData.MinGustAmt значение MinGustAmt
118 Записывает в WindData.MaxGustAmt значение MaxGustAmt
119 Возвращает true
```

<a id="sym-1360699"></a>

## FWindSourceSceneProxy::GetDirectionalWindParameters

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 122 · function

```
bool FWindSourceSceneProxy::GetDirectionalWindParameters(FWindData & WindData,float & Weight) const
```

AST · строки 122–137

```
124 Если (bIsPointSource)
126   Записывает в Weight значение 0.f
127   Записывает в WindData значение FWindData()
128   Возвращает false
131 Записывает в Weight значение Strength
132 Записывает в WindData.Direction значение Direction
133 Записывает в WindData.Speed значение Speed
134 Записывает в WindData.MinGustAmt значение MinGustAmt
135 Записывает в WindData.MaxGustAmt значение MaxGustAmt
136 Возвращает true
```

<a id="sym-1360700"></a>

## FWindSourceSceneProxy::ApplyWorldOffset

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 139 · function

```
void FWindSourceSceneProxy::ApplyWorldOffset(FVector InOffset)
```

AST · строки 139–145

```
141 Если (bIsPointSource)
143   Обновляет Position операцией += с InOffset
```

<a id="sym-1360701"></a>

## UWindDirectionalSourceComponent::UWindDirectionalSourceComponent

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 147 · function

```
UWindDirectionalSourceComponent::UWindDirectionalSourceComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 147–157

```
148 Инициализирует — : Super(ObjectInitializer)
150 Записывает в Strength значение 0.1f
151 Записывает в Speed значение 0.1f
152 Записывает в MinGustAmount значение 0.1f
153 Записывает в MaxGustAmount значение 0.2f
156 Записывает в bAutoActivate значение true
```

<a id="sym-1360702"></a>

## UWindDirectionalSourceComponent::Activate

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 159 · function

```
void UWindDirectionalSourceComponent::Activate(bool bReset)
```

AST · строки 159–166

```
161 Вызывает Super::Activate(bReset)
162 Если (bRenderStateCreated)
164   Вызывает GetWorld()->Scene->AddWindSource(this)
```

<a id="sym-1360703"></a>

## UWindDirectionalSourceComponent::Deactivate

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 168 · function

```
void UWindDirectionalSourceComponent::Deactivate()
```

AST · строки 168–175

```
170 Вызывает Super::Deactivate()
171 Если (SceneProxy)
173   Вызывает GetWorld()->Scene->RemoveWindSource(this)
```

<a id="sym-1360704"></a>

## UWindDirectionalSourceComponent::SetStrength

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 177 · function

```
void UWindDirectionalSourceComponent::SetStrength(float InNewStrength)
```

AST · строки 177–183

```
179 Записывает в Strength значение InNewStrength
182 Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-1360705"></a>

## UWindDirectionalSourceComponent::SetSpeed

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 185 · function

```
void UWindDirectionalSourceComponent::SetSpeed(float InNewSpeed)
```

AST · строки 185–191

```
187 Записывает в Speed значение InNewSpeed
190 Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-1360706"></a>

## UWindDirectionalSourceComponent::SetMinimumGustAmount

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 193 · function

```
void UWindDirectionalSourceComponent::SetMinimumGustAmount(float InNewMinGust)
```

AST · строки 193–199

```
195 Записывает в MinGustAmount значение InNewMinGust
198 Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-1360707"></a>

## UWindDirectionalSourceComponent::SetMaximumGustAmount

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 201 · function

```
void UWindDirectionalSourceComponent::SetMaximumGustAmount(float InNewMaxGust)
```

AST · строки 201–207

```
203 Записывает в MaxGustAmount значение InNewMaxGust
206 Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-1360708"></a>

## UWindDirectionalSourceComponent::SetRadius

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 209 · function

```
void UWindDirectionalSourceComponent::SetRadius(float InNewRadius)
```

AST · строки 209–215

```
211 Записывает в Radius значение InNewRadius
214 Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-1360709"></a>

## UWindDirectionalSourceComponent::SetWindType

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 217 · function

```
void UWindDirectionalSourceComponent::SetWindType(EWindSourceType InNewType)
```

AST · строки 217–223

```
219 Записывает в bPointWind значение InNewType == EWindSourceType::Point
222 Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-1360710"></a>

## UWindDirectionalSourceComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 225 · function

```
void UWindDirectionalSourceComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 225–229

```
227 Вызывает Super::CreateRenderState_Concurrent(Context)
228 Вызывает GetWorld()->Scene->AddWindSource(this)
```

<a id="sym-1360711"></a>

## UWindDirectionalSourceComponent::SendRenderTransform_Concurrent

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 231 · function

```
void UWindDirectionalSourceComponent::SendRenderTransform_Concurrent()
```

AST · строки 231–235

```
233 Вызывает Super::SendRenderTransform_Concurrent()
234 Вызывает GetWorld()->Scene->UpdateWindSource(this)
```

<a id="sym-1360712"></a>

## UWindDirectionalSourceComponent::SendRenderDynamicData_Concurrent

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 237 · function

```
void UWindDirectionalSourceComponent::SendRenderDynamicData_Concurrent()
```

AST · строки 237–241

```
239 Вызывает Super::SendRenderDynamicData_Concurrent()
240 Вызывает GetWorld()->Scene->UpdateWindSource(this)
```

<a id="sym-1360713"></a>

## UWindDirectionalSourceComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 243 · function

```
void UWindDirectionalSourceComponent::DestroyRenderState_Concurrent()
```

AST · строки 243–247

```
245 Вызывает Super::DestroyRenderState_Concurrent()
246 Вызывает GetWorld()->Scene->RemoveWindSource(this)
```

<a id="sym-1360714"></a>

## UWindDirectionalSourceComponent::CreateSceneProxy

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 249 · function

```
FWindSourceSceneProxy * UWindDirectionalSourceComponent::CreateSceneProxy() const
```

AST · строки 249–272

```
251 Если (bPointWind)
253   Возвращает new FWindSourceSceneProxy( GetComponentTransform().GetLocation(), Strength, Speed, MinGustAmount, MaxGustAmount, Radius )
262 Иначе
264   Возвращает new FWindSourceSceneProxy( GetComponentTransform().GetUnitAxis(EAxis::X), Strength, Speed, MinGustAmount, MaxGustAmount )
```

<a id="sym-1360715"></a>

## UWindDirectionalSourceComponent::GetWindParameters

Source/Runtime/Engine/Private/WindDirectionalSource.cpp, строка 274 · function

```
bool UWindDirectionalSourceComponent::GetWindParameters(const FVector & EvaluatePosition,FWindData & OutData,float & Weight) const
```

AST · строки 274–291

```
277 Объявляет — bool bFoundWind = false;
279 Если (bPointWind)
281   Объявляет — FWindSourceSceneProxy LocalProxy = FWindSourceSceneProxy(GetComponentTransform().GetLocation(), Strength, Speed, MinGustAmount, MaxGustAmount, Radius);
282   Записывает в bFoundWind значение LocalProxy.GetWindParameters(EvaluatePosition, OutData, Weight)
284 Иначе
286   Объявляет — FWindSourceSceneProxy LocalProxy = FWindSourceSceneProxy(GetComponentTransform().GetUnitAxis(EAxis::X), Strength, Speed, MinGustAmount, MaxGustAmount);
287   Записывает в bFoundWind значение LocalProxy.GetWindParameters(EvaluatePosition, OutData, Weight)
290 Возвращает bFoundWind
```

<a id="sym-1360716"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/World.cpp, строка 145 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorld,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1360717"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/World.cpp, строка 146 · prototype

```
DEFINE_LOG_CATEGORY(LogSpawn)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1360718"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Engine/Private/World.cpp, строка 149 · prototype

```
CSV_DEFINE_CATEGORY(LevelStreamingProfiling,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1360719"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Engine/Private/World.cpp, строка 150 · prototype

```
CSV_DEFINE_CATEGORY(LevelStreamingAdaptive,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1360720"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Engine/Private/World.cpp, строка 151 · prototype

```
CSV_DEFINE_CATEGORY(LevelStreamingAdaptiveDetail,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1360721"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Engine/Private/World.cpp, строка 152 · prototype

```
CSV_DEFINE_CATEGORY(LevelStreamingDetail,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1360722"></a>

## __anonfd40e3800102

Source/Runtime/Engine/Private/World.cpp, строка 163 · function

```
__anonfd40e3800102(const TArray<FString>& Args)
```

Лямбда AST · строки 163–216

```
162 Захват лямбды — []
164 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
165 Вызывает AssetRegistry.WaitForCompletion()
167 Объявляет — TArray<FAssetData> WorldAssets;
169 Объявляет — FARFilter Filter;
170 Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
171 Вызывает Filter.ClassPaths.Add(FTopLevelAssetPath(UWorld::StaticClass()))
172 Записывает в Filter.bRecursiveClasses значение true
174 Вызывает IAssetRegistry::GetChecked().GetAssets(Filter, WorldAssets)
177 Объявляет — TArray<TPair<FName, uint32>> InconsistentWorlds;
179 Объявляет — int32 Percentage = 0;
180 Объявляет — int32 WorldAssetIndex = 0;
181 Перебор — for (const FAssetData& WorldAsset : WorldAssets)
183   Если (!ULevel::GetIsLevelUsingExternalActorsFromAsset(WorldAsset))
185     Объявляет — FARFilter Filter;
186     Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
187     Вызывает Filter.PackagePaths.Add(*ULevel::GetExternalActorsPath(WorldAsset.PackageName.ToString()))
188     Записывает в Filter.bRecursivePaths значение true
190     Объявляет — TArray<FAssetData> ActorAssets;
191     Вызывает IAssetRegistry::GetChecked().GetAssets(Filter, ActorAssets)
193     Если (!ActorAssets.IsEmpty())
195       Вызывает InconsistentWorlds.Add({ WorldAsset.PackageName, ActorAssets.Num()})
199   Объявляет — const int32 CurrentPercentage = (++WorldAssetIndex * 100) / WorldAssets.Num();
200   Если (Percentage != CurrentPercentage)
202     Записывает в Percentage значение CurrentPercentage
203     Вызывает UE_LOGF(LogWorld, Log, "Processing world packages (%02d%%)", Percentage)
207 Если (InconsistentWorlds.Num())
209   Вызывает UE_LOGF(LogWorld, Warning, "Found %d inconsistent worlds:", InconsistentWorlds.Num())
211   Перебор — for (TPair<FName, uint32> InconsistentWorld : InconsistentWorlds)
213     Вызывает UE_LOGF(LogWorld, Warning, "\t %ls (%d)", *InconsistentWorld.Key.ToString(), InconsistentWorld.Value)
```

<a id="sym-1360723"></a>

## UWorld::GetAddToWorldTimeout

Source/Runtime/Engine/Private/World.cpp, строка 267 · function

```
UE::FTimeout UWorld::GetAddToWorldTimeout() const
```

AST · строки 267–271

```
269 Вызывает check(IsInGameThread())
270 Возвращает AddToWorldTimeout.Get(UE::FTimeout::Never())
```

<a id="sym-1360724"></a>

## UWorld::GetRemoveFromWorldTimeout

Source/Runtime/Engine/Private/World.cpp, строка 273 · function

```
UE::FTimeout UWorld::GetRemoveFromWorldTimeout() const
```

AST · строки 273–277

```
275 Вызывает check(IsInGameThread())
276 Возвращает RemoveFromWorldTimeout.Get(UE::FTimeout::Never())
```

<a id="sym-1360725"></a>

## UE::Private::World::FStreamingLevelsToConsiderIterationScope::FStreamingLevelsToConsiderIterationScope

Source/Runtime/Engine/Private/World.cpp, строка 319 · function

```
UE::Private::World::FStreamingLevelsToConsiderIterationScope::FStreamingLevelsToConsiderIterationScope(FStreamingLevelsToConsider & InStreamingLevelsToConsider)
```

AST · строки 319–323

```
320 Инициализирует — : StreamingLevelsToConsider(InStreamingLevelsToConsider)
322 Вызывает StreamingLevelsToConsider.BeginConsideration()
```

<a id="sym-1360726"></a>

## UE::Private::World::FStreamingLevelsToConsiderIterationScope::~FStreamingLevelsToConsiderIterationScope

Source/Runtime/Engine/Private/World.cpp, строка 325 · function

```
UE::Private::World::FStreamingLevelsToConsiderIterationScope::~FStreamingLevelsToConsiderIterationScope()
```

Передаёт управление StreamingLevelsToConsider.EndConsideration без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает StreamingLevelsToConsider.EndConsideration()
```

<a id="sym-1360727"></a>

## UE::Private::World::ParseAndSetClientHandshakeId

Source/Runtime/Engine/Private/World.cpp, строка 333 · function

```
void UE::Private::World::ParseAndSetClientHandshakeId(FURL & InUrl,UNetConnection * Connection)
```

AST · строки 333–348

```
335 Если (const TCHAR* HandshakeIdStr = InUrl.GetOption(TEXT("HandshakeId="), nullptr))
337   Объявляет — TCHAR* EndStr = nullptr;
338   Объявляет — uint32 HandshakeId = FCString::Strtoi(HandshakeIdStr, &EndStr, 10);
339   Если (HandshakeIdStr != EndStr && HandshakeId )
341     Вызывает Connection->SetClientHandshakeId(HandshakeId)
343   Иначе
345     Вызывает UE_LOGF(LogNet, Warning, "Connection %ls received an invalid client handshake id.", *Connection->GetName())
```

<a id="sym-1360728"></a>

## UE::Private::World::GetLocalPlayerIdentifier

Source/Runtime/Engine/Private/World.cpp, строка 350 · function

```
int32 UE::Private::World::GetLocalPlayerIdentifier(FURL & InUrl)
```

AST · строки 350–367

```
352 Если (const TCHAR* LocalPlayerIdStr = InUrl.GetOption(TEXT("LocalPlayerId="), nullptr))
354   Объявляет — TCHAR* EndStr = nullptr;
355   Объявляет — uint32 LocalPlayerId = FCString::Strtoi(LocalPlayerIdStr, &EndStr, 10);
356   Если (LocalPlayerIdStr != EndStr)
358     Возвращает LocalPlayerId
360   Иначе
362     Вызывает UE_LOGF(LogNet, Warning, "Invalid local player id.")
366 Возвращает 0
```

<a id="sym-1360729"></a>

## FAdaptiveAddToWorld::FAdaptiveAddToWorld

Source/Runtime/Engine/Private/World.cpp, строка 417 · function

```
FAdaptiveAddToWorld::FAdaptiveAddToWorld()
```

AST · строки 417–419

```
418 Пустое тело функции.
```

<a id="sym-1360730"></a>

## FAdaptiveAddToWorld::IsEnabled

Source/Runtime/Engine/Private/World.cpp, строка 421 · function

```
bool FAdaptiveAddToWorld::IsEnabled() const
```

AST · строки 421–424

```
423 Возвращает bEnabled
```

<a id="sym-1360731"></a>

## FAdaptiveAddToWorld::SetEnabled

Source/Runtime/Engine/Private/World.cpp, строка 426 · function

```
void FAdaptiveAddToWorld::SetEnabled(bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 426–429

```
428 Записывает в bEnabled значение bInEnabled
```

<a id="sym-1360732"></a>

## FAdaptiveAddToWorld::BeginUpdate

Source/Runtime/Engine/Private/World.cpp, строка 433 · function

```
void FAdaptiveAddToWorld::BeginUpdate()
```

AST · строки 433–441

```
435 Если (bEnabled)
437   Записывает в WorkUnitsProcessedThisUpdate значение 0
438   Записывает в TotalWorkUnitsRemaining значение 0
439   Записывает в TotalWorkUnitsForLevelsInFlight значение 0
```

<a id="sym-1360733"></a>

## FAdaptiveAddToWorld::EndUpdate

Source/Runtime/Engine/Private/World.cpp, строка 444 · function

```
void FAdaptiveAddToWorld::EndUpdate()
```

AST · строки 444–529

```
446 Если ( !bEnabled )
448   Завершает вызов без значения
450 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_LevelStreamingAdaptiveUpdate)
451 Вызывает CSV_SCOPED_TIMING_STAT(LevelStreamingAdaptiveDetail, Update)
453 Объявляет — double CurrentTimestamp = FPlatformTime::Seconds();
454 Объявляет — float DeltaT = float(CurrentTimestamp - LastUpdateTimestamp);
456 Если (TotalWorkUnitsRemaining > 0)
458   Объявляет — FHistoryEntry& HistoryEntry = UpdateHistory[HistoryFrameIndex];
459   Записывает в HistoryEntry.WorkUnitsProcessed значение WorkUnitsProcessedThisUpdate
460   Записывает в HistoryEntry.DeltaT значение DeltaT
461   Записывает в HistoryEntry.TimeSlice значение GetTimeSlice()
462   Записывает в HistoryFrameIndex значение (HistoryFrameIndex + 1) % HistorySize
465   Если (ValidFrameCount < HistorySize)
467     Записывает в BaseTimeSlice значение GAdaptiveAddToWorldTimeSliceMin
468     Операция — ValidFrameCount++
470   Иначе
473     Объявляет — int32 TotalWorkUnits = 0;
474     Объявляет — float TotalTime = 0.0f;
475     Объявляет — float TotalTimeSliceMs = 0.0f;
476     Цикл — for (int i = 0; i < HistorySize; i++)
478       Обновляет TotalWorkUnits операцией += с UpdateHistory[i].WorkUnitsProcessed
479       Обновляет TotalTime операцией += с UpdateHistory[i].DeltaT
480       Обновляет TotalTimeSliceMs операцией += с UpdateHistory[i].TimeSlice
483     Объявляет — float AverageTimeSliceMs = TotalTimeSliceMs / float(HistorySize);
485     Объявляет — float AverageWorkUnitsPerSecondWith1MsTimeSlice = (float)TotalWorkUnits / ( TotalTime * AverageTimeSliceMs );
486     Вызывает CSV_CUSTOM_STAT(LevelStreamingAdaptiveDetail, AverageWorkUnitsPerSecondWith1MsTimeSlice, AverageWorkUnitsPerSecondWith1MsTimeSlice, ECsvCustomStatOp::Set)
489     Объявляет — float TargetTimeSlice = 0.0f;
490     Если (GAdaptiveAddToWorldMethod == 1)
492       Объявляет — float EstimatedTotalTimeForCurrentLevelsWith1MsTimeSlice = (float)TotalWorkUnitsForLevelsInFlight / AverageWorkUnitsPerSecondWith1MsTimeSlice;
493       Вызывает CSV_CUSTOM_STAT(LevelStreamingAdaptiveDetail, EstimatedTotalTimeForCurrentLevelsWith1MsTimeSlice, EstimatedTotalTimeForCurrentLevelsWith1MsTimeSlice, ECsvCustomStatOp::Set)
494       Записывает в TargetTimeSlice значение EstimatedTotalTimeForCurrentLevelsWith1MsTimeSlice / GAdaptiveAddToWorldTargetMaxTimeRemaining - ExtraTimeSlice
496     Иначе
498       Объявляет — float EstimatedTimeRemainingWith1MsTimeSlice = (float)TotalWorkUnitsRemaining / AverageWorkUnitsPerSecondWith1MsTimeSlice;
499       Вызывает CSV_CUSTOM_STAT(LevelStreamingAdaptiveDetail, EstimatedTimeRemainingWith1MsTimeSlice, EstimatedTimeRemainingWith1MsTimeSlice, ECsvCustomStatOp::Set)
500       Записывает в TargetTimeSlice значение EstimatedTimeRemainingWith1MsTimeSlice / GAdaptiveAddToWorldTargetMaxTimeRemaining - ExtraTimeSlice
503     Объявляет — float DesiredBaseTimeSlice = FMath::Clamp(TargetTimeSlice, GAdaptiveAddToWorldTimeSliceMin, GAdaptiveAddToWorldTimeSliceMax);
506     Объявляет — float NewBaseTimeSlice = DesiredBaseTimeSlice;
507     Если (DesiredBaseTimeSlice > BaseTimeSlice && GAdaptiveAddToWorldTimeSliceMaxIncreasePerSecond > 0.0)
509       Записывает в NewBaseTimeSlice значение FMath::Min(NewBaseTimeSlice, BaseTimeSlice + GAdaptiveAddToWorldTimeSliceMaxIncreasePerSecond * DeltaT)
511     Если (DesiredBaseTimeSlice < BaseTimeSlice && GAdaptiveAddToWorldTimeSliceMaxReducePerSecond > 0.0)
513       Записывает в NewBaseTimeSlice значение FMath::Max(NewBaseTimeSlice, BaseTimeSlice - GAdaptiveAddToWorldTimeSliceMaxReducePerSecond * DeltaT)
515     Записывает в BaseTimeSlice значение NewBaseTimeSlice
518 Иначе
520   Записывает в BaseTimeSlice значение GAdaptiveAddToWorldTimeSliceMin
523 Вызывает CSV_CUSTOM_STAT(LevelStreamingAdaptiveDetail, WorkUnitsProcessedPerSecond, float(WorkUnitsProcessedThisUpdate)/DeltaT, ECsvCustomStatOp::Set)
524 Вызывает CSV_CUSTOM_STAT(LevelStreamingAdaptiveDetail, WorkUnitsProcessedThisUpdate, WorkUnitsProcessedThisUpdate, ECsvCustomStatOp::Set)
525 Вызывает CSV_CUSTOM_STAT(LevelStreamingAdaptive, TimeSlice, GetTimeSlice(), ECsvCustomStatOp::Set)
526 Вызывает CSV_CUSTOM_STAT(LevelStreamingAdaptive, WorkUnitsRemaining, TotalWorkUnitsRemaining, ECsvCustomStatOp::Set)
527 Вызывает CSV_CUSTOM_STAT(LevelStreamingAdaptive, TotalWorkUnitsForLevelsInFlight, TotalWorkUnitsForLevelsInFlight, ECsvCustomStatOp::Set)
528 Записывает в LastUpdateTimestamp значение CurrentTimestamp
```

<a id="sym-1360734"></a>

## FAdaptiveAddToWorld::RegisterAddToWorldWork

Source/Runtime/Engine/Private/World.cpp, строка 531 · function

```
void FAdaptiveAddToWorld::RegisterAddToWorldWork(int32 StartWorkUnits,int32 EndWorkUnits,int32 TotalWorkUnits)
```

AST · строки 531–536

```
533 Обновляет WorkUnitsProcessedThisUpdate операцией += с StartWorkUnits - EndWorkUnits
534 Обновляет TotalWorkUnitsRemaining операцией += с EndWorkUnits
535 Обновляет TotalWorkUnitsForLevelsInFlight операцией += с TotalWorkUnits
```

<a id="sym-1360735"></a>

## FAdaptiveAddToWorld::GetTimeSlice

Source/Runtime/Engine/Private/World.cpp, строка 538 · function

```
float FAdaptiveAddToWorld::GetTimeSlice() const
```

AST · строки 538–541

```
540 Возвращает ExtraTimeSlice + BaseTimeSlice
```

<a id="sym-1360736"></a>

## FAdaptiveAddToWorld::SetExtraTimeSlice

Source/Runtime/Engine/Private/World.cpp, строка 543 · function

```
void FAdaptiveAddToWorld::SetExtraTimeSlice(float InExtraTimeSlice)
```

Выполняет присваивание ExtraTimeSlice из InExtraTimeSlice. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 543–546

```
545 Записывает в ExtraTimeSlice значение InExtraTimeSlice
```

<a id="sym-1360737"></a>

## ForEachNetDriver

Source/Runtime/Engine/Private/World.cpp, строка 568 · function

```
void ForEachNetDriver(UEngine * Engine,const UWorld * const World,const Function InFunction)
```

AST · строки 568–583

```
570 Если (Engine == nullptr || World == nullptr)
572   Завершает вызов без значения
575 Объявляет — FWorldContext* const Context = Engine->GetWorldContextFromWorld(World);
576 Если (Context != nullptr)
578   Перебор — for (FNamedNetDriver& Driver : Context->ActiveNetDrivers)
580     Вызывает InFunction(Driver.NetDriver)
```

<a id="sym-1360738"></a>

## FActorSpawnParameters::FActorSpawnParameters

Source/Runtime/Engine/Private/World.cpp, строка 585 · function

```
FActorSpawnParameters::FActorSpawnParameters()
```

AST · строки 585–610

```
586 Инициализирует — : Name(NAME_None) , Template(NULL) , Owner(NULL) , Instigator(NULL) , OverrideLevel(NULL) #if WITH_EDITOR , OverridePackage(nullptr) #endif , OverrideParentComponent(nullptr) , SpawnCollisionHandlingOverride(ESpawnActorCollisionHandlingMethod::Undefined) , bRemoteOwned(false) , bNoFail(false) , bDeferConstruction(false) , bAllowDuringConstructionScript(false) #if !WITH_EDITOR , bForceGloballyUniqueName(false) #else , bTemporaryEditorActor(false) , bHideFromSceneOutliner(false) , bCreateActorPackage(true) #endif , NameMode(ESpawnActorNameMode::Required_Fatal) , ObjectFlags(RF_Transactional)
609 Пустое тело функции.
```

<a id="sym-1360739"></a>

## FLevelCollection::FLevelCollection

Source/Runtime/Engine/Private/World.cpp, строка 612 · function

```
FLevelCollection::FLevelCollection()
```

AST · строки 612–620

```
613 Инициализирует — : CollectionType(ELevelCollectionType::DynamicSourceLevels) , bIsVisible(true) , GameState(nullptr) , NetDriver(nullptr) , DemoNetDriver(nullptr) , PersistentLevel(nullptr)
619 Пустое тело функции.
```

<a id="sym-1360740"></a>

## FLevelCollection::~FLevelCollection

Source/Runtime/Engine/Private/World.cpp, строка 622 · function

```
FLevelCollection::~FLevelCollection()
```

AST · строки 622–632

```
624 Перебор — for (ULevel* Level : Levels)
626   Если (Level)
628     Вызывает check(Level->GetCachedLevelCollection() == this)
629     Вызывает Level->SetCachedLevelCollection(nullptr)
```

<a id="sym-1360741"></a>

## FLevelCollection::FLevelCollection

Source/Runtime/Engine/Private/World.cpp, строка 634 · function

```
FLevelCollection::FLevelCollection(FLevelCollection && Other)
```

AST · строки 634–651

```
635 Инициализирует — : CollectionType(Other.CollectionType) , bIsVisible(Other.bIsVisible) , GameState(Other.GameState) , NetDriver(Other.NetDriver) , DemoNetDriver(Other.DemoNetDriver) , PersistentLevel(Other.PersistentLevel) , Levels(MoveTemp(Other.Levels))
643 Перебор — for (ULevel* Level : Levels)
645   Если (Level)
647     Вызывает check(Level->GetCachedLevelCollection() == &Other)
648     Вызывает Level->SetCachedLevelCollection(this)
```

<a id="sym-1360742"></a>

## FLevelCollection::operator =

Source/Runtime/Engine/Private/World.cpp, строка 653 · function

```
FLevelCollection & FLevelCollection::operator =(FLevelCollection && Other)
```

Границы Ctags · строки 653–676

```
655 Если (this != &Other)
657   Записывает в CollectionType значение Other.CollectionType
658   Записывает в GameState значение Other.GameState
659   Записывает в NetDriver значение Other.NetDriver
660   Записывает в DemoNetDriver значение Other.DemoNetDriver
661   Записывает в PersistentLevel значение Other.PersistentLevel
662   Записывает в Levels значение MoveTemp(Other.Levels)
663   Записывает в bIsVisible значение Other.bIsVisible
665   Перебор — for (ULevel* Level : Levels)
667     Если (Level)
669       Вызывает check(Level->GetCachedLevelCollection() == &Other)
670       Вызывает Level->SetCachedLevelCollection(this)
675 Возвращает *this
```

<a id="sym-1360743"></a>

## FLevelCollection::SetPersistentLevel

Source/Runtime/Engine/Private/World.cpp, строка 678 · function

```
void FLevelCollection::SetPersistentLevel(ULevel * const Level)
```

Выполняет присваивание PersistentLevel из Level. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 678–681

```
680 Записывает в PersistentLevel значение Level
```

<a id="sym-1360744"></a>

## FLevelCollection::AddLevel

Source/Runtime/Engine/Private/World.cpp, строка 683 · function

```
void FLevelCollection::AddLevel(ULevel * const Level)
```

AST · строки 683–692

```
685 Если (Level)
688   Вызывает check(Level->GetCachedLevelCollection() == nullptr)
689   Вызывает Levels.Add(Level)
690   Вызывает Level->SetCachedLevelCollection(this)
```

<a id="sym-1360745"></a>

## FLevelCollection::RemoveLevel

Source/Runtime/Engine/Private/World.cpp, строка 694 · function

```
void FLevelCollection::RemoveLevel(ULevel * const Level)
```

AST · строки 694–702

```
696 Если (Level)
698   Вызывает check(Level->GetCachedLevelCollection() == this)
699   Вызывает Level->SetCachedLevelCollection(nullptr)
700   Вызывает Levels.Remove(Level)
```

<a id="sym-1360746"></a>

## FScopedLevelCollectionContextSwitch::FScopedLevelCollectionContextSwitch

Source/Runtime/Engine/Private/World.cpp, строка 704 · function

```
FScopedLevelCollectionContextSwitch::FScopedLevelCollectionContextSwitch(const FLevelCollection * const InLevelCollection,UWorld * const InWorld)
```

AST · строки 704–717

```
705 Инициализирует — : World(InWorld) , SavedTickingCollectionIndex(InWorld ? InWorld->GetActiveLevelCollectionIndex() : INDEX_NONE)
708 Если (World)
710   Объявляет — const int32 FoundIndex = World->GetLevelCollections().IndexOfByPredicate([InLevelCollection](const FLevelCollection& Collection) { return &Collection == InLevelCollection; });
715   Вызывает World->SetActiveLevelCollection(FoundIndex)
```

<a id="sym-1360747"></a>

## FScopedLevelCollectionContextSwitch::FScopedLevelCollectionContextSwitch::__anonfd40e3800202

Source/Runtime/Engine/Private/World.cpp, строка 711 · function

```
FScopedLevelCollectionContextSwitch::FScopedLevelCollectionContextSwitch::__anonfd40e3800202(const FLevelCollection& Collection)
```

Лямбда AST · строки 711–713

```
710 Захват лямбды — [InLevelCollection]
712 Возвращает &Collection == InLevelCollection
```

<a id="sym-1360748"></a>

## FScopedLevelCollectionContextSwitch::FScopedLevelCollectionContextSwitch

Source/Runtime/Engine/Private/World.cpp, строка 719 · function

```
FScopedLevelCollectionContextSwitch::FScopedLevelCollectionContextSwitch(int32 InLevelCollectionIndex,UWorld * const InWorld)
```

AST · строки 719–727

```
720 Инициализирует — : World(InWorld) , SavedTickingCollectionIndex(InWorld ? InWorld->GetActiveLevelCollectionIndex() : INDEX_NONE)
723 Если (World)
725   Вызывает World->SetActiveLevelCollection(InLevelCollectionIndex)
```

<a id="sym-1360749"></a>

## FScopedLevelCollectionContextSwitch::~FScopedLevelCollectionContextSwitch

Source/Runtime/Engine/Private/World.cpp, строка 729 · function

```
FScopedLevelCollectionContextSwitch::~FScopedLevelCollectionContextSwitch()
```

AST · строки 729–735

```
731 Если (World)
733   Вызывает World->SetActiveLevelCollection(SavedTickingCollectionIndex)
```

<a id="sym-1360750"></a>

## FWorldPartitionEvents::BroadcastWorldPartitionInitialized

Source/Runtime/Engine/Private/World.cpp, строка 737 · function

```
void FWorldPartitionEvents::BroadcastWorldPartitionInitialized(UWorld * InWorld,UWorldPartition * InWorldPartition)
```

AST · строки 737–741

```
739 Вызывает check(InWorld)
740 Вызывает InWorld->BroadcastWorldPartitionInitialized(InWorldPartition)
```

<a id="sym-1360751"></a>

## FWorldPartitionEvents::BroadcastWorldPartitionUninitialized

Source/Runtime/Engine/Private/World.cpp, строка 743 · function

```
void FWorldPartitionEvents::BroadcastWorldPartitionUninitialized(UWorld * InWorld,UWorldPartition * InWorldPartition)
```

AST · строки 743–747

```
745 Вызывает check(InWorld)
746 Вызывает InWorld->BroadcastWorldPartitionUninitialized(InWorldPartition)
```

<a id="sym-1360752"></a>

## FWorldSubsystemCollection::FWorldSubsystemCollection

Source/Runtime/Engine/Private/World.cpp, строка 749 · prototype

```
FWorldSubsystemCollection::FWorldSubsystemCollection()
```

Явное объявление · строки 749–749

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1360753"></a>

## FWorldSubsystemCollection::~FWorldSubsystemCollection

Source/Runtime/Engine/Private/World.cpp, строка 750 · prototype

```
FWorldSubsystemCollection::~FWorldSubsystemCollection()
```

Явное объявление · строки 750–750

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1360754"></a>

## FWorldSubsystemCollection::OnSubsystemAdded

Source/Runtime/Engine/Private/World.cpp, строка 752 · function

```
void FWorldSubsystemCollection::OnSubsystemAdded(TNonNullPtr<USubsystem> Subsystem)
```

AST · строки 752–771

```
754 Вызывает Super::OnSubsystemAdded(Subsystem)
756 Объявляет — UWorldSubsystem* WorldSubsystem = CastChecked<UWorldSubsystem>(Subsystem.Get());
757 Объявляет — UWorld* World = CastChecked<UWorld>(GetOuter());
760 Если (!WorldSubsystem->HasCalledPostInitialize() && World->bIsWorldInitialized)
762   Вызывает WorldSubsystem->PostInitialize()
763   Вызывает WorldSubsystem->EnsureHasCalledPostInitialize()
766 Если (!WorldSubsystem->HasCalledBeginPlay() && World->HasBegunPlay())
768   Вызывает WorldSubsystem->OnWorldBeginPlay(*World)
769   Вызывает WorldSubsystem->EnsureHasCalledBeginPlay()
```

<a id="sym-1360755"></a>

## UWorld::UWorld

Source/Runtime/Engine/Private/World.cpp, строка 835 · function

```
UWorld::UWorld(const FObjectInitializer & ObjectInitializer)
```

AST · строки 835–886

```
836 Инициализирует — : UObject(ObjectInitializer) , bAllowDeferredPhysicsStateCreation(false) , FeatureLevel(GMaxRHIFeatureLevel) , bIsBuilt(false) , bIsWorldInitialized(false) #if WITH_EDITOR , bDebugFrameStepExecutedThisFrame(false) , bToggledBetweenPIEandSIEThisFrame(false) , bPurgedScene(false) #endif , bShouldTick(true) , bHasEverBeenInitialized(false) , bAllowLumenPrimitiveTrackingInPreviewWorld(false) , bIsThePostGCDelegateRegistered(false) , bIsBeingCleanedUp(false) , ActiveLevelCollectionIndex(INDEX_NONE) , AudioDeviceHandle() #if WITH_EDITOR , HierarchicalLODBuilder(new FHierarchicalLODBuilder(this)) #endif , URL(FURL(NULL)) , FXSystem(NULL) , FlushLevelStreamingType(EFlushLevelStreamingType::None) , NextTravelType(TRAVEL_Relative) #if WITH_EDITOR , bWorldWasCleanedUp(false) #endif , CleanupWorldTag(0)
866 Записывает в TimerManager значение new FTimerManager()
867 Ветка препроцессора — #if WITH_EDITOR
868   Вызывает SetPlayInEditorInitialNetMode(ENetMode::NM_Standalone)
869   Записывает в bBroadcastSelectionChange значение true
870   Вызывает EditorViews.SetNum(ELevelViewportType::LVT_MAX)
873 Вызывает FWorldDelegates::OnPostWorldCreation.Broadcast(this)
875 Если (!bDisableInGamePerfTrackersForUninitializedWorlds)
877   Записывает в PerfTrackers значение new FWorldInGamePerformanceTrackers()
879 Иначе
881   Записывает в PerfTrackers значение nullptr
884 Записывает в IsInBlockTillLevelStreamingCompleted значение 0
885 Записывает в BlockTillLevelStreamingCompletedEpoch значение 0
```

<a id="sym-1360756"></a>

## UWorld::~UWorld

Source/Runtime/Engine/Private/World.cpp, строка 889 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UWorld::~UWorld()
```

AST · строки 889–899

```
891 Ветка препроцессора — #if WITH_STATE_STREAM
892   Вызывает check(!StateStreamManager)
895 Если (PerfTrackers)
897   Операция — delete PerfTrackers
```

<a id="sym-1360757"></a>

## UWorld::Serialize

Source/Runtime/Engine/Private/World.cpp, строка 902 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UWorld::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 902–1017

```
904 Вызывает Super::Serialize( Ar )
906 Операция — Ar << PersistentLevel
908 Если (Ar.UEVer() < VER_UE4_ADD_EDITOR_VIEWS)
910   Ветка препроцессора — #if WITH_EDITOR
911     Вызывает EditorViews.SetNum(4)
913   Цикл — for (int32 i = 0; i < 4; ++i)
915     Объявляет — FLevelViewportInfo TempViewportInfo;
916     Операция — Ar << TempViewportInfo
917     Ветка препроцессора — #if WITH_EDITOR
918       Если (Ar.IsLoading())
920         Записывает в EditorViews[i] значение TempViewportInfo
925 Ветка препроцессора — #if WITH_EDITOR
926   Если ( Ar.IsLoading() )
928     Перебор — for (FLevelViewportInfo& ViewportInfo : EditorViews)
930       Записывает в ViewportInfo.CamUpdated значение true
932       Если ( ViewportInfo.CamOrthoZoom < MIN_ORTHOZOOM || ViewportInfo.CamOrthoZoom > MAX_ORTHOZOOM )
934         Записывает в ViewportInfo.CamOrthoZoom значение DEFAULT_ORTHOZOOM
937     Вызывает EditorViews.SetNum(ELevelViewportType::LVT_MAX)
941 Если (Ar.UEVer() < VER_UE4_REMOVE_SAVEGAMESUMMARY)
943   Объявляет — UObject* DummyObject;
944   Операция — Ar << DummyObject
947 Если ( !Ar.IsLoading() && !Ar.IsSaving() )
949   Операция — Ar << Levels
950   Ветка препроцессора — #if WITH_EDITORONLY_DATA
951     Операция — Ar << CurrentLevel
953   Операция — Ar << URL
955   Операция — Ar << NetDriver
957   Перебор — for (TObjectPtr<ULineBatchComponent>& LineBatcher : LineBatchers)
959     Операция — Ar << LineBatcher
962   Операция — Ar << PhysicsField
964   Операция — Ar << MyParticleEventManager
965   Операция — Ar << GameState
966   Операция — Ar << AuthorityGameMode
967   Операция — Ar << NetworkManager
969   Операция — Ar << NavigationSystem
970   Операция — Ar << AvoidanceManager
973 Операция — Ar << ExtraReferencedObjects
975 Ветка препроцессора — #if WITH_EDITOR
976   Если (Ar.IsSaving() && Ar.IsPersistent())
978     Объявляет — TArray<ULevelStreaming*> PersistedStreamingLevels;
979     Вызывает PersistedStreamingLevels.Reserve(StreamingLevels.Num())
980     Вызывает Algo::CopyIf(StreamingLevels, PersistedStreamingLevels, [&](ULevelStreaming* LevelStreaming) { return LevelStreaming && !LevelStreaming->HasAnyFlags(RF_Transient); })
981     Операция — Ar << PersistedStreamingLevels
983     Если (Ar.IsObjectReferenceCollector())
985       Вызывает FWorldDelegates::OnCollectSaveReferences.Broadcast(this, Ar)
988   Фрагмент с неоднозначным синтаксисом — else
991 Операция — Ar << StreamingLevels
995 Если ( !HasAnyFlags( RF_ClassDefaultObject ) && Ar.IsPersistent() )
997   Вызывает Ar.ThisContainsMap()
998   Вызывает GetOutermost()->ThisContainsMap()
999   Вызывает GetOutermost()->ThisShouldLoadUncooked(Ar)
1002 Ветка препроцессора — #if WITH_EDITOR
1004   Если (Ar.GetPortFlags() & PPF_DuplicateForPIE)
1006     Операция — Ar << OriginLocation
1007     Операция — Ar << RequestedOriginLocation
1008     Операция — Ar << OriginalWorldName
1012   Если (GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor))
1014     Вызывает ClearFlags(RF_Public|RF_Standalone)
```

<a id="sym-1360758"></a>

## UWorld::Serialize::__anonfd40e3800302

Source/Runtime/Engine/Private/World.cpp, строка 980 · function

```
UWorld::Serialize::__anonfd40e3800302(ULevelStreaming* LevelStreaming)
```

Лямбда AST · строки 980–980

```
980 Захват лямбды — [&]
980 Возвращает LevelStreaming && !LevelStreaming->HasAnyFlags(RF_Transient)
```

<a id="sym-1360759"></a>

## UWorld::AddReferencedObjects

Source/Runtime/Engine/Private/World.cpp, строка 1019 · function

```
void UWorld::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 1019–1050

```
1021 Объявляет — UWorld* This = CastChecked<UWorld>(InThis);
1023 Ветка препроцессора — #if WITH_EDITOR
1024   Если ( GIsEditor )
1026     Вызывает Collector.AddReferencedObject( This->PersistentLevel, This )
1027     Вызывает Collector.AddReferencedObjects(This->Levels, This)
1028     Вызывает Collector.AddReferencedObject( This->CurrentLevel, This )
1029     Вызывает Collector.AddReferencedObject( This->NetDriver, This )
1030     Вызывает Collector.AddReferencedObject( This->DemoNetDriver, This )
1031     Перебор — for (TObjectPtr<ULineBatchComponent>& LineBatcher : This->LineBatchers)
1033       Вызывает Collector.AddReferencedObject(LineBatcher, This)
1035     Вызывает Collector.AddReferencedObject( This->PhysicsField, This)
1036     Вызывает Collector.AddReferencedObject( This->MyParticleEventManager, This )
1037     Вызывает Collector.AddReferencedObject( This->GameState, This )
1038     Вызывает Collector.AddReferencedObject( This->AuthorityGameMode, This )
1039     Вызывает Collector.AddReferencedObject( This->NetworkManager, This )
1040     Вызывает Collector.AddReferencedObject( This->NavigationSystem, This )
1041     Вызывает Collector.AddReferencedObject( This->AvoidanceManager, This )
1045 Вызывает This->StreamingLevelsToConsider.AddReferencedObjects(InThis, Collector)
1047 Вызывает This->SubsystemCollection.AddReferencedObjects(InThis, Collector)
1049 Вызывает Super::AddReferencedObjects( InThis, Collector )
```

<a id="sym-1360760"></a>

## UWorld::IsDataValid

Source/Runtime/Engine/Private/World.cpp, строка 1053 · function

```
EDataValidationResult UWorld::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 1053–1085

```
1055 Объявляет — EDataValidationResult Result = EDataValidationResult::NotValidated;
1058 Если (Context.GetAssociatedExternalObjects().Num() != 0)
1060   Перебор — for (const FAssetData& Asset : Context.GetAssociatedExternalObjects())
1062     Если (AActor* Actor = Cast<AActor>(Asset.FastGetAsset(false)))
1064       Вызывает ensureMsgf(Actor->GetWorld() == this, TEXT("Attempting to validate actor %s whose owning world is %s and not this (%s)"), *GetPathNameSafe(Actor), *GetPathNameSafe(Actor->GetWorld()), *GetPathName())
1068       Записывает в Result значение CombineDataValidationResults(Result, Actor->IsDataValid(Context))
1072 Иначе
1075   Цикл — for (FActorIterator It(this, EActorIteratorFlags::SkipPendingKill); It; ++It)
1077     Объявляет — AActor* Actor = *It;
1078     Если (Actor)
1080       Записывает в Result значение CombineDataValidationResults(Result, Actor->IsDataValid(Context))
1084 Возвращает CombineDataValidationResults(Result, Super::IsDataValid(Context))
```

<a id="sym-1360761"></a>

## UWorld::Rename

Source/Runtime/Engine/Private/World.cpp, строка 1087 · function

```
bool UWorld::Rename(const TCHAR * InName,UObject * NewOuter,ERenameFlags Flags)
```

AST · строки 1087–1343

```
1089 Вызывает check(PersistentLevel)
1091 Объявляет — UPackage* OldPackage = GetOutermost();
1093 Объявляет — bool bShouldFail = false;
1094 Вызывает FWorldDelegates::OnPreWorldRename.Broadcast(this, InName, NewOuter, Flags, bShouldFail)
1097 Вызывает PersistentLevel->HandleLegacyMapBuildData()
1099 Объявляет — const bool bTestRename = (Flags & REN_Test) != 0;
1101 Объявляет — FHierarchicalLODUtilitiesModule& Module = FModuleManager::LoadModuleChecked<FHierarchicalLODUtilitiesModule>("HierarchicalLODUtilities");
1102 Объявляет — IHierarchicalLODUtilities* Utilities = Module.GetUtilities();
1104 Объявляет — TArray<UPackage*> OldHLODPackages;
1105 Объявляет — const int32 NumHLODLevels = PersistentLevel->GetWorldSettings()->GetNumHierarchicalLODLevels();
1107 Если (!bTestRename)
1109   Вызывает OldHLODPackages.SetNumZeroed(NumHLODLevels)
1111   Перебор — for (AActor* Actor : PersistentLevel->Actors)
1113     Если (ALODActor* LODActor = Cast<ALODActor>(Actor))
1115       Если (UHLODProxy* HLODProxy = LODActor->GetProxy())
1117         Записывает в OldHLODPackages[LODActor->LODLevel - 1] значение HLODProxy->GetPackage()
1123 Если (bShouldFail)
1125   Возвращает false
1128 Объявляет — const FWorldRenameFromRootContext PreRenameFromRootContext({ InName, NewOuter, Flags });
1129 Объявляет — const FWorldRenameFromRootContext PostRenameFromRootContext({ GetFName(), GetOuter(), Flags });
1131 Если (!bTestRename)
1133   Вызывает PersistentLevel->PreRenameFromRoot(PreRenameFromRootContext)
1137 Если ( !Super::Rename(InName, NewOuter, Flags) )
1139   Возвращает false
1142 Если (!bTestRename)
1144   Вызывает PersistentLevel->PostRenameFromRoot(PostRenameFromRootContext)
1150 Если (PersistentLevel->MapBuildData)
1152   Объявляет — FName NewMapBuildDataName = PersistentLevel->MapBuildData->GetFName();
1153   Объявляет — UObject* NewMapBuildDataOuter = nullptr;
1155   Если (PersistentLevel->MapBuildData->IsLegacyBuildData())
1157     Записывает в NewMapBuildDataOuter значение NewOuter
1159     Объявляет — TArray<UTexture2D*> LightMapsAndShadowMaps;
1160     Вызывает GetLightMapsAndShadowMaps(PersistentLevel, LightMapsAndShadowMaps)
1162     Перебор — for (UTexture2D* Tex : LightMapsAndShadowMaps)
1164       Если (Tex)
1166         Если (!Tex->Rename(*Tex->GetName(), NewOuter, Flags))
1168           Возвращает false
1172     Записывает в NewMapBuildDataOuter значение NewOuter
1174   Иначе
1176     Объявляет — FString NewPackageName = NewOuter ? NewOuter->GetOutermost()->GetName() : GetOutermost()->GetName();
1177     Обновляет NewPackageName операцией += с TEXT("_BuiltData")
1178     Записывает в NewMapBuildDataName значение FPackageName::GetShortFName(*NewPackageName)
1179     Объявляет — UPackage* BuildDataPackage = PersistentLevel->MapBuildData->GetOutermost();
1181     Если (!BuildDataPackage->Rename(*NewPackageName, nullptr, Flags))
1183       Возвращает false
1186     Записывает в NewMapBuildDataOuter значение BuildDataPackage
1189   Если (!PersistentLevel->MapBuildData->Rename(*NewMapBuildDataName.ToString(), NewMapBuildDataOuter, Flags))
1191     Возвращает false
1196 Если (!bTestRename)
1200   Объявляет — TArray<AActor*> CopyActors;
1201   Вызывает CopyActors.Reserve(PersistentLevel->Actors.Num())
1202   Вызывает Algo::CopyIf(PersistentLevel->Actors, CopyActors, [](AActor* InActor) { return InActor && InActor->IsMainPackageActor(); })
1206   Перебор — for (AActor* Actor : CopyActors)
1208     Объявляет — UPackage* ExternalPackage = Actor->GetPackage();
1209     Вызывает Actor->SetPackageExternal(false)
1211     Объявляет — TArray<UObject*> DependantObjects;
1212     Вызывает ForEachObjectWithPackage(ExternalPackage, [&DependantObjects](UObject* Object) { if (!Cast<UDeletedObjectPlaceholder>(Object)) { DependantObjects.Add(Object); } return true; }, EGetObjectsFlags::None)
1221     Вызывает Actor->SetPackageExternal(true)
1224     Перебор — for (UObject* DependantObject : DependantObjects)
1226       Вызывает DependantObject->Rename(nullptr, Actor->GetExternalPackage(), Flags)
1231   Если (PersistentLevel->IsUsingExternalObjects())
1233     Вызывает ForEachObjectWithOuter(PersistentLevel, [this](UObject* Object) { if (Object->IsPackageExternal() && !Object->IsA<AActor>()) { FExternalPackageHelper::SetPackagingMode(Object, PersistentLevel, false); FExternalPackageHelper::SetPackagingMode(Object, PersistentLevel, true); } return true; }, EGetObjectsFlags::IncludeNestedObjects)
1246 Если (!FUObjectThreadContext::Get().IsRoutingPostLoad)
1248   Объявляет — const bool bDontCreate = true;
1249   Объявляет — UBlueprint* LevelScriptBlueprint = PersistentLevel->GetLevelScriptBlueprint(bDontCreate);
1250   Если ( LevelScriptBlueprint )
1253     Если ( bTestRename )
1256       Если (!LevelScriptBlueprint->RenameGeneratedClasses(InName, NewOuter, Flags))
1258         Возвращает false
1261     Иначе
1265       Если (UObject* ExistingObject = StaticFindObject(nullptr, LevelScriptBlueprint->GetOuter(), InName))
1267         Вызывает ExistingObject->Rename(nullptr, nullptr, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
1271       Если ( !LevelScriptBlueprint->Rename(InName, LevelScriptBlueprint->GetOuter(), Flags) )
1273         Возвращает false
1280 Объявляет — UPackage* NewPackage = GetOutermost();
1281 Если ( !bTestRename && NewPackage != OldPackage )
1284   Если ( UWorld::FindWorldInPackage(OldPackage) == NULL )
1286     Вызывает OldPackage->ClearPackageFlags(PKG_ContainsMap)
1290   Вызывает NewPackage->ThisContainsMap()
1294 Если (!bTestRename && OldHLODPackages.FindByPredicate([](UPackage* InPackage) -> bool { return InPackage != nullptr; }))
1296   Объявляет — TArray<UObject*> DeleteObjects;
1298   Цикл — for (int32 HLODIndex = 0; HLODIndex < NumHLODLevels; ++HLODIndex)
1300     Если (OldHLODPackages[HLODIndex] != nullptr)
1302       Объявляет — UPackage* NewHLODPackage = Utilities->CreateOrRetrieveLevelHLODPackage(PersistentLevel, HLODIndex);
1304       Объявляет — TArray<UObject*> Objects;
1306       Вызывает ForEachObjectWithOuter(OldHLODPackages[HLODIndex], [&Objects](UObject* Obj) { if (ObjectTools::IsObjectBrowsable(Obj)) { Objects.Add(Obj); } })
1314       Перебор — for (UObject* Object : Objects)
1316         Если (UHLODProxy* HLODProxy = Cast<UHLODProxy>(Object))
1319           Вызывает HLODProxy->Rename(*FPackageName::GetShortName(*NewHLODPackage->GetName()), NewHLODPackage)
1320           Вызывает HLODProxy->SetMap(this)
1322         Иначе
1324           Вызывает Object->Rename(*Object->GetName(), NewHLODPackage)
1328       Вызывает DeleteObjects.Add(Cast<UObject>(OldHLODPackages[HLODIndex]))
1333   Вызывает ObjectTools::DeleteObjectsUnchecked(DeleteObjects)
1337 Если (!bTestRename)
1339   Вызывает FWorldDelegates::OnPostWorldRename.Broadcast(this)
1342 Возвращает true
```

<a id="sym-1360762"></a>

## UWorld::Rename::__anonfd40e3800402

Source/Runtime/Engine/Private/World.cpp, строка 1202 · function

```
UWorld::Rename::__anonfd40e3800402(AActor* InActor)
```

Лямбда AST · строки 1202–1202

```
1202 Захват лямбды — []
1202 Возвращает InActor && InActor->IsMainPackageActor()
```

<a id="sym-1360763"></a>

## UWorld::Rename::__anonfd40e3800502

Source/Runtime/Engine/Private/World.cpp, строка 1213 · function

```
UWorld::Rename::__anonfd40e3800502(UObject* Object)
```

Лямбда AST · строки 1213–1219

```
1212 Захват лямбды — [&DependantObjects]
1214 Если (!Cast<UDeletedObjectPlaceholder>(Object))
1216   Вызывает DependantObjects.Add(Object)
1218 Возвращает true
```

<a id="sym-1360764"></a>

## UWorld::Rename::__anonfd40e3800602

Source/Runtime/Engine/Private/World.cpp, строка 1234 · function

```
UWorld::Rename::__anonfd40e3800602(UObject* Object)
```

Лямбда AST · строки 1234–1241

```
1233 Захват лямбды — [this]
1235 Если (Object->IsPackageExternal() && !Object->IsA<AActor>())
1237   Вызывает FExternalPackageHelper::SetPackagingMode(Object, PersistentLevel, false)
1238   Вызывает FExternalPackageHelper::SetPackagingMode(Object, PersistentLevel, true)
1240 Возвращает true
```

<a id="sym-1360765"></a>

## UWorld::Rename::__anonfd40e3800702

Source/Runtime/Engine/Private/World.cpp, строка 1294 · function

```
bool UWorld::Rename::__anonfd40e3800702(UPackage* InPackage)
```

Лямбда AST · строки 1294–1294

```
1294 Захват лямбды — []
1294 Возвращает InPackage != nullptr
```

<a id="sym-1360766"></a>

## UWorld::Rename::__anonfd40e3800802

Source/Runtime/Engine/Private/World.cpp, строка 1307 · function

```
UWorld::Rename::__anonfd40e3800802(UObject* Obj)
```

Лямбда AST · строки 1307–1312

```
1306 Захват лямбды — [&Objects]
1308 Если (ObjectTools::IsObjectBrowsable(Obj))
1310   Вызывает Objects.Add(Obj)
```

<a id="sym-1360767"></a>

## UWorld::PostDuplicate

Source/Runtime/Engine/Private/World.cpp, строка 1346 · function

```
void UWorld::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 1346–1516

```
1348 Вызывает Super::PostDuplicate(bDuplicateForPIE)
1350 Объявляет — TArray<UObject*> ObjectsToFixReferences;
1351 Объявляет — TMap<UObject*, UObject*> ReplacementMap;
1355 Если ( !bDuplicateForPIE )
1357   Вызывает check(PersistentLevel)
1360   Если ( !PersistentLevel->OwningWorld )
1362     Записывает в PersistentLevel->OwningWorld значение this
1365   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1367     Если ( !CurrentLevel )
1369       Записывает в CurrentLevel значение PersistentLevel
1373   Объявляет — UPackage* MyPackage = GetOutermost();
1376   Вызывает MyPackage->ThisContainsMap()
1378   Ветка препроцессора — #if WITH_EDITOR
1380     Вызывает ObjectsToFixReferences.Add(this)
1385     Если (PersistentLevel->MapBuildData)
1387       Объявляет — UPackage* BuildDataPackage = MyPackage;
1388       Объявляет — FName NewMapBuildDataName = PersistentLevel->MapBuildData->GetFName();
1390       Если (!PersistentLevel->MapBuildData->IsLegacyBuildData())
1392         Записывает в BuildDataPackage значение PersistentLevel->CreateMapBuildDataPackage()
1393         Записывает в NewMapBuildDataName значение FPackageName::GetShortFName(BuildDataPackage->GetFName())
1396       Объявляет — UObject* NewBuildData = StaticDuplicateObject(PersistentLevel->MapBuildData, BuildDataPackage, NewMapBuildDataName);
1397       Вызывает NewBuildData->MarkPackageDirty()
1398       Вызывает ReplacementMap.Add(PersistentLevel->MapBuildData, NewBuildData)
1399       Вызывает ObjectsToFixReferences.Add(NewBuildData)
1401       Объявляет — UObject* NewTextureOuter = MyPackage;
1403       Если (!PersistentLevel->MapBuildData->IsLegacyBuildData())
1405         Записывает в NewTextureOuter значение NewBuildData
1408       Объявляет — TArray<UTexture2D*> LightMapsAndShadowMaps;
1409       Вызывает GetLightMapsAndShadowMaps(PersistentLevel, LightMapsAndShadowMaps)
1412       Перебор — for (UTexture2D* Tex : LightMapsAndShadowMaps)
1414         Если (Tex && Tex->GetOutermost() != NewTextureOuter)
1416           Объявляет — UObject* NewTex = StaticDuplicateObject(Tex, NewTextureOuter, Tex->GetFName());
1417           Вызывает ReplacementMap.Add(Tex, NewTex)
1424 Вызывает FWorldDelegates::OnPostDuplicate.Broadcast(this, bDuplicateForPIE, ReplacementMap, ObjectsToFixReferences)
1426 Ветка препроцессора — #if WITH_EDITOR
1428   Если (ReplacementMap.Num() > 0)
1430     Перебор — for (UObject* Obj : ObjectsToFixReferences)
1432       Объявляет — FArchiveReplaceObjectRef<UObject> ReplaceAr(Obj, ReplacementMap, EArchiveReplaceObjectFlags::IgnoreOuterRef);
1435     Перебор — for (UObject* Obj : ObjectsToFixReferences)
1437       Вызывает Obj->PostEditChange()
1441   Если (bDuplicateForPIE)
1445     Объявляет — TWeakObjectPtr<ULevel> PersistentLevelPtr(PersistentLevel);
1446     Объявляет — auto ValidateTextureOverridesForPIE = [PersistentLevelPtr, FeatureLevel = GetFeatureLevel()]() { ULevel* Level = PersistentLevelPtr.Get(); if (Level) { TRACE_CPUPROFILER_EVENT_SCOPE(ValidateTextureOverridesForPIE); TSet<UMaterialInterface*> ProcessedMaterials; TArray<UMaterialInterface*> Materials; TArray<UPrimitiveComponent*> Components; // When duplicating for PIE, duplicated objects will have RF_NeedPostLoad, and GetUsedMaterials might invoke ConditionalPostLoad on its MID, triggering a // PostLoad chain from MID->Component->Actor->Level, which will remove null entries from the Actors array, resulting in an assert in the iterator. TArray<TObjectPtr<AActor>> LocalActors(Level->Actors); for (const TObjectPtr<AActor>& Actor : LocalActors) { if (Actor != nullptr) { Components.Reset(); Actor->GetComponents<UPrimitiveComponent>(Components); for (UPrimitiveComponent* Component : Components) { Materials.Reset(); Component->GetUsedMaterials(Materials); for (UMaterialInterface* Material : Materials) { bool bIsAlreadyInSet = false; ProcessedMaterials.FindOrAdd(Material, &bIsAlreadyInSet); if (!bIsAlreadyInSet) { if (UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(Material)) { MaterialInstance->ValidateTextureOverrides(GetFeatureLevelShaderPlatform_Checked(FeatureLevel)); } } } } } } } };
1492     Если (FAssetCompilingManager::Get().GetNumRemainingAssets() == 0)
1494       Вызывает ValidateTextureOverridesForPIE()
1496     Иначе
1500       Объявляет — TSharedPtr<FDelegateHandle> DelegateHandle = MakeShareable(new FDelegateHandle());
1501       Записывает в *DelegateHandle значение FAssetCompilingManager::Get().OnAssetPostCompileEvent().AddWeakLambda(this, [DelegateHandle, ValidateTextureOverridesForPIE](const TArray<FAssetCompileData>&) { if (FAssetCompilingManager::Get().GetNumRemainingAssets() == 0) { ValidateTextureOverridesForPIE(); // Must be the last line because it will destroy the lambda along with the capture verify(FAssetCompilingManager::Get().OnAssetPostCompileEvent().Remove(*DelegateHandle)); } } )
```

<a id="sym-1360768"></a>

## UWorld::PostDuplicate::__anonfd40e3800902

Source/Runtime/Engine/Private/World.cpp, строка 1448 · function

```
UWorld::PostDuplicate::__anonfd40e3800902()
```

Лямбда AST · строки 1448–1488

```
1447 Захват лямбды — [PersistentLevelPtr, FeatureLevel = GetFeatureLevel()]
1449 Объявляет — ULevel* Level = PersistentLevelPtr.Get();
1450 Если (Level)
1452   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ValidateTextureOverridesForPIE)
1454   Объявляет — TSet<UMaterialInterface*> ProcessedMaterials;
1455   Объявляет — TArray<UMaterialInterface*> Materials;
1456   Объявляет — TArray<UPrimitiveComponent*> Components;
1460   Объявляет — TArray<TObjectPtr<AActor>> LocalActors(Level->Actors);
1462   Перебор — for (const TObjectPtr<AActor>& Actor : LocalActors)
1464     Если (Actor != nullptr)
1466       Вызывает Components.Reset()
1467       Вызывает Actor->GetComponents<UPrimitiveComponent>(Components)
1468       Перебор — for (UPrimitiveComponent* Component : Components)
1470         Вызывает Materials.Reset()
1471         Вызывает Component->GetUsedMaterials(Materials)
1472         Перебор — for (UMaterialInterface* Material : Materials)
1474           Объявляет — bool bIsAlreadyInSet = false;
1475           Вызывает ProcessedMaterials.FindOrAdd(Material, &bIsAlreadyInSet)
1476           Если (!bIsAlreadyInSet)
1478             Если (UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(Material))
1480               Вызывает MaterialInstance->ValidateTextureOverrides(GetFeatureLevelShaderPlatform_Checked(FeatureLevel))
```

<a id="sym-1360769"></a>

## UWorld::PostDuplicate::__anonfd40e3800a02

Source/Runtime/Engine/Private/World.cpp, строка 1503 · function

```
UWorld::PostDuplicate::__anonfd40e3800a02(const TArray<FAssetCompileData>&)
```

Лямбда AST · строки 1503–1511

```
1502 Захват лямбды — [DelegateHandle, ValidateTextureOverridesForPIE]
1504 Если (FAssetCompilingManager::Get().GetNumRemainingAssets() == 0)
1506   Вызывает ValidateTextureOverridesForPIE()
1509   Вызывает verify(FAssetCompilingManager::Get().OnAssetPostCompileEvent().Remove(*DelegateHandle))
```

<a id="sym-1360770"></a>

## UWorld::BeginDestroy

Source/Runtime/Engine/Private/World.cpp, строка 1518 · function

```
void UWorld::BeginDestroy()
```

AST · строки 1518–1554

```
1520 Вызывает Super::BeginDestroy()
1522 Ветка препроцессора — #if WITH_EDITOR
1525   Если (WorldType == EWorldType::Inactive && IsInitialized())
1527     Вызывает CleanupWorld()
1531 Перебор — for (FLevelCollection& LevelCollection : LevelCollections)
1533   Объявляет — TSet<TObjectPtr<ULevel>> CollectionLevels = LevelCollection.GetLevels();
1534   Перебор — for (ULevel* CollectionLevel : CollectionLevels)
1536     Вызывает LevelCollection.RemoveLevel(CollectionLevel)
1540 Если (PhysicsScene != nullptr)
1543   Вызывает PhysicsScene->BeginDestroy()
1546 Если (Scene)
1548   Вызывает Scene->UpdateParameterCollections(TArray<FMaterialParameterCollectionInstanceResource*>())
1551 Объявляет — FAudioDeviceHandle EmptyHandle;
1552 Вызывает SetAudioDevice(EmptyHandle)
1553 Вызывает check(!AudioDeviceDestroyedHandle.IsValid())
```

<a id="sym-1360771"></a>

## UWorld::ReleasePhysicsScene

Source/Runtime/Engine/Private/World.cpp, строка 1556 · function

```
void UWorld::ReleasePhysicsScene()
```

AST · строки 1556–1568

```
1558 Если (PhysicsScene)
1560   Операция — delete PhysicsScene
1561   Записывает в PhysicsScene значение NULL
1563   Если (GPhysCommandHandler)
1565     Вызывает GPhysCommandHandler->Flush()
```

<a id="sym-1360772"></a>

## UWorld::FinishDestroy

Source/Runtime/Engine/Private/World.cpp, строка 1570 · function

```
void UWorld::FinishDestroy()
```

AST · строки 1570–1666

```
1572 Если (bIsWorldInitialized)
1574   Вызывает UE_LOGF(LogWorld, Warning, "UWorld::FinishDestroy called after InitWorld without calling CleanupWorld first.")
1579 Если (bHasEverBeenInitialized)
1581   Вызывает FWorldDelegates::OnPreWorldFinishDestroy.Broadcast(this)
1584   Вызывает WaitForAllAsyncTraceTasks()
1588   Вызывает SetNavigationSystem(nullptr)
1590   Если (FXSystem)
1592     Вызывает FFXSystemInterface::MarkPendingKill( FXSystem.Get() )
1593     Записывает в FXSystem значение NULL
1596   Вызывает ReleasePhysicsScene()
1598   Ветка препроцессора — #if WITH_STATE_STREAM
1599     Вызывает StateStreamManager->Game_DestroyLane(LaneId)
1602   Если (Scene)
1604     Вызывает Scene->Release()
1605     Записывает в Scene значение NULL
1607     Ветка препроцессора — #if WITH_STATE_STREAM
1608       Записывает в StateStreamManager значение nullptr
1614 Ветка препроцессора — #if WITH_STATE_STREAM
1615   Если (StateStreamManager)
1617     Записывает в StateStreamManager значение nullptr
1622 Если ( GWorld == this )
1624   Записывает в GWorld значение NULL
1627 Если (TimerManager)
1629   Операция — delete TimerManager
1632 Ветка препроцессора — #if WITH_EDITOR
1633   Если (HierarchicalLODBuilder)
1635     Операция — delete HierarchicalLODBuilder
1641 Объявляет — UPackage* WorldPackage = GetOutermost();
1643 Если (WorldPackage->HasAnyPackageFlags(PKG_ContainsMap))
1645   Объявляет — bool bContainsAnotherWorld = false;
1646   Объявляет — TArray<UObject*> PotentialWorlds;
1647   Вызывает GetObjectsWithPackage(WorldPackage, PotentialWorlds, EGetObjectsFlags::None)
1648   Перебор — for (UObject* PotentialWorld : PotentialWorlds)
1650     Объявляет — UWorld* World = Cast<UWorld>(PotentialWorld);
1651     Если (World && World != this)
1653       Записывает в bContainsAnotherWorld значение true
1654       Выходит из ближайшего цикла или switch — break;
1658   Если ( !bContainsAnotherWorld )
1660     Вызывает WorldPackage->ClearPackageFlags(PKG_ContainsMap)
1665 Вызывает Super::FinishDestroy()
```

<a id="sym-1360773"></a>

## UWorld::IsReadyForFinishDestroy

Source/Runtime/Engine/Private/World.cpp, строка 1668 · function

```
bool UWorld::IsReadyForFinishDestroy()
```

AST · строки 1668–1688

```
1672 Объявляет — const bool bIsSingleThreadEnvironment = FPlatformProcess::SupportsMultithreading() == false;
1673 Если (bIsSingleThreadEnvironment == false)
1675   Если (PhysicsScene != nullptr)
1677     Вызывает PhysicsScene->KillSafeAsyncTasks()
1678     Вызывает PhysicsScene->WaitSolverTasks()
1680     Если (PhysicsScene->AreAnyTasksPending())
1682       Возвращает false
1687 Возвращает Super::IsReadyForFinishDestroy()
```

<a id="sym-1360774"></a>

## UWorld::PostLoad

Source/Runtime/Engine/Private/World.cpp, строка 1690 · function

```
void UWorld::PostLoad()
```

AST · строки 1690–1810

```
1693 Записывает в WorldType значение EWorldType::Inactive
1695 Если (!UWorld::WorldTypePreLoadMap.IsEmpty())
1697   Объявляет — EWorldType::Type * PreLoadWorldType = UWorld::WorldTypePreLoadMap.Find(GetOuter()->GetFName());
1698   Если (PreLoadWorldType)
1700     Записывает в WorldType значение *PreLoadWorldType
1702   Иначе
1704     Перебор — for (const TPair<FName, EWorldType::Type>& WorldTypePair : UWorld::WorldTypePreLoadMap)
1706       Если (UPackage* WorldPackage = FindPackage(nullptr, *WorldTypePair.Key.ToString()))
1708         Если (FollowWorldRedirectorInPackage(WorldPackage) == this)
1710           Вызывает check(WorldType == WorldTypePair.Value)
1711           Выходит из ближайшего цикла или switch — break;
1718 Вызывает Super::PostLoad()
1719 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1720   Записывает в CurrentLevel значение PersistentLevel
1722 Ветка препроцессора — #if WITH_EDITOR
1723   Вызывает RepairSingletonActors()
1724   Вызывает RepairStreamingLevels()
1727 Цикл — for (auto It = StreamingLevels.CreateIterator(); It; ++It)
1729   Если (ULevelStreaming* const StreamingLevel = *It)
1733     Если (PersistentLevel && (StreamingLevel->GetWorldAsset() == this || StreamingLevel->GetLoadedLevel() == PersistentLevel))
1736       Вызывает It.RemoveCurrent()
1737       Вызывает MarkPackageDirty()
1739     Иначе
1741       Вызывает FStreamingLevelPrivateAccessor::OnLevelAdded(StreamingLevel)
1742       Если (FStreamingLevelPrivateAccessor::UpdateTargetState(StreamingLevel))
1744         Вызывает StreamingLevelsToConsider.Add(StreamingLevel)
1748   Иначе
1751     Вызывает It.RemoveCurrent()
1756 Вызывает FLevelStreamingGCHelper::AddGarbageCollectorCallback()
1759 Вызывает SetupParameterCollectionInstances()
1762 Если (!bIsThePostGCDelegateRegistered)
1764   Записывает в bIsThePostGCDelegateRegistered значение true
1765   Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().AddUObject(this, &UWorld::OnPostGC)
1768 Ветка препроцессора — #if WITH_EDITOR
1769   Если (GIsEditor)
1772     Объявляет — const bool bLoadedForDiff = GetPackage()->HasAnyPackageFlags(PKG_ForDiffing);
1773     Если (!GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor) && !bLoadedForDiff && (!IsInstanced() || GetPackage()->GetPathName().StartsWith(TEXT("/Temp/Untitled"))))
1776       Объявляет — const FString ShortPackageName = FPackageName::GetLongPackageAssetName(GetPackage()->GetName());
1777       Записывает в OriginalWorldName значение GetFName()
1778       Если (GetName() != ShortPackageName)
1781         Вызывает UObject::Rename(*ShortPackageName, NULL, REN_NonTransactional | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
1785       Вызывает SetFlags(RF_Public | RF_Standalone)
1789     Если (ABrush* DefaultBrush = PersistentLevel->Actors.Num() < 2 ? NULL : Cast<ABrush>(PersistentLevel->Actors[1]))
1791       Если (UModel* Model = DefaultBrush->Brush)
1793         Если (Model->GetOuter() != DefaultBrush->GetOuter())
1795           Вызывает Model->Rename(TEXT("Brush"), DefaultBrush->GetOuter(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
1801     Если ( !ThumbnailInfo )
1803       Записывает в ThumbnailInfo значение NewObject<UWorldThumbnailInfo>(this, NAME_None, RF_Transactional)
1809 Вызывает ResetAverageRequiredTexturePoolSize()
```

<a id="sym-1360775"></a>

## UWorld::AppendToClassSchema

Source/Runtime/Engine/Private/World.cpp, строка 1813 · function

```
void UWorld::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

AST · строки 1813–1818

```
1815 Вызывает Super::AppendToClassSchema(Context)
1816 Объявляет — constexpr FGuid WorldCookGuid(0x4b58bae1, 0x85e04e88, 0xa8511c76, 0x1d656890);
1817 Вызывает Context.Update(&WorldCookGuid, sizeof(WorldCookGuid))
```

<a id="sym-1360776"></a>

## UWorld::DeclareConstructClasses

Source/Runtime/Engine/Private/World.cpp, строка 1820 · function

```
void UWorld::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 1820–1825

```
1822 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
1823 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(GEngine->WorldSettingsClass))
1824 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UWorldThumbnailInfo::StaticClass()))
```

<a id="sym-1360777"></a>

## UWorld::PreDuplicate

Source/Runtime/Engine/Private/World.cpp, строка 1828 · function

```
void UWorld::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

AST · строки 1828–1834

```
1830 Если (PersistentLevel)
1832   Вызывает PersistentLevel->PreDuplicate(DupParams)
```

<a id="sym-1360778"></a>

## UWorld::PreSaveRoot

Source/Runtime/Engine/Private/World.cpp, строка 1836 · function

```
void UWorld::PreSaveRoot(FObjectPreSaveRootContext ObjectSaveContext)
```

AST · строки 1836–1859

```
1838 Если (!ObjectSaveContext.IsFirstConcurrentSave())
1840   Завершает вызов без значения
1843 Ветка препроцессора — #if WITH_EDITOR
1845   Вызывает FStaticMeshCompilingManager::Get().FinishAllCompilation()
1848   Вызывает FActorDeferredScriptManager::Get().FinishAllCompilation()
1850   Если (!PersistentLevel->bAreComponentsCurrentlyRegistered)
1853     Записывает в bWorldWasCleanedUp значение IsCleanedUp()
1854     Вызывает ResetCleanedUpState()
1858 Вызывает PersistentLevel->PreSaveFromRoot(ObjectSaveContext)
```

<a id="sym-1360779"></a>

## UWorld::PostSaveRoot

Source/Runtime/Engine/Private/World.cpp, строка 1861 · function

```
void UWorld::PostSaveRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

AST · строки 1861–1887

```
1863 Вызывает Super::PostSaveRoot(ObjectSaveContext)
1864 Если (!ObjectSaveContext.IsLastConcurrentSave())
1866   Завершает вызов без значения
1869 Вызывает PersistentLevel->PostSaveFromRoot(ObjectSaveContext)
1871 Ветка препроцессора — #if WITH_EDITOR
1872   Если ( ObjectSaveContext.IsCleanupRequired() )
1874     Если (!bWorldWasCleanedUp)
1877       Записывает в CleanupWorldTag значение ++CleanupWorldGlobalTag
1881   Если (!ObjectSaveContext.IsProceduralSave() && !ObjectSaveContext.IsFromAutoSave())
1884     Записывает в OriginalWorldName значение GetFName()
```

<a id="sym-1360780"></a>

## UWorld::GetWorld

Source/Runtime/Engine/Private/World.cpp, строка 1889 · function

```
UWorld * UWorld::GetWorld() const
```

AST · строки 1889–1895

```
1894 Возвращает const_cast<UWorld*>(this)
```

<a id="sym-1360781"></a>

## UWorld::SetupParameterCollectionInstances

Source/Runtime/Engine/Private/World.cpp, строка 1897 · function

```
void UWorld::SetupParameterCollectionInstances()
```

AST · строки 1897–1913

```
1899 Объявляет — ULevel* Level = PersistentLevel;
1900 Объявляет — const bool bIsWorldPartitionRuntimeCell = Level && Level->IsWorldPartitionRuntimeCell();
1901 Если (!bIsWorldPartitionRuntimeCell)
1903   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_World_SetupParameterCollectionInstances)
1906   Перебор — for (UMaterialParameterCollection* CurrentCollection : TObjectRange<UMaterialParameterCollection>())
1908     Вызывает AddParameterCollectionInstance(CurrentCollection, false)
1911   Вызывает UpdateParameterCollectionInstances(false, false)
```

<a id="sym-1360782"></a>

## UWorld::AddParameterCollectionInstance

Source/Runtime/Engine/Private/World.cpp, строка 1915 · function

```
void UWorld::AddParameterCollectionInstance(UMaterialParameterCollection * Collection,bool bUpdateScene)
```

AST · строки 1915–1934

```
1917 Вызывает check(Collection)
1919 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_World_AddParameterCollectionInstance)
1921 Объявляет — int32 ExistingIndex = INDEX_NONE;
1923 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < ParameterCollectionInstances.Num(); InstanceIndex++)
1925   Объявляет — const UMaterialParameterCollectionInstance* Instance = ParameterCollectionInstances[InstanceIndex];
1926   Если (Instance != nullptr && Instance->GetCollection() == Collection)
1928     Записывает в ExistingIndex значение InstanceIndex
1929     Выходит из ближайшего цикла или switch — break;
1933 Вызывает CreateParameterCollectionInstance(ExistingIndex, Collection, bUpdateScene)
```

<a id="sym-1360783"></a>

## UWorld::GetParameterCollectionInstance

Source/Runtime/Engine/Private/World.cpp, строка 1936 · function

```
UMaterialParameterCollectionInstance * UWorld::GetParameterCollectionInstance(const UMaterialParameterCollection * Collection) const
```

AST · строки 1936–1953

```
1938 Если (!Collection)
1940   Возвращает nullptr
1943 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < ParameterCollectionInstances.Num(); InstanceIndex++)
1945   Если (ParameterCollectionInstances[InstanceIndex]->GetCollection() == Collection)
1947     Возвращает ParameterCollectionInstances[InstanceIndex]
1952 Возвращает const_cast<UWorld*>(this)->CreateParameterCollectionInstance(INDEX_NONE, const_cast<UMaterialParameterCollection*>(Collection), true)
```

<a id="sym-1360784"></a>

## UWorld::UpdateParameterCollectionInstances

Source/Runtime/Engine/Private/World.cpp, строка 1955 · function

```
void UWorld::UpdateParameterCollectionInstances(bool bUpdateInstanceUniformBuffers,bool bRecreateUniformBuffer)
```

AST · строки 1955–1979

```
1957 Если (Scene)
1959   Объявляет — TArray<FMaterialParameterCollectionInstanceResource*> InstanceResources;
1961   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < ParameterCollectionInstances.Num(); InstanceIndex++)
1963     Объявляет — UMaterialParameterCollectionInstance* Instance = ParameterCollectionInstances[InstanceIndex];
1965     Если (bUpdateInstanceUniformBuffers)
1967       Вызывает Instance->UpdateRenderState(bRecreateUniformBuffer)
1969     Иначе
1971       Вызывает checkf(!bRecreateUniformBuffer, TEXT("Recreate Uniform Buffer was requested but cannot be executed because bUpdateInstanceUniformBuffers was false"))
1974     Вызывает InstanceResources.Add(Instance->GetResource())
1977   Вызывает Scene->UpdateParameterCollections(InstanceResources)
```

<a id="sym-1360785"></a>

## UWorld::CreateParameterCollectionInstance

Source/Runtime/Engine/Private/World.cpp, строка 1981 · function

```
UMaterialParameterCollectionInstance * UWorld::CreateParameterCollectionInstance(int32 ExistingIndex,UMaterialParameterCollection * Collection,bool bUpdateScene)
```

AST · строки 1981–2010

```
1983 Объявляет — UMaterialParameterCollectionInstance* NewInstance = NewObject<UMaterialParameterCollectionInstance>();
1984 Вызывает NewInstance->SetCollection(Collection, this)
1986 Если (ExistingIndex != INDEX_NONE)
1989   Записывает в ParameterCollectionInstances[ExistingIndex] значение NewInstance
1991 Иначе
1994   Вызывает ParameterCollectionInstances.Add(NewInstance)
1999 Вызывает NewInstance->UpdateRenderState(true)
2001 Если (bUpdateScene)
2006   Вызывает UpdateParameterCollectionInstances(false, false)
2009 Возвращает NewInstance
```

<a id="sym-1360786"></a>

## UWorld::OnPostGC

Source/Runtime/Engine/Private/World.cpp, строка 2013 · function

```
void UWorld::OnPostGC()
```

AST · строки 2013–2028

```
2015 Объявляет — bool bRemovedSomething = false;
2016 Цикл — for (int32 InstanceIndex = ParameterCollectionInstances.Num()-1; InstanceIndex >= 0; InstanceIndex--)
2018   Если (!ParameterCollectionInstances[InstanceIndex]->IsCollectionValid())
2020     Вызывает ParameterCollectionInstances.RemoveAt(InstanceIndex)
2021     Записывает в bRemovedSomething значение true
2024 Если (bRemovedSomething)
2026   Вызывает UpdateParameterCollectionInstances(false, false)
```

<a id="sym-1360787"></a>

## UWorld::GetCanvasForRenderingToTarget

Source/Runtime/Engine/Private/World.cpp, строка 2032 · function

```
UCanvas * UWorld::GetCanvasForRenderingToTarget()
```

AST · строки 2032–2040

```
2034 Если (!CanvasForRenderingToTarget)
2036   Записывает в CanvasForRenderingToTarget значение NewObject<UCanvas>(GetTransientPackage(), NAME_None)
2039 Возвращает CanvasForRenderingToTarget
```

<a id="sym-1360788"></a>

## UWorld::GetCanvasForDrawMaterialToRenderTarget

Source/Runtime/Engine/Private/World.cpp, строка 2042 · function

```
UCanvas * UWorld::GetCanvasForDrawMaterialToRenderTarget()
```

AST · строки 2042–2050

```
2044 Если (!CanvasForDrawMaterialToRenderTarget)
2046   Записывает в CanvasForDrawMaterialToRenderTarget значение NewObject<UCanvas>(GetTransientPackage(), NAME_None)
2049 Возвращает CanvasForDrawMaterialToRenderTarget
```

<a id="sym-1360789"></a>

## UWorld::GetCollisionProfileChannelAndResponseParams

Source/Runtime/Engine/Private/World.cpp, строка 2052 · function

```
void UWorld::GetCollisionProfileChannelAndResponseParams(FName ProfileName,ECollisionChannel & CollisionChannel,FCollisionResponseParams & ResponseParams)
```

AST · строки 2052–2064

```
2054 Если (UCollisionProfile::GetChannelAndResponseParams(ProfileName, CollisionChannel, ResponseParams))
2056   Завершает вызов без значения
2060 Вызывает UE_LOGF(LogPhysics, Warning, "COLLISION PROFILE [%ls] is not found", *ProfileName.ToString())
2062 Записывает в CollisionChannel значение ECC_WorldStatic
2063 Записывает в ResponseParams значение FCollisionResponseParams::DefaultResponseParam
```

<a id="sym-1360790"></a>

## UWorld::CreateAISystem

Source/Runtime/Engine/Private/World.cpp, строка 2066 · function

```
UAISystemBase * UWorld::CreateAISystem()
```

AST · строки 2066–2096

```
2068 Объявляет — const bool bShouldHaveAISystemInThisNetMode = UAISystemBase::ShouldInstantiateInNetMode(GetNetMode());
2074 Если (AISystem && !bShouldHaveAISystemInThisNetMode)
2076   Вызывает AISystem->CleanupWorld(/*bSessionEnded*/false, /*bCleanupResources*/true)
2077   Записывает в AISystem значение nullptr
2081 Если (AISystem == nullptr && bShouldHaveAISystemInThisNetMode && PersistentLevel)
2083   Объявляет — const FName AIModuleName = UAISystemBase::GetAISystemModuleName();
2084   Объявляет — const AWorldSettings* WorldSettings = PersistentLevel->GetWorldSettings(false);
2085   Если (AIModuleName.IsNone() == false && WorldSettings && WorldSettings->IsAISystemEnabled())
2087     Объявляет — IAISystemModule* AISystemModule = FModuleManager::LoadModulePtr<IAISystemModule>(AIModuleName);
2088     Если (AISystemModule)
2090       Записывает в AISystem значение AISystemModule->CreateAISystemInstance(this)
2095 Возвращает AISystem
```

<a id="sym-1360791"></a>

## UWorld::RepairChaosActors

Source/Runtime/Engine/Private/World.cpp, строка 2098 · function

```
void UWorld::RepairChaosActors()
```

AST · строки 2098–2166

```
2100 Если (!PhysicsScene_Chaos)
2103   Объявляет — UWorld *OwningWorld = ULevel::StreamedLevelsOwningWorld.FindRef(PersistentLevel->GetOutermost()->GetFName()).Get();
2104   Если (OwningWorld)
2106     Записывает в PersistentLevel->OwningWorld значение OwningWorld
2107     Записывает в PhysicsScene_Chaos значение PersistentLevel->OwningWorld->PhysicsScene_Chaos
2111 Если (!PhysicsScene_Chaos)
2113   Объявляет — FChaosSolversModule* ChaosModule = FChaosSolversModule::GetModule();
2114   Вызывает check(ChaosModule)
2115   Объявляет — bool bHasChaosActor = false;
2116   Цикл — for (int32 i = 0; i < PersistentLevel->Actors.Num(); ++i)
2118     Если (PersistentLevel->Actors[i] && ChaosModule->IsValidSolverActorClass(PersistentLevel->Actors[i]->GetClass()))
2120       Записывает в bHasChaosActor значение true
2122       Объявляет — bool bClearOwningWorld = false;
2124       Если (PersistentLevel->OwningWorld == nullptr)
2126         Записывает в bClearOwningWorld значение true
2127         Записывает в PersistentLevel->OwningWorld значение this
2130       Вызывает PersistentLevel->Actors[i]->SetHasActorRegisteredAllComponents()
2131       Вызывает PersistentLevel->Actors[i]->PostRegisterAllComponents()
2133       Если (bClearOwningWorld)
2135         Записывает в PersistentLevel->OwningWorld значение nullptr
2138       Выходит из ближайшего цикла или switch — break;
2141   Если (!bHasChaosActor)
2143     Объявляет — bool bClearOwningWorld = false;
2145     Если (PersistentLevel->OwningWorld == nullptr)
2147       Записывает в bClearOwningWorld значение true
2148       Записывает в PersistentLevel->OwningWorld значение this
2151     Объявляет — FActorSpawnParameters ChaosSpawnInfo;
2152     Записывает в ChaosSpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
2153     Записывает в ChaosSpawnInfo.Name значение TEXT("DefaultChaosActor")
2154     Вызывает SpawnActor(ChaosModule->GetSolverActorClass(), nullptr, nullptr, ChaosSpawnInfo)
2155     Вызывает check(PhysicsScene_Chaos)
2157     Если (bClearOwningWorld)
2159       Записывает в PersistentLevel->OwningWorld значение nullptr
2165 Записывает в DefaultPhysicsScene_Chaos значение PhysicsScene_Chaos
```

<a id="sym-1360792"></a>

## UWorld::GetChaosEventRelay

Source/Runtime/Engine/Private/World.cpp, строка 2168 · function

```
UChaosEventRelay * UWorld::GetChaosEventRelay()
```

AST · строки 2168–2175

```
2170 Если (PhysicsScene)
2172   Возвращает PhysicsScene->GetChaosEventRelay()
2174 Возвращает nullptr
```

<a id="sym-1360793"></a>

## UWorld::RepairStreamingLevels

Source/Runtime/Engine/Private/World.cpp, строка 2177 · function

```
void UWorld::RepairStreamingLevels()
```

AST · строки 2177–2191

```
2179 Цикл — for (int32 Index = 0; Index < StreamingLevels.Num(); )
2181   Объявляет — ULevelStreaming* StreamingLevel = StreamingLevels[Index];
2182   Если (StreamingLevel && !StreamingLevel->IsValidStreamingLevel())
2184     Вызывает StreamingLevels.RemoveAtSwap(Index)
2186   Иначе
2188     Операция — ++Index
```

<a id="sym-1360794"></a>

## UWorld::RepairSingletonActorOfClass

Source/Runtime/Engine/Private/World.cpp, строка 2193 · function

```
void UWorld::RepairSingletonActorOfClass(TSubclassOf<AActor> ActorClass)
```

AST · строки 2193–2223

```
2195 Объявляет — AActor* FoundActor = nullptr;
2197 Цикл — for (int32 i=0; i<PersistentLevel->Actors.Num(); i++)
2199   Если (AActor* CurrentActor = PersistentLevel->Actors[i])
2201     Если (CurrentActor->IsA(ActorClass))
2203       Если (FoundActor)
2205         Если (FoundActor == CurrentActor)
2207           Вызывает UE_LOGF(LogWorld, Log, "Extra '%ls' actor found. Resave level %ls to clean up.", *CurrentActor->GetPathName(), *PersistentLevel->GetPathName())
2208           Записывает в PersistentLevel->Actors[i] значение nullptr
2210         Иначе
2212           Вызывает UE_LOGF(LogWorld, Log, "Extra '%ls' actor found. Resave level %ls and actor to cleanup.", *CurrentActor->GetPathName(), *PersistentLevel->GetPathName())
2213           Вызывает CurrentActor->Destroy()
2216       Иначе
2218         Записывает в FoundActor значение CurrentActor
```

<a id="sym-1360795"></a>

## UWorld::RepairWorldSettings

Source/Runtime/Engine/Private/World.cpp, строка 2225 · function

```
void UWorld::RepairWorldSettings()
```

AST · строки 2225–2298

```
2227 Объявляет — AWorldSettings* ExistingWorldSettings = PersistentLevel->GetWorldSettings(false);
2229 Если (ExistingWorldSettings == nullptr && PersistentLevel->Actors.Num() > 0)
2231   Записывает в ExistingWorldSettings значение Cast<AWorldSettings>(PersistentLevel->Actors[0])
2232   Если (ExistingWorldSettings)
2235     Вызывает PersistentLevel->SetWorldSettings(ExistingWorldSettings)
2241 Если (ExistingWorldSettings == nullptr || ExistingWorldSettings->GetClass() != GEngine->WorldSettingsClass)
2244   Если (ExistingWorldSettings)
2246     Вызывает ExistingWorldSettings->Rename(nullptr, PersistentLevel, REN_AllowPackageLinkerMismatch)
2249   Объявляет — bool bClearOwningWorld = false;
2251   Если (PersistentLevel->OwningWorld == nullptr)
2253     Записывает в bClearOwningWorld значение true
2254     Записывает в PersistentLevel->OwningWorld значение this
2257   Объявляет — FActorSpawnParameters SpawnInfo;
2258   Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
2259   Записывает в SpawnInfo.Name значение GEngine->WorldSettingsClass->GetFName()
2260   Объявляет — AWorldSettings* const NewWorldSettings = SpawnActor<AWorldSettings>( GEngine->WorldSettingsClass, SpawnInfo );
2263   Если (ExistingWorldSettings)
2265     Вызывает NewWorldSettings->UnregisterAllComponents()
2266     Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams CopyParams;
2267     Записывает в CopyParams.bNotifyObjectReplacement значение true
2268     Вызывает UEngine::CopyPropertiesForUnrelatedObjects(ExistingWorldSettings, NewWorldSettings, CopyParams)
2269     Вызывает NewWorldSettings->RegisterAllComponents()
2272   Вызывает PersistentLevel->SetWorldSettings(NewWorldSettings)
2275   Вызывает PersistentLevel->SortActorList()
2277   Если (bClearOwningWorld)
2279     Записывает в PersistentLevel->OwningWorld значение nullptr
2284 Если (PersistentLevel->Actors.Num() > 1)
2286   Цикл — for (int32 Index = 1, ActorNum = PersistentLevel->Actors.Num(); Index < ActorNum; ++Index)
2288     Объявляет — AActor* Actor = PersistentLevel->Actors[Index];
2289     Если (Actor != nullptr && Actor->IsA<AWorldSettings>())
2291       Вызывает UE_LOGF(LogWorld, Warning, "Extra World Settings '%ls' actor found. Resave level %ls to clean up.", *Actor->GetPathName(), *PersistentLevel->GetPathName())
2292       Вызывает Actor->Destroy()
2297 Вызывает check(GetWorldSettings())
```

<a id="sym-1360796"></a>

## UWorld::RepairSingletonActors

Source/Runtime/Engine/Private/World.cpp, строка 2300 · function

```
void UWorld::RepairSingletonActors()
```

Передаёт управление RepairWorldSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2300–2303

```
2302 Вызывает RepairWorldSettings()
```

<a id="sym-1360797"></a>

## UWorld::RepairDefaultBrush

Source/Runtime/Engine/Private/World.cpp, строка 2306 · function

```
void UWorld::RepairDefaultBrush()
```

AST · строки 2306–2411

```
2310 Объявляет — ABrush* DefaultBrush = PersistentLevel->Actors.Num()<2 ? NULL : Cast<ABrush>(PersistentLevel->Actors[1]);
2311 Если (GIsEditor)
2313   Если (!DefaultBrush || !DefaultBrush->IsStaticBrush() || DefaultBrush->BrushType != Brush_Default || !DefaultBrush->GetBrushComponent() || !DefaultBrush->Brush || !DefaultBrush->Brush->Polys || DefaultBrush->Brush->Polys->Element.IsEmpty())
2317     Записывает в DefaultBrush значение SpawnBrush()
2318     Вызывает check(DefaultBrush->GetBrushComponent())
2319     Записывает в DefaultBrush->Brush значение NewObject<UModel>(DefaultBrush->GetOuter(), TEXT("Brush"))
2320     Вызывает DefaultBrush->Brush->Initialize(DefaultBrush, true)
2321     Записывает в DefaultBrush->GetBrushComponent()->Brush значение DefaultBrush->Brush
2322     Вызывает DefaultBrush->SetNotForClientOrServer()
2323     Вызывает DefaultBrush->Brush->SetFlags( RF_Transactional )
2324     Вызывает DefaultBrush->Brush->Polys->SetFlags( RF_Transactional )
2330     Объявляет — constexpr float HalfSize = 128.0f;
2331     Объявляет — static const FVector3f Vertices[8] = { {-HalfSize, -HalfSize, -HalfSize}, {-HalfSize, -HalfSize, HalfSize}, {-HalfSize, HalfSize, -HalfSize}, {-HalfSize, HalfSize, HalfSize}, { HalfSize, -HalfSize, -HalfSize}, { HalfSize, -HalfSize, HalfSize}, { HalfSize, HalfSize, -HalfSize}, { HalfSize, HalfSize, HalfSize} };
2342     Объявляет — constexpr int32 Indices[24] = { 0, 1, 3, 2, 2, 3, 7, 6, 6, 7, 5, 4, 4, 5, 1, 0, 3, 1, 5, 7, 0, 2, 6, 4 };
2351     Цикл — for (int32 i = 0; i < 6; ++i)
2353       Объявляет — FPoly Poly;
2354       Вызывает Poly.Init()
2355       Записывает в Poly.Base значение Vertices[0]
2357       Цикл — for (int32 j = 0; j < 4; ++j)
2359         Операция — new(Poly.Vertices) FVector3f(Vertices[Indices[i * 4 + j]])
2361       Если (Poly.Finalize(DefaultBrush, 1) == 0)
2363         Операция — new(DefaultBrush->Brush->Polys->Element)FPoly(Poly)
2367     Вызывает DefaultBrush->Brush->BuildBound()
2371     Вызывает DefaultBrush->SetIsTemporarilyHiddenInEditor(true)
2375     Объявляет — const int32 DefaultBrushActorIndex = PersistentLevel->Actors.Find( DefaultBrush );
2378     Вызывает Exchange(PersistentLevel->Actors[1],PersistentLevel->Actors[DefaultBrushActorIndex])
2381     Вызывает PersistentLevel->SortActorList()
2383   Иначе
2386     Записывает в DefaultBrush->GetBrushComponent()->Brush значение DefaultBrush->Brush
2391   Если (DefaultBrush->Brush != NULL)
2393     Объявляет — UModel* Model = DefaultBrush->Brush;
2395     Объявляет — const FLightmassPrimitiveSettings DefaultSettings;
2397     Цикл — for (int32 i = 0; i < Model->LightmassSettings.Num(); ++i)
2399       Записывает в Model->LightmassSettings[i] значение DefaultSettings
2402     Если (Model->Polys != NULL)
2404       Цикл — for (int32 i = 0; i < Model->Polys->Element.Num(); ++i)
2406         Записывает в Model->Polys->Element[i].LightmassSettings значение DefaultSettings
```

<a id="sym-1360798"></a>

## UWorld::InitWorld

Source/Runtime/Engine/Private/World.cpp, строка 2414 · function

```
void UWorld::InitWorld(const InitializationValues IVS)
```

AST · строки 2414–2616

```
2416 Если (!ensure(!bIsWorldInitialized))
2418   Завершает вызов без значения
2422 Если (WorldComposition && WorldType != EWorldType::PIE && !FPlatformProperties::RequiresCookedData())
2424   Вызывает WorldComposition->Rescan()
2429 Если (IVS.bInitializeScenes && GShouldInitWorldReleaseScene)
2431   Вызывает ReleaseScene()
2434 Записывает в bIsLevelStreamingFrozen значение false
2435 Записывает в bShouldForceUnloadStreamingLevels значение false
2436 Ветка препроцессора — #if WITH_EDITOR
2437   Вызывает ResetCleanedUpState()
2441 Если (!bIsThePostGCDelegateRegistered)
2443   Записывает в bIsThePostGCDelegateRegistered значение true
2444   Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().AddUObject(this, &UWorld::OnPostGC)
2447 Вызывает InitializeSubsystems()
2449 Вызывает FWorldDelegates::OnPreWorldInitialization.Broadcast(this, IVS)
2451 Объявляет — AWorldSettings* WorldSettings = GetWorldSettings();
2452 Если (IVS.bInitializeScenes)
2455   Ветка препроцессора — #if WITH_EDITOR
2456     Записывает в bEnableTraceCollision значение IVS.bEnableTraceCollision
2457     Записывает в bForceUseMovementComponentInNonGameWorld значение IVS.bForceUseMovementComponentInNonGameWorld
2461   Если (IVS.bCreatePhysicsScene)
2464     Вызывает CreatePhysicsScene(WorldSettings)
2467   Записывает в bShouldSimulatePhysics значение IVS.bShouldSimulatePhysics
2470   Записывает в bRequiresHitProxies значение IVS.bRequiresHitProxies
2471   Записывает в bAllowLumenPrimitiveTrackingInPreviewWorld значение IVS.bAllowLumenPrimitiveTrackingInPreviewWorld
2472   Вызывает GetRendererModule().AllocateScene(this, bRequiresHitProxies, IVS.bCreateFXSystem, GetFeatureLevel())
2475 Ветка препроцессора — #if WITH_STATE_STREAM
2476   Записывает в StateStreamManager значение GetRendererModule().GetStateStreamManager()
2477   Записывает в LaneId значение StateStreamManager->Game_CreateLane()
2478   Вызывает StateStreamManager->Game_SetLaneUserData(LaneId, Scene)
2479   Вызывает StateStreamManager->Game_BeginTick(LaneId)
2483 Если (WorldSettings)
2485   Если (IVS.bCreateNavigation || IVS.bCreateAISystem)
2487     Если (IVS.bCreateNavigation)
2489       Вызывает FNavigationSystem::AddNavigationSystemToWorld(*this, FNavigationSystemRunMode::InvalidMode, WorldSettings->GetNavigationSystemConfig(), /*bInitializeForWorld=*/false)
2491     Если (IVS.bCreateAISystem && WorldSettings->IsAISystemEnabled())
2493       Вызывает CreateAISystem()
2498 Если (GEngine->AvoidanceManagerClass != NULL)
2500   Записывает в AvoidanceManager значение NewObject<UAvoidanceManager>(this, GEngine->AvoidanceManagerClass)
2503 Вызывает SetupParameterCollectionInstances()
2505 Если (PersistentLevel->GetOuter() != this)
2509   Вызывает PersistentLevel->Rename(*PersistentLevel->GetName(), this, REN_AllowPackageLinkerMismatch)
2512 Вызывает Levels.Empty(1)
2513 Вызывает Levels.Add( PersistentLevel )
2518 Если (GEngine->GetWorldContextFromWorld(this) && !IsInSeamlessTravel())
2520   Если (FLevelCollection* Collection = PersistentLevel->GetCachedLevelCollection())
2522     Вызывает Collection->RemoveLevel(PersistentLevel)
2526 Записывает в PersistentLevel->OwningWorld значение this
2527 Записывает в PersistentLevel->bIsVisible значение true
2529 Ветка препроцессора — #if WITH_EDITOR
2530   Вызывает RepairSingletonActors()
2531   Вызывает RepairStreamingLevels()
2536 Записывает в DefaultPhysicsVolume значение GetDefaultPhysicsVolume()
2539 Если (GetPhysicsScene())
2541   Объявляет — FVector Gravity = FVector( 0.f, 0.f, GetGravityZ() );
2542   Вызывает GetPhysicsScene()->SetUpForFrame( &Gravity, 0, 0, 0, 0, 0, false)
2546 Если (IVS.bCreatePhysicsScene)
2549   Объявляет — TSubclassOf<UPhysicsCollisionHandler> PhysHandlerClass = (WorldSettings ? WorldSettings->GetPhysicsCollisionHandlerClass() : nullptr);
2551   Если (PhysHandlerClass == NULL)
2553     Записывает в PhysHandlerClass значение GEngine->PhysicsCollisionHandlerClass
2556   Если (PhysHandlerClass != NULL)
2558     Записывает в PhysicsCollisionHandler значение NewObject<UPhysicsCollisionHandler>(this, PhysHandlerClass)
2559     Вызывает PhysicsCollisionHandler->InitCollisionHandler()
2563 Записывает в URL значение PersistentLevel->URL
2564 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2565   Записывает в CurrentLevel значение PersistentLevel
2568 Записывает в bAllowAudioPlayback значение IVS.bAllowAudioPlayback
2569 Записывает в bDoDelayedUpdateCullDistanceVolumes значение false
2571 Ветка препроцессора — #if WITH_EDITOR
2572   Вызывает RepairDefaultBrush()
2574   Если (!IsRunningCookCommandlet())
2577     Перебор — for (auto Level : Levels) //Note: PersistentLevel is part of this array
2579       Если (Level && Level->MapBuildData)
2581         Если (Level->MapBuildData->IsLightingValid(GetFeatureLevel()) == false)
2583           Вызывает Level->MapBuildData->InvalidateSurfaceLightmaps(this)
2592 Записывает в bIsDefaultLevel значение (FPaths::GetBaseFilename(GetMapName()) == FPaths::GetBaseFilename(UGameMapsSettings::GetGameDefaultMap()))
2594 Вызывает ConditionallyCreateDefaultLevelCollections()
2597 Записывает в bIsWorldInitialized значение true
2598 Записывает в bHasEverBeenInitialized значение true
2601 Вызывает FWorldDelegates::OnPostWorldInitialization.Broadcast(this, IVS)
2603 Вызывает PersistentLevel->PrecomputedVisibilityHandler.UpdateScene(Scene)
2604 Вызывает PersistentLevel->PrecomputedVolumeDistanceField.UpdateScene(Scene)
2605 Вызывает PersistentLevel->InitializeRenderingResources()
2606 Вызывает PersistentLevel->OnLevelLoaded()
2608 Вызывает IStreamingManager::Get().AddLevel(PersistentLevel)
2610 Вызывает PostInitializeSubsystems()
2612 Вызывает BroadcastLevelsChanged()
2614 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
2615 Вызывает AssetRegistryModule.Get().AssetTagsFinalized(*this)
```

<a id="sym-1360799"></a>

## UWorld::ReInitWorld

Source/Runtime/Engine/Private/World.cpp, строка 2619 · function

```
void UWorld::ReInitWorld()
```

AST · строки 2619–2647

```
2621 Если (!IsInitialized())
2623   Вызывает UE_LOGF(LogWorld, Warning, "ReInitWorld called on World %ls, but it is not yet initialized. ReInitWorld will be ignored.", *GetPathName())
2624   Завершает вызов без значения
2627 Объявляет — InitializationValues IVS;
2628 Записывает в IVS.bInitializeScenes значение Scene != nullptr
2629 Записывает в IVS.bAllowAudioPlayback значение bAllowAudioPlayback
2630 Записывает в IVS.bRequiresHitProxies значение bRequiresHitProxies
2631 Записывает в IVS.bCreatePhysicsScene значение PhysicsScene != nullptr
2632 Записывает в IVS.bCreateNavigation значение NavigationSystem != nullptr
2633 Записывает в IVS.bCreateAISystem значение AISystem != nullptr
2634 Записывает в IVS.bShouldSimulatePhysics значение bShouldSimulatePhysics
2635 Записывает в IVS.bEnableTraceCollision значение bEnableTraceCollision
2636 Записывает в IVS.bForceUseMovementComponentInNonGameWorld значение bForceUseMovementComponentInNonGameWorld
2637 Записывает в IVS.bTransactional значение HasAnyFlags(RF_Transactional)
2638 Записывает в IVS.bCreateFXSystem значение FXSystem != nullptr
2639 Записывает в IVS.bAllowLumenPrimitiveTrackingInPreviewWorld значение bAllowLumenPrimitiveTrackingInPreviewWorld
2643 Вызывает CleanupWorld()
2644 Вызывает InitWorld(IVS)
2645 Вызывает RefreshStreamingLevels()
2646 Вызывает UpdateWorldComponents(false /* bRerunConstructionScripts */, false /* bCurrentLevelOnly */)
```

<a id="sym-1360800"></a>

## UWorld::ConditionallyCreateDefaultLevelCollections

Source/Runtime/Engine/Private/World.cpp, строка 2652 · function

```
void UWorld::ConditionallyCreateDefaultLevelCollections()
```

AST · строки 2652–2685

```
2654 Если (WorldType == EWorldType::Inactive)
2656   Завершает вызов без значения
2658 Иначе
2658   Если (bCreateStaticLevelCollection)
2660     Вызывает LevelCollections.Reserve((int32)ELevelCollectionType::MAX)
2662   Иначе
2664     Вызывает LevelCollections.Reserve(1)
2668 Записывает в ActiveLevelCollectionIndex значение FindOrAddCollectionByType_Index(ELevelCollectionType::DynamicSourceLevels)
2669 Вызывает LevelCollections[ActiveLevelCollectionIndex].SetPersistentLevel(PersistentLevel)
2674 Если (PersistentLevel->GetCachedLevelCollection() == nullptr)
2676   Вызывает LevelCollections[ActiveLevelCollectionIndex].AddLevel(PersistentLevel)
2680 Если (bCreateStaticLevelCollection && !FindCollectionByType(ELevelCollectionType::StaticLevels))
2682   Объявляет — FLevelCollection& StaticCollection = FindOrAddCollectionByType(ELevelCollectionType::StaticLevels);
2683   Вызывает StaticCollection.SetPersistentLevel(PersistentLevel)
```

<a id="sym-1360801"></a>

## UWorld::InitializeNewWorld

Source/Runtime/Engine/Private/World.cpp, строка 2687 · function

```
void UWorld::InitializeNewWorld(const InitializationValues IVS,bool bInSkipInitWorld)
```

AST · строки 2687–2767

```
2689 Если (!IVS.bTransactional)
2691   Вызывает ClearFlags(RF_Transactional)
2694 Записывает в PersistentLevel значение NewObject<ULevel>(this, TEXT("PersistentLevel"))
2695 Вызывает PersistentLevel->Initialize(FURL(nullptr))
2696 Записывает в PersistentLevel->Model значение NewObject<UModel>(PersistentLevel)
2697 Вызывает PersistentLevel->Model->Initialize(nullptr, 1)
2698 Записывает в PersistentLevel->OwningWorld значение this
2701 Объявляет — FActorSpawnParameters SpawnInfo;
2704 Если (IVS.bTransactional)
2706   Обновляет SpawnInfo.ObjectFlags операцией |= с RF_Transactional
2707   Вызывает PersistentLevel->SetFlags( RF_Transactional )
2708   Вызывает PersistentLevel->Model->SetFlags( RF_Transactional )
2710 Иначе
2712   Обновляет SpawnInfo.ObjectFlags операцией &= с ~RF_Transactional
2713   Вызывает PersistentLevel->ClearFlags( RF_Transactional )
2714   Вызывает PersistentLevel->Model->ClearFlags( RF_Transactional )
2717 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2719   Записывает в CurrentLevel значение PersistentLevel
2722 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
2724 Записывает в SpawnInfo.Name значение GEngine->WorldSettingsClass->GetFName()
2725 Объявляет — AWorldSettings* WorldSettings = SpawnActor<AWorldSettings>(GEngine->WorldSettingsClass, SpawnInfo );
2728 Если (IVS.DefaultGameMode)
2730   Записывает в WorldSettings->DefaultGameMode значение IVS.DefaultGameMode
2733 Вызывает PersistentLevel->SetWorldSettings(WorldSettings)
2734 Вызывает check(GetWorldSettings())
2735 Ветка препроцессора — #if WITH_EDITOR
2736   Вызывает WorldSettings->SetIsTemporarilyHiddenInEditor(true)
2739   Если (IVS.bCreateWorldPartition)
2742     Вызывает FLevelActorFoldersHelper::SetUseActorFolders(PersistentLevel, true)
2743     Вызывает PersistentLevel->ConvertAllActorsToPackaging(true)
2745     Вызывает check(!GetStreamingLevels().Num())
2747     Объявляет — UWorldPartition* WorldPartition = UWorldPartition::CreateOrRepairWorldPartition(WorldSettings);
2748     Записывает в WorldPartition->bEnableStreaming значение IVS.bEnableWorldPartitionStreaming
2752 Если (!bInSkipInitWorld)
2755   Если (bDisableInGamePerfTrackersForUninitializedWorlds && !PerfTrackers)
2757     Записывает в PerfTrackers значение new FWorldInGamePerformanceTrackers()
2761   Вызывает InitWorld(IVS)
2764   Объявляет — const bool bRerunConstructionScripts = !FPlatformProperties::RequiresCookedData();
2765   Вызывает UpdateWorldComponents(bRerunConstructionScripts, false)
```

<a id="sym-1360802"></a>

## UWorld::DestroyWorld

Source/Runtime/Engine/Private/World.cpp, строка 2770 · function

```
void UWorld::DestroyWorld(bool bInformEngineOfWorld,UWorld * NewWorld)
```

AST · строки 2770–2803

```
2773 Записывает в bIsLevelStreamingFrozen значение false
2774 Вызывает SetShouldForceUnloadStreamingLevels(true)
2775 Вызывает FlushLevelStreaming()
2776 Вызывает CleanupWorld(true, true, NewWorld)
2778 Вызывает ForEachNetDriver(GEngine, this, [](UNetDriver* const Driver) { if (Driver != nullptr) { check(Driver->GetNetworkObjectList().GetAllObjects().Num() == 0); check(Driver->GetNetworkObjectList().GetActiveObjects().Num() == 0); } })
2788 Если ( ( GEngine ) && ( bInformEngineOfWorld == true ) )
2790   Вызывает GEngine->WorldDestroyed( this )
2792 Вызывает RemoveFromRoot()
2793 Вызывает ClearFlags(RF_Standalone)
2795 Цикл — for (int32 LevelIndex=0; LevelIndex < GetNumLevels(); ++LevelIndex)
2797   Объявляет — UWorld* World = CastChecked<UWorld>(GetLevel(LevelIndex)->GetOuter());
2798   Если (World != this && World != NewWorld)
2800     Вызывает World->ClearFlags(RF_Standalone)
```

<a id="sym-1360803"></a>

## UWorld::DestroyWorld::__anonfd40e3800b02

Source/Runtime/Engine/Private/World.cpp, строка 2779 · function

```
UWorld::DestroyWorld::__anonfd40e3800b02(UNetDriver* const Driver)
```

Лямбда AST · строки 2779–2785

```
2778 Захват лямбды — []
2780 Если (Driver != nullptr)
2782   Вызывает check(Driver->GetNetworkObjectList().GetAllObjects().Num() == 0)
2783   Вызывает check(Driver->GetNetworkObjectList().GetActiveObjects().Num() == 0)
```

<a id="sym-1360804"></a>

## UWorld::MarkObjectsPendingKill

Source/Runtime/Engine/Private/World.cpp, строка 2805 · function

```
void UWorld::MarkObjectsPendingKill()
```

AST · строки 2805–2815

```
2807 Объявляет — auto MarkObjectPendingKill = [](UObject* Object) { Object->MarkAsGarbage(); };
2811 Вызывает ForEachObjectWithOuter(this, MarkObjectPendingKill, EGetObjectsFlags::IncludeNestedObjects, RF_NoFlags, EInternalObjectFlags::Garbage)
2813 Вызывает MarkAsGarbage()
2814 Записывает в bMarkedObjectsPendingKill значение true
```

<a id="sym-1360805"></a>

## UWorld::MarkObjectsPendingKill::__anonfd40e3800c02

Source/Runtime/Engine/Private/World.cpp, строка 2808 · function

```
UWorld::MarkObjectsPendingKill::__anonfd40e3800c02(UObject* Object)
```

Лямбда AST · строки 2808–2810

```
2807 Захват лямбды — []
2809 Вызывает Object->MarkAsGarbage()
```

<a id="sym-1360806"></a>

## UWorld::CreateWorld

Source/Runtime/Engine/Private/World.cpp, строка 2817 · function

```
UWorld * UWorld::CreateWorld(const EWorldType::Type InWorldType,bool bInformEngineOfWorld,FName WorldName,UPackage * InWorldPackage,bool bAddToRoot,ERHIFeatureLevel::Type InFeatureLevel,const InitializationValues * InIVS,bool bInSkipInitWorld)
```

AST · строки 2817–2872

```
2819 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorld::CreateWorld)
2821 Если (InFeatureLevel >= ERHIFeatureLevel::Num)
2823   Записывает в InFeatureLevel значение GMaxRHIFeatureLevel
2826 Объявляет — UPackage* WorldPackage = InWorldPackage;
2827 Если ( !WorldPackage )
2829   Записывает в WorldPackage значение CreatePackage(nullptr)
2832 Если (InWorldType == EWorldType::PIE)
2834   Вызывает WorldPackage->SetPackageFlags(PKG_PlayInEditor)
2839 Если ( WorldPackage != GetTransientPackage() )
2841   Вызывает WorldPackage->ThisContainsMap()
2845 Объявляет — const FString WorldNameString = (WorldName != NAME_None) ? WorldName.ToString() : TEXT("Untitled");
2846 Объявляет — UWorld* NewWorld = NewObject<UWorld>(WorldPackage, *WorldNameString);
2847 Вызывает NewWorld->SetFlags(RF_Transactional)
2848 Записывает в NewWorld->WorldType значение InWorldType
2849 Вызывает NewWorld->SetFeatureLevel(InFeatureLevel)
2850 Вызывает NewWorld->InitializeNewWorld(InIVS ? *InIVS : UWorld::InitializationValues().CreatePhysicsScene(InWorldType != EWorldType::Inactive).ShouldSimulatePhysics(false).EnableTraceCollision(true).CreateNavigation(InWorldType == EWorldType::Editor).CreateAISystem(InWorldType == EWorldType::Editor), bInSkipInitWorld)
2853 Вызывает WorldPackage->SetDirtyFlag(false)
2854 Перебор — for (UPackage* ExternalPackage : WorldPackage->GetExternalPackages())
2856   Вызывает ExternalPackage->SetDirtyFlag(false)
2859 Если ( bAddToRoot )
2862   Вызывает NewWorld->AddToRoot()
2866 Если ( ( GEngine ) && ( bInformEngineOfWorld == true ) )
2868   Вызывает GEngine->WorldAdded( NewWorld )
2871 Возвращает NewWorld
```

<a id="sym-1360807"></a>

## UWorld::RemoveActor

Source/Runtime/Engine/Private/World.cpp, строка 2874 · function

```
void UWorld::RemoveActor(AActor * Actor,bool bShouldModifyLevel) const
```

AST · строки 2874–2903

```
2876 Если (ULevel* CheckLevel = Actor->GetLevel())
2878   Объявляет — const int32 ActorListIndex = CheckLevel->Actors.Find(Actor);
2880   Если (ActorListIndex != INDEX_NONE)
2882     Если (bShouldModifyLevel && GUndo)
2884       Вызывает ModifyLevel(CheckLevel)
2887     Если (!IsGameWorld())
2889       Вызывает CheckLevel->Actors[ActorListIndex]->Modify()
2892     Записывает в CheckLevel->Actors[ActorListIndex] значение nullptr
2894     Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GetPackage(), ELLMTagSet::Assets)
2895     Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GetClass(), ELLMTagSet::AssetClasses)
2896     Вызывает UE_TRACE_METADATA_SCOPE_ASSET(this, GetClass())
2897     Вызывает CheckLevel->ActorsForGC.RemoveSwap(Actor)
2902 Вызывает RemoveNetworkActor( Actor )
```

<a id="sym-1360808"></a>

## UWorld::ContainsActor

Source/Runtime/Engine/Private/World.cpp, строка 2906 · function

```
bool UWorld::ContainsActor(AActor * Actor) const
```

AST · строки 2906–2909

```
2908 Возвращает (Actor && Actor->GetWorld() == this)
```

<a id="sym-1360809"></a>

## UWorld::AllowAudioPlayback

Source/Runtime/Engine/Private/World.cpp, строка 2911 · function

```
bool UWorld::AllowAudioPlayback() const
```

AST · строки 2911–2914

```
2913 Возвращает bAllowAudioPlayback
```

<a id="sym-1360810"></a>

## UWorld::ShrinkLevel

Source/Runtime/Engine/Private/World.cpp, строка 2917 · function

```
void UWorld::ShrinkLevel()
```

AST · строки 2917–2920

```
2919 Вызывает GetModel()->ShrinkModel()
```

<a id="sym-1360811"></a>

## UWorld::ClearWorldComponents

Source/Runtime/Engine/Private/World.cpp, строка 2923 · function

```
void UWorld::ClearWorldComponents()
```

AST · строки 2923–2945

```
2925 Объявляет — TGuardValue<bool> IsBeingCleanedUp(bIsBeingCleanedUp, true);
2927 Цикл — for( int32 LevelIndex=0; LevelIndex<Levels.Num(); LevelIndex++ )
2929   Объявляет — ULevel* Level = Levels[LevelIndex];
2930   Вызывает Level->ClearLevelComponents()
2933 Перебор — for (TObjectPtr<ULineBatchComponent>& LineBatcher : LineBatchers)
2935   Если (LineBatcher && LineBatcher->IsRegistered())
2937     Вызывает LineBatcher->UnregisterComponent()
2941 Если (PhysicsField && PhysicsField->IsRegistered())
2943   Вызывает PhysicsField->UnregisterComponent()
```

<a id="sym-1360812"></a>

## UWorld::UpdateWorldComponents

Source/Runtime/Engine/Private/World.cpp, строка 2948 · function

```
void UWorld::UpdateWorldComponents(bool bRerunConstructionScripts,bool bCurrentLevelOnly,FRegisterComponentContext * Context)
```

AST · строки 2948–3019

```
2950 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorld::UpdateWorldComponents)
2952 Ветка препроцессора — #if !WITH_EDITOR
2953   Вызывает ensure(!bRerunConstructionScripts)
2956 Если ( !IsRunningDedicatedServer() )
2958   Перебор — for (TObjectPtr<ULineBatchComponent>& LineBatcher : LineBatchers)
2960     Если (!LineBatcher)
2962       Записывает в LineBatcher значение NewObject<ULineBatchComponent>()
2963       Записывает в LineBatcher->bCalculateAccurateBounds значение false
2967   Перебор — for (TObjectPtr<ULineBatchComponent>& LineBatcher : LineBatchers)
2969     Если (!LineBatcher->IsRegistered())
2971       Вызывает LineBatcher->RegisterComponentWithWorld(this, Context)
2975   Объявляет — static IConsoleVariable* PhysicsFieldEnableClipmapCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PhysicsField.EnableField"));
2976   Если (PhysicsFieldEnableClipmapCVar && PhysicsFieldEnableClipmapCVar->GetInt() == 1)
2978     Если (!PhysicsField)
2980       Записывает в PhysicsField значение NewObject<UPhysicsFieldComponent>()
2983     Если (!PhysicsField->IsRegistered())
2985       Вызывает PhysicsField->RegisterComponentWithWorld(this, Context)
2990 Если ( bCurrentLevelOnly )
2992   Ветка препроцессора — #if !WITH_EDITORONLY_DATA
2993     Объявляет — ULevel* CurrentLevel = PersistentLevel;
2995   Вызывает check( CurrentLevel )
2996   Вызывает CurrentLevel->UpdateLevelComponents(bRerunConstructionScripts, Context)
2998 Иначе
3000   Цикл — for( int32 LevelIndex=0; LevelIndex<Levels.Num(); LevelIndex++ )
3002     Объявляет — ULevel* Level = Levels[LevelIndex];
3003     Объявляет — ULevelStreaming* StreamingLevel = FLevelUtils::FindStreamingLevel(Level);
3005     Если (!StreamingLevel || Level->bIsVisible)
3007       Вызывает Level->UpdateLevelComponents(bRerunConstructionScripts, Context)
3008       Вызывает IStreamingManager::Get().AddLevel(Level)
3013 Вызывает SubsystemCollection.ForEachSubsystem([this](UWorldSubsystem* WorldSubsystem) { WorldSubsystem->OnWorldComponentsUpdated(*this); })
3018 Вызывает UpdateCullDistanceVolumes()
```

<a id="sym-1360813"></a>

## UWorld::UpdateWorldComponents::__anonfd40e3800d02

Source/Runtime/Engine/Private/World.cpp, строка 3014 · function

```
UWorld::UpdateWorldComponents::__anonfd40e3800d02(UWorldSubsystem* WorldSubsystem)
```

Лямбда AST · строки 3014–3016

```
3013 Захват лямбды — [this]
3015 Вызывает WorldSubsystem->OnWorldComponentsUpdated(*this)
```

<a id="sym-1360814"></a>

## UWorld::UpdateCullDistanceVolumes

Source/Runtime/Engine/Private/World.cpp, строка 3022 · function

```
bool UWorld::UpdateCullDistanceVolumes(AActor * ActorToUpdate,UPrimitiveComponent * ComponentToUpdate)
```

AST · строки 3022–3129

```
3024 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorld::UpdateCullDistanceVolumes)
3027 Объявляет — TMap<UPrimitiveComponent*,float> CompToNewMaxDrawMap;
3028 Объявляет — bool bUpdatedDrawDistances = false;
3031 Объявляет — double Duration = 0.0;
3033 Вызывает SCOPE_SECONDS_COUNTER(Duration)
3035 Объявляет — TArray<ACullDistanceVolume*> CullDistanceVolumes;
3037 Объявляет — auto EvaluateComponent = [&bUpdatedDrawDistances, &CompToNewMaxDrawMap](UPrimitiveComponent* PrimitiveComponent) { if (ACullDistanceVolume::CanBeAffectedByVolumes(PrimitiveComponent)) { CompToNewMaxDrawMap.Add(PrimitiveComponent, PrimitiveComponent->LDMaxDrawDistance); if (!bUpdatedDrawDistances && !FMath::IsNearlyEqual(PrimitiveComponent->LDMaxDrawDistance, PrimitiveComponent->CachedMaxDrawDistance)) { bUpdatedDrawDistances = true; } } };
3050 Если (ActorToUpdate || ComponentToUpdate)
3052   Если (ComponentToUpdate)
3054     Вызывает check((ActorToUpdate == nullptr) || (ActorToUpdate == ComponentToUpdate->GetOwner()))
3055     Вызывает EvaluateComponent(ComponentToUpdate)
3057   Иначе
3059     Перебор — for (UActorComponent* ActorComponent : ActorToUpdate->GetComponents())
3061       Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(ActorComponent))
3063         Вызывает EvaluateComponent(PrimitiveComponent)
3068   Если (CompToNewMaxDrawMap.Num() > 0)
3070     Цикл — for (TActorIterator<ACullDistanceVolume> It(this); It; ++It)
3072       Вызывает CullDistanceVolumes.Add(*It)
3076 Иначе
3078   Перебор — for( AActor* Actor : FActorRange(this) )
3080     Перебор — for (UActorComponent* ActorComponent : Actor->GetComponents())
3082       Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(ActorComponent))
3084         Вызывает EvaluateComponent(PrimitiveComponent)
3088     Объявляет — ACullDistanceVolume* CullDistanceVolume = Cast<ACullDistanceVolume>(Actor);
3089     Если (CullDistanceVolume)
3091       Вызывает CullDistanceVolumes.Add(CullDistanceVolume)
3096 Если (CullDistanceVolumes.Num() > 0 && CompToNewMaxDrawMap.Num() > 0)
3099   Перебор — for (ACullDistanceVolume* CullDistanceVolume : CullDistanceVolumes)
3101     Вызывает CullDistanceVolume->GetPrimitiveMaxDrawDistances(CompToNewMaxDrawMap)
3104   Записывает в bUpdatedDrawDistances значение true
3109 Если (bUpdatedDrawDistances)
3113   Цикл — for (TMap<UPrimitiveComponent*, float>::TIterator It(CompToNewMaxDrawMap); It; ++It)
3115     Объявляет — UPrimitiveComponent* PrimComp = It.Key();
3116     Объявляет — const float NewMaxDrawDist = It.Value();
3118     Вызывает PrimComp->SetCachedMaxDrawDistance(NewMaxDrawDist)
3123 Если ( Duration > 1.f )
3125   Вызывает UE_LOGF(LogWorld, Log, "Updating cull distance volumes took %5.2f seconds",Duration)
3128 Возвращает bUpdatedDrawDistances
```

<a id="sym-1360815"></a>

## UWorld::UpdateCullDistanceVolumes::__anonfd40e3800e02

Source/Runtime/Engine/Private/World.cpp, строка 3038 · function

```
UWorld::UpdateCullDistanceVolumes::__anonfd40e3800e02(UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 3038–3047

```
3037 Захват лямбды — [&bUpdatedDrawDistances, &CompToNewMaxDrawMap]
3039 Если (ACullDistanceVolume::CanBeAffectedByVolumes(PrimitiveComponent))
3041   Вызывает CompToNewMaxDrawMap.Add(PrimitiveComponent, PrimitiveComponent->LDMaxDrawDistance)
3042   Если (!bUpdatedDrawDistances && !FMath::IsNearlyEqual(PrimitiveComponent->LDMaxDrawDistance, PrimitiveComponent->CachedMaxDrawDistance))
3044     Записывает в bUpdatedDrawDistances значение true
```

<a id="sym-1360816"></a>

## UWorld::ModifyLevel

Source/Runtime/Engine/Private/World.cpp, строка 3131 · function

```
void UWorld::ModifyLevel(ULevel * Level) const
```

AST · строки 3131–3139

```
3133 Если ( Level && Level->HasAnyFlags(RF_Transactional))
3135   Вызывает Level->Modify( false )
3137   Вызывает Level->Model->Modify( false )
```

<a id="sym-1360817"></a>

## UWorld::EnsureCollisionTreeIsBuilt

Source/Runtime/Engine/Private/World.cpp, строка 3141 · function

```
void UWorld::EnsureCollisionTreeIsBuilt()
```

AST · строки 3141–3162

```
3143 Если (bInTick || bIsBuilt)
3146   Завершает вызов без значения
3149 Если (GIsEditor && !IsPlayInEditor())
3152   Завершает вызов без значения
3156 Если (PhysicsScene)
3158   Вызывает PhysicsScene->EnsureCollisionTreeIsBuilt(this)
3161 Записывает в bIsBuilt значение true
```

<a id="sym-1360818"></a>

## UWorld::InvalidateModelGeometry

Source/Runtime/Engine/Private/World.cpp, строка 3164 · function

```
void UWorld::InvalidateModelGeometry(ULevel * InLevel)
```

AST · строки 3164–3178

```
3166 Если ( InLevel )
3168   Вызывает InLevel->InvalidateModelGeometry()
3170 Иначе
3172   Цикл — for( int32 LevelIndex=0; LevelIndex<Levels.Num(); LevelIndex++ )
3174     Объявляет — ULevel* Level = Levels[LevelIndex];
3175     Вызывает Level->InvalidateModelGeometry()
```

<a id="sym-1360819"></a>

## UWorld::InvalidateModelSurface

Source/Runtime/Engine/Private/World.cpp, строка 3181 · function

```
void UWorld::InvalidateModelSurface(bool bCurrentLevelOnly)
```

AST · строки 3181–3199

```
3183 Если ( bCurrentLevelOnly )
3185   Ветка препроцессора — #if !WITH_EDITORONLY_DATA
3186     Объявляет — ULevel* CurrentLevel = PersistentLevel;
3188   Вызывает check( bCurrentLevelOnly )
3189   Вызывает CurrentLevel->InvalidateModelSurface()
3191 Иначе
3193   Цикл — for( int32 LevelIndex=0; LevelIndex<Levels.Num(); LevelIndex++ )
3195     Объявляет — ULevel* Level = Levels[LevelIndex];
3196     Вызывает Level->InvalidateModelSurface()
```

<a id="sym-1360820"></a>

## UWorld::CommitModelSurfaces

Source/Runtime/Engine/Private/World.cpp, строка 3202 · function

```
void UWorld::CommitModelSurfaces()
```

AST · строки 3202–3209

```
3204 Цикл — for( int32 LevelIndex=0; LevelIndex<Levels.Num(); LevelIndex++ )
3206   Объявляет — ULevel* Level = Levels[LevelIndex];
3207   Вызывает Level->CommitModelSurfaces()
```

<a id="sym-1360821"></a>

## UWorld::TransferBlueprintDebugReferences

Source/Runtime/Engine/Private/World.cpp, строка 3212 · function

```
void UWorld::TransferBlueprintDebugReferences(UWorld * NewWorld)
```

AST · строки 3212–3319

```
3214 Ветка препроцессора — #if WITH_EDITOR
3216   Объявляет — TArray<FName> NewWorldExistingBlueprintNames;
3217   Цикл — for (FBlueprintToDebuggedObjectMap::TIterator It(NewWorld->BlueprintObjectsBeingDebugged); It; ++It)
3219     Если (UBlueprint* TargetBP = It.Key().Get())
3221       Вызывает NewWorldExistingBlueprintNames.AddUnique( TargetBP->GetFName() )
3226   Объявляет — const FBlueprintToDebuggedObjectMap LocalBlueprintObjectsBeingDebugged = MoveTemp(BlueprintObjectsBeingDebugged);
3228   Цикл — for (FBlueprintToDebuggedObjectMap::TConstIterator It(LocalBlueprintObjectsBeingDebugged); It; ++It)
3230     Если (UBlueprint* TargetBP = It.Key().Get())
3232       Объявляет — const FName SourceName = TargetBP->GetFName();
3234       Если ( NewWorldExistingBlueprintNames.Find( SourceName ) == INDEX_NONE )
3236         Объявляет — const TWeakObjectPtr<UObject>& WeakTargetObject = It.Value();
3237         Объявляет — UObject* NewTargetObject = nullptr;
3238         Объявляет — bool bForceClear = false;
3240         Если (WeakTargetObject.IsValid())
3242           Объявляет — const UObject* OldTargetObject = WeakTargetObject.Get();
3243           Вызывает check(OldTargetObject)
3246           Если (GetNetMode() != NM_Client)
3248             Записывает в NewTargetObject значение FindObject<UObject>(NewWorld, *OldTargetObject->GetPathName(this))
3251             Если (!NewTargetObject && NewWorld->GetWorldSettings()->IsPartitionedWorld())
3253               Объявляет — const FString OldTargetPathName = OldTargetObject->GetPathName(PersistentLevel);
3254               Перебор — for (TObjectPtr<ULevelStreaming>& StreamingLevel : NewWorld->StreamingLevels)
3256                 Если (StreamingLevel && StreamingLevel->GetLoadedLevel())
3258                   Записывает в NewTargetObject значение FindObject<UObject>(StreamingLevel->GetLoadedLevel(), *OldTargetPathName)
3259                   Если (NewTargetObject)
3261                     Выходит из ближайшего цикла или switch — break;
3269         Если (NewTargetObject != nullptr)
3272           Если (!NewTargetObject->IsA(TargetBP->GeneratedClass))
3274             Записывает в bForceClear значение true
3275             Объявляет — const FString BlueprintFullPath = TargetBP->GetPathName();
3277             Если (BlueprintFullPath.StartsWith(TEXT("/Temp/Autosaves")) || BlueprintFullPath.StartsWith(TEXT("/Temp//Autosaves")))
3283             Иначе
3283               Если (!NewTargetObject->IsA(ALevelScriptActor::StaticClass()))
3286                 Вызывает UE_LOGF(LogWorld, Warning, "Found object to debug in main world that isn't the correct type")
3287                 Вызывает UE_LOGF(LogWorld, Warning, "  TargetBP path is %ls", *TargetBP->GetPathName())
3288                 Вызывает UE_LOGF(LogWorld, Warning, "  TargetBP gen class path is %ls", *TargetBP->GeneratedClass->GetPathName())
3289                 Вызывает UE_LOGF(LogWorld, Warning, "  NewTargetObject path is %ls", *NewTargetObject->GetPathName())
3290                 Вызывает UE_LOGF(LogWorld, Warning, "  NewTargetObject class path is %ls", *NewTargetObject->GetClass()->GetPathName())
3292                 Объявляет — const UObject* OldTargetObject = WeakTargetObject.Get();
3293                 Вызывает UE_LOGF(LogWorld, Warning, "  OldObject path is %ls", *OldTargetObject->GetPathName())
3294                 Вызывает UE_LOGF(LogWorld, Warning, "  OldObject class path is %ls", *OldTargetObject->GetClass()->GetPathName())
3296                 Вызывает ensureMsgf(false, TEXT("Failed to find an appropriate object to debug back in the editor world"))
3299             Записывает в NewTargetObject значение nullptr
3303         Если (NewTargetObject || bForceClear)
3305           Вызывает TargetBP->SetObjectBeingDebugged(NewTargetObject)
3307         Иначе
3310           Вызывает TargetBP->UnregisterObjectBeingDebugged()
3317   Вызывает BlueprintObjectsBeingDebugged.Empty()
```

<a id="sym-1360822"></a>

## UWorld::NotifyOfBlueprintDebuggingAssociation

Source/Runtime/Engine/Private/World.cpp, строка 3322 · function

```
void UWorld::NotifyOfBlueprintDebuggingAssociation(class UBlueprint * Blueprint,UObject * DebugObject)
```

AST · строки 3322–3336

```
3324 Ветка препроцессора — #if WITH_EDITOR
3325   Объявляет — TWeakObjectPtr<UBlueprint> Key(Blueprint);
3327   Если (DebugObject)
3329     Записывает в BlueprintObjectsBeingDebugged.FindOrAdd(Key) значение DebugObject
3331   Иначе
3333     Вызывает BlueprintObjectsBeingDebugged.Remove(Key)
```

<a id="sym-1360823"></a>

## UWorld::BroadcastLevelsChanged

Source/Runtime/Engine/Private/World.cpp, строка 3338 · function

```
void UWorld::BroadcastLevelsChanged()
```

AST · строки 3338–3344

```
3340 Вызывает LevelsChangedEvent.Broadcast()
3341 Ветка препроцессора — #if WITH_EDITOR
3342   Вызывает FWorldDelegates::RefreshLevelScriptActions.Broadcast(this)
```

<a id="sym-1360824"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/World.cpp, строка 3346 · prototype

```
DEFINE_STAT(STAT_AddToWorldTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1360825"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/World.cpp, строка 3347 · prototype

```
DEFINE_STAT(STAT_RemoveFromWorldTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1360826"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/World.cpp, строка 3348 · prototype

```
DEFINE_STAT(STAT_UpdateLevelStreamingTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1360827"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/World.cpp, строка 3349 · prototype

```
DEFINE_STAT(STAT_ManageLevelsToConsider)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1360828"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/World.cpp, строка 3350 · prototype

```
DEFINE_STAT(STAT_UpdateStreamingState)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1360829"></a>

## IsTimeLimitExceeded

Source/Runtime/Engine/Private/World.cpp, строка 3362 · function

```
bool IsTimeLimitExceeded(const UE::FTimeout & Timeout,const TCHAR * CurrentTask,ULevel * Level)
```

AST · строки 3362–3391

```
3364 Объявляет — const bool bIsTimeLimitExceed = Timeout.IsExpired();
3366 Если (UE_LOG_ACTIVE(LogStreaming, Display))
3369   Объявляет — static double LastElapsed = 0.0;
3370   Если (bIsTimeLimitExceed)
3372     Если (LastElapsed > 0.0)
3374       Объявляет — const double DeltaMS = (Timeout.GetElapsedSeconds() - LastElapsed) * 1000.0;
3375       Объявляет — constexpr double WarningLimit = 20.0;
3376       Если (DeltaMS > WarningLimit)
3379         Вызывает UE_LOGF(LogStreaming, Display, "UWorld::AddToWorld: %ls for %ls took (less than) %5.2f ms", CurrentTask, *Level->GetOutermost()->GetName(), float(DeltaMS) )
3381       Записывает в LastElapsed значение 0.0
3384   Иначе
3386     Записывает в LastElapsed значение Timeout.GetElapsedSeconds()
3390 Возвращает bIsTimeLimitExceed
```

<a id="sym-1360830"></a>

## FAddWorldScopeTimeVar::FAddWorldScopeTimeVar

Source/Runtime/Engine/Private/World.cpp, строка 3410 · function

```
FAddWorldScopeTimeVar::FAddWorldScopeTimeVar(double * Time)
```

AST · строки 3410–3414

```
3412 Записывает в TimeVar значение Time
3413 Записывает в Start значение FPlatformTime::Seconds()
```

<a id="sym-1360831"></a>

## FAddWorldScopeTimeVar::~FAddWorldScopeTimeVar

Source/Runtime/Engine/Private/World.cpp, строка 3416 · function

```
FAddWorldScopeTimeVar::~FAddWorldScopeTimeVar()
```

AST · строки 3416–3419

```
3418 Обновляет *TimeVar операцией += с (FPlatformTime::Seconds() - Start)
```

<a id="sym-1360832"></a>

## ResetLevelFlagsOnLevelAddedToWorld

Source/Runtime/Engine/Private/World.cpp, строка 3442 · function

```
void ResetLevelFlagsOnLevelAddedToWorld(ULevel * Level)
```

AST · строки 3442–3449

```
3444 Записывает в Level->bAlreadyShiftedActors значение false
3445 Записывает в Level->bAlreadyUpdatedComponents значение false
3446 Записывает в Level->bAlreadySortedActorList значение false
3447 Записывает в Level->bAlreadyClearedActorsSeamlessTravelFlag значение false
3448 Вызывает Level->ResetRouteActorInitializationState()
```

<a id="sym-1360833"></a>

## UWorld::GetLineBatcher

Source/Runtime/Engine/Private/World.cpp, строка 3451 · function

```
ULineBatchComponent * UWorld::GetLineBatcher(ELineBatcherType Type) const
```

AST · строки 3451–3461

```
3453 Объявляет — ULineBatchComponent* LineBatcher = nullptr;
3455 Если (ensure(Type < ELineBatcherType::NUM))
3457   Записывает в LineBatcher значение LineBatchers[(int32)Type].Get()
3460 Возвращает LineBatcher
```

<a id="sym-1360834"></a>

## UWorld::FlushLineBatchers

Source/Runtime/Engine/Private/World.cpp, строка 3463 · function

```
void UWorld::FlushLineBatchers(const TArrayView<const UWorld::ELineBatcherType> & TypesToFlush)
```

AST · строки 3463–3475

```
3465 Перебор — for (const UWorld::ELineBatcherType& BatcherType : TypesToFlush)
3467   Если (ULineBatchComponent* LineBatcher = GetLineBatcher(BatcherType))
3469     Если (LineBatcher->BatchedLines.Num() || LineBatcher->BatchedPoints.Num() || LineBatcher->BatchedMeshes.Num())
3471       Вызывает LineBatcher->Flush()
```

<a id="sym-1360835"></a>

## UWorld::SupportsMakingVisibleTransactionRequests

Source/Runtime/Engine/Private/World.cpp, строка 3477 · function

```
bool UWorld::SupportsMakingVisibleTransactionRequests() const
```

AST · строки 3477–3489

```
3479 Если (GetWorld()->IsGameWorld())
3482   Если (!bSupportsMakingVisibleTransactionRequests.IsSet())
3484     Записывает в bSupportsMakingVisibleTransactionRequests значение ULevelStreaming::DefaultAllowClientUseMakingVisibleTransactionRequests() || (IsPartitionedWorld() && GetWorldPartition()->UseMakingVisibleTransactionRequests())
3486   Возвращает bSupportsMakingVisibleTransactionRequests.GetValue()
3488 Возвращает false
```

<a id="sym-1360836"></a>

## UWorld::SupportsMakingInvisibleTransactionRequests

Source/Runtime/Engine/Private/World.cpp, строка 3491 · function

```
bool UWorld::SupportsMakingInvisibleTransactionRequests() const
```

AST · строки 3491–3503

```
3493 Если (GetWorld()->IsGameWorld())
3496   Если (!bSupportsMakingInvisibleTransactionRequests.IsSet())
3498     Записывает в bSupportsMakingInvisibleTransactionRequests значение ULevelStreaming::DefaultAllowClientUseMakingInvisibleTransactionRequests() || (IsPartitionedWorld() && GetWorldPartition()->UseMakingInvisibleTransactionRequests())
3500   Возвращает bSupportsMakingInvisibleTransactionRequests.GetValue()
3502 Возвращает false
```

<a id="sym-1360837"></a>

## UWorld::InvalidateVisiblityTransactionRequestCachedVariables

Source/Runtime/Engine/Private/World.cpp, строка 3505 · function

```
void UWorld::InvalidateVisiblityTransactionRequestCachedVariables()
```

AST · строки 3505–3514

```
3507 Вызывает bSupportsMakingVisibleTransactionRequests.Reset()
3508 Вызывает bSupportsMakingInvisibleTransactionRequests.Reset()
3510 Если (IsPartitionedWorld())
3512   Вызывает GetWorldPartition()->InvalidateVisiblityTransactionRequestCachedVariables()
```

<a id="sym-1360838"></a>

## UWorld::GetServerStreamingLevelsVisibility

Source/Runtime/Engine/Private/World.cpp, строка 3516 · function

```
const AServerStreamingLevelsVisibility * UWorld::GetServerStreamingLevelsVisibility() const
```

AST · строки 3516–3520

```
3518 Вызывает check(!IsValid(ServerStreamingLevelsVisibility) || SupportsMakingVisibleTransactionRequests())
3519 Возвращает ServerStreamingLevelsVisibility
```

<a id="sym-1360839"></a>

## UWorld::HasAnyLevelMakingVisible

Source/Runtime/Engine/Private/World.cpp, строка 3522 · function

```
bool UWorld::HasAnyLevelMakingVisible() const
```

AST · строки 3522–3526

```
3524 Объявляет — UE::TReadScopeLock ReadLock(PendingVisibilityLock);
3525 Возвращает MakingVisibleLevels.Num() > 0
```

<a id="sym-1360840"></a>

## UWorld::HasAnyLevelMakingInvisible

Source/Runtime/Engine/Private/World.cpp, строка 3528 · function

```
bool UWorld::HasAnyLevelMakingInvisible() const
```

AST · строки 3528–3532

```
3530 Объявляет — UE::TReadScopeLock ReadLock(PendingVisibilityLock);
3531 Возвращает MakingInvisibleLevels.Num() > 0
```

<a id="sym-1360841"></a>

## UWorld::IsLevelMakingVisible

Source/Runtime/Engine/Private/World.cpp, строка 3534 · function

```
bool UWorld::IsLevelMakingVisible(const ULevel * InLevel) const
```

AST · строки 3534–3540

```
3536 Объявляет — UE::TReadScopeLock ReadLock(PendingVisibilityLock);
3537 Объявляет — const bool bIsMakingVisible = InLevel && (InLevel->GetPendingVisibilityState() == ELevelPendingVisibilityState::MakingVisible);
3538 Вызывает check(bIsMakingVisible == MakingVisibleLevels.Contains(InLevel))
3539 Возвращает bIsMakingVisible
```

<a id="sym-1360842"></a>

## UWorld::IsLevelMakingInvisible

Source/Runtime/Engine/Private/World.cpp, строка 3542 · function

```
bool UWorld::IsLevelMakingInvisible(const ULevel * InLevel) const
```

AST · строки 3542–3548

```
3544 Объявляет — UE::TReadScopeLock ReadLock(PendingVisibilityLock);
3545 Объявляет — const bool bIsMakingInvisible = InLevel && (InLevel->GetPendingVisibilityState() == ELevelPendingVisibilityState::MakingInvisible);
3546 Вызывает check(bIsMakingInvisible == MakingInvisibleLevels.Contains(InLevel))
3547 Возвращает bIsMakingInvisible
```

<a id="sym-1360843"></a>

## UWorld::EnableActorTickAndUserCallbacks

Source/Runtime/Engine/Private/World.cpp, строка 3551 · function

```
void UWorld::EnableActorTickAndUserCallbacks(bool bEnable)
```

AST · строки 3551–3563

```
3553 Если (bEnable)
3555   Вызывает UE_LOGF(LogWorld, Warning, "EnableActorTickAndUserCallbacks: Enabling actor ticking and actor user callbacks.")
3557 Иначе
3559   Вызывает UE_LOGF(LogWorld, Warning, "EnableActorTickAndUserCallbacks: Disabling actor ticking and actor user callbacks.")
3562 Записывает в bEnableActorTickAndUserCallbacks значение bEnable
```

<a id="sym-1360844"></a>

## UWorld::PushComponentGroupMove

Source/Runtime/Engine/Private/World.cpp, строка 3566 · function

```
void UWorld::PushComponentGroupMove(const FScopedMovementUpdate * Scope)
```

AST · строки 3566–3594

```
3568 Если (!ensure(USceneComponent::IsGroupedComponentMovementEnabled()))
3570   Завершает вызов без значения
3573 Если (!Scope)
3575   Завершает вызов без значения
3578 Вызывает check(IsInGameThread())
3580 Объявляет — FDeferredComponentMoveData& GroupedMoveData = DeferredComponentMoves.AddDefaulted_GetRef();
3582 Записывает в GroupedMoveData.ComponentToMove значение MakeWeakObjectPtr<USceneComponent>(Scope->GetOwner())
3583 Записывает в GroupedMoveData.InitialTransform значение Scope->GetInitialTransform()
3584 Записывает в GroupedMoveData.PendingOverlaps значение Scope->GetPendingOverlaps()
3585 Записывает в GroupedMoveData.BlockingHits значение Scope->GetPendingBlockingHits()
3586 Обновляет GroupedMoveData.bHasTransformMovedForGroupUpdate операцией |= с Scope->IsTransformDirty()
3587 Обновляет GroupedMoveData.bHasMoved операцией |= с Scope->GetHasMoved()
3588 Записывает в GroupedMoveData.OverlapState значение Scope->GetOverlapState()
3589 Записывает в GroupedMoveData.TeleportType значение Scope->GetTeleportType()
3590 Записывает в GroupedMoveData.FinalOverlapCandidatesIndex значение Scope->GetFinalOverlapCandidatesIndex()
3593 Вызывает ProcessPendingGroupMoves(false)
```

<a id="sym-1360845"></a>

## UWorld::ProcessPendingGroupMoves

Source/Runtime/Engine/Private/World.cpp, строка 3596 · function

```
void UWorld::ProcessPendingGroupMoves(bool bProcessAllMoves)
```

AST · строки 3596–3625

```
3598 Если (bProcessAllMoves)
3600   Если (DeferredComponentMoves.Num() == 0)
3602     Завершает вызов без значения
3605 Иначе
3605   Если (DeferredComponentMoves.Num() < GGroupedComponentMovementBufferSize)
3608     Завершает вызов без значения
3611 Вызывает check(IsInGameThread())
3612 Вызывает ensure(USceneComponent::IsGroupedComponentMovementEnabled())
3613 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessPendingGroupMoves)
3616 Перебор — for (const FDeferredComponentMoveData& MoveData : DeferredComponentMoves)
3618   Если (USceneComponent* SceneComp = MoveData.ComponentToMove.Get())
3620     Вызывает SceneComp->ProcessDeferredMovementGroup(MoveData)
3624 Вызывает DeferredComponentMoves.Reset()
```

<a id="sym-1360846"></a>

## UWorld::SetLevelPendingVisibilityState

Source/Runtime/Engine/Private/World.cpp, строка 3627 · function

```
void UWorld::SetLevelPendingVisibilityState(ULevel * InLevel,ELevelPendingVisibilityState InState)
```

AST · строки 3627–3664

```
3629 Объявляет — UE::TWriteScopeLock WriteLock(PendingVisibilityLock);
3631 Если (InLevel->GetPendingVisibilityState() == InState)
3633   Завершает вызов без значения
3635 Вызывает FLevelPendingVisibilityStateAccessor::SetPendingVisibilityState(InLevel, InState)
3637 Выбор ветви — switch (InState)
3639   Ветка ELevelPendingVisibilityState::None
3641     Вызывает MakingVisibleLevels.Remove(InLevel)
3642     Вызывает MakingInvisibleLevels.Remove(InLevel)
3643     Вызывает check(!MakingVisibleLevels.Contains(InLevel))
3644     Вызывает check(!MakingInvisibleLevels.Contains(InLevel))
3646     Если (ULevelStreaming* StreamingLevel = FLevelUtils::FindStreamingLevel(InLevel))
3648       Вызывает StreamingLevel->ResetPriorityOverride()
3651     Выходит из ближайшего цикла или switch — break;
3652   Ветка ELevelPendingVisibilityState::MakingVisible
3653     Вызывает check(!MakingInvisibleLevels.Contains(InLevel))
3654     Вызывает MakingVisibleLevels.Add(InLevel)
3655     Вызывает check(MakingVisibleLevels.Num() <= FMath::Max<int32>(1, GMaximumMakingVisibleLevels))
3656     Выходит из ближайшего цикла или switch — break;
3657   Ветка ELevelPendingVisibilityState::MakingInvisible
3658     Вызывает check(!MakingVisibleLevels.Contains(InLevel))
3659     Вызывает MakingInvisibleLevels.Add(InLevel)
3660     Вызывает check(!InLevel->bIncrementalUnregisterComponentsCompleted)
3661     Вызывает check(MakingInvisibleLevels.Num() <= FMath::Max<int32>(1, GMaximumMakingInvisibleLevels))
3662     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1360847"></a>

## UWorld::AddToWorld

Source/Runtime/Engine/Private/World.cpp, строка 3666 · function

```
void UWorld::AddToWorld(ULevel * Level,const FTransform & LevelTransform,bool bConsiderTimeLimit,const TOptional<const UE::FTimeout> & ExternalTimeout,FNetLevelVisibilityTransactionId TransactionId,ULevelStreaming * InOwningLevelStreaming)
```

AST с фрагментами · строки 3666–4094

```
3668 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddToWorld)
3669 Вызывает SCOPE_CYCLE_COUNTER(STAT_AddToWorldTime)
3670 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(AddToWorld)
3672 Вызывает check(IsValid(Level))
3673 Вызывает check(!Level->IsUnreachable())
3675 Объявляет — FScopeCycleCounterUObject ContextScope(Level);
3678 Объявляет — ULevelStreaming* OwningLevelStreaming = InOwningLevelStreaming ? InOwningLevelStreaming : FLevelUtils::FindStreamingLevel(Level);
3682 Записывает в Level->bIsAssociatingLevel значение true
3684 Объявляет — const double StartTime = FPlatformTime::Seconds();
3686 Объявляет — const bool bIsLevelMakingVisible = IsLevelMakingVisible(Level);
3687 Объявляет — bool bExecuteNextStep = bIsLevelMakingVisible || (MakingVisibleLevels.Num() < FMath::Max<int32>(1, GMaximumMakingVisibleLevels));
3688 Объявляет — bool bPerformedLastStep = false;
3689 Объявляет — const bool bIsGameWorld = IsGameWorld();
3691 Если (bExecuteNextStep)
3694   Если (!bIsLevelMakingVisible && !CanAddLoadedLevelToWorld(Level))
3696     Записывает в bExecuteNextStep значение false
3701 Обновляет bConsiderTimeLimit операцией &= с bMatchStarted && bIsGameWorld
3703 Объявляет — UE::FTimeout Timeout = UE::FTimeout::Never();
3704 Если (bExecuteNextStep && bConsiderTimeLimit)
3706   Если (ExternalTimeout.IsSet())
3709     Записывает в Timeout значение ExternalTimeout.GetValue()
3711   Иначе
3713     Объявляет — double TimeLimit = 0.0;
3714     Объявляет — float ExtraTimeLimit = 0.0f;
3716     Если (AWorldSettings* WorldSettings = GetWorldSettings(false, false))
3718       Если (WorldSettings->bHighPriorityLoading || WorldSettings->bHighPriorityLoadingLocal || IsInSeamlessTravel())
3720         Записывает в ExtraTimeLimit значение GPriorityLevelStreamingActorsUpdateExtraTime
3723     Если (GAdaptiveAddToWorld.IsEnabled())
3725       Вызывает GAdaptiveAddToWorld.SetExtraTimeSlice(ExtraTimeLimit)
3726       Записывает в TimeLimit значение GAdaptiveAddToWorld.GetTimeSlice()
3728     Иначе
3730       Записывает в TimeLimit значение GLevelStreamingActorsUpdateTimeLimit + ExtraTimeLimit
3734     Записывает в TimeLimit значение FMath::Max<double>(0.0, TimeLimit - GAddToWorldTimeCumul)
3735     Вызывает Timeout.SetTimeoutSeconds(TimeLimit / 1000.0)
3738   Записывает в bExecuteNextStep значение !IsTimeLimitExceeded(Timeout, TEXT("computing time limit"), Level)
3741 Записывает в AddToWorldTimeout значение Timeout
3742 Операция — ON_SCOPE_EXIT { AddToWorldTimeout.Reset(); }
3745 Если ( bExecuteNextStep && !bIsLevelMakingVisible && !IsLevelMakingInvisible(Level) )
3747   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddToWorld_CurrentLevelPendingInvisibility)
3748   Вызывает TRACE_BEGIN_REGION(*WriteToString<256>(TEXT("AddToWorld: "), Level->GetOutermost()->GetName()), TEXT("LevelStreaming"))
3750   Записывает в Level->OwningWorld значение this
3752   Если (OwningLevelStreaming)
3754     Вызывает FLevelStreamingDelegates::OnLevelBeginMakingVisible.Broadcast(this, OwningLevelStreaming, Level)
3758   Вызывает SetLevelPendingVisibilityState(Level, ELevelPendingVisibilityState::MakingVisible)
3761   Вызывает Levels.AddUnique( Level )
3763   Ветка препроцессора — #if PERF_TRACK_DETAILED_ASYNC_STATS
3764     Записывает в MoveActorTime значение 0.0
3765     Записывает в ShiftActorsTime значение 0.0
3766     Записывает в UpdateComponentsTime значение 0.0
3767     Записывает в InitBSPPhysTime значение 0.0
3768     Записывает в InitActorPhysTime значение 0.0
3769     Записывает в InitActorTime значение 0.0
3770     Записывает в RouteActorInitializeTime значение 0.0
3771     Записывает в CrossLevelRefsTime значение 0.0
3772     Записывает в SortActorListTime значение 0.0
3773     Записывает в PerformLastStepTime значение 0.0
3776   Записывает в bExecuteNextStep значение (!bConsiderTimeLimit || !IsTimeLimitExceeded(Timeout, TEXT("begin making visible"), Level))
3779 Объявляет — int32 StartWorkUnitsRemaining = Level->GetEstimatedAddToWorldWorkUnitsRemaining();
3781 Если ( bExecuteNextStep && !Level->bAlreadyMovedActors )
3783   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddToWorld_MoveActors)
3784   Вызывает CSV_SCOPED_TIMING_STAT(LevelStreamingDetail, AddToWorld_MoveActors)
3785   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AddToWorldTime_MoveActors)
3786   Вызывает SCOPE_TIME_TO_VAR(&MoveActorTime)
3788   Объявляет — FLevelUtils::FApplyLevelTransformParams TransformParams(Level, LevelTransform);
3789   Записывает в TransformParams.bSetRelativeTransformDirectly значение true
3790   Вызывает FLevelUtils::ApplyLevelTransform(TransformParams)
3792   Записывает в Level->bAlreadyMovedActors значение true
3793   Записывает в bExecuteNextStep значение (!bConsiderTimeLimit || !IsTimeLimitExceeded( Timeout, TEXT("moving actors"), Level))
3796 Если ( bExecuteNextStep && !Level->bAlreadyShiftedActors )
3798   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddToWorld_ShiftActors)
3799   Вызывает CSV_SCOPED_TIMING_STAT(LevelStreamingDetail, AddToWorld_ShiftActors)
3800   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AddToWorldTime_ShiftActors)
3801   Вызывает SCOPE_TIME_TO_VAR(&ShiftActorsTime)
3804   Если (WorldComposition)
3806     Вызывает WorldComposition->OnLevelAddedToWorld(Level)
3809   Записывает в Level->bAlreadyShiftedActors значение true
3810   Записывает в bExecuteNextStep значение (!bConsiderTimeLimit || !IsTimeLimitExceeded( Timeout, TEXT("shifting actors"), Level))
3813 Ветка препроцессора — #if WITH_EDITOR
3814   Объявляет — AssetCompilation::FProcessAsyncTaskParams ProcessAsyncTasksParams;
3815   Записывает в ProcessAsyncTasksParams.bPlayInEditorAssetsOnly значение true
3817   Если (bExecuteNextStep)
3820     Если (AsyncPreRegisterDDCRequests.Num())
3822       Если (!bConsiderTimeLimit)
3824         Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_World_AddToWorld_WaitFor_AsyncPreRegisterLevelStreamingTasks)
3826         Перебор — for (TSharedPtr<FAsyncPreRegisterDDCRequest>& Request : AsyncPreRegisterDDCRequests)
3828           Вызывает Request->WaitAsynchronousCompletion()
3830         Вызывает AsyncPreRegisterDDCRequests.Empty()
3832       Иначе
3834         Цикл — for (int32 Index = 0; Index < AsyncPreRegisterDDCRequests.Num(); Index++)
3836           Если (AsyncPreRegisterDDCRequests[Index]->PollAsynchronousCompletion())
3838             Вызывает AsyncPreRegisterDDCRequests.RemoveAtSwap(Index--)
3840           Иначе
3842             Записывает в bExecuteNextStep значение false
3843             Выходит из ближайшего цикла или switch — break;
3850     Вызывает FAssetCompilingManager::Get().ProcessAsyncTasks(ProcessAsyncTasksParams)
3855 Если ( bExecuteNextStep && !Level->bAlreadyUpdatedComponents )
3857   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddToWorld_UpdateComponents)
3858   Вызывает CSV_SCOPED_TIMING_STAT(LevelStreamingDetail, AddToWorld_UpdateComponents)
3859   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AddToWorldTime_UpdatingComponents)
3860   Вызывает SCOPE_TIME_TO_VAR(&UpdateComponentsTime)
3863   Записывает в Level->bAreComponentsCurrentlyRegistered значение false
3865   Ветка препроцессора — #if WITH_EDITOR
3867     Объявляет — TGuardValueAccessors<bool> IsEditorLoadingPackage(UE::GetIsEditorLoadingPackage, UE::SetIsEditorLoadingPackage, (GIsEditor ? true : UE::GetIsEditorLoadingPackage()));
3872   Объявляет — const bool bRerunConstructionScript = !FPlatformProperties::RequiresCookedData() && (!bIsGameWorld || !Level->bHasRerunConstructionScripts);
3877   Объявляет — FRegisterComponentContext Context = FRegisterComponentContext(this) .SetIncrementalUpdateTimeout(Timeout) .SetIncrementalUpdateAddPrimitiveBatchSize(FMath::Max<int32>(0, GLevelStreamingAddPrimitiveGranularity));
3882   Объявляет — bool bTimeLimitExceeded = false;
3883   Объявляет — const int32 NumComponentsToUpdate = (!bConsiderTimeLimit || !bIsGameWorld || IsRunningCommandlet() ? 0 : GLevelStreamingComponentsRegistrationGranularity);
3884   Тело цикла — do
3886     Вызывает Level->IncrementalUpdateComponents(NumComponentsToUpdate, bRerunConstructionScript, &Context)
3887     Если (Level->bAreComponentsCurrentlyRegistered || FLevelRegistrationAccessor::HasPreRegisteringComponents(Level))
3889       Выходит из ближайшего цикла или switch — break;
3891     Записывает в bTimeLimitExceeded значение IsTimeLimitExceeded(Timeout, TEXT("updating components"), Level)
3884   Условие продолжения — (!bTimeLimitExceeded)
3896   Записывает в Level->bAlreadyUpdatedComponents значение Level->bAreComponentsCurrentlyRegistered
3897   Записывает в bExecuteNextStep значение Level->bAreComponentsCurrentlyRegistered && (!bConsiderTimeLimit || !IsTimeLimitExceeded(Timeout, TEXT("updating components"), Level))
3900 Ветка препроцессора — #if WITH_EDITOR
3903   Вызывает FAssetCompilingManager::Get().ProcessAsyncTasks(ProcessAsyncTasksParams)
3906 Если ( bIsGameWorld && AreActorsInitialized() )
3909   Если (bExecuteNextStep && !(Level->bAlreadyInitializedNetworkActors && Level->bAlreadyClearedActorsSeamlessTravelFlag))
3911     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddToWorld_InitializeNetworkActors)
3912     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AddToWorldTime_InitializeNetworkActors)
3913     Вызывает CSV_SCOPED_TIMING_STAT(LevelStreamingDetail, AddToWorld_InitNetworkActors)
3914     Вызывает SCOPE_TIME_TO_VAR(&InitActorTime)
3920     Если (!Level->bAlreadyInitializedNetworkActors)
3922       Вызывает Level->InitializeNetworkActors()
3924     Иначе
3926       Вызывает Level->ClearActorsSeamlessTraveledFlag()
3929     Если (bConsiderTimeLimit)
3932       Записывает в bExecuteNextStep значение !GLevelStreamingForceRouteActorInitializeNextFrame && !IsTimeLimitExceeded(Timeout, TEXT("initializing network actors"), Level)
3937   Если (bExecuteNextStep && !Level->IsFinishedRouteActorInitialization())
3939     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddToWorld_RouteActorInit)
3940     Вызывает CSV_SCOPED_TIMING_STAT(LevelStreamingDetail, AddToWorld_RouteActorInit)
3941     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AddToWorldTime_RouteActorInitialize)
3942     Вызывает SCOPE_TIME_TO_VAR(&RouteActorInitializeTime)
3943     Объявляет — const int32 NumActorsToProcess = (!bConsiderTimeLimit || !bIsGameWorld || IsRunningCommandlet()) ? 0 : GLevelStreamingRouteActorInitializationGranularity;
3944     Записывает в bStartup значение 1
3945     Тело цикла — do
3947       Вызывает Level->RouteActorInitialize(NumActorsToProcess)
3945     Условие продолжения — (!Level->IsFinishedRouteActorInitialization() && !IsTimeLimitExceeded(Timeout, TEXT("routing Initialize on actors"), Level))
3949     Записывает в bStartup значение 0
3951     Записывает в bExecuteNextStep значение Level->IsFinishedRouteActorInitialization() && (!bConsiderTimeLimit || !IsTimeLimitExceeded(Timeout, TEXT("routing Initialize on actors"), Level ))
3954   Если ( bExecuteNextStep )
3957     Если (!Level->bAlreadySortedActorList)
3959       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddToWorld_SortActorList)
3960       Вызывает CSV_SCOPED_TIMING_STAT(LevelStreamingDetail, AddToWorld_SortActorList)
3961       Вызывает SCOPE_TIME_TO_VAR(&SortActorListTime)
3963       Вызывает Level->SortActorList()
3964       Записывает в Level->bAlreadySortedActorList значение true
3965       Записывает в bExecuteNextStep значение (!bConsiderTimeLimit || !IsTimeLimitExceeded(Timeout, TEXT("sorting actor list"), Level))
3968     Записывает в bPerformedLastStep значение true
3971 Иначе
3973   Записывает в bPerformedLastStep значение true
3976 Если (IsLevelMakingVisible(Level))
3978   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddToWorld_Extension)
3979   Объявляет — bool bWaitForCompletion = !bConsiderTimeLimit;
3980   Объявляет — bool bOutHasCompleted = true;
3981   Вызывает AddLevelToWorldExtensionEvent.Broadcast(Level, bWaitForCompletion, bOutHasCompleted)
3982   Если (!bOutHasCompleted)
3984     Записывает в bPerformedLastStep значение false
3988 Записывает в Level->bIsAssociatingLevel значение false
3991 Если ( bPerformedLastStep )
3993   Вызывает SCOPE_TIME_TO_VAR(&PerformLastStepTime)
3994   Вызывает CSV_CUSTOM_STAT(LevelStreamingDetail, AddToWorldLevelCompleteCount, 1, ECsvCustomStatOp::Accumulate)
3996   Вызывает ResetLevelFlagsOnLevelAddedToWorld(Level)
3999   Вызывает SetLevelPendingVisibilityState(Level, ELevelPendingVisibilityState::None)
4001   Если (bIsGameWorld && !Level->bClientOnlyVisible)
4003     Объявляет — FUpdateLevelVisibilityLevelInfo LevelVisibility(Level, true);
4004     Объявляет — const FName UnmappedPackageName = LevelVisibility.PackageName;
4007     Цикл — for (FLocalPlayerIterator It(GEngine, this); It; ++It)
4009       Если (APlayerController* LocalPlayerController = It->GetPlayerController(this))
4011         Записывает в LevelVisibility.PackageName значение LocalPlayerController->NetworkRemapPath(UnmappedPackageName, false)
4012         Записывает в LevelVisibility.VisibilityRequestId значение TransactionId
4013         Вызывает LocalPlayerController->ServerUpdateLevelVisibility(LevelVisibility)
4017     Если (IsValid(ServerStreamingLevelsVisibility))
4019       Вызывает check(IsNetMode(NM_ListenServer) || IsNetMode(NM_DedicatedServer))
4020       Вызывает ServerStreamingLevelsVisibility->SetIsVisible(OwningLevelStreaming, true)
4025   Записывает в Level->bIsVisible значение true
4028   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AddToWorldTime_InitializeRenderingResources)
4029   Вызывает Level->InitializeRenderingResources()
4033   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AddToWorldTime_NotifyLevelVisible)
4036   Вызывает IStreamingManager::Get().AddLevel(Level)
4039   Вызывает FWorldDelegates::LevelAddedToWorld.Broadcast(Level, this)
4041   Вызывает BroadcastLevelsChanged()
4043   Вызывает ULevelStreaming::BroadcastLevelVisibleStatus(this, Level->GetOutermost()->GetFName(), true)
4046   Вызывает TRACE_END_REGION(*WriteToString<256>(TEXT("AddToWorld: "), Level->GetOutermost()->GetName()))
4048 Ветка препроцессора — #if CSV_PROFILER_STATS
4049   Операция — else { CSV_CUSTOM_STAT(LevelStreamingDetail, AddToWorldLevelIncompleteCount, 1, ECsvCustomStatOp::Accumulate); }
4055 Ветка препроцессора — #if PERF_TRACK_DETAILED_ASYNC_STATS
4056   Если (bPerformedLastStep)
4059     Объявляет — double TotalTime = MoveActorTime + ShiftActorsTime + UpdateComponentsTime + InitBSPPhysTime + InitActorPhysTime + InitActorTime + RouteActorInitializeTime + CrossLevelRefsTime + SortActorListTime + PerformLastStepTime;
4071     Вызывает UE_LOGF(LogStreaming, Display, "Detailed AddToWorld stats for '%ls' - Total %6.2fms", *Level->GetOutermost()->GetName(), TotalTime * 1000 )
4072     Вызывает UE_LOGF(LogStreaming, Display, "Move Actors             : %6.2f ms", MoveActorTime * 1000 )
4073     Вызывает UE_LOGF(LogStreaming, Display, "Shift Actors            : %6.2f ms", ShiftActorsTime * 1000 )
4074     Вызывает UE_LOGF(LogStreaming, Display, "Update Components       : %6.2f ms", UpdateComponentsTime * 1000 )
4075     Вызывает UE_LOGF(LogStreaming, Display, "Init BSP Phys           : %6.2f ms", InitBSPPhysTime * 1000 )
4076     Вызывает UE_LOGF(LogStreaming, Display, "Init Actor Phys         : %6.2f ms", InitActorPhysTime * 1000 )
4077     Вызывает UE_LOGF(LogStreaming, Display, "Init Actors             : %6.2f ms", InitActorTime * 1000 )
4078     Вызывает UE_LOGF(LogStreaming, Display, "Initialize              : %6.2f ms", RouteActorInitializeTime * 1000 )
4079     Вызывает UE_LOGF(LogStreaming, Display, "Cross Level Refs        : %6.2f ms", CrossLevelRefsTime * 1000 )
4080     Вызывает UE_LOGF(LogStreaming, Display, "Sort Actor List         : %6.2f ms", SortActorListTime * 1000 )
4081     Вызывает UE_LOGF(LogStreaming, Display, "Perform Last Step       : %6.2f ms", PerformLastStepTime * 1000 )
4086 Объявляет — double DeltaTime = (FPlatformTime::Seconds() - StartTime) * 1000;
4087 Обновляет GAddToWorldTimeCumul операцией += с DeltaTime
4090 Если (GAdaptiveAddToWorld.IsEnabled())
4092   Вызывает GAdaptiveAddToWorld.RegisterAddToWorldWork(StartWorkUnitsRemaining, Level->GetEstimatedAddToWorldWorkUnitsRemaining(), Level->GetEstimatedAddToWorldWorkUnitsTotal())
```

<a id="sym-1360848"></a>

## UWorld::RemoveFromWorld

Source/Runtime/Engine/Private/World.cpp, строка 4099 · function

```
void UWorld::RemoveFromWorld(ULevel * Level,bool bAllowIncrementalRemoval,const TOptional<const UE::FTimeout> & ExternalTimeout,FNetLevelVisibilityTransactionId TransactionId,ULevelStreaming * InOwningLevelStreaming)
```

AST с фрагментами · строки 4099–4350

```
4101 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemoveFromWorld)
4102 Вызывает SCOPE_CYCLE_COUNTER(STAT_RemoveFromWorldTime)
4103 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(RemoveFromWorld)
4105 Объявляет — UE::FTimeout Timeout = UE::FTimeout::Never();
4107 Записывает в bAllowIncrementalRemoval значение bAllowIncrementalRemoval && (ExternalTimeout.IsSet() || GLevelStreamingUnregisterComponentsTimeLimit > 0.0)
4108 Если (bAllowIncrementalRemoval)
4111   Записывает в Timeout значение ExternalTimeout.IsSet() ? ExternalTimeout.GetValue() : UE::FTimeout(FMath::Max<double>(0.0, GLevelStreamingUnregisterComponentsTimeLimit - GRemoveFromWorldTimeCumul) / 1000.0)
4115 Записывает в RemoveFromWorldTimeout значение Timeout
4116 Операция — ON_SCOPE_EXIT { RemoveFromWorldTimeout.Reset(); }
4118 Объявляет — FScopeCycleCounterUObject ScopeContext(Level);
4119 Вызывает check(IsValid(Level))
4120 Вызывает check(!Level->IsUnreachable())
4122 Объявляет — const bool bIsGameWorld = IsGameWorld();
4124 Записывает в Level->bIsDisassociatingLevel значение true
4127 Объявляет — ULevelStreaming* OwningLevelStreaming = InOwningLevelStreaming ? InOwningLevelStreaming : FLevelUtils::FindStreamingLevel(Level);
4129 Объявляет — auto BeginRemoval = [Level, bIsGameWorld, this, OwningLevelStreaming]() { check(!Level->bIsBeingRemoved); FWorldDelegates::PreLevelRemovedFromWorld.Broadcast(Level, this); Level->bIsBeingRemoved = true; if (OwningLevelStreaming) { FLevelStreamingDelegates::OnLevelBeginMakingInvisible.Broadcast(this, OwningLevelStreaming, Level); } if (Level->bRequireFullVisibilityToRender && Level->bIsVisible) { Level->bIsVisible = false; ULevelStreaming::BroadcastLevelVisibleStatus(this, Level->GetOutermost()->GetFName(), false); } // Set server level as not visible right away so that clients trying to make visible // will fail for this level as it is currently removed from world on the server if (bIsGameWorld && !Level->bClientOnlyVisible && IsValid(ServerStreamingLevelsVisibility)) { // Update server's visible levels check(IsNetMode(NM_ListenServer) || IsNetMode(NM_DedicatedServer)); check(OwningLevelStreaming || !ServerStreamingLevelsVisibility->Contains(Level->GetPackage()->GetFName())); ServerStreamingLevelsVisibility->SetIsVisible(OwningLevelStreaming, false); } };
4160 Объявляет — const bool bIsCandidateForRemoval = ULevelStreaming::AllowIncrementalRemovalWhilePendingVisibility() ? true : !bAllowIncrementalRemoval;
4163 Если ( (!HasAnyLevelMakingVisible() || (bIsCandidateForRemoval && !IsLevelMakingVisible(Level))) && (Level->bIsVisible || Level->bIsBeingRemoved) )
4165   Объявляет — double StartTime = FPlatformTime::Seconds();
4166   Объявляет — bool bWaitForCompletion = false;
4167   Объявляет — bool bFinishRemovingLevel = true;
4169   Если (bAllowIncrementalRemoval)
4171     Записывает в bFinishRemovingLevel значение false
4172     Если (!IsLevelMakingInvisible(Level) && (MakingInvisibleLevels.Num() < FMath::Max<int32>(1, GMaximumMakingInvisibleLevels)))
4174       Если (!Timeout.IsExpired())
4176         Вызывает TRACE_BEGIN_REGION(*WriteToString<256>(TEXT("RemoveFromWorld: "), Level->GetPackage()->GetName()), TEXT("LevelStreaming"))
4180         Вызывает SetLevelPendingVisibilityState(Level, ELevelPendingVisibilityState::MakingInvisible)
4182         Вызывает BeginRemoval()
4186     Если (IsLevelMakingInvisible(Level))
4188       Если (!Timeout.IsExpired())
4190         Объявляет — FUnregisterComponentContext Context = FUnregisterComponentContext(this) .SetIncrementalRemoveTimeout(Timeout);
4195         Вызывает check(bIsGameWorld)
4196         Объявляет — int32 NumComponentsToUnregister = GLevelStreamingComponentsUnregistrationGranularity;
4197         Тело цикла — do
4199           Если (Level->IncrementalUnregisterComponents(NumComponentsToUnregister, &Context))
4201             Записывает в bFinishRemovingLevel значение true
4202             Выходит из ближайшего цикла или switch — break;
4204           Иначе
4204             Если (FLevelRegistrationAccessor::HasPreUnregisteringComponents(Level))
4206               Выходит из ближайшего цикла или switch — break;
4197         Условие продолжения — (!IsTimeLimitExceeded(Timeout, TEXT("unregistering components"), Level))
4212   Иначе
4212     Если (IsLevelMakingInvisible(Level))
4215       Вызывает check(Level->bIsBeingRemoved)
4216       Цикл с условием — while (!Level->IncrementalUnregisterComponents(0))
4217       Записывает в bWaitForCompletion значение true
4218       Вызывает check(bFinishRemovingLevel)
4220     Иначе
4220       Если (!Level->bIsBeingRemoved)
4222         Вызывает BeginRemoval()
4223         Записывает в bWaitForCompletion значение true
4224         Вызывает check(bFinishRemovingLevel)
4227   Если (Level->bIsBeingRemoved)
4229     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemoveFromWorld_Extension)
4230     Вызывает check(bWaitForCompletion == !bAllowIncrementalRemoval)
4231     Объявляет — bool bOutHasCompleted = true;
4232     Вызывает RemoveLevelFromWorldExtensionEvent.Broadcast(Level, bWaitForCompletion, bOutHasCompleted)
4233     Если (!bOutHasCompleted)
4235       Записывает в bFinishRemovingLevel значение false
4239   Если (bFinishRemovingLevel)
4241     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemoveFromWorld_FinishRemovingLevel)
4244     Если (!Timeout.IsExpired() && !FLevelRemoveFromWorldAccessor::IsFinishedRouteActorEndPlayForRemoveFromWorld(Level))
4246       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemoveFromWorld_RouteActorEndPlay)
4247       Объявляет — const int32 NumActorsToProcess = (!bAllowIncrementalRemoval || !bIsGameWorld || IsRunningCommandlet()) ? 0 : GLevelStreamingRouteActorEndPlayForRemoveFromWorldGranularity;
4248       Тело цикла — do
4250         Вызывает FLevelRemoveFromWorldAccessor::RouteActorEndPlayForRemoveFromWorld(Level, NumActorsToProcess)
4248       Условие продолжения — (!FLevelRemoveFromWorldAccessor::IsFinishedRouteActorEndPlayForRemoveFromWorld(Level) && !IsTimeLimitExceeded(Timeout, TEXT("routing actor EndPlay"), Level))
4254     Если (!Timeout.IsExpired() && FLevelRemoveFromWorldAccessor::IsFinishedRouteActorEndPlayForRemoveFromWorld(Level))
4257       Вызывает SetLevelPendingVisibilityState(Level, ELevelPendingVisibilityState::None)
4260       Перебор — for (APawn* Pawn : TActorRange<APawn>(this))
4262         Если (Pawn->IsInLevel(Level))
4264           Объявляет — AController* Controller = Pawn->GetController();
4267           Если (!ensure(Controller == nullptr || (Controller->GetPawn() == Pawn)))
4269             Вызывает Controller->UnPossess()
4272         Иначе
4272           Если (UCharacterMovementComponent* CharacterMovement = Cast<UCharacterMovementComponent>(Pawn->GetMovementComponent()))
4275             Записывает в CharacterMovement->bForceNextFloorCheck значение true
4279       Вызывает Level->ReleaseRenderingResources()
4282       Вызывает IStreamingManager::Get().RemoveLevel(Level)
4284       Вызывает Level->ClearLevelComponents()
4286       Если (bIsGameWorld && !Level->bClientOnlyVisible)
4288         Объявляет — FUpdateLevelVisibilityLevelInfo LevelVisibility(Level, false);
4289         Объявляет — const FName UnmappedPackageName = LevelVisibility.PackageName;
4292         Цикл — for (FLocalPlayerIterator It(GEngine, this); It; ++It)
4294           Если (APlayerController* LocalPlayerController = It->GetPlayerController(this))
4296             Записывает в LevelVisibility.PackageName значение LocalPlayerController->NetworkRemapPath(UnmappedPackageName, false)
4297             Записывает в LevelVisibility.VisibilityRequestId значение TransactionId
4298             Вызывает LocalPlayerController->ServerUpdateLevelVisibility(LevelVisibility)
4304       Вызывает check(!Level->bRequireFullVisibilityToRender || !Level->bIsVisible)
4305       Записывает в Level->bIsVisible значение false
4308       Если (WorldComposition)
4310         Вызывает WorldComposition->OnLevelRemovedFromWorld(Level)
4314       Если (bIsGameWorld)
4316         Вызывает Levels.Remove(Level)
4317         Записывает в Level->OwningWorld значение nullptr
4321       Вызывает FWorldDelegates::LevelRemovedFromWorld.Broadcast(Level, this)
4322       Вызывает BroadcastLevelsChanged()
4325       Если (!Level->bRequireFullVisibilityToRender)
4327         Вызывает ULevelStreaming::BroadcastLevelVisibleStatus(this, Level->GetOutermost()->GetFName(), false)
4330       Вызывает FLevelRemoveFromWorldAccessor::ResetRouteActorEndPlayForRemoveFromWorld(Level)
4331       Записывает в Level->bIsBeingRemoved значение false
4333       Вызывает TRACE_END_REGION(*WriteToString<256>(TEXT("RemoveFromWorld: "), Level->GetPackage()->GetName()))
4339   Если (bAllowIncrementalRemoval)
4341     Объявляет — double DeltaTime = (FPlatformTime::Seconds() - StartTime) * 1000;
4342     Обновляет GRemoveFromWorldTimeCumul операцией += с DeltaTime
4345   Записывает в Level->bIsDisassociatingLevel значение false
4346   Ветка препроцессора — #if PERF_TRACK_DETAILED_ASYNC_STATS
4347     Вызывает UE_LOGF(LogStreaming, Display, "UWorld::RemoveFromWorld for %ls took %5.2f ms", *Level->GetOutermost()->GetName(), (FPlatformTime::Seconds() - StartTime) * 1000.0)
```

<a id="sym-1360849"></a>

## UWorld::RemoveFromWorld::__anonfd40e3800f02

Source/Runtime/Engine/Private/World.cpp, строка 4130 · function

```
UWorld::RemoveFromWorld::__anonfd40e3800f02()
```

Лямбда AST · строки 4130–4156

```
4129 Захват лямбды — [Level, bIsGameWorld, this, OwningLevelStreaming]
4131 Вызывает check(!Level->bIsBeingRemoved)
4133 Вызывает FWorldDelegates::PreLevelRemovedFromWorld.Broadcast(Level, this)
4134 Записывает в Level->bIsBeingRemoved значение true
4136 Если (OwningLevelStreaming)
4138   Вызывает FLevelStreamingDelegates::OnLevelBeginMakingInvisible.Broadcast(this, OwningLevelStreaming, Level)
4141 Если (Level->bRequireFullVisibilityToRender && Level->bIsVisible)
4143   Записывает в Level->bIsVisible значение false
4144   Вызывает ULevelStreaming::BroadcastLevelVisibleStatus(this, Level->GetOutermost()->GetFName(), false)
4149 Если (bIsGameWorld && !Level->bClientOnlyVisible && IsValid(ServerStreamingLevelsVisibility))
4152   Вызывает check(IsNetMode(NM_ListenServer) || IsNetMode(NM_DedicatedServer))
4153   Вызывает check(OwningLevelStreaming || !ServerStreamingLevelsVisibility->Contains(Level->GetPackage()->GetFName()))
4154   Вызывает ServerStreamingLevelsVisibility->SetIsVisible(OwningLevelStreaming, false)
```

<a id="sym-1360850"></a>

## FGameTime::GetTimeSinceAppStart

Source/Runtime/Engine/Private/World.cpp, строка 4354 · function

```
FGameTime FGameTime::GetTimeSinceAppStart()
```

AST · строки 4354–4357

```
4356 Возвращает FGameTime::CreateUndilated(FApp::GetCurrentTime() - GStartTime, FApp::GetDeltaTime())
```

<a id="sym-1360851"></a>

## UWorld::RenameToPIEWorld

Source/Runtime/Engine/Private/World.cpp, строка 4359 · function

```
void UWorld::RenameToPIEWorld(int32 PIEInstanceID)
```

AST · строки 4359–4392

```
4361 Ветка препроцессора — #if WITH_EDITOR
4362   Объявляет — UPackage* WorldPackage = GetOutermost();
4364   Вызывает WorldPackage->SetPIEInstanceID(PIEInstanceID)
4365   Вызывает WorldPackage->SetPackageFlags(PKG_PlayInEditor)
4367   Объявляет — const FString PIEPackageName = *UWorld::ConvertToPIEPackageName(WorldPackage->GetName(), PIEInstanceID);
4368   Вызывает WorldPackage->Rename(*PIEPackageName, nullptr, REN_AllowPackageLinkerMismatch)
4369   Вызывает FSoftObjectPath::AddPIEPackageName(FName(*PIEPackageName))
4371   Перебор — for (UPackage* ExternalPackage : WorldPackage->GetExternalPackages())
4373     Объявляет — const FString ExternalPackageName = *UWorld::ConvertToPIEPackageName(ExternalPackage->GetName(), PIEInstanceID);
4374     Вызывает ExternalPackage->Rename(*ExternalPackageName, nullptr)
4375     Вызывает FSoftObjectPath::AddPIEPackageName(FName(*ExternalPackageName))
4378   Записывает в StreamingLevelsPrefix значение UWorld::BuildPIEPackagePrefix(PIEInstanceID)
4380   Если (WorldComposition)
4382     Вызывает WorldComposition->ReinitializeForPIE()
4385   Перебор — for (ULevelStreaming* LevelStreaming : StreamingLevels)
4387     Вызывает LevelStreaming->RenameForPIE(PIEInstanceID)
4390   Вызывает PersistentLevel->FixupForPIE(PIEInstanceID)
```

<a id="sym-1360852"></a>

## UWorld::IsInstanced

Source/Runtime/Engine/Private/World.cpp, строка 4394 · function

```
bool UWorld::IsInstanced() const
```

AST · строки 4394–4398

```
4396 Объявляет — UPackage* Package = GetPackage();
4397 Возвращает !Package->GetLoadedPath().IsEmpty() && Package->GetFName() != Package->GetLoadedPath().GetPackageFName()
```

<a id="sym-1360853"></a>

## UWorld::GetSoftObjectPathMapping

Source/Runtime/Engine/Private/World.cpp, строка 4400 · function

```
bool UWorld::GetSoftObjectPathMapping(FString & OutSourceWorldPath,FString & OutRemappedWorldPath) const
```

AST · строки 4400–4420

```
4402 Если (IsInstanced())
4404   Объявляет — UPackage* Package = GetPackage();
4405   Объявляет — const FString SourcePackageName = Package->GetLoadedPath().GetPackageName();
4406   Объявляет — const FString SourceWorldName = FPaths::GetBaseFilename(SourcePackageName);
4407   Объявляет — const FString RemmappedPackageName = Package->GetName();
4408   Объявляет — const FString RemappedWorldName = GetName();
4410   Записывает в OutSourceWorldPath значение SourcePackageName + TEXT(".") + SourceWorldName
4412   Записывает в OutRemappedWorldPath значение RemmappedPackageName + TEXT(".") + RemappedWorldName
4414   Возвращает true
4417 Записывает в OutSourceWorldPath значение OutRemappedWorldPath = GetPathName()
4419 Возвращает false
```

<a id="sym-1360854"></a>

## UWorld::ConvertToPIEPackageName

Source/Runtime/Engine/Private/World.cpp, строка 4422 · function

```
FString UWorld::ConvertToPIEPackageName(const FString & PackageName,int32 PIEInstanceID)
```

AST · строки 4422–4437

```
4424 Объявляет — const FString PackageAssetName = FPackageName::GetLongPackageAssetName(PackageName);
4426 Если (PackageAssetName.StartsWith(PLAYWORLD_PACKAGE_PREFIX))
4428   Возвращает PackageName
4430 Иначе
4432   Вызывает check(PIEInstanceID != -1)
4433   Объявляет — const FString PackageAssetPath = FPackageName::GetLongPackagePath(PackageName);
4434   Объявляет — const FString PackagePIEPrefix = BuildPIEPackagePrefix(PIEInstanceID);
4435   Возвращает FString::Printf(TEXT("%s/%s%s"), *PackageAssetPath, *PackagePIEPrefix, *PackageAssetName )
```

<a id="sym-1360855"></a>

## UWorld::StripPIEPrefixFromPackageName

Source/Runtime/Engine/Private/World.cpp, строка 4439 · function

```
FString UWorld::StripPIEPrefixFromPackageName(const FString & PrefixedName,const FString & Prefix)
```

AST · строки 4439–4454

```
4441 Объявляет — FString ResultName;
4442 Объявляет — FString ShortPrefixedName = FPackageName::GetLongPackageAssetName(PrefixedName);
4443 Если (ShortPrefixedName.StartsWith(Prefix))
4445   Объявляет — FString NamePath = FPackageName::GetLongPackagePath(PrefixedName);
4446   Записывает в ResultName значение NamePath + "/" + ShortPrefixedName.RightChop(Prefix.Len())
4448 Иначе
4450   Записывает в ResultName значение PrefixedName
4453 Возвращает ResultName
```

<a id="sym-1360856"></a>

## UWorld::BuildPIEPackagePrefix

Source/Runtime/Engine/Private/World.cpp, строка 4456 · function

```
FString UWorld::BuildPIEPackagePrefix(int PIEInstanceID)
```

AST · строки 4456–4460

```
4458 Вызывает check(PIEInstanceID != -1)
4459 Возвращает FString::Printf(TEXT("%s_%d_"), PLAYWORLD_PACKAGE_PREFIX, PIEInstanceID)
```

<a id="sym-1360857"></a>

## UWorld::RemapCompiledScriptActor

Source/Runtime/Engine/Private/World.cpp, строка 4462 · function

```
bool UWorld::RemapCompiledScriptActor(FString & Str) const
```

AST · строки 4462–4484

```
4465 Если (bDisableRemapScriptActors != 0 || !Str.Contains(TEXT("_C_")))
4467   Возвращает false
4471 Объявляет — const FName ActorName(*Str);
4472 Цикл — for (TArray<ULevel*>::TConstIterator it = GetLevels().CreateConstIterator(); it; ++it)
4474   Объявляет — const ALevelScriptActor* const LSA = GetLevelScriptActor(*it);
4476   Если (LSA && LSA->GetFName().IsEqual(ActorName, ENameCase::IgnoreCase, false))
4478     Записывает в Str значение LSA->GetFName().ToString()
4479     Возвращает true
4483 Возвращает false
```

<a id="sym-1360858"></a>

## UWorld::GetDuplicatedWorldForPIE

Source/Runtime/Engine/Private/World.cpp, строка 4486 · function

```
UWorld * UWorld::GetDuplicatedWorldForPIE(UWorld * InWorld,UPackage * InPIEackage,int32 PIEInstanceID)
```

AST · строки 4486–4505

```
4488 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorld::GetDuplicatedWorldForPIE)
4490 Вызывает check(PIEInstanceID != INDEX_NONE)
4492 Объявляет — UPackage* InPackage = InWorld->GetOutermost();
4494 Объявляет — FObjectDuplicationParameters Parameters(InWorld, InPIEackage);
4495 Записывает в Parameters.DestName значение InWorld->GetFName()
4496 Записывает в Parameters.DestClass значение InWorld->GetClass()
4497 Записывает в Parameters.DuplicateMode значение EDuplicateMode::PIE
4498 Записывает в Parameters.PortFlags значение PPF_DuplicateForPIE
4500 Объявляет — UWorld* DuplicatedWorld = CastChecked<UWorld>(StaticDuplicateObjectEx(Parameters));
4502 Записывает в DuplicatedWorld->StreamingLevelsPrefix значение UWorld::BuildPIEPackagePrefix(PIEInstanceID)
4504 Возвращает DuplicatedWorld
```

<a id="sym-1360859"></a>

## UWorld::DuplicateWorldForPIE

Source/Runtime/Engine/Private/World.cpp, строка 4507 · function

```
UWorld * UWorld::DuplicateWorldForPIE(const FString & PackageName,UWorld * OwningWorld)
```

AST · строки 4507–4636

```
4509 Ветка препроцессора — #if WITH_EDITOR
4510   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_World_DuplicateWorldForPIE)
4511   Объявляет — FScopeCycleCounterUObject Context(OwningWorld);
4513   Объявляет — FName PackageFName(*PackageName);
4516   Объявляет — UPackage* EditorLevelPackage = FindObjectFast<UPackage>(nullptr, PackageFName);
4517   Если (!EditorLevelPackage)
4519     Возвращает nullptr
4523   Объявляет — UWorld* EditorLevelWorld = UWorld::FindWorldInPackage(EditorLevelPackage);
4526   Если ( !EditorLevelWorld )
4528     Записывает в EditorLevelWorld значение UWorld::FollowWorldRedirectorInPackage(EditorLevelPackage)
4529     Если ( EditorLevelWorld )
4531       Записывает в EditorLevelPackage значение EditorLevelWorld->GetOutermost()
4535   Если (!EditorLevelWorld)
4537     Возвращает nullptr
4540   Объявляет — int32 PIEInstanceID = -1;
4542   Если (FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(OwningWorld))
4544     Записывает в PIEInstanceID значение WorldContext->PIEInstance
4546   Иначе
4546     Если (OwningWorld)
4548       Записывает в PIEInstanceID значение OwningWorld->GetOutermost()->GetPIEInstanceID()
4550     Иначе
4552       Вызывает checkf(false, TEXT("Unable to determine PIEInstanceID to duplicate for PIE."))
4555   Объявляет — FTemporaryPlayInEditorIDOverride IDHelper(PIEInstanceID);
4557   Объявляет — FString PrefixedLevelName = ConvertToPIEPackageName(PackageName, PIEInstanceID);
4558   Объявляет — const FName PrefixedLevelFName = FName(*PrefixedLevelName);
4559   Вызывает FSoftObjectPath::AddPIEPackageName(PrefixedLevelFName)
4561   Записывает в UWorld::WorldTypePreLoadMap.FindOrAdd(PrefixedLevelFName) значение EWorldType::PIE
4562   Объявляет — UPackage* PIELevelPackage = CreatePackage(*PrefixedLevelName);
4564   Вызывает PIELevelPackage->SetPackageFlags(PKG_PlayInEditor | PKG_NewlyCreated)
4565   Вызывает PIELevelPackage->SetPIEInstanceID(PIEInstanceID)
4566   Вызывает PIELevelPackage->SetLoadedPath(EditorLevelPackage->GetLoadedPath())
4567   Вызывает PIELevelPackage->SetSavedHash( EditorLevelPackage->GetSavedHash() )
4568   Вызывает PIELevelPackage->MarkAsFullyLoaded()
4570   Вызывает ULevel::StreamedLevelsOwningWorld.Add(PIELevelPackage->GetFName(), OwningWorld)
4572   Объявляет — UWorld* PIELevelWorld = GetDuplicatedWorldForPIE(EditorLevelWorld, PIELevelPackage, PIEInstanceID);
4575   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FixupForPIE)
4577   Объявляет — FPIEFixupSerializer FixupSerializer(OwningWorld, PIEInstanceID);
4578   Операция — FixupSerializer << OwningWorld
4583   Вызывает PIELevelWorld->SetFeatureLevel(EditorLevelWorld->GetFeatureLevel())
4586   Вызывает UWorld::WorldTypePreLoadMap.Remove(PrefixedLevelFName)
4587   Вызывает ULevel::StreamedLevelsOwningWorld.Remove(PIELevelPackage->GetFName())
4590   Объявляет — ULevel* EditorLevel = EditorLevelWorld->PersistentLevel;
4591   Объявляет — ULevel* PIELevel = PIELevelWorld->PersistentLevel;
4594   Записывает в PIELevel->bAlreadyMovedActors значение EditorLevel->bAlreadyMovedActors
4595   Записывает в PIELevel->bHasRerunConstructionScripts значение EditorLevel->bHasRerunConstructionScripts
4600   Если (PIELevel->Model != NULL && PIELevel->Model == EditorLevel->Model && PIELevel->ModelComponents.Num() == EditorLevel->ModelComponents.Num() )
4604     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_World_DuplicateWorldForPIE_UpdateModelComponents)
4606     Вызывает PIELevel->Model->ClearLocalMaterialIndexBuffersData()
4607     Цикл — for (int32 ComponentIndex = 0; ComponentIndex < PIELevel->ModelComponents.Num(); ++ComponentIndex)
4609       Объявляет — UModelComponent* SrcComponent = EditorLevel->ModelComponents[ComponentIndex];
4610       Объявляет — UModelComponent* DestComponent = PIELevel->ModelComponents[ComponentIndex];
4611       Вызывает DestComponent->CopyElementsFrom(SrcComponent)
4617   Если (EditorLevel->OwningWorld->WorldComposition && EditorLevel->bIsVisible)
4619     Объявляет — FIntVector LevelOffset = FIntVector::ZeroValue - EditorLevel->OwningWorld->WorldComposition->GetLevelOffset(EditorLevel);
4620     Вызывает PIELevel->ApplyWorldOffset(FVector(LevelOffset), false)
4624   Вызывает PIELevelWorld->ClearFlags(RF_Standalone)
4625   Вызывает EditorLevelWorld->TransferBlueprintDebugReferences(PIELevelWorld)
4627   Вызывает UE_LOGF(LogWorld, Verbose, "PIE: Copying PIE streaming level from %ls to %ls. OwningWorld: %ls", *EditorLevelWorld->GetPathName(), *PIELevelWorld->GetPathName(), OwningWorld ? *OwningWorld->GetPathName() : TEXT("<null>"))
4632   Возвращает PIELevelWorld
4633   Ветка препроцессора — #else
4634     Возвращает nullptr
```

<a id="sym-1360860"></a>

## FStreamingLevelsToConsider::Add_Internal

Source/Runtime/Engine/Private/World.cpp, строка 4638 · function

```
void FStreamingLevelsToConsider::Add_Internal(ULevelStreaming * StreamingLevel,bool bGuaranteedNotInContainer)
```

AST · строки 4638–4676

```
4640 Если (StreamingLevel)
4642   Вызывает SCOPE_CYCLE_COUNTER(STAT_ManageLevelsToConsider)
4643   Если (AreStreamingLevelsBeingConsidered())
4647     Объявляет — EProcessReason& ProcessReason = LevelsToProcess.FindOrAdd(ObjectPtrWrap(StreamingLevel));
4648     Записывает в ProcessReason значение EProcessReason::Add
4650   Иначе
4652     Если (bGuaranteedNotInContainer || !StreamingLevels.Contains(StreamingLevel))
4654       Объявляет — auto PrioritySort = [](ULevelStreaming* LambdaStreamingLevel, ULevelStreaming* OtherStreamingLevel) { if (LambdaStreamingLevel && OtherStreamingLevel) { const int32 Priority = LambdaStreamingLevel->GetPriority(); const int32 OtherPriority = OtherStreamingLevel->GetPriority(); if (Priority == OtherPriority) { return ((UPTRINT)LambdaStreamingLevel < (UPTRINT)OtherStreamingLevel); } return (Priority < OtherPriority); } return (LambdaStreamingLevel != nullptr); };
4672       Вызывает StreamingLevels.Insert(StreamingLevel, Algo::LowerBound(StreamingLevels, StreamingLevel, PrioritySort))
```

<a id="sym-1360861"></a>

## FStreamingLevelsToConsider::Add_Internal::__anonfd40e3801002

Source/Runtime/Engine/Private/World.cpp, строка 4655 · function

```
FStreamingLevelsToConsider::Add_Internal::__anonfd40e3801002(ULevelStreaming* LambdaStreamingLevel, ULevelStreaming* OtherStreamingLevel)
```

Лямбда AST · строки 4655–4670

```
4654 Захват лямбды — []
4656 Если (LambdaStreamingLevel && OtherStreamingLevel)
4658   Объявляет — const int32 Priority = LambdaStreamingLevel->GetPriority();
4659   Объявляет — const int32 OtherPriority = OtherStreamingLevel->GetPriority();
4661   Если (Priority == OtherPriority)
4663     Возвращает ((UPTRINT)LambdaStreamingLevel < (UPTRINT)OtherStreamingLevel)
4666   Возвращает (Priority < OtherPriority)
4669 Возвращает (LambdaStreamingLevel != nullptr)
```

<a id="sym-1360862"></a>

## FStreamingLevelsToConsider::Remove

Source/Runtime/Engine/Private/World.cpp, строка 4678 · function

```
bool FStreamingLevelsToConsider::Remove(ULevelStreaming * StreamingLevel)
```

AST · строки 4678–4701

```
4680 Объявляет — bool bRemoved = false;
4681 Если (StreamingLevel)
4683   Вызывает SCOPE_CYCLE_COUNTER(STAT_ManageLevelsToConsider)
4684   Если (AreStreamingLevelsBeingConsidered())
4686     Объявляет — int32 Index;
4687     Если (StreamingLevels.Find(StreamingLevel, Index))
4690       Записывает в StreamingLevels[Index] значение nullptr
4691       Записывает в bRemoved значение true
4693     Обновляет bRemoved операцией |= с (LevelsToProcess.Remove(ObjectPtrWrap(StreamingLevel)) > 0)
4695   Иначе
4697     Записывает в bRemoved значение (StreamingLevels.Remove(ObjectPtrWrap(StreamingLevel)) > 0)
4700 Возвращает bRemoved
```

<a id="sym-1360863"></a>

## FStreamingLevelsToConsider::RemoveAt

Source/Runtime/Engine/Private/World.cpp, строка 4703 · function

```
void FStreamingLevelsToConsider::RemoveAt(const int32 Index)
```

AST · строки 4703–4719

```
4705 Если (AreStreamingLevelsBeingConsidered())
4707   Если (ULevelStreaming* StreamingLevel = StreamingLevels[Index])
4709     Вызывает LevelsToProcess.Remove(ObjectPtrWrap(StreamingLevel))
4712     Записывает в StreamingLevels[Index] значение nullptr
4715 Иначе
4717   Вызывает StreamingLevels.RemoveAt(Index, EAllowShrinking::No)
```

<a id="sym-1360864"></a>

## FStreamingLevelsToConsider::Reevaluate

Source/Runtime/Engine/Private/World.cpp, строка 4721 · function

```
void FStreamingLevelsToConsider::Reevaluate(ULevelStreaming * StreamingLevel)
```

AST · строки 4721–4744

```
4723 Если (StreamingLevel)
4725   Если (AreStreamingLevelsBeingConsidered())
4729     Если (!LevelsToProcess.Contains(ObjectPtrWrap(StreamingLevel)))
4731       Вызывает LevelsToProcess.Add(ObjectPtrWrap(StreamingLevel), EProcessReason::Reevaluate)
4734   Иначе
4738     Если (Remove(StreamingLevel))
4740       Вызывает Add_Internal(StreamingLevel, true)
```

<a id="sym-1360865"></a>

## FStreamingLevelsToConsider::Contains

Source/Runtime/Engine/Private/World.cpp, строка 4746 · function

```
bool FStreamingLevelsToConsider::Contains(ULevelStreaming * StreamingLevel) const
```

AST · строки 4746–4749

```
4748 Возвращает (StreamingLevel && (StreamingLevels.Contains(ObjectPtrWrap(StreamingLevel)) || LevelsToProcess.Contains(ObjectPtrWrap(StreamingLevel))))
```

<a id="sym-1360866"></a>

## FStreamingLevelsToConsider::Reset

Source/Runtime/Engine/Private/World.cpp, строка 4751 · function

```
void FStreamingLevelsToConsider::Reset()
```

AST · строки 4751–4763

```
4753 Если (AreStreamingLevelsBeingConsidered())
4756   Вызывает FMemory::Memzero(StreamingLevels.GetData(), StreamingLevels.Num() * sizeof(ULevelStreaming*))
4758 Иначе
4760   Вызывает StreamingLevels.Reset()
4762 Вызывает LevelsToProcess.Reset()
```

<a id="sym-1360867"></a>

## FStreamingLevelsToConsider::BeginConsideration

Source/Runtime/Engine/Private/World.cpp, строка 4765 · function

```
void FStreamingLevelsToConsider::BeginConsideration()
```

AST · строки 4765–4768

```
4767 Операция — StreamingLevelsBeingConsidered++
```

<a id="sym-1360868"></a>

## FStreamingLevelsToConsider::EndConsideration

Source/Runtime/Engine/Private/World.cpp, строка 4770 · function

```
void FStreamingLevelsToConsider::EndConsideration()
```

AST · строки 4770–4800

```
4772 Операция — StreamingLevelsBeingConsidered--
4774 Если (!AreStreamingLevelsBeingConsidered())
4776   Если (LevelsToProcess.Num() > 0)
4780     Объявляет — auto LevelsToProcessCopy = MoveTemp(LevelsToProcess);
4781     Перебор — for (const auto& LevelToProcessPair : LevelsToProcessCopy)
4783       Если (ULevelStreaming* StreamingLevel = LevelToProcessPair.Key)
4786         Объявляет — const bool bIsBeingConsidered = Remove(StreamingLevel);
4789         Если (bIsBeingConsidered || LevelToProcessPair.Value == EProcessReason::Add)
4791           Вызывает Add_Internal(StreamingLevel, true)
4798   Вызывает StreamingLevels.Remove(nullptr)
```

<a id="sym-1360869"></a>

## FStreamingLevelsToConsider::AddReferencedObjects

Source/Runtime/Engine/Private/World.cpp, строка 4802 · function

```
void FStreamingLevelsToConsider::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 4802–4811

```
4804 Перебор — for (auto& LevelToProcessPair : LevelsToProcess)
4806   Если (auto& StreamingLevel = LevelToProcessPair.Key)
4808     Вызывает Collector.AddReferencedObject(StreamingLevel, InThis)
```

<a id="sym-1360870"></a>

## UWorld::BlockTillLevelStreamingCompleted

Source/Runtime/Engine/Private/World.cpp, строка 4813 · function

```
void UWorld::BlockTillLevelStreamingCompleted()
```

AST · строки 4813–4860

```
4815 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorld::BlockTillLevelStreamingCompleted)
4817 Объявляет — const double StartTime = FPlatformTime::Seconds();
4818 Объявляет — TScopeCounter<uint32> IsInBlockTillLevelStreamingCompletedCounter(IsInBlockTillLevelStreamingCompleted);
4820 Если (IsInBlockTillLevelStreamingCompleted == 1)
4822   Операция — ++BlockTillLevelStreamingCompletedEpoch
4825 Объявляет — bool bIsStreamingPaused = false;
4828 Объявляет — int32 WorkToDo = 2;
4829 Тело цикла — do
4832   Вызывает InternalUpdateStreamingState()
4835   Вызывает UpdateLevelStreaming()
4838   Если (IsVisibilityRequestPending() || HasAsyncLevelRequests())
4840     Записывает в WorkToDo значение 2
4842     Если (!bIsStreamingPaused && GEngine->GameViewport && GEngine->BeginStreamingPauseDelegate && GEngine->BeginStreamingPauseDelegate->IsBound())
4844       Вызывает GEngine->BeginStreamingPauseDelegate->Execute(GEngine->GameViewport->Viewport)
4845       Записывает в bIsStreamingPaused значение true
4850   Вызывает FlushLevelStreaming(EFlushLevelStreamingType::Full)
4829 Условие продолжения — (--WorkToDo > 0)
4853 Если (bIsStreamingPaused && GEngine->EndStreamingPauseDelegate && GEngine->EndStreamingPauseDelegate->IsBound())
4855   Вызывает GEngine->EndStreamingPauseDelegate->Execute()
4858 Объявляет — const double ElapsedTime = FPlatformTime::Seconds() - StartTime;
4859 Вызывает UE_LOGF(LogWorld, Verbose, "BlockTillLevelStreamingCompleted took %ls seconds (MatchStarted %d)", *FText::AsNumber(ElapsedTime).ToString(), bMatchStarted)
```

<a id="sym-1360871"></a>

## UWorld::InternalUpdateStreamingState

Source/Runtime/Engine/Private/World.cpp, строка 4862 · function

```
void UWorld::InternalUpdateStreamingState()
```

AST с фрагментами · строки 4862–4897

```
4864 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(UpdateStreamingState)
4865 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateStreamingState)
4870 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE && UE_AUTORTFM
4872   Если (HasBegunPlay())
4874     Объявляет — static FName TransactionalWorkName("UWorld::InternalUpdateStreamingState");
4875     Вызывает UE::RemoteExecutor::ExecuteTransactional(TransactionalWorkName,[this]() { ProcessLevelStreamingVolumes(); })
4880   Фрагмент с неоднозначным синтаксисом — else
4883 Вызывает ProcessLevelStreamingVolumes()
4887 Если (WorldComposition)
4889   Вызывает WorldComposition->UpdateStreamingState()
4893 Вызывает SubsystemCollection.ForEachSubsystemWithInterface<UStreamingWorldSubsystemInterface>([](UWorldSubsystem* WorldSubsystem) { CastChecked<IStreamingWorldSubsystemInterface>(WorldSubsystem)->OnUpdateStreamingState(); })
```

<a id="sym-1360872"></a>

## UWorld::InternalUpdateStreamingState::__anonfd40e3801102

Source/Runtime/Engine/Private/World.cpp, строка 4876 · function

```
UWorld::InternalUpdateStreamingState::__anonfd40e3801102()
```

Лямбда AST · строки 4876–4878

```
4875 Захват лямбды — [this]
4877 Вызывает ProcessLevelStreamingVolumes()
```

<a id="sym-1360873"></a>

## UWorld::InternalUpdateStreamingState::__anonfd40e3801202

Source/Runtime/Engine/Private/World.cpp, строка 4894 · function

```
UWorld::InternalUpdateStreamingState::__anonfd40e3801202(UWorldSubsystem* WorldSubsystem)
```

Лямбда AST · строки 4894–4896

```
4893 Захват лямбды — []
4895 Вызывает CastChecked<IStreamingWorldSubsystemInterface>(WorldSubsystem)->OnUpdateStreamingState()
```

<a id="sym-1360874"></a>

## UWorld::InternalGetStateStream

Source/Runtime/Engine/Private/World.cpp, строка 4900 · function

```
void * UWorld::InternalGetStateStream(uint32 Id)
```

AST · строки 4900–4904

```
4902 Вызывает check(StateStreamManager)
4903 Возвращает StateStreamManager->Game_GetStreamPointer(Id)
```

<a id="sym-1360875"></a>

## UWorld::CanAddLoadedLevelToWorld

Source/Runtime/Engine/Private/World.cpp, строка 4907 · function

```
bool UWorld::CanAddLoadedLevelToWorld(ULevel * Level) const
```

AST с фрагментами · строки 4907–4922

```
4909 Вызывает check(!IsLevelMakingVisible(Level))
4912 Если (const IWorldPartitionCell* Cell = Level->GetWorldPartitionRuntimeCell())
4914   Объявляет — const UWorld* OuterWorld = Cell->GetOuterWorld();
4915   Если (UWorldPartition* OuterWorldPartition = OuterWorld ? OuterWorld->GetWorldPartition() : nullptr)
4917     Возвращает OuterWorldPartition->CanAddCellToWorld(Cell)
4921 Возвращает true
```

<a id="sym-1360876"></a>

## UWorld::SpawnAndSetNoPawnPlayerController

Source/Runtime/Engine/Private/World.cpp, строка 4924 · function

```
void UWorld::SpawnAndSetNoPawnPlayerController(UNetConnection * Connection,uint8 NetPlayerIndex,int32 LocalPlayerIdentifier)
```

AST · строки 4924–4944

```
4926 Объявляет — FActorSpawnParameters SpawnInfo;
4927 Обновляет SpawnInfo.ObjectFlags операцией |= с RF_Transient
4928 Записывает в SpawnInfo.bDeferConstruction значение true
4930 Записывает в Connection->PlayerController значение GetWorld()->SpawnActor<APlayerController>(ANoPawnPlayerController::StaticClass(), FVector(), FRotator(), SpawnInfo)
4931 Записывает в Connection->PlayerController->NetPlayerIndex значение NetPlayerIndex
4932 Записывает в Connection->PlayerController->NetConnection значение Connection
4933 Вызывает Connection->PlayerController->FinishSpawning(FTransform())
4935 Вызывает Connection->PlayerController->SetPlayer(Connection)
4936 Вызывает Connection->PlayerController->SetRole(ROLE_Authority)
4937 Вызывает Connection->PlayerController->SetReplicates(true)
4938 Вызывает Connection->PlayerController->SetAutonomousProxy(true)
4939 Вызывает Connection->PlayerController->SetClientHandshakeId(Connection->GetClientHandshakeId())
4940 Вызывает Connection->PlayerController->SetLocalPlayerConnectionIdentifier(LocalPlayerIdentifier)
4942 Записывает в Connection->OwningActor значение Connection->PlayerController
4943 Вызывает Connection->SetClientLoginState(EClientLoginState::ReceivedJoin)
```

<a id="sym-1360877"></a>

## UWorld::SetBegunPlay

Source/Runtime/Engine/Private/World.cpp, строка 4947 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UWorld::SetBegunPlay(bool bHasBegunPlay)
```

AST · строки 4947–4959

```
4949 Если (bBegunPlay == bHasBegunPlay)
4951   Завершает вызов без значения
4954 Записывает в bBegunPlay значение bHasBegunPlay
4955 Если (OnBeginPlay.IsBound())
4957   Вызывает OnBeginPlay.Broadcast(bBegunPlay)
```

<a id="sym-1360878"></a>

## UWorld::GetBegunPlay

Source/Runtime/Engine/Private/World.cpp, строка 4961 · function

```
bool UWorld::GetBegunPlay() const
```

AST · строки 4961–4964

```
4963 Возвращает bBegunPlay
```

<a id="sym-1360879"></a>

## UWorld::HasAsyncLevelRequests

Source/Runtime/Engine/Private/World.cpp, строка 4970 · function

```
bool UWorld::HasAsyncLevelRequests()
```

AST · строки 4970–4988

```
4972 Объявляет — const TArray<TObjectPtr<ULevelStreaming>>& ConsideredStreamingLevels = StreamingLevelsToConsider.GetStreamingLevels();
4973 Если (ConsideredStreamingLevels.IsEmpty())
4975   Возвращает false
4978 Объявляет — UE::Private::World::FStreamingLevelsToConsiderIterationScope Scope(StreamingLevelsToConsider);
4979 Перебор — for (const ULevelStreaming* StreamingLevel : ConsideredStreamingLevels)
4981   Если (!StreamingLevel->GetAsyncRequestIDs().IsEmpty())
4983     Возвращает true
4987 Возвращает false
```

<a id="sym-1360880"></a>

## UWorld::FlushAsyncLevelRequests

Source/Runtime/Engine/Private/World.cpp, строка 4990 · function

```
void UWorld::FlushAsyncLevelRequests()
```

AST · строки 4990–5022

```
4992 Если (bForceFlushAllAsyncLoadsDuringLevelStreaming)
4995   Вызывает FlushAsyncLoading()
4996   Завершает вызов без значения
4999 Объявляет — TArray<int32> LevelStreamingRequestIDs;
5001 Объявляет — const TArray<TObjectPtr<ULevelStreaming>>& ConsideredStreamingLevels = StreamingLevelsToConsider.GetStreamingLevels();
5002 Если (ConsideredStreamingLevels.IsEmpty())
5004   Завершает вызов без значения
5007 Объявляет — UE::Private::World::FStreamingLevelsToConsiderIterationScope Scope(StreamingLevelsToConsider);
5008 Перебор — for (ULevelStreaming* StreamingLevel : ConsideredStreamingLevels)
5010   Объявляет — const TArray<int32>& RequestIDs = StreamingLevel->GetAsyncRequestIDs();
5011   Если (!RequestIDs.IsEmpty())
5013     Вызывает LevelStreamingRequestIDs.Append(RequestIDs)
5018 Если (!LevelStreamingRequestIDs.IsEmpty())
5020   Вызывает FlushAsyncLoading(LevelStreamingRequestIDs)
```

<a id="sym-1360881"></a>

## UWorld::UpdateLevelStreaming

Source/Runtime/Engine/Private/World.cpp, строка 5024 · function

```
void UWorld::UpdateLevelStreaming(const TOptional<const UE::FTimeout> & ExternalTimeout)
```

AST · строки 5024–5200

```
5026 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorld::UpdateLevelStreaming)
5027 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateLevelStreamingTime)
5028 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(UpdateLevelStreaming)
5029 Вызывает LLM_SCOPE(ELLMTag::LoadMapMisc)
5031 Объявляет — static bool bIsReentrant = false;
5032 Вызывает UE_CLOGF(bIsReentrant, LogWorld, Fatal, "Attempted to call UWorld::UpdateLevelStreaming while already inside UWorld::UpdateLevelStreaming.")
5033 Объявляет — TGuardValue<bool> ReentrantGuard(bIsReentrant, true);
5036 Записывает в GAddToWorldTimeCumul значение 0.0
5037 Записывает в GRemoveFromWorldTimeCumul значение 0.0
5040 Если (bIsLevelStreamingFrozen)
5042   Завершает вызов без значения
5045 Вызывает FinishAsyncSendAllEndOfFrameUpdates()
5047 Вызывает GAdaptiveAddToWorld.SetEnabled(GAdaptiveAddToWorldEnabled == 1)
5049 Если ( GAdaptiveAddToWorld.IsEnabled() )
5051   Вызывает GAdaptiveAddToWorld.BeginUpdate()
5055 Объявляет — const int32 NumLevelsPendingPurge = FLevelStreamingGCHelper::GetNumLevelsPendingPurge();
5056 Объявляет — const int32 NumActorsPendingPurge = FLevelStreamingGCHelper::GetNumActorsPendingPurge();
5058 Если (GLevelVisibilityPrioritySort >= 0)
5061   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UpdateLevelVisibilityPriority)
5062   Объявляет — static constexpr int32 MaxPriority = MAX_int32;
5063   Объявляет — int32 Priority = MaxPriority;
5066   Вызывает check(GLevelVisibilityPrioritySort <= 3)
5067   Объявляет — const bool bAlternatePriority = GLevelVisibilityPrioritySort >= 2;
5068   Объявляет — bool bVisibleNext = (GLevelVisibilityPrioritySort == 0 || GLevelVisibilityPrioritySort == 2);
5069   Объявляет — int32 VisibleIndex = 0, InvisibleIndex = 0;
5070   Объявляет — ULevel* NextLevel = nullptr;
5073   Объявляет — auto SetNextLevel = [&]() -> bool { if (bVisibleNext) { if (MakingVisibleLevels.IsValidIndex(VisibleIndex)) { NextLevel = MakingVisibleLevels[VisibleIndex++]; return true; } } else if (MakingInvisibleLevels.IsValidIndex(InvisibleIndex)) { NextLevel = MakingInvisibleLevels[InvisibleIndex++]; return true; } return false; };
5091   Цикл с условием — while (true)
5093     Если (!SetNextLevel())
5096       Записывает в bVisibleNext значение !bVisibleNext
5097       Если (!SetNextLevel())
5099         Выходит из ближайшего цикла или switch — break;
5103     Если (ULevelStreaming* StreamingLevel = ULevelStreaming::FindStreamingLevel(NextLevel))
5105       Вызывает check(StreamingLevelsToConsider.GetStreamingLevels().Contains(StreamingLevel))
5106       Вызывает StreamingLevel->SetPriorityOverride(Priority--)
5109     Если (bAlternatePriority)
5111       Записывает в bVisibleNext значение !bVisibleNext
5117 Объявляет — UE::Private::World::FStreamingLevelsToConsiderIterationScope Scope(StreamingLevelsToConsider);
5118 Объявляет — const int32 NumStreamingLevelsToConsider = StreamingLevelsToConsider.GetStreamingLevels().Num();
5119 Вызывает TRACE_COUNTER_SET(NumStreamingLevelsToConsider, NumStreamingLevelsToConsider)
5120 Вызывает CSV_CUSTOM_STAT(LevelStreamingProfiling, NumStreamingLevelsToConsider, NumStreamingLevelsToConsider, ECsvCustomStatOp::Set)
5121 Цикл — for (int32 Index = NumStreamingLevelsToConsider - 1; Index >= 0; --Index)
5124   Если ((Index & 0x7) == 7)
5126     Вызывает FMoviePlayerProxy::BlockingTick()
5129   Если (ULevelStreaming* StreamingLevel = StreamingLevelsToConsider.GetStreamingLevels()[Index])
5131     Объявляет — bool bUpdateAgain = true;
5132     Объявляет — bool bShouldContinueToConsider = true;
5133     Цикл с условием — while (bUpdateAgain && bShouldContinueToConsider)
5135       Объявляет — bool bRedetermineTarget = false;
5136       Вызывает FStreamingLevelPrivateAccessor::UpdateStreamingState(StreamingLevel, bUpdateAgain, bRedetermineTarget, ExternalTimeout)
5138       Если (bRedetermineTarget)
5140         Записывает в bShouldContinueToConsider значение FStreamingLevelPrivateAccessor::UpdateTargetState(StreamingLevel)
5144     Если (!bShouldContinueToConsider)
5146       Вызывает StreamingLevelsToConsider.RemoveAt(Index)
5149   Иначе
5151     Вызывает StreamingLevelsToConsider.RemoveAt(Index)
5155 Вызывает AllLevelsChangedEvent.Broadcast()
5158 Объявляет — const int32 CurrentNumLevelsPendingPurge = FLevelStreamingGCHelper::GetNumLevelsPendingPurge();
5159 Объявляет — const int32 CurrentNumActorsPendingPurge = FLevelStreamingGCHelper::GetNumActorsPendingPurge();
5160 Объявляет — const bool bShouldPurgeLevels = (GLevelStreamingContinuouslyIncrementalGCWhileLevelsPendingPurge && CurrentNumLevelsPendingPurge >= GLevelStreamingContinuouslyIncrementalGCWhileLevelsPendingPurge) || (GLevelStreamingContinuouslyIncrementalGCWhileActorsPendingPurge && CurrentNumActorsPendingPurge >= GLevelStreamingContinuouslyIncrementalGCWhileActorsPendingPurge);
5166 Объявляет — const bool bShouldDoLowMemoryGC = GIsLowMemory && ( (CurrentNumLevelsPendingPurge >= GLevelStreamingLowMemoryPendingPurgeCount) || (CurrentNumActorsPendingPurge >= GLevelStreamingLowMemoryActorsPendingPurgeCount) );
5172 Если (bShouldDoLowMemoryGC)
5174   Вызывает GEngine->ForceGarbageCollection(false)
5176 Иначе
5176   Если (bShouldPurgeLevels)
5181     Вызывает GEngine->ForceGarbageCollection(false)
5185 Если (GLevelStreamingForceGCAfterLevelStreamedOut != 0)
5187   Если (NumLevelsPendingPurge < FLevelStreamingGCHelper::GetNumLevelsPendingPurge())
5189     Вызывает GEngine->ForceGarbageCollection(true)
5191   Иначе
5191     Если (NumActorsPendingPurge < FLevelStreamingGCHelper::GetNumActorsPendingPurge())
5193       Вызывает GEngine->ForceGarbageCollection(true)
5196 Если ( GAdaptiveAddToWorld.IsEnabled() )
5198   Вызывает GAdaptiveAddToWorld.EndUpdate()
```

<a id="sym-1360882"></a>

## UWorld::UpdateLevelStreaming::__anonfd40e3801302

Source/Runtime/Engine/Private/World.cpp, строка 5074 · function

```
bool UWorld::UpdateLevelStreaming::__anonfd40e3801302()
```

Лямбда AST · строки 5074–5089

```
5073 Захват лямбды — [&]
5075 Если (bVisibleNext)
5077   Если (MakingVisibleLevels.IsValidIndex(VisibleIndex))
5079     Записывает в NextLevel значение MakingVisibleLevels[VisibleIndex++]
5080     Возвращает true
5083 Иначе
5083   Если (MakingInvisibleLevels.IsValidIndex(InvisibleIndex))
5085     Записывает в NextLevel значение MakingInvisibleLevels[InvisibleIndex++]
5086     Возвращает true
5088 Возвращает false
```

<a id="sym-1360883"></a>

## UWorld::SetShouldForceUnloadStreamingLevels

Source/Runtime/Engine/Private/World.cpp, строка 5202 · function

```
void UWorld::SetShouldForceUnloadStreamingLevels(const bool bInShouldForceUnloadStreamingLevels)
```

AST · строки 5202–5212

```
5204 Если (bInShouldForceUnloadStreamingLevels != bShouldForceUnloadStreamingLevels)
5206   Записывает в bShouldForceUnloadStreamingLevels значение bInShouldForceUnloadStreamingLevels
5207   Если (bShouldForceUnloadStreamingLevels)
5209     Вызывает PopulateStreamingLevelsToConsider()
```

<a id="sym-1360884"></a>

## UWorld::SetShouldForceVisibleStreamingLevels

Source/Runtime/Engine/Private/World.cpp, строка 5214 · function

```
void UWorld::SetShouldForceVisibleStreamingLevels(const bool bInShouldForceVisibleStreamingLevels)
```

AST · строки 5214–5224

```
5216 Если (bInShouldForceVisibleStreamingLevels != bShouldForceVisibleStreamingLevels)
5218   Записывает в bShouldForceVisibleStreamingLevels значение bInShouldForceVisibleStreamingLevels
5219   Если (bShouldForceVisibleStreamingLevels)
5221     Вызывает PopulateStreamingLevelsToConsider()
```

<a id="sym-1360885"></a>

## UWorld::AddStreamingLevel

Source/Runtime/Engine/Private/World.cpp, строка 5226 · function

```
void UWorld::AddStreamingLevel(ULevelStreaming * StreamingLevelToAdd)
```

AST · строки 5226–5243

```
5228 Если (StreamingLevelToAdd)
5230   Если (ensure(StreamingLevelToAdd->GetWorld() == this))
5232     Если (ensure(StreamingLevelToAdd->GetLevelStreamingState() == ELevelStreamingState::Removed))
5234       Вызывает StreamingLevels.Add(StreamingLevelToAdd)
5235       Вызывает FStreamingLevelPrivateAccessor::OnLevelAdded(StreamingLevelToAdd)
5236       Если (FStreamingLevelPrivateAccessor::UpdateTargetState(StreamingLevelToAdd))
5238         Вызывает StreamingLevelsToConsider.Add(StreamingLevelToAdd)
```

<a id="sym-1360886"></a>

## UWorld::AddStreamingLevels

Source/Runtime/Engine/Private/World.cpp, строка 5245 · function

```
void UWorld::AddStreamingLevels(TArrayView<ULevelStreaming * const> StreamingLevelsToAdd)
```

AST · строки 5245–5251

```
5247 Перебор — for (ULevelStreaming* StreamingLevelToAdd : StreamingLevelsToAdd)
5249   Вызывает AddStreamingLevel(StreamingLevelToAdd)
```

<a id="sym-1360887"></a>

## UWorld::AddUniqueStreamingLevel

Source/Runtime/Engine/Private/World.cpp, строка 5253 · function

```
void UWorld::AddUniqueStreamingLevel(ULevelStreaming * StreamingLevelToAdd)
```

AST · строки 5253–5259

```
5255 Если (!StreamingLevels.Contains(StreamingLevelToAdd))
5257   Вызывает AddStreamingLevel(StreamingLevelToAdd)
```

<a id="sym-1360888"></a>

## UWorld::AddUniqueStreamingLevels

Source/Runtime/Engine/Private/World.cpp, строка 5261 · function

```
void UWorld::AddUniqueStreamingLevels(TArrayView<ULevelStreaming * const> StreamingLevelsToAdd)
```

AST · строки 5261–5267

```
5263 Перебор — for (ULevelStreaming* StreamingLevelToAdd : StreamingLevelsToAdd)
5265   Вызывает AddUniqueStreamingLevel(StreamingLevelToAdd)
```

<a id="sym-1360889"></a>

## UWorld::SetStreamingLevels

Source/Runtime/Engine/Private/World.cpp, строка 5269 · function

```
void UWorld::SetStreamingLevels(TArrayView<ULevelStreaming * const> InStreamingLevels)
```

AST · строки 5269–5275

```
5271 Вызывает StreamingLevels.Reset(InStreamingLevels.Num())
5272 Вызывает StreamingLevels.Append(InStreamingLevels.GetData(), InStreamingLevels.Num())
5274 Вызывает PopulateStreamingLevelsToConsider()
```

<a id="sym-1360890"></a>

## UWorld::SetStreamingLevels

Source/Runtime/Engine/Private/World.cpp, строка 5277 · function

```
void UWorld::SetStreamingLevels(TArray<ULevelStreaming * > && InStreamingLevels)
```

AST · строки 5277–5282

```
5279 Записывает в StreamingLevels значение MoveTemp(InStreamingLevels)
5281 Вызывает PopulateStreamingLevelsToConsider()
```

<a id="sym-1360891"></a>

## UWorld::RemoveStreamingLevelAt

Source/Runtime/Engine/Private/World.cpp, строка 5284 · function

```
bool UWorld::RemoveStreamingLevelAt(const int32 IndexToRemove)
```

AST · строки 5284–5300

```
5286 Если (IndexToRemove >= 0 && IndexToRemove < StreamingLevels.Num())
5288   Объявляет — ULevelStreaming* StreamingLevel = StreamingLevels[IndexToRemove];
5289   Если (StreamingLevel && StreamingLevel->GetLevelStreamingState() == ELevelStreamingState::Loading)
5291     Операция — --NumStreamingLevelsBeingLoaded
5293   Вызывает StreamingLevels.RemoveAt(IndexToRemove)
5294   Вызывает StreamingLevelsToConsider.Remove(StreamingLevel)
5295   Вызывает FStreamingLevelPrivateAccessor::OnLevelRemoved(StreamingLevel)
5296   Возвращает true
5299 Возвращает false
```

<a id="sym-1360892"></a>

## UWorld::RemoveStreamingLevel

Source/Runtime/Engine/Private/World.cpp, строка 5302 · function

```
bool UWorld::RemoveStreamingLevel(ULevelStreaming * StreamingLevelToRemove)
```

AST · строки 5302–5306

```
5304 Объявляет — const int32 Index = StreamingLevels.Find(StreamingLevelToRemove);
5305 Возвращает RemoveStreamingLevelAt(Index)
```

<a id="sym-1360893"></a>

## UWorld::RemoveStreamingLevels

Source/Runtime/Engine/Private/World.cpp, строка 5308 · function

```
int32 UWorld::RemoveStreamingLevels(TArrayView<ULevelStreaming * const> StreamingLevelsToRemove)
```

AST · строки 5308–5320

```
5310 Объявляет — int32 RemovedLevels = 0;
5311 Перебор — for (ULevelStreaming* StreamingLevelToRemove : StreamingLevelsToRemove)
5313   Если (RemoveStreamingLevel(StreamingLevelToRemove))
5315     Операция — ++RemovedLevels
5319 Возвращает RemovedLevels
```

<a id="sym-1360894"></a>

## UWorld::ClearStreamingLevels

Source/Runtime/Engine/Private/World.cpp, строка 5322 · function

```
void UWorld::ClearStreamingLevels()
```

AST · строки 5322–5327

```
5324 Вызывает StreamingLevels.Reset()
5325 Вызывает StreamingLevelsToConsider.Reset()
5326 Записывает в NumStreamingLevelsBeingLoaded значение 0
```

<a id="sym-1360895"></a>

## UWorld::PopulateStreamingLevelsToConsider

Source/Runtime/Engine/Private/World.cpp, строка 5329 · function

```
void UWorld::PopulateStreamingLevelsToConsider()
```

AST · строки 5329–5350

```
5331 Записывает в NumStreamingLevelsBeingLoaded значение 0
5332 Вызывает StreamingLevelsToConsider.Reset()
5333 Перебор — for (ULevelStreaming* StreamingLevel : StreamingLevels)
5336   Если (StreamingLevel->GetLevelStreamingState() == ELevelStreamingState::Removed)
5338     Вызывает FStreamingLevelPrivateAccessor::OnLevelAdded(StreamingLevel)
5340   Иначе
5340     Если (StreamingLevel->GetLevelStreamingState() == ELevelStreamingState::Loading)
5342       Операция — ++NumStreamingLevelsBeingLoaded
5345   Если (FStreamingLevelPrivateAccessor::UpdateTargetState(StreamingLevel))
5347     Вызывает StreamingLevelsToConsider.Add(StreamingLevel)
```

<a id="sym-1360896"></a>

## UWorld::UpdateStreamingLevelShouldBeConsidered

Source/Runtime/Engine/Private/World.cpp, строка 5352 · function

```
void UWorld::UpdateStreamingLevelShouldBeConsidered(ULevelStreaming * StreamingLevelToConsider)
```

AST · строки 5352–5361

```
5354 Если (StreamingLevelToConsider && ensure(StreamingLevelToConsider->GetWorld() == this) && StreamingLevelToConsider->GetLevelStreamingState() != ELevelStreamingState::Removed)
5356   Если (FStreamingLevelPrivateAccessor::UpdateTargetState(StreamingLevelToConsider))
5358     Вызывает StreamingLevelsToConsider.Add(StreamingLevelToConsider)
```

<a id="sym-1360897"></a>

## UWorld::UpdateStreamingLevelPriority

Source/Runtime/Engine/Private/World.cpp, строка 5363 · function

```
void UWorld::UpdateStreamingLevelPriority(ULevelStreaming * StreamingLevel)
```

AST · строки 5363–5369

```
5365 Если (StreamingLevel)
5367   Вызывает StreamingLevelsToConsider.Reevaluate(StreamingLevel)
```

<a id="sym-1360898"></a>

## UWorld::FlushLevelStreaming

Source/Runtime/Engine/Private/World.cpp, строка 5371 · function

```
void UWorld::FlushLevelStreaming(EFlushLevelStreamingType FlushType)
```

AST · строки 5371–5446

```
5373 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorld::FlushLevelStreaming)
5375 Если (FlushType == FlushLevelStreamingType || FlushLevelStreamingType == EFlushLevelStreamingType::Full || FlushType == EFlushLevelStreamingType::None)
5381   Завершает вызов без значения
5383 Иначе
5383   Если (FlushType == EFlushLevelStreamingType::Full && FlushLevelStreamingType == EFlushLevelStreamingType::Visibility)
5387     Записывает в FlushLevelStreamingType значение EFlushLevelStreamingType::Full
5388     Завершает вызов без значения
5391 Объявляет — AWorldSettings* WorldSettings = GetWorldSettings();
5393 Объявляет — TGuardValue<EFlushLevelStreamingType> FlushingLevelStreamingGuard(FlushLevelStreamingType, FlushType);
5395 Если (FlushLevelStreamingType == EFlushLevelStreamingType::Full)
5398   Вызывает UpdateLevelStreaming()
5401 Объявляет — auto TickLevelStreaming = [this]() { // Only flush async loading if we're performing a full flush. if (FlushLevelStreamingType == EFlushLevelStreamingType::Full) { // Make sure all outstanding loads are taken care of, other than ones associated with the excluded type FlushAsyncLevelRequests(); } // Kick off making levels visible if loading finished by flushing. UpdateLevelStreaming(); };
5414 Вызывает TickLevelStreaming()
5417 Объявляет — bool bLevelsPendingVisibility = IsVisibilityRequestPending();
5418 Цикл с условием — while( bLevelsPendingVisibility )
5420   Объявляет — const EFlushLevelStreamingType LastStreamingType = FlushLevelStreamingType;
5423   Вызывает TickLevelStreaming()
5427   Записывает в bLevelsPendingVisibility значение ((LastStreamingType != FlushLevelStreamingType) || IsVisibilityRequestPending())
5431 Вызывает SubsystemCollection.ForEachSubsystemWithInterface<UStreamingWorldSubsystemInterface>([](UWorldSubsystem* WorldSubsystem) { CastChecked<IStreamingWorldSubsystemInterface>(WorldSubsystem)->OnFlushStreaming(); })
5436 Вызывает check(!IsVisibilityRequestPending())
5439 Вызывает EnsureCollisionTreeIsBuilt()
5442 Если (FlushLevelStreamingType == EFlushLevelStreamingType::Full)
5444   Записывает в bRequestedBlockOnAsyncLoading значение false
```

<a id="sym-1360899"></a>

## UWorld::FlushLevelStreaming::__anonfd40e3801402

Source/Runtime/Engine/Private/World.cpp, строка 5402 · function

```
UWorld::FlushLevelStreaming::__anonfd40e3801402()
```

Лямбда AST · строки 5402–5412

```
5401 Захват лямбды — [this]
5404 Если (FlushLevelStreamingType == EFlushLevelStreamingType::Full)
5407   Вызывает FlushAsyncLevelRequests()
5411 Вызывает UpdateLevelStreaming()
```

<a id="sym-1360900"></a>

## UWorld::FlushLevelStreaming::__anonfd40e3801502

Source/Runtime/Engine/Private/World.cpp, строка 5432 · function

```
UWorld::FlushLevelStreaming::__anonfd40e3801502(UWorldSubsystem* WorldSubsystem)
```

Лямбда AST · строки 5432–5434

```
5431 Захват лямбды — []
5433 Вызывает CastChecked<IStreamingWorldSubsystemInterface>(WorldSubsystem)->OnFlushStreaming()
```

<a id="sym-1360901"></a>

## ForceBuildStreamingData

Source/Runtime/Engine/Private/World.cpp, строка 5451 · function

```
void ForceBuildStreamingData()
```

AST · строки 5451–5461

```
5453 Цикл — for (TObjectIterator<UWorld> ObjIt; ObjIt; ++ObjIt)
5455   Объявляет — UWorld* WorldComp = *ObjIt;
5456   Если (WorldComp && WorldComp->PersistentLevel && WorldComp->PersistentLevel->OwningWorld == WorldComp)
5458     Вызывает ULevel::BuildStreamingData(WorldComp)
```

<a id="sym-1360902"></a>

## UWorld::TriggerStreamingDataRebuild

Source/Runtime/Engine/Private/World.cpp, строка 5470 · function

```
void UWorld::TriggerStreamingDataRebuild()
```

AST · строки 5470–5474

```
5472 Записывает в bStreamingDataDirty значение true
5473 Записывает в BuildStreamingDataTimer значение FPlatformTime::Seconds() + 5.0
```

<a id="sym-1360903"></a>

## UWorld::ConditionallyBuildStreamingData

Source/Runtime/Engine/Private/World.cpp, строка 5477 · function

```
void UWorld::ConditionallyBuildStreamingData()
```

AST · строки 5477–5484

```
5479 Если ( bStreamingDataDirty && FPlatformTime::Seconds() > BuildStreamingDataTimer )
5481   Записывает в bStreamingDataDirty значение false
5482   Вызывает ULevel::BuildStreamingData( this )
```

<a id="sym-1360904"></a>

## UWorld::IsVisibilityRequestPending

Source/Runtime/Engine/Private/World.cpp, строка 5486 · function

```
bool UWorld::IsVisibilityRequestPending() const
```

AST · строки 5486–5489

```
5488 Возвращает HasAnyLevelMakingVisible() || HasAnyLevelMakingInvisible()
```

<a id="sym-1360905"></a>

## UWorld::AreAlwaysLoadedLevelsLoaded

Source/Runtime/Engine/Private/World.cpp, строка 5491 · function

```
bool UWorld::AreAlwaysLoadedLevelsLoaded() const
```

AST · строки 5491–5510

```
5493 Перебор — for (ULevelStreaming* LevelStreaming : StreamingLevels)
5496   Если (LevelStreaming && LevelStreaming->ShouldBeAlwaysLoaded() && LevelStreaming->GetLevelStreamingState() != ELevelStreamingState::FailedToLoad)
5498     Объявляет — const ULevel* LoadedLevel = LevelStreaming->GetLoadedLevel();
5500     Если (LevelStreaming->HasLoadRequestPending() || !LoadedLevel || LoadedLevel->bIsVisible != LevelStreaming->ShouldBeVisible())
5504       Возвращает false
5509 Возвращает true
```

<a id="sym-1360906"></a>

## UWorld::AsyncLoadAlwaysLoadedLevelsForSeamlessTravel

Source/Runtime/Engine/Private/World.cpp, строка 5512 · function

```
void UWorld::AsyncLoadAlwaysLoadedLevelsForSeamlessTravel()
```

AST · строки 5512–5531

```
5516 Вызывает ConditionallyCreateDefaultLevelCollections()
5518 Перебор — for (ULevelStreaming* LevelStreaming : StreamingLevels)
5521   Если (LevelStreaming && LevelStreaming->ShouldBeAlwaysLoaded())
5523     Объявляет — const ULevel* LoadedLevel = LevelStreaming->GetLoadedLevel();
5525     Если (LevelStreaming->HasLoadRequestPending() || !LoadedLevel)
5527       Вызывает FStreamingLevelPrivateAccessor::RequestLevel(LevelStreaming, this, true, ULevelStreaming::NeverBlock)
```

<a id="sym-1360907"></a>

## UWorld::AllowLevelLoadRequests

Source/Runtime/Engine/Private/World.cpp, строка 5533 · function

```
bool UWorld::AllowLevelLoadRequests() const
```

AST · строки 5533–5562

```
5536 Если (IsGameWorld() && FlushLevelStreamingType != EFlushLevelStreamingType::Full)
5538   Объявляет — const bool bAreLevelsPendingPurge = GLevelStreamingForceGCAfterLevelStreamedOut != 0 && FLevelStreamingGCHelper::GetNumLevelsPendingPurge() > 0;
5546   Объявляет — const bool bWorldIsRendering = GetGameViewport() != nullptr && !GetGameViewport()->bDisableWorldRendering;
5547   Объявляет — const bool bIsPlaying = bWorldIsRendering && GetTimeSeconds() > 1.f;
5548   Объявляет — const bool bIsPlayingWhileLoading = IsAsyncLoading() && bIsPlaying;
5549   Если (bAreLevelsPendingPurge || FlushLevelStreamingType == EFlushLevelStreamingType::Visibility || (bIsPlayingWhileLoading && !GLevelStreamingAllowLevelRequestsWhileAsyncLoadingInMatch))
5551     Возвращает false
5555   Если (bIsPlaying && GLevelStreamingMaxLevelRequestsAtOnceWhileInMatch > 0 && NumStreamingLevelsBeingLoaded >= GLevelStreamingMaxLevelRequestsAtOnceWhileInMatch)
5557     Возвращает false
5561 Возвращает true
```

<a id="sym-1360908"></a>

## UWorld::HandleTimelineScrubbed

Source/Runtime/Engine/Private/World.cpp, строка 5564 · function

```
void UWorld::HandleTimelineScrubbed()
```

AST · строки 5564–5593

```
5568 Если (AWorldSettings* WorldSettings = GetWorldSettings())
5570   Объявляет — TArray<UFXSystemComponent*> FXSystemComponents;
5571   Вызывает WorldSettings->GetComponents(FXSystemComponents)
5572   Перебор — for (UFXSystemComponent* FXSystemComponent : FXSystemComponents)
5574     Вызывает FXSystemComponent->DeactivateImmediate()
5579 Если (GameState && !IsValid(GameState))
5581   Записывает в GameState значение nullptr
5585 Перебор — for (FLevelCollection& Collection : LevelCollections)
5587   Объявляет — const AGameStateBase* CollectionGameState = Collection.GetGameState();
5588   Если (CollectionGameState && !IsValid(CollectionGameState))
5590     Вызывает Collection.SetGameState(nullptr)
```

<a id="sym-1360909"></a>

## UWorld::HandleDemoScrubCommand

Source/Runtime/Engine/Private/World.cpp, строка 5595 · function

```
bool UWorld::HandleDemoScrubCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 5595–5613

```
5597 Объявляет — FString TimeString;
5598 Если (!FParse::Token(Cmd, TimeString, 0))
5600   Вызывает Ar.Log(TEXT("You must specify a time"))
5602 Иначе
5602   Если (DemoNetDriver != nullptr && DemoNetDriver->GetReplayStreamer().IsValid() && DemoNetDriver->ServerConnection != nullptr && DemoNetDriver->ServerConnection->OwningActor != nullptr)
5604     Объявляет — APlayerController* PlayerController = Cast<APlayerController>(DemoNetDriver->ServerConnection->OwningActor);
5605     Если (PlayerController != nullptr)
5607       Вызывает GetWorldSettings()->SetPauserPlayerState(PlayerController->PlayerState)
5608       Объявляет — const float Time = FCString::Atof(*TimeString);
5609       Вызывает DemoNetDriver->GotoTimeInSeconds(Time)
5612 Возвращает true
```

<a id="sym-1360910"></a>

## UWorld::HandleDemoPauseCommand

Source/Runtime/Engine/Private/World.cpp, строка 5615 · function

```
bool UWorld::HandleDemoPauseCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 5615–5638

```
5617 Объявляет — FString TimeString;
5619 Объявляет — AWorldSettings* WorldSettings = GetWorldSettings();
5620 Вызывает check(WorldSettings != nullptr)
5622 Если (WorldSettings->GetPauserPlayerState() == nullptr)
5624   Если (DemoNetDriver != nullptr && DemoNetDriver->ServerConnection != nullptr && DemoNetDriver->ServerConnection->OwningActor != nullptr)
5626     Объявляет — APlayerController* PlayerController = Cast<APlayerController>(DemoNetDriver->ServerConnection->OwningActor);
5627     Если (PlayerController != nullptr)
5629       Вызывает WorldSettings->SetPauserPlayerState(PlayerController->PlayerState)
5633 Иначе
5635   Вызывает WorldSettings->SetPauserPlayerState(nullptr)
5637 Возвращает true
```

<a id="sym-1360911"></a>

## UWorld::HandleDemoSpeedCommand

Source/Runtime/Engine/Private/World.cpp, строка 5640 · function

```
bool UWorld::HandleDemoSpeedCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 5640–5658

```
5642 Объявляет — FString TimeString;
5644 Объявляет — AWorldSettings* WorldSettings = GetWorldSettings();
5645 Вызывает check(WorldSettings != nullptr)
5647 Объявляет — FString SpeedString;
5648 Если (!FParse::Token(Cmd, SpeedString, 0))
5650   Вызывает Ar.Log(TEXT("You must specify a speed in the form of a float"))
5652 Иначе
5654   Объявляет — const float Speed = FCString::Atof(*SpeedString);
5655   Записывает в WorldSettings->DemoPlayTimeDilation значение Speed
5657 Возвращает true
```

<a id="sym-1360912"></a>

## UWorld::HandleDemoCheckpointCommand

Source/Runtime/Engine/Private/World.cpp, строка 5660 · function

```
bool UWorld::HandleDemoCheckpointCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 5660–5675

```
5662 Объявляет — const UGameInstance* GameInst = GetGameInstance();
5663 Объявляет — UReplaySubsystem* ReplaySubsystem = GameInst ? GameInst->GetSubsystem<UReplaySubsystem>() : nullptr;
5665 Если (ReplaySubsystem)
5667   Вызывает ReplaySubsystem->RequestCheckpoint()
5669 Иначе
5671   Вызывает Ar.Log(TEXT("Unable to get the replay subsystem."))
5674 Возвращает true
```

<a id="sym-1360913"></a>

## UWorld::Exec

Source/Runtime/Engine/Private/World.cpp, строка 5677 · function

```
bool UWorld::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST с фрагментами · строки 5677–5735

```
5679 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
5680   Если ( FParse::Command( &Cmd, TEXT("TRACETAG") ) )
5682     Возвращает HandleTraceTagCommand( Cmd, Ar )
5684   Иначе
5684     Если ( FParse::Command( &Cmd, TEXT("TRACETAGALL")))
5686       Записывает в bDebugDrawAllTraceTags значение !bDebugDrawAllTraceTags
5687       Возвращает true
5689   Фрагмент с неоднозначным синтаксисом — else
5691 Если ( FParse::Command( &Cmd, TEXT("FLUSHPERSISTENTDEBUGLINES") ) )
5693   Возвращает HandleFlushPersistentDebugLinesCommand( Cmd, Ar )
5695 Иначе
5695   Если (FParse::Command(&Cmd, TEXT("LOGACTORCOUNTS")))
5697     Возвращает HandleLogActorCountsCommand( Cmd, Ar, InWorld )
5699   Иначе
5699     Если (FParse::Command(&Cmd, TEXT("DEMOREC")))
5701       Возвращает HandleDemoRecordCommand( Cmd, Ar, InWorld )
5703     Иначе
5703       Если ( FParse::Command( &Cmd, TEXT("DEMOPLAY") ) )
5705         Возвращает HandleDemoPlayCommand( Cmd, Ar, InWorld )
5707       Иначе
5707         Если ( FParse::Command( &Cmd, TEXT("DEMOSTOP") ) )
5709           Возвращает HandleDemoStopCommand( Cmd, Ar, InWorld )
5711         Иначе
5711           Если (FParse::Command(&Cmd, TEXT("DEMOSCRUB")))
5713             Возвращает HandleDemoScrubCommand(Cmd, Ar, InWorld)
5715           Иначе
5715             Если (FParse::Command(&Cmd, TEXT("DEMOPAUSE")))
5717               Возвращает HandleDemoPauseCommand(Cmd, Ar, InWorld)
5719             Иначе
5719               Если (FParse::Command(&Cmd, TEXT("DEMOSPEED")))
5721                 Возвращает HandleDemoSpeedCommand(Cmd, Ar, InWorld)
5723               Иначе
5723                 Если (FParse::Command(&Cmd, TEXT("DEMOCHECKPOINT")))
5725                   Возвращает HandleDemoCheckpointCommand(Cmd, Ar, InWorld)
5727                 Иначе
5727                   Если (FPhysicsInterface::ExecPhysCommands( Cmd, &Ar, InWorld ) )
5729                     Возвращает HandleLogActorCountsCommand( Cmd, Ar, InWorld )
5731                   Иначе
5733                     Возвращает 0
```

<a id="sym-1360914"></a>

## UWorld::HandleTraceTagCommand

Source/Runtime/Engine/Private/World.cpp, строка 5737 · function

```
bool UWorld::HandleTraceTagCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 5737–5745

```
5739 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
5740   Объявляет — FString TagStr;
5741   Вызывает FParse::Token(Cmd, TagStr, 0)
5742   Записывает в DebugDrawTraceTag значение FName(*TagStr)
5744 Возвращает true
```

<a id="sym-1360915"></a>

## UWorld::HandleFlushPersistentDebugLinesCommand

Source/Runtime/Engine/Private/World.cpp, строка 5747 · function

```
bool UWorld::HandleFlushPersistentDebugLinesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 5747–5752

```
5749 Вызывает GetLineBatcher(ELineBatcherType::WorldPersistent)->Flush()
5750 Вызывает GetLineBatcher(ELineBatcherType::ForegroundPersistent)->Flush()
5751 Возвращает true
```

<a id="sym-1360916"></a>

## UWorld::HandleLogActorCountsCommand

Source/Runtime/Engine/Private/World.cpp, строка 5754 · function

```
bool UWorld::HandleLogActorCountsCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 5754–5758

```
5756 Вызывает Ar.Logf(TEXT("Num Actors: %i"), InWorld->GetActorCount())
5757 Возвращает true
```

<a id="sym-1360917"></a>

## UWorld::HandleDemoRecordCommand

Source/Runtime/Engine/Private/World.cpp, строка 5760 · function

```
bool UWorld::HandleDemoRecordCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 5760–5783

```
5762 Если (InWorld != nullptr && InWorld->GetGameInstance() != nullptr)
5764   Объявляет — FString DemoName;
5766   Вызывает FParse::Token( Cmd, DemoName, 0 )
5769   Объявляет — TArray<FString> Options;
5770   Если (DemoName.ParseIntoArray(Options, TEXT("?")) > 1)
5772     Записывает в DemoName значение Options[0]
5773     Вызывает Options.RemoveAtSwap(0)
5777   Объявляет — const FString FriendlyName = DemoName.IsEmpty() ? InWorld->GetMapName() : DemoName;
5779   Вызывает InWorld->GetGameInstance()->StartRecordingReplay( DemoName, FriendlyName, Options )
5782 Возвращает true
```

<a id="sym-1360918"></a>

## UWorld::HandleDemoPlayCommand

Source/Runtime/Engine/Private/World.cpp, строка 5785 · function

```
bool UWorld::HandleDemoPlayCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 5785–5854

```
5787 Объявляет — FString Temp;
5788 Объявляет — const TCHAR* ErrorString = nullptr;
5790 Если ( !FParse::Token( Cmd, Temp, 0 ) )
5792   Записывает в ErrorString значение TEXT( "You must specify a filename" )
5794 Иначе
5794   Если ( InWorld == nullptr )
5796     Записывает в ErrorString значение TEXT( "InWorld is null" )
5798   Иначе
5798     Если (InWorld->WorldType == EWorldType::Editor)
5800       Записывает в ErrorString значение TEXT("Cannot play a demo without a PIE instance running")
5802     Иначе
5802       Если ( InWorld->GetGameInstance() == nullptr )
5804         Записывает в ErrorString значение TEXT( "InWorld->GetGameInstance() is null" )
5806       Иначе
5806         Если (InWorld->WorldType == EWorldType::PIE)
5809           Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
5811             Если (Context.World()->IsPlayingReplay())
5813               Записывает в ErrorString значение TEXT("A demo is already in progress, cannot play more than one demo at a time in PIE.")
5814               Выходит из ближайшего цикла или switch — break;
5819 Если (ErrorString != nullptr)
5821   Вызывает UE_SUPPRESS(LogDemo, Error, Ar.Log(ErrorString))
5823   Если (GetGameInstance() != nullptr)
5825     Вызывает GetGameInstance()->HandleDemoPlaybackFailure(EReplayResult::Unknown)
5828 Иначе
5831   Вызывает GetTimerManager().SetTimerForNextTick(FTimerDelegate::CreateWeakLambda(InWorld, [InWorld, Temp]() { if (InWorld->GetGameInstance()) { FString ReplayName = Temp; // Allow additional url arguments after the demo name TArray<FString> Options; if (Temp.ParseIntoArray(Options, TEXT("?")) > 1) { ReplayName = Options[0]; Options.RemoveAtSwap(0); InWorld->GetGameInstance()->PlayReplay(ReplayName, nullptr, Options); } else { InWorld->GetGameInstance()->PlayReplay(ReplayName); } } }))
5853 Возвращает true
```

<a id="sym-1360919"></a>

## UWorld::HandleDemoPlayCommand::__anonfd40e3801602

Source/Runtime/Engine/Private/World.cpp, строка 5832 · function

```
UWorld::HandleDemoPlayCommand::__anonfd40e3801602()
```

Лямбда AST · строки 5832–5850

```
5831 Захват лямбды — [InWorld, Temp]
5833 Если (InWorld->GetGameInstance())
5835   Объявляет — FString ReplayName = Temp;
5837   Объявляет — TArray<FString> Options;
5838   Если (Temp.ParseIntoArray(Options, TEXT("?")) > 1)
5840     Записывает в ReplayName значение Options[0]
5841     Вызывает Options.RemoveAtSwap(0)
5843     Вызывает InWorld->GetGameInstance()->PlayReplay(ReplayName, nullptr, Options)
5845   Иначе
5847     Вызывает InWorld->GetGameInstance()->PlayReplay(ReplayName)
```

<a id="sym-1360920"></a>

## UWorld::HandleDemoStopCommand

Source/Runtime/Engine/Private/World.cpp, строка 5856 · function

```
bool UWorld::HandleDemoStopCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

AST · строки 5856–5864

```
5858 Если ( InWorld != nullptr && InWorld->GetGameInstance() != nullptr )
5860   Вызывает InWorld->GetGameInstance()->StopRecordingReplay()
5863 Возвращает true
```

<a id="sym-1360921"></a>

## UWorld::DestroyDemoNetDriver

Source/Runtime/Engine/Private/World.cpp, строка 5866 · function

```
void UWorld::DestroyDemoNetDriver()
```

AST · строки 5866–5883

```
5868 Если ( DemoNetDriver != nullptr )
5870   Объявляет — const FName DemoNetDriverName = DemoNetDriver->NetDriverName;
5872   Вызывает check( GEngine->FindNamedNetDriver( this, DemoNetDriverName ) == DemoNetDriver )
5874   Вызывает DemoNetDriver->StopDemo()
5875   Вызывает DemoNetDriver->SetWorld(nullptr)
5877   Вызывает GEngine->DestroyNamedNetDriver( this, DemoNetDriverName )
5879   Вызывает check( GEngine->FindNamedNetDriver( this, DemoNetDriverName ) == nullptr)
5881   Записывает в DemoNetDriver значение nullptr
```

<a id="sym-1360922"></a>

## UWorld::ClearDemoNetDriver

Source/Runtime/Engine/Private/World.cpp, строка 5885 · function

```
void UWorld::ClearDemoNetDriver()
```

AST · строки 5885–5899

```
5887 Объявляет — FLevelCollection* const SourceCollection = FindCollectionByType(ELevelCollectionType::DynamicSourceLevels);
5888 Если (SourceCollection)
5890   Вызывает SourceCollection->SetDemoNetDriver(nullptr)
5892 Объявляет — FLevelCollection* const StaticCollection = FindCollectionByType(ELevelCollectionType::StaticLevels);
5893 Если (StaticCollection)
5895   Вызывает StaticCollection->SetDemoNetDriver(nullptr)
5898 Записывает в DemoNetDriver значение nullptr
```

<a id="sym-1360923"></a>

## UWorld::ClearNetDriver

Source/Runtime/Engine/Private/World.cpp, строка 5901 · function

```
void UWorld::ClearNetDriver(UNetDriver * Driver)
```

AST · строки 5901–5925

```
5903 Если (GetNetDriver() == Driver)
5905   Вызывает SetNetDriver(nullptr)
5908 Если (GetDemoNetDriver() == Driver)
5910   Вызывает SetDemoNetDriver(nullptr)
5913 Перебор — for (FLevelCollection& Collection : LevelCollections)
5915   Если (Collection.GetNetDriver() == Driver)
5917     Вызывает Collection.SetNetDriver(nullptr)
5920   Если (Collection.GetDemoNetDriver() == Driver)
5922     Вызывает Collection.SetDemoNetDriver(nullptr)
```

<a id="sym-1360924"></a>

## UWorld::SetGameMode

Source/Runtime/Engine/Private/World.cpp, строка 5927 · function

```
bool UWorld::SetGameMode(const FURL & InURL)
```

AST · строки 5927–5944

```
5929 Если (!IsNetMode(NM_Client) && !AuthorityGameMode)
5931   Записывает в AuthorityGameMode значение GetGameInstance()->CreateGameModeForURL(InURL, this)
5932   Если ( AuthorityGameMode != NULL )
5934     Возвращает true
5936   Иначе
5938     Вызывает UE_LOGF(LogWorld, Error, "Failed to spawn GameMode actor.")
5939     Возвращает false
5943 Возвращает false
```

<a id="sym-1360925"></a>

## UWorld::InitializeActorsForPlay

Source/Runtime/Engine/Private/World.cpp, строка 5946 · function

```
void UWorld::InitializeActorsForPlay(const FURL & InURL,bool bResetTime,FRegisterComponentContext * Context)
```

AST · строки 5946–6136

```
5948 Вызывает TRACE_WORLD(this)
5949 Вызывает TRACE_OBJECT_EVENT(this, InitializeActorsForPlay)
5951 Вызывает check(bIsWorldInitialized)
5952 Вызывает SCOPED_BOOT_TIMING("UWorld::InitializeActorsForPlay")
5953 Объявляет — double StartTime = FPlatformTime::Seconds();
5956 Ветка препроцессора — #if WITH_STATE_STREAM
5957   Объявляет — FStateStreamLaneScope LaneScope(StateStreamManager, LaneId);
5961 Если (bResetTime)
5963   Записывает в TimeSeconds значение 0.0
5964   Записывает в UnpausedTimeSeconds значение 0.0
5965   Записывает в RealTimeSeconds значение 0.0
5966   Записывает в AudioTimeSeconds значение 0.0
5970 Объявляет — FString Options;
5971 Объявляет — FString Error;
5972 Цикл — for( int32 i=0; i<InURL.Op.Num(); i++ )
5974   Обновляет Options операцией += с TEXT("?")
5975   Обновляет Options операцией += с InURL.Op[i]
5979 Если ( !InURL.GetOption(TEXT("load"),NULL) )
5981   Записывает в URL значение InURL
5987 Объявляет — const bool bRerunConstructionScript = !(FPlatformProperties::RequiresCookedData() || (IsGameWorld() && (PersistentLevel->bHasRerunConstructionScripts || PersistentLevel->bWasDuplicatedForPIE)));
5988 Вызывает UpdateWorldComponents( bRerunConstructionScript, true, Context)
5991 Если ( !AreActorsInitialized() )
5994   Если ( !IsNavigationRebuilt() )
5996     Вызывает UE_LOGF(LogWorld, Warning, "*** WARNING - PATHS MAY NOT BE VALID ***")
5999   Если (GEngine != NULL)
6002     Если (IsPreviewWorld())
6004       Вызывает UE_LOGF(LogWorld, Verbose, "Bringing preview %ls up for play (max tick rate %i) at %ls", *GetFullName(), FMath::RoundToInt(GEngine->GetMaxTickRate(0, false)), *FDateTime::Now().ToString())
6006     Иначе
6008       Вызывает UE_LOGF(LogWorld, Log, "Bringing %ls up for play (max tick rate %i) at %ls", *GetFullName(), FMath::RoundToInt(GEngine->GetMaxTickRate(0, false)), *FDateTime::Now().ToString())
6013   Цикл — for( int32 LevelIndex=0; LevelIndex<Levels.Num(); LevelIndex++ )
6015     Объявляет — ULevel* const Level = Levels[LevelIndex];
6016     Вызывает Level->InitializeNetworkActors()
6020   Записывает в bStartup значение true
6021   Записывает в bActorsInitialized значение true
6024   Объявляет — ENetMode CurNetMode = GEngine != NULL ? GEngine->GetNetMode(this) : NM_Standalone;
6026   Если (CurNetMode == NM_ListenServer || CurNetMode == NM_DedicatedServer)
6028     Вызывает GEngine->SpawnServerActors(this)
6032   Если (AuthorityGameMode && !AuthorityGameMode->IsActorInitialized())
6034     Вызывает AuthorityGameMode->InitGame( FPaths::GetBaseFilename(InURL.Map), Options, Error )
6038   Объявляет — const int32 ProcessAllRouteActorInitializationGranularity = 0;
6039   Цикл — for (int32 LevelIndex = 0; LevelIndex < Levels.Num(); LevelIndex++)
6041     Объявляет — ULevel* const Level = Levels[LevelIndex];
6042     Вызывает Level->RouteActorInitialize(ProcessAllRouteActorInitializationGranularity)
6047   Цикл — for (FLocalPlayerIterator It(GEngine, this); It; ++It)
6049     Если (APlayerController* LocalPlayerController = It->GetPlayerController(this))
6051       Объявляет — TArray<FUpdateLevelVisibilityLevelInfo> LevelVisibilities;
6052       Цикл — for (int32 LevelIndex = 1; LevelIndex < Levels.Num(); LevelIndex++)
6054         Объявляет — ULevel* SubLevel = Levels[LevelIndex];
6056         Объявляет — FUpdateLevelVisibilityLevelInfo& LevelVisibility = *new (LevelVisibilities) FUpdateLevelVisibilityLevelInfo(SubLevel, SubLevel->bIsVisible);
6057         Записывает в LevelVisibility.PackageName значение LocalPlayerController->NetworkRemapPath(LevelVisibility.PackageName, false)
6060       Если (LevelVisibilities.Num() > 0)
6062         Вызывает LocalPlayerController->ServerUpdateMultipleLevelsVisibility(LevelVisibilities)
6068   Записывает в bStartup значение 0
6072 Вызывает check( Levels.Num() )
6073 Вызывает check( PersistentLevel )
6074 Вызывает check( Levels[0] == PersistentLevel )
6075 Цикл — for( int32 LevelIndex=0; LevelIndex<Levels.Num(); LevelIndex++ )
6077   Объявляет — ULevel* Level = Levels[LevelIndex];
6078   Вызывает Level->SortActorList()
6088 Цикл — for (int32 LevelIndex = 1; LevelIndex < Levels.Num(); LevelIndex++)
6090   Вызывает ResetLevelFlagsOnLevelAddedToWorld(Levels[LevelIndex])
6094 Объявляет — UConsole* ViewportConsole = (GEngine->GameViewport != nullptr) ? GEngine->GameViewport->ViewportConsole : nullptr;
6095 Если (ViewportConsole != nullptr)
6097   Вызывает ViewportConsole->BuildRuntimeAutoCompleteList()
6101 Объявляет — FActorsInitializedParams OnActorInitParams(this, bResetTime);
6103 Вызывает OnActorsInitialized.Broadcast(OnActorInitParams)
6104 Вызывает FWorldDelegates::OnWorldInitializedActors.Broadcast(OnActorInitParams)
6110 Если (NavigationSystem != nullptr)
6112   Вызывает NavigationSystem->OnInitializeActors()
6115 Если (AISystem != nullptr)
6117   Вызывает AISystem->InitializeActorsForPlay(bResetTime)
6120 Цикл — for (int32 LevelIndex = 0; LevelIndex < Levels.Num(); LevelIndex++)
6122   Объявляет — ULevel* Level = Levels[LevelIndex];
6123   Вызывает IStreamingManager::Get().AddLevel(Level)
6126 Вызывает CheckTextureStreamingBuildValidity(this)
6128 Если (IsPreviewWorld())
6130   Вызывает UE_LOGF(LogWorld, Verbose, "Bringing up preview level for play took: %f", FPlatformTime::Seconds() - StartTime )
6132 Иначе
6134   Вызывает UE_LOGF(LogWorld, Log, "Bringing up level for play took: %f", FPlatformTime::Seconds() - StartTime )
```

<a id="sym-1360926"></a>

## UWorld::BeginTearingDown

Source/Runtime/Engine/Private/World.cpp, строка 6138 · function

```
void UWorld::BeginTearingDown()
```

AST · строки 6138–6151

```
6140 Если (bIsTearingDown)
6142   Вызывает UE_LOGF(LogWorld, Warning, "BeginTearingDown called twice for %ls!", *GetOutermost()->GetName())
6144 Иначе
6146   Вызывает UE_LOGF(LogWorld, Log, "BeginTearingDown for %ls", *GetOutermost()->GetName())
6149 Записывает в bIsTearingDown значение true
6150 Вызывает FWorldDelegates::OnWorldBeginTearDown.Broadcast(this)
```

<a id="sym-1360927"></a>

## UWorld::BeginPlay

Source/Runtime/Engine/Private/World.cpp, строка 6153 · function

```
void UWorld::BeginPlay()
```

AST · строки 6153–6187

```
6155 Если (SupportsMakingVisibleTransactionRequests() && (IsNetMode(NM_DedicatedServer) || IsNetMode(NM_ListenServer)))
6157   Записывает в ServerStreamingLevelsVisibility значение AServerStreamingLevelsVisibility::SpawnServerActor(this)
6160 Ветка препроцессора — #if WITH_EDITOR
6162   Вызывает FAssetCompilingManager::Get().ProcessAsyncTasks()
6165 Вызывает SubsystemCollection.ForEachSubsystem([this](UWorldSubsystem* WorldSubsystem) { WorldSubsystem->OnWorldBeginPlay(*this); WorldSubsystem->EnsureHasCalledBeginPlay(); })
6171 Объявляет — AGameModeBase* const GameMode = GetAuthGameMode();
6172 Если (GameMode)
6174   Вызывает GameMode->StartPlay()
6175   Если (GetAISystem())
6177     Вызывает GetAISystem()->StartPlay()
6181 Вызывает OnWorldBeginPlay.Broadcast()
6183 Если (PhysicsScene)
6185   Вызывает PhysicsScene->OnWorldBeginPlay()
```

<a id="sym-1360928"></a>

## UWorld::BeginPlay::__anonfd40e3801702

Source/Runtime/Engine/Private/World.cpp, строка 6166 · function

```
UWorld::BeginPlay::__anonfd40e3801702(UWorldSubsystem* WorldSubsystem)
```

Лямбда AST · строки 6166–6169

```
6165 Захват лямбды — [this]
6167 Вызывает WorldSubsystem->OnWorldBeginPlay(*this)
6168 Вызывает WorldSubsystem->EnsureHasCalledBeginPlay()
```

<a id="sym-1360929"></a>

## UWorld::EndPlay

Source/Runtime/Engine/Private/World.cpp, строка 6189 · function

```
bool UWorld::EndPlay(EEndPlayReason::Type EndPlayReason)
```

AST · строки 6189–6216

```
6192 Если (!bIsTearingDown)
6194   Вызывает BeginTearingDown()
6197 Если (!HasBegunPlay())
6200   Возвращает false
6203 Цикл — for (FActorIterator ActorIt(this); ActorIt; ++ActorIt)
6205   Вызывает ActorIt->RouteEndPlay(EndPlayReason)
6208 Вызывает SubsystemCollection.ForEachSubsystem([this](UWorldSubsystem* WorldSubsystem) { WorldSubsystem->OnWorldEndPlay(*this); })
6213 Вызывает SetBegunPlay(false)
6215 Возвращает true
```

<a id="sym-1360930"></a>

## UWorld::EndPlay::__anonfd40e3801802

Source/Runtime/Engine/Private/World.cpp, строка 6209 · function

```
UWorld::EndPlay::__anonfd40e3801802(UWorldSubsystem* WorldSubsystem)
```

Лямбда AST · строки 6209–6211

```
6208 Захват лямбды — [this]
6210 Вызывает WorldSubsystem->OnWorldEndPlay(*this)
```

<a id="sym-1360931"></a>

## UWorld::IsNavigationRebuilt

Source/Runtime/Engine/Private/World.cpp, строка 6218 · function

```
bool UWorld::IsNavigationRebuilt() const
```

AST · строки 6218–6221

```
6220 Возвращает GetNavigationSystem() == NULL || GetNavigationSystem()->IsNavigationBuilt(GetWorldSettings())
```

<a id="sym-1360932"></a>

## UWorld::CleanupWorld

Source/Runtime/Engine/Private/World.cpp, строка 6223 · function

```
void UWorld::CleanupWorld(bool bSessionEnded,bool bCleanupResources,UWorld * NewWorld)
```

AST · строки 6223–6242

```
6225 Операция — CleanupWorldGlobalTag++
6226 Если (!bIsWorldInitialized)
6231   Объявляет — bool bIsStreamingSubWorld = PersistentLevel && PersistentLevel->OwningWorld != this;
6232   Вызывает UE_CLOGF(!bIsStreamingSubWorld, LogWorld, Warning, "UWorld::CleanupWorld called twice or called without InitWorld called first (%ls)", *GetName())
6234 Если (HasBegunPlay())
6236   Вызывает UE_LOGF(LogWorld, Warning, "UWorld::CleanupWorld called on a world that has begun play, missing call to EndPlay (%ls)", *GetName())
6239 Объявляет — const bool bWorldChanged = NewWorld != this;
6240 Вызывает CleanupWorldInternal(bSessionEnded, bCleanupResources, bWorldChanged)
6241 Записывает в bIsWorldInitialized значение false
```

<a id="sym-1360933"></a>

## ValidateComponentsRegistration

Source/Runtime/Engine/Private/World.cpp, строка 6244 · function

```
void ValidateComponentsRegistration(UWorld * World)
```

AST · строки 6244–6277

```
6246 Ветка препроцессора — #if !WITH_EDITOR
6247   Объявляет — TStringBuilder<2048> Errors;
6249   Перебор — for (UActorComponent* Component : TObjectRange<UActorComponent>())
6251     Объявляет — UWorld* ComponentWorld = Component->GetWorld();
6252     Если (ComponentWorld == World)
6254       Объявляет — bool bComponentUnregisteredIncorrectly = Component->IsRegistered() && Component->IsRenderStateCreated();
6256       Если (bComponentUnregisteredIncorrectly)
6258         Вызывает Errors.Appendf(TEXT("Component %s (Outer: %s) still registered and renderstate created after world cleanup. It was either re-registered during clean up or registered in the world without being owned by an actor and never unregistered.\n"), * Component->GetFullName(), * Component->GetOuter()->GetFullName())
6263   Если (Errors.Len())
6265     Если (bIncorrectComponentUnregistrationIsFatal)
6267       Вызывает UE_LOGF(LogWorld, Fatal, "Found components to be incorrectly unregistered: \n%ls", Errors.GetData())
6269     Иначе
6271       Вызывает UE_LOGF(LogWorld, Error, "Found components to be incorrectly unregistered: \n%ls", Errors.GetData())
6275   Вызывает ensureMsgf(Errors.Len() == 0, TEXT("Found components to be incorrectly unregistered: \n%s"), Errors.GetData())
```

<a id="sym-1360934"></a>

## UWorld::ReleaseScene

Source/Runtime/Engine/Private/World.cpp, строка 6279 · function

```
void UWorld::ReleaseScene()
```

AST · строки 6279–6288

```
6281 Если (Scene)
6283   Вызывает Scene->Release()
6284   Объявляет — IRendererModule& RendererModule = GetRendererModule();
6285   Вызывает RendererModule.RemoveScene(Scene)
6286   Записывает в Scene значение nullptr
```

<a id="sym-1360935"></a>

## UWorld::CleanupWorldInternal

Source/Runtime/Engine/Private/World.cpp, строка 6290 · function

```
void UWorld::CleanupWorldInternal(bool bSessionEnded,bool bCleanupResources,bool bWorldChanged)
```

AST · строки 6290–6497

```
6292 Объявляет — TGuardValue<bool> IsBeingCleanedUp(bIsBeingCleanedUp, true);
6294 Если (CleanupWorldTag == CleanupWorldGlobalTag)
6296   Завершает вызов без значения
6298 Записывает в CleanupWorldTag значение CleanupWorldGlobalTag
6301 Ветка препроцессора — #if !NO_LOGGING
6302   Объявляет — FString Message = FString::Printf(TEXT("UWorld::CleanupWorld for %s, bSessionEnded=%s, bCleanupResources=%s"), *GetName(), bSessionEnded ? TEXT("true") : TEXT("false"), bCleanupResources ? TEXT("true") : TEXT("false"));
6304   Если (IsRunningCommandlet())
6306     Вызывает UE_LOGF(LogWorld, Verbose, "%ls", *Message)
6308   Иначе
6310     Вызывает UE_LOGF(LogWorld, Log, "%ls", *Message)
6314 Вызывает check(IsVisibilityRequestPending() == false)
6317 Если (FPhysScene* CurrPhysicsScene = GetPhysicsScene())
6319   Вызывает CurrPhysicsScene->WaitPhysScenes()
6321   Вызывает CurrPhysicsScene->OnWorldEndPlay()
6324 Вызывает FWorldDelegates::OnWorldCleanup.Broadcast(this, bSessionEnded, bCleanupResources)
6326 Вызывает GetRendererModule().OnWorldCleanup(this, bSessionEnded, bCleanupResources, bWorldChanged)
6328 Если (AISystem != nullptr)
6330   Вызывает AISystem->CleanupWorld(bSessionEnded, bCleanupResources)
6333 Если (bCleanupResources == true)
6336   Вызывает SetNavigationSystem(nullptr)
6339 Вызывает ForEachNetDriver(GEngine, this, [](UNetDriver* const Driver) { if (Driver != nullptr) { Driver->GetNetworkObjectList().Reset(); } })
6347 Ветка препроцессора — #if WITH_EDITOR
6350   Если (IsGameWorld() && !GIsEditor && !IsRunningCommandlet() && bSessionEnded && bCleanupResources && PersistentLevel)
6352     Вызывает PersistentLevel->CleanupLevelScriptBlueprint()
6356 Ветка препроцессора — #if ENABLE_VISUAL_LOG
6357   Вызывает FVisualLogger::Get().Cleanup(this)
6361 Вызывает ClearWorldComponents()
6363 Ветка препроцессора — #if WITH_STATE_STREAM
6364   Если (StateStreamManager)
6366     Вызывает StateStreamManager->Game_EndTick(RealTimeSeconds, LaneId)
6370 Если (bCleanupResources && PersistentLevel)
6372   Вызывает PersistentLevel->ReleaseRenderingResources()
6375   Если ( FSlateApplication::IsInitialized() )
6377     Вызывает FSlateApplication::Get().FlushRenderState()
6381 Ветка препроцессора — #if WITH_EDITOR
6382   Объявляет — const bool bUnloadFromEditor = GIsEditor && !IsTemplate() && bWorldChanged && bCleanupResources;
6386   Если (bUnloadFromEditor)
6389     Вызывает ForEachObjectWithPackage(GetOutermost(), [this](UObject* CurrentObject) { if (CurrentObject != this) { CurrentObject->ClearFlags(RF_Standalone); } return true; })
6398     Если (WorldType != EWorldType::PIE)
6400       Если (PersistentLevel && PersistentLevel->MapBuildData)
6402         Вызывает PersistentLevel->MapBuildData->ClearFlags(RF_Standalone)
6406         Вызывает ForEachObjectWithPackage(PersistentLevel->MapBuildData->GetOutermost(), [this](UObject* CurrentObject) { if (CurrentObject != this) { CurrentObject->ClearFlags(RF_Standalone); } return true; })
6420   Если (PersistentLevel)
6422     Вызывает PersistentLevel->CleanupLevel(bCleanupResources, bUnloadFromEditor)
6425   Если (GetNumLevels() > 1)
6427     Вызывает check(GetLevel(0) == PersistentLevel)
6428     Цикл — for (int32 LevelIndex = 1; LevelIndex < GetNumLevels(); ++LevelIndex)
6430       Объявляет — ULevel* Level = GetLevel(LevelIndex);
6431       Вызывает Level->CleanupLevel(bCleanupResources, bUnloadFromEditor)
6435   Ветка препроцессора — #else
6436     Если (PersistentLevel)
6438       Вызывает check(bCleanupResources)
6439       Вызывает PersistentLevel->CleanupLevel()
6443 Цикл — for (int32 LevelIndex = 0; LevelIndex < GetNumLevels(); ++LevelIndex)
6445   Объявляет — UWorld* World = CastChecked<UWorld>(GetLevel(LevelIndex)->GetOuter());
6446   Вызывает World->CleanupWorldInternal(bSessionEnded, bCleanupResources, bWorldChanged)
6449 Перебор — for (ULevelStreaming* StreamingLevel : GetStreamingLevels())
6451   Если (ULevel* Level = StreamingLevel->GetLoadedLevel())
6453     Объявляет — UWorld* World = CastChecked<UWorld>(Level->GetOuter());
6454     Вызывает World->CleanupWorldInternal(bSessionEnded, bCleanupResources, bWorldChanged)
6459 Объявляет — const FLevelCollection* const DuplicateCollection = FindCollectionByType(ELevelCollectionType::DynamicDuplicatedLevels);
6460 Если (DuplicateCollection)
6462   Перебор — for (const ULevel* Level : DuplicateCollection->GetLevels())
6464     Если (Level)
6466       Объявляет — UWorld* const LevelWorld = CastChecked<UWorld>(Level->GetOuter());
6467       Вызывает LevelWorld->CleanupWorldInternal(bSessionEnded, bCleanupResources, bWorldChanged)
6472 Вызывает PSCPool.Cleanup(this)
6474 Если (bCleanupResources)
6476   Вызывает SubsystemCollection.ForEachSubsystem([](UWorldSubsystem* WorldSubsystem) { WorldSubsystem->PreDeinitialize(); })
6482 Вызывает FWorldDelegates::OnPostWorldCleanup.Broadcast(this, bSessionEnded, bCleanupResources)
6484 Если (bCleanupResources)
6486   Вызывает SubsystemCollection.Deinitialize()
6489 Если (FXSystem && bWorldChanged)
6491   Вызывает FFXSystemInterface::MarkPendingKill( FXSystem.Get() )
6492   Вызывает Scene->SetFXSystem(NULL)
6493   Записывает в FXSystem значение NULL
6496 Вызывает ValidateComponentsRegistration(this)
```

<a id="sym-1360936"></a>

## UWorld::CleanupWorldInternal::__anonfd40e3801902

Source/Runtime/Engine/Private/World.cpp, строка 6340 · function

```
UWorld::CleanupWorldInternal::__anonfd40e3801902(UNetDriver* const Driver)
```

Лямбда AST · строки 6340–6345

```
6339 Захват лямбды — []
6341 Если (Driver != nullptr)
6343   Вызывает Driver->GetNetworkObjectList().Reset()
```

<a id="sym-1360937"></a>

## UWorld::CleanupWorldInternal::__anonfd40e3801a02

Source/Runtime/Engine/Private/World.cpp, строка 6390 · function

```
UWorld::CleanupWorldInternal::__anonfd40e3801a02(UObject* CurrentObject)
```

Лямбда AST · строки 6390–6396

```
6389 Захват лямбды — [this]
6391 Если (CurrentObject != this)
6393   Вызывает CurrentObject->ClearFlags(RF_Standalone)
6395 Возвращает true
```

<a id="sym-1360938"></a>

## UWorld::CleanupWorldInternal::__anonfd40e3801b02

Source/Runtime/Engine/Private/World.cpp, строка 6407 · function

```
UWorld::CleanupWorldInternal::__anonfd40e3801b02(UObject* CurrentObject)
```

Лямбда AST · строки 6407–6413

```
6406 Захват лямбды — [this]
6408 Если (CurrentObject != this)
6410   Вызывает CurrentObject->ClearFlags(RF_Standalone)
6412 Возвращает true
```

<a id="sym-1360939"></a>

## UWorld::CleanupWorldInternal::__anonfd40e3801c02

Source/Runtime/Engine/Private/World.cpp, строка 6477 · function

```
UWorld::CleanupWorldInternal::__anonfd40e3801c02(UWorldSubsystem* WorldSubsystem)
```

Лямбда AST · строки 6477–6479

```
6476 Захват лямбды — []
6478 Вызывает WorldSubsystem->PreDeinitialize()
```

<a id="sym-1360940"></a>

## UWorld::GetGameViewport

Source/Runtime/Engine/Private/World.cpp, строка 6499 · function

```
UGameViewportClient * UWorld::GetGameViewport() const
```

AST · строки 6499–6503

```
6501 Объявляет — FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(this);
6502 Возвращает (WorldContext ? WorldContext->GameViewport : NULL)
```

<a id="sym-1360941"></a>

## UWorld::GetControllerIterator

Source/Runtime/Engine/Private/World.cpp, строка 6505 · function

```
FConstControllerIterator UWorld::GetControllerIterator() const
```

Возвращает результат ControllerList.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6505–6508

```
6507 Возвращает ControllerList.CreateConstIterator()
```

<a id="sym-1360942"></a>

## UWorld::GetNumControllers

Source/Runtime/Engine/Private/World.cpp, строка 6510 · function

```
int32 UWorld::GetNumControllers() const
```

Возвращает результат ControllerList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6510–6513

```
6512 Возвращает ControllerList.Num()
```

<a id="sym-1360943"></a>

## UWorld::GetPlayerControllerIterator

Source/Runtime/Engine/Private/World.cpp, строка 6515 · function

```
FConstPlayerControllerIterator UWorld::GetPlayerControllerIterator() const
```

Возвращает результат PlayerControllerList.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6515–6518

```
6517 Возвращает PlayerControllerList.CreateConstIterator()
```

<a id="sym-1360944"></a>

## UWorld::GetNumPlayerControllers

Source/Runtime/Engine/Private/World.cpp, строка 6520 · function

```
int32 UWorld::GetNumPlayerControllers() const
```

Возвращает результат PlayerControllerList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6520–6523

```
6522 Возвращает PlayerControllerList.Num()
```

<a id="sym-1360945"></a>

## UWorld::GetFirstPlayerController

Source/Runtime/Engine/Private/World.cpp, строка 6525 · function

```
APlayerController * UWorld::GetFirstPlayerController() const
```

AST · строки 6525–6533

```
6527 Объявляет — APlayerController* PlayerController = NULL;
6528 Если ( GetPlayerControllerIterator() )
6530   Записывает в PlayerController значение GetPlayerControllerIterator()->Get()
6532 Возвращает PlayerController
```

<a id="sym-1360946"></a>

## UWorld::GetFirstLocalPlayerFromController

Source/Runtime/Engine/Private/World.cpp, строка 6535 · function

```
ULocalPlayer * UWorld::GetFirstLocalPlayerFromController() const
```

AST · строки 6535–6550

```
6537 Цикл — for( FConstPlayerControllerIterator Iterator = GetPlayerControllerIterator(); Iterator; ++Iterator )
6539   Объявляет — APlayerController* PlayerController = Iterator->Get();
6540   Если ( PlayerController )
6542     Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(PlayerController->Player);
6543     Если ( LocalPlayer )
6545       Возвращает LocalPlayer
6549 Возвращает NULL
```

<a id="sym-1360947"></a>

## UWorld::AddController

Source/Runtime/Engine/Private/World.cpp, строка 6552 · function

```
void UWorld::AddController(AController * Controller)
```

AST · строки 6552–6564

```
6554 Вызывает check( Controller )
6555 Вызывает ControllerList.AddUnique( Controller )
6556 Если ( APlayerController* PlayerController = Cast<APlayerController>(Controller) )
6558   Если (!PlayerControllerList.Contains( PlayerController ))
6560     Вызывает PlayerControllerList.Add(PlayerController)
6561     Вызывает PlayerController->OnAddedToPlayerControllerList()
```

<a id="sym-1360948"></a>

## UWorld::RemoveController

Source/Runtime/Engine/Private/World.cpp, строка 6567 · function

```
void UWorld::RemoveController(AController * Controller)
```

AST · строки 6567–6580

```
6569 Вызывает check( Controller )
6570 Если ( ControllerList.Remove( Controller ) > 0 )
6572   Если ( APlayerController* PlayerController = Cast<APlayerController>(Controller) )
6574     Если (PlayerControllerList.Remove(PlayerController) > 0)
6576       Вызывает PlayerController->OnRemovedFromPlayerControllerList()
```

<a id="sym-1360949"></a>

## FConstPawnIterator::FConstPawnIterator

Source/Runtime/Engine/Private/World.cpp, строка 6582 · function

```
FConstPawnIterator::FConstPawnIterator(UWorld * World)
```

AST · строки 6582–6585

```
6583 Инициализирует — : Iterator(new TActorIterator<APawn>(World))
6584 Пустое тело функции.
```

<a id="sym-1360950"></a>

## FConstPawnIterator::FConstPawnIterator

Source/Runtime/Engine/Private/World.cpp, строка 6588 · prototype

```
FConstPawnIterator::FConstPawnIterator(FConstPawnIterator &&)
```

Явное объявление · строки 6588–6588

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1360951"></a>

## FConstPawnIterator::operator =

Source/Runtime/Engine/Private/World.cpp, строка 6589 · prototype

```
FConstPawnIterator & FConstPawnIterator::operator =(FConstPawnIterator &&)
```

Явное объявление · строки 6589–6589

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1360952"></a>

## FConstPawnIterator::~FConstPawnIterator

Source/Runtime/Engine/Private/World.cpp, строка 6590 · prototype

```
FConstPawnIterator::~FConstPawnIterator()
```

Явное объявление · строки 6590–6590

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1360953"></a>

## FConstPawnIterator::operator bool

Source/Runtime/Engine/Private/World.cpp, строка 6592 · function

```
FConstPawnIterator::operator bool() const
```

Границы Ctags · строки 6592–6595

```
6594 Возвращает Iterator.IsValid() && (bool)*Iterator
```

<a id="sym-1360954"></a>

## FConstPawnIterator::operator ++

Source/Runtime/Engine/Private/World.cpp, строка 6597 · function

```
FConstPawnIterator & FConstPawnIterator::operator ++()
```

Границы Ctags · строки 6597–6603

```
6599 Вызывает checkf(Iterator.IsValid(), TEXT("FConstPawnIterator::operator++() - this iterator has been moved from and is now invalid."))
6601 Операция — ++(*Iterator)
6602 Возвращает *this
```

<a id="sym-1360955"></a>

## FConstPawnIterator::operator ++

Source/Runtime/Engine/Private/World.cpp, строка 6605 · function

```
FConstPawnIterator & FConstPawnIterator::operator ++(int)
```

Границы Ctags · строки 6605–6611

```
6607 Вызывает checkf(Iterator.IsValid(), TEXT("FConstPawnIterator::operator++(int) - this iterator has been moved from and is now invalid."))
6609 Операция — ++(*Iterator)
6610 Возвращает *this
```

<a id="sym-1360956"></a>

## FConstPawnIterator::operator *

Source/Runtime/Engine/Private/World.cpp, строка 6613 · function

```
FPawnIteratorObject FConstPawnIterator::operator *() const
```

AST · строки 6613–6618

```
6615 Вызывает checkf(Iterator.IsValid(), TEXT("FConstPawnIterator::operator*() - this iterator has been moved from and is now invalid."))
6617 Возвращает FPawnIteratorObject(**Iterator)
```

<a id="sym-1360957"></a>

## FConstPawnIterator::operator ->

Source/Runtime/Engine/Private/World.cpp, строка 6620 · function

```
TUniquePtr<FPawnIteratorObject> FConstPawnIterator::operator ->() const
```

AST · строки 6620–6625

```
6622 Вызывает checkf(Iterator.IsValid(), TEXT("FConstPawnIterator::operator->() - this iterator has been moved from and is now invalid."))
6624 Возвращает TUniquePtr<FPawnIteratorObject>(new FPawnIteratorObject(**Iterator))
```

<a id="sym-1360958"></a>

## UWorld::RegisterAutoActivateCamera

Source/Runtime/Engine/Private/World.cpp, строка 6627 · function

```
void UWorld::RegisterAutoActivateCamera(ACameraActor * CameraActor,int32 PlayerIndex)
```

AST · строки 6627–6632

```
6629 Вызывает check(CameraActor)
6630 Вызывает check(PlayerIndex >= 0)
6631 Вызывает AutoCameraActorList.AddUnique(CameraActor)
```

<a id="sym-1360959"></a>

## UWorld::GetAutoActivateCameraIterator

Source/Runtime/Engine/Private/World.cpp, строка 6634 · function

```
FConstCameraActorIterator UWorld::GetAutoActivateCameraIterator() const
```

AST · строки 6634–6638

```
6636 Объявляет — auto Result = AutoCameraActorList.CreateConstIterator();
6637 Возвращает (const FConstCameraActorIterator&)Result
```

<a id="sym-1360960"></a>

## UWorld::AddNetworkActor

Source/Runtime/Engine/Private/World.cpp, строка 6641 · function

```
void UWorld::AddNetworkActor(AActor * Actor)
```

AST · строки 6641–6665

```
6643 Если (Actor == nullptr)
6645   Завершает вызов без значения
6648 Если (Actor->IsPendingKillPending())
6650   Завершает вызов без значения
6653 Если (!ContainsLevel(Actor->GetLevel()))
6655   Завершает вызов без значения
6658 Вызывает ForEachNetDriver(GEngine, this, [Actor](UNetDriver* const Driver) { if (Driver != nullptr) { Driver->AddNetworkActor(Actor); } })
```

<a id="sym-1360961"></a>

## UWorld::AddNetworkActor::__anonfd40e3801d02

Source/Runtime/Engine/Private/World.cpp, строка 6659 · function

```
UWorld::AddNetworkActor::__anonfd40e3801d02(UNetDriver* const Driver)
```

Лямбда AST · строки 6659–6664

```
6658 Захват лямбды — [Actor]
6660 Если (Driver != nullptr)
6662   Вызывает Driver->AddNetworkActor(Actor)
```

<a id="sym-1360962"></a>

## UWorld::RemoveNetworkActor

Source/Runtime/Engine/Private/World.cpp, строка 6667 · function

```
void UWorld::RemoveNetworkActor(AActor * Actor) const
```

AST · строки 6667–6679

```
6669 Если (Actor)
6671   Вызывает ForEachNetDriver(GEngine, this, [Actor](UNetDriver* const Driver) { if (Driver != nullptr) { Driver->RemoveNetworkActor(Actor); } })
```

<a id="sym-1360963"></a>

## UWorld::RemoveNetworkActor::__anonfd40e3801e02

Source/Runtime/Engine/Private/World.cpp, строка 6672 · function

```
UWorld::RemoveNetworkActor::__anonfd40e3801e02(UNetDriver* const Driver)
```

Лямбда AST · строки 6672–6677

```
6671 Захват лямбды — [Actor]
6673 Если (Driver != nullptr)
6675   Вызывает Driver->RemoveNetworkActor(Actor)
```

<a id="sym-1360964"></a>

## UWorld::AddOnActorSpawnedHandler

Source/Runtime/Engine/Private/World.cpp, строка 6681 · function

```
FDelegateHandle UWorld::AddOnActorSpawnedHandler(const FOnActorSpawned::FDelegate & InHandler) const
```

Возвращает результат OnActorSpawned.Add с аргументами InHandler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6681–6684

```
6683 Возвращает OnActorSpawned.Add(InHandler)
```

<a id="sym-1360965"></a>

## UWorld::RemoveOnActorSpawnedHandler

Source/Runtime/Engine/Private/World.cpp, строка 6686 · function

```
void UWorld::RemoveOnActorSpawnedHandler(FDelegateHandle InHandle) const
```

Передаёт управление OnActorSpawned.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 6686–6689

```
6688 Вызывает OnActorSpawned.Remove(InHandle)
```

<a id="sym-1360966"></a>

## UWorld::OnActorFinishedSpawning

Source/Runtime/Engine/Private/World.cpp, строка 6691 · function

```
void UWorld::OnActorFinishedSpawning(AActor * Actor)
```

AST · строки 6691–6701

```
6693 Если (UE::Gameplay::CVars::bDelayOnActorSpawnedUntilFinishedSpawning)
6696   Вызывает OnActorSpawned.Broadcast(Actor)
6699   Вызывает AddNetworkActor(Actor)
```

<a id="sym-1360967"></a>

## UWorld::AddOnActorPreSpawnInitialization

Source/Runtime/Engine/Private/World.cpp, строка 6703 · function

```
FDelegateHandle UWorld::AddOnActorPreSpawnInitialization(const FOnActorSpawned::FDelegate & InHandler) const
```

Возвращает результат OnActorPreSpawnInitialization.Add с аргументами InHandler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6703–6706

```
6705 Возвращает OnActorPreSpawnInitialization.Add(InHandler)
```

<a id="sym-1360968"></a>

## UWorld::RemoveOnActorPreSpawnInitialization

Source/Runtime/Engine/Private/World.cpp, строка 6708 · function

```
void UWorld::RemoveOnActorPreSpawnInitialization(FDelegateHandle InHandle) const
```

Передаёт управление OnActorPreSpawnInitialization.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 6708–6711

```
6710 Вызывает OnActorPreSpawnInitialization.Remove(InHandle)
```

<a id="sym-1360969"></a>

## UWorld::AddOnActorDestroyedHandler

Source/Runtime/Engine/Private/World.cpp, строка 6713 · function

```
FDelegateHandle UWorld::AddOnActorDestroyedHandler(const FOnActorDestroyed::FDelegate & InHandler) const
```

Возвращает результат OnActorDestroyed.Add с аргументами InHandler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6713–6716

```
6715 Возвращает OnActorDestroyed.Add(InHandler)
```

<a id="sym-1360970"></a>

## UWorld::RemoveOnActorDestroyededHandler

Source/Runtime/Engine/Private/World.cpp, строка 6718 · function

```
void UWorld::RemoveOnActorDestroyededHandler(FDelegateHandle InHandle) const
```

Передаёт управление RemoveOnActorDestroyedHandler с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 6718–6721

```
6720 Вызывает RemoveOnActorDestroyedHandler(InHandle)
```

<a id="sym-1360971"></a>

## UWorld::RemoveOnActorDestroyedHandler

Source/Runtime/Engine/Private/World.cpp, строка 6723 · function

```
void UWorld::RemoveOnActorDestroyedHandler(FDelegateHandle InHandle) const
```

Передаёт управление OnActorDestroyed.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 6723–6726

```
6725 Вызывает OnActorDestroyed.Remove(InHandle)
```

<a id="sym-1360972"></a>

## UWorld::AddOnPostRegisterAllActorComponentsHandler

Source/Runtime/Engine/Private/World.cpp, строка 6728 · function

```
FDelegateHandle UWorld::AddOnPostRegisterAllActorComponentsHandler(const FOnPostRegisterAllActorComponents::FDelegate & InHandler) const
```

Возвращает результат OnPostRegisterAllActorComponents.Add с аргументами InHandler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6728–6731

```
6730 Возвращает OnPostRegisterAllActorComponents.Add(InHandler)
```

<a id="sym-1360973"></a>

## UWorld::RemoveOnPostRegisterAllActorComponentsHandler

Source/Runtime/Engine/Private/World.cpp, строка 6733 · function

```
void UWorld::RemoveOnPostRegisterAllActorComponentsHandler(FDelegateHandle InHandle) const
```

Передаёт управление OnPostRegisterAllActorComponents.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 6733–6736

```
6735 Вызывает OnPostRegisterAllActorComponents.Remove(InHandle)
```

<a id="sym-1360974"></a>

## UWorld::NotifyPostRegisterAllActorComponents

Source/Runtime/Engine/Private/World.cpp, строка 6738 · function

```
void UWorld::NotifyPostRegisterAllActorComponents(AActor * Actor)
```

AST · строки 6738–6745

```
6741 Если (WorldType != EWorldType::Inactive)
6743   Вызывает OnPostRegisterAllActorComponents.Broadcast(Actor)
```

<a id="sym-1360975"></a>

## UWorld::AddOnPreUnregisterAllActorComponentsHandler

Source/Runtime/Engine/Private/World.cpp, строка 6747 · function

```
FDelegateHandle UWorld::AddOnPreUnregisterAllActorComponentsHandler(const FOnPreUnregisterAllActorComponents::FDelegate & InHandler) const
```

Возвращает результат OnPreUnregisterAllActorComponents.Add с аргументами InHandler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6747–6750

```
6749 Возвращает OnPreUnregisterAllActorComponents.Add(InHandler)
```

<a id="sym-1360976"></a>

## UWorld::RemoveOnPreUnregisterAllActorComponentsHandler

Source/Runtime/Engine/Private/World.cpp, строка 6752 · function

```
void UWorld::RemoveOnPreUnregisterAllActorComponentsHandler(FDelegateHandle InHandle) const
```

Передаёт управление OnPreUnregisterAllActorComponents.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 6752–6755

```
6754 Вызывает OnPreUnregisterAllActorComponents.Remove(InHandle)
```

<a id="sym-1360977"></a>

## UWorld::NotifyPreUnregisterAllActorComponents

Source/Runtime/Engine/Private/World.cpp, строка 6757 · function

```
void UWorld::NotifyPreUnregisterAllActorComponents(AActor * Actor)
```

AST · строки 6757–6764

```
6760 Если (WorldType != EWorldType::Inactive && IsValidChecked(this))
6762   Вызывает OnPreUnregisterAllActorComponents.Broadcast(Actor)
```

<a id="sym-1360978"></a>

## UWorld::AddOnActorRemovedFromWorldHandler

Source/Runtime/Engine/Private/World.cpp, строка 6766 · function

```
FDelegateHandle UWorld::AddOnActorRemovedFromWorldHandler(const FOnActorRemovedFromWorld::FDelegate & InHandler) const
```

Возвращает результат OnActorRemovedFromWorld.Add с аргументами InHandler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6766–6769

```
6768 Возвращает OnActorRemovedFromWorld.Add(InHandler)
```

<a id="sym-1360979"></a>

## UWorld::RemoveOnActorRemovedFromWorldHandler

Source/Runtime/Engine/Private/World.cpp, строка 6771 · function

```
void UWorld::RemoveOnActorRemovedFromWorldHandler(FDelegateHandle InHandle) const
```

Передаёт управление OnActorRemovedFromWorld.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 6771–6774

```
6773 Вызывает OnActorRemovedFromWorld.Remove(InHandle)
```

<a id="sym-1360980"></a>

## UWorld::AddMovieSceneSequenceTickHandler

Source/Runtime/Engine/Private/World.cpp, строка 6776 · function

```
FDelegateHandle UWorld::AddMovieSceneSequenceTickHandler(const FOnMovieSceneSequenceTick::FDelegate & InHandler)
```

Возвращает результат MovieSceneSequenceTick.Add с аргументами InHandler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6776–6779

```
6778 Возвращает MovieSceneSequenceTick.Add(InHandler)
```

<a id="sym-1360981"></a>

## UWorld::RemoveMovieSceneSequenceTickHandler

Source/Runtime/Engine/Private/World.cpp, строка 6781 · function

```
void UWorld::RemoveMovieSceneSequenceTickHandler(FDelegateHandle InHandle)
```

Передаёт управление MovieSceneSequenceTick.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 6781–6784

```
6783 Вызывает MovieSceneSequenceTick.Remove(InHandle)
```

<a id="sym-1360982"></a>

## UWorld::IsMovieSceneSequenceTickHandlerBound

Source/Runtime/Engine/Private/World.cpp, строка 6786 · function

```
bool UWorld::IsMovieSceneSequenceTickHandlerBound() const
```

Возвращает результат MovieSceneSequenceTick.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6786–6789

```
6788 Возвращает MovieSceneSequenceTick.IsBound()
```

<a id="sym-1360983"></a>

## UWorld::GetDefaultBrush

Source/Runtime/Engine/Private/World.cpp, строка 6791 · function

```
ABrush * UWorld::GetDefaultBrush() const
```

AST · строки 6791–6795

```
6793 Вызывает check(PersistentLevel)
6794 Возвращает PersistentLevel->GetDefaultBrush()
```

<a id="sym-1360984"></a>

## UWorld::HasBegunPlay

Source/Runtime/Engine/Private/World.cpp, строка 6797 · function

```
bool UWorld::HasBegunPlay() const
```

AST · строки 6797–6800

```
6799 Возвращает GetBegunPlay() && PersistentLevel && PersistentLevel->Actors.Num()
```

<a id="sym-1360985"></a>

## UWorld::AreActorsInitialized

Source/Runtime/Engine/Private/World.cpp, строка 6802 · function

```
bool UWorld::AreActorsInitialized() const
```

AST · строки 6802–6805

```
6804 Возвращает bActorsInitialized && PersistentLevel && PersistentLevel->Actors.Num()
```

<a id="sym-1360986"></a>

## UWorld::CreatePhysicsScene

Source/Runtime/Engine/Private/World.cpp, строка 6807 · function

```
void UWorld::CreatePhysicsScene(const AWorldSettings * Settings)
```

AST · строки 6807–6825

```
6809 Ветка препроцессора — #if CHAOS_SOLVER_DEBUG_NAME
6810   Объявляет — TStringBuilder<128> PhysicsSceneNameBuilder;
6811   Вызывает PhysicsSceneNameBuilder.Appendf(TEXT("%s | %s | World Type [%s]"), IsNetMode(NM_DedicatedServer) ? TEXT("Server") : TEXT("Client"), *GetMapName(), LexToString(WorldType))
6813   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
6814     Вызывает PhysicsSceneNameBuilder.Appendf(TEXT(" | Remote Server ID [%s]"), *FRemoteServerId::GetLocalServerId().ToString())
6817   Объявляет — const FName PhysicsName = FName(PhysicsSceneNameBuilder);
6819   Объявляет — FPhysScene* NewScene = new FPhysScene(nullptr, PhysicsName);
6820   Ветка препроцессора — #else
6821     Объявляет — FPhysScene* NewScene = new FPhysScene(nullptr);
6824 Вызывает SetPhysicsScene(NewScene)
```

<a id="sym-1360987"></a>

## UWorld::SetPhysicsScene

Source/Runtime/Engine/Private/World.cpp, строка 6827 · function

```
void UWorld::SetPhysicsScene(FPhysScene * InScene)
```

AST · строки 6827–6844

```
6830 Если (PhysicsScene != NULL)
6832   Вызывает PhysicsScene->SetOwningWorld(nullptr)
6833   Операция — delete PhysicsScene
6837 Записывает в PhysicsScene значение InScene
6839 Если (PhysicsScene != NULL)
6842   Вызывает PhysicsScene->SetOwningWorld(this)
```

<a id="sym-1360988"></a>

## UWorld::InternalGetDefaultPhysicsVolume

Source/Runtime/Engine/Private/World.cpp, строка 6846 · function

```
APhysicsVolume * UWorld::InternalGetDefaultPhysicsVolume() const
```

AST · строки 6846–6874

```
6849 Если (DefaultPhysicsVolume == nullptr)
6852   Объявляет — AWorldSettings* WorldSettings = GetWorldSettings(/*bCheckStreamingPesistent=*/ false, /*bChecked=*/ false);
6853   Объявляет — UClass* DefaultPhysicsVolumeClass = (WorldSettings ? *WorldSettings->DefaultPhysicsVolumeClass : nullptr);
6856   Если (DefaultPhysicsVolumeClass == nullptr)
6858     Записывает в DefaultPhysicsVolumeClass значение ADefaultPhysicsVolume::StaticClass()
6862   Объявляет — FActorSpawnParameters SpawnParams;
6863   Записывает в SpawnParams.bAllowDuringConstructionScript значение true
6865   Ветка препроцессора — #if WITH_EDITOR
6866     Записывает в SpawnParams.bCreateActorPackage значение false
6869   Объявляет — UWorld* MutableThis = const_cast<UWorld*>(this);
6870   Записывает в MutableThis->DefaultPhysicsVolume значение MutableThis->SpawnActor<APhysicsVolume>(DefaultPhysicsVolumeClass, SpawnParams)
6871   Записывает в MutableThis->DefaultPhysicsVolume->Priority значение -1000000
6873 Возвращает DefaultPhysicsVolume
```

<a id="sym-1360989"></a>

## UWorld::AddPhysicsVolume

Source/Runtime/Engine/Private/World.cpp, строка 6876 · function

```
void UWorld::AddPhysicsVolume(APhysicsVolume * Volume)
```

AST · строки 6876–6882

```
6878 Если (!Cast<ADefaultPhysicsVolume>(Volume))
6880   Вызывает NonDefaultPhysicsVolumeList.Add(Volume)
```

<a id="sym-1360990"></a>

## UWorld::RemovePhysicsVolume

Source/Runtime/Engine/Private/World.cpp, строка 6884 · function

```
void UWorld::RemovePhysicsVolume(APhysicsVolume * Volume)
```

AST · строки 6884–6889

```
6886 Вызывает NonDefaultPhysicsVolumeList.RemoveSwap(Volume)
6888 Вызывает NonDefaultPhysicsVolumeList.RemoveSwap(nullptr)
```

<a id="sym-1360991"></a>

## UWorld::SetAllowDeferredPhysicsStateCreation

Source/Runtime/Engine/Private/World.cpp, строка 6891 · function

```
void UWorld::SetAllowDeferredPhysicsStateCreation(bool bAllow)
```

Выполняет присваивание bAllowDeferredPhysicsStateCreation из bAllow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6891–6894

```
6893 Записывает в bAllowDeferredPhysicsStateCreation значение bAllow
```

<a id="sym-1360992"></a>

## UWorld::GetAllowDeferredPhysicsStateCreation

Source/Runtime/Engine/Private/World.cpp, строка 6896 · function

```
bool UWorld::GetAllowDeferredPhysicsStateCreation() const
```

AST · строки 6896–6899

```
6898 Возвращает bAllowDeferredPhysicsStateCreation
```

<a id="sym-1360993"></a>

## UWorld::GetLevelScriptActor

Source/Runtime/Engine/Private/World.cpp, строка 6901 · function

```
ALevelScriptActor * UWorld::GetLevelScriptActor(ULevel * OwnerLevel) const
```

AST · строки 6901–6913

```
6903 Если ( OwnerLevel == NULL )
6905   Ветка препроцессора — #if WITH_EDITORONLY_DATA
6906     Записывает в OwnerLevel значение CurrentLevel
6907     Ветка препроцессора — #else
6908       Записывает в OwnerLevel значение PersistentLevel
6911 Вызывает check(OwnerLevel)
6912 Возвращает OwnerLevel->GetLevelScriptActor()
```

<a id="sym-1360994"></a>

## UWorld::K2_GetWorldSettings

Source/Runtime/Engine/Private/World.cpp, строка 6916 · function

```
AWorldSettings * UWorld::K2_GetWorldSettings()
```

Возвращает результат GetWorldSettings с аргументами /*bCheckStreamingPersistent*/false, /*bChecked*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6916–6919

```
6918 Возвращает GetWorldSettings(/*bCheckStreamingPersistent*/false, /*bChecked*/false)
```

<a id="sym-1360995"></a>

## UWorld::GetWorldSettings

Source/Runtime/Engine/Private/World.cpp, строка 6922 · function

```
AWorldSettings * UWorld::GetWorldSettings(const bool bCheckStreamingPersistent,const bool bChecked) const
```

AST · строки 6922–6951

```
6924 Объявляет — AWorldSettings* WorldSettings = nullptr;
6926 Если (bChecked)
6928   Вызывает checkf(PersistentLevel != nullptr, TEXT("%s"), *GetPathName())
6931 Если (PersistentLevel)
6933   Записывает в WorldSettings значение PersistentLevel->GetWorldSettings(bChecked)
6935   Если ( bCheckStreamingPersistent )
6937     Если ( StreamingLevels.Num() > 0 && StreamingLevels[0] && StreamingLevels[0]->IsA<ULevelStreamingPersistent>())
6941       Объявляет — ULevel* Level = StreamingLevels[0]->GetLoadedLevel();
6942       Если (Level != nullptr)
6944         Записывает в WorldSettings значение Level->GetWorldSettings(bChecked)
6950 Возвращает WorldSettings
```

<a id="sym-1360996"></a>

## UWorld::GetWorldDataLayers

Source/Runtime/Engine/Private/World.cpp, строка 6953 · function

```
AWorldDataLayers * UWorld::GetWorldDataLayers() const
```

AST · строки 6953–6961

```
6955 Объявляет — AWorldDataLayers* WorldDataLayers = nullptr;
6956 Если (PersistentLevel)
6958   Записывает в WorldDataLayers значение PersistentLevel->GetWorldDataLayers()
6960 Возвращает WorldDataLayers
```

<a id="sym-1360997"></a>

## UWorld::SetWorldDataLayers

Source/Runtime/Engine/Private/World.cpp, строка 6963 · function

```
void UWorld::SetWorldDataLayers(AWorldDataLayers * NewWorldDataLayers)
```

AST · строки 6963–6969

```
6965 Если (PersistentLevel)
6967   Вызывает PersistentLevel->SetWorldDataLayers(NewWorldDataLayers)
```

<a id="sym-1360998"></a>

## UWorld::GetDebugDisplayName

Source/Runtime/Engine/Private/World.cpp, строка 6971 · function

```
FString UWorld::GetDebugDisplayName() const
```

AST · строки 6971–6974

```
6973 Возвращает FString::Printf(TEXT("%s (%s)"), *GetDebugStringForWorld(this), *GetPathNameSafe(this))
```

<a id="sym-1360999"></a>

## UWorld::GetWorldPartition

Source/Runtime/Engine/Private/World.cpp, строка 6976 · function

```
UWorldPartition * UWorld::GetWorldPartition() const
```

AST · строки 6976–6980

```
6978 Объявляет — AWorldSettings* WorldSettings = GetWorldSettings(/*bCheckStreamingPersistent*/false, /*bChecked*/false);
6979 Возвращает WorldSettings ? WorldSettings->GetWorldPartition() : nullptr
```

<a id="sym-1361000"></a>

## UWorld::GetDataLayerManager

Source/Runtime/Engine/Private/World.cpp, строка 6982 · function

```
UDataLayerManager * UWorld::GetDataLayerManager() const
```

AST · строки 6982–6986

```
6984 Объявляет — UWorldPartition* WorldPartition = GetWorldPartition();
6985 Возвращает WorldPartition ? WorldPartition->GetDataLayerManager() : nullptr
```

