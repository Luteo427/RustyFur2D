# Записи 1510001–1511000

[По модулям](README.md) · [Предыдущий том](symbols-1510.md) · [Следующий том](symbols-1512.md)

<a id="sym-1510001"></a>

## FFileIoStore::ResolveIoRequests

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 139 · prototype

```
void FFileIoStore::ResolveIoRequests(FIoRequestList Requests,FIoRequestList & OutUnresolved)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509914)

<a id="sym-1510002"></a>

## FFileIoStore::CancelIoRequest

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 140 · prototype

```
void FFileIoStore::CancelIoRequest(FIoRequestImpl * Request)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509915)

<a id="sym-1510003"></a>

## FFileIoStore::UpdatePriorityForIoRequest

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 141 · prototype

```
void FFileIoStore::UpdatePriorityForIoRequest(FIoRequestImpl * Request)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509916)

<a id="sym-1510004"></a>

## FFileIoStore::DoesChunkExist

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 142 · prototype

```
bool FFileIoStore::DoesChunkExist(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509917)

<a id="sym-1510005"></a>

## FFileIoStore::GetSizeForChunk

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 143 · prototype

```
TIoStatusOr<uint64> FFileIoStore::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509918)

<a id="sym-1510006"></a>

## FFileIoStore::GetCompletedIoRequests

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 144 · prototype

```
FIoRequestImpl * FFileIoStore::GetCompletedIoRequests()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509924)

<a id="sym-1510007"></a>

## FFileIoStore::OpenMapped

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 145 · prototype

```
TIoStatusOr<FIoMappedRegion> FFileIoStore::OpenMapped(const FIoChunkId & ChunkId,const FIoReadOptions & Options)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509926)

<a id="sym-1510008"></a>

## FFileIoStore::GetName

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 146 · prototype

```
const TCHAR * FFileIoStore::GetName() const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509927)

<a id="sym-1510009"></a>

## FFileIoStore::ReopenAllFileHandles

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 147 · prototype

```
void FFileIoStore::ReopenAllFileHandles()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509928)

<a id="sym-1510010"></a>

## FFileIoStore::Init

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 149 · prototype

```
bool FFileIoStore::Init()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509934)

<a id="sym-1510011"></a>

## FFileIoStore::Run

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 150 · prototype

```
uint32 FFileIoStore::Run()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509936)

<a id="sym-1510012"></a>

## FFileIoStore::Stop

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 151 · prototype

```
void FFileIoStore::Stop()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509935)

<a id="sym-1510013"></a>

## FFileIoStore::GetThreadId

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 153 · prototype

```
uint32 FFileIoStore::GetThreadId() const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509938)

<a id="sym-1510014"></a>

## FFileIoStore::Resolve

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 157 · prototype

```
bool FFileIoStore::Resolve(FIoRequestImpl * Request)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509913)

<a id="sym-1510015"></a>

## FFileIoStore::OnNewPendingRequestsAdded

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 158 · prototype

```
void FFileIoStore::OnNewPendingRequestsAdded()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509929)

<a id="sym-1510016"></a>

## FFileIoStore::ReadBlocks

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 159 · prototype

```
void FFileIoStore::ReadBlocks(FFileIoStoreResolvedRequest & ResolvedRequest)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509930)

<a id="sym-1510017"></a>

## FFileIoStore::FreeBuffer

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 160 · prototype

```
void FFileIoStore::FreeBuffer(FFileIoStoreBuffer & Buffer)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509931)

<a id="sym-1510018"></a>

## FFileIoStore::AllocCompressionContext

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 161 · prototype

```
FFileIoStoreCompressionContext * FFileIoStore::AllocCompressionContext()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509932)

<a id="sym-1510019"></a>

## FFileIoStore::FreeCompressionContext

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 162 · prototype

```
void FFileIoStore::FreeCompressionContext(FFileIoStoreCompressionContext * CompressionContext)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509933)

<a id="sym-1510020"></a>

## FFileIoStore::ScatterBlock

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 163 · prototype

```
void FFileIoStore::ScatterBlock(FFileIoStoreCompressedBlock * CompressedBlock,bool bIsAsync)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509919)

<a id="sym-1510021"></a>

## FFileIoStore::CompleteDispatcherRequest

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 164 · prototype

```
void FFileIoStore::CompleteDispatcherRequest(FFileIoStoreResolvedRequest * ResolvedRequest)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509920)

<a id="sym-1510022"></a>

## FFileIoStore::FinalizeCompressedBlock

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 165 · prototype

```
void FFileIoStore::FinalizeCompressedBlock(FFileIoStoreCompressedBlock * CompressedBlock)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509921)

<a id="sym-1510023"></a>

## FFileIoStore::StopThread

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 166 · prototype

```
void FFileIoStore::StopThread()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509908)

<a id="sym-1510024"></a>

## CreateIoDispatcherFileBackend

Source/Runtime/PakFile/Private/IoDispatcherFileBackend.h, строка 195 · prototype

```
TSharedRef<FFileIoStore> CreateIoDispatcherFileBackend()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509937)

<a id="sym-1510025"></a>

## LLM_DEFINE_TAG

Source/Runtime/PakFile/Private/PakFile.cpp, строка 23 · prototype

```
LLM_DEFINE_TAG(PakSharedReaders)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1510026"></a>

## GetPakchunkIndexFromPakFile

Source/Runtime/PakFile/Private/PakFile.cpp, строка 25 · prototype

```
int32 GetPakchunkIndexFromPakFile(const FString &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1510027"></a>

## ShouldCheckPak

Source/Runtime/PakFile/Private/PakFile.cpp, строка 26 · prototype

```
bool ShouldCheckPak()
```

Реализация для этой записи пока не установлена.

<a id="sym-1510028"></a>

## DecryptData

Source/Runtime/PakFile/Private/PakFile.cpp, строка 27 · prototype

```
void DecryptData(uint8 *,uint64,FGuid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1510029"></a>

## LegacyMemFnv64

Source/Runtime/PakFile/Private/PakFile.cpp, строка 36 · function

```
uint64 LegacyMemFnv64(const void * InData,int32 Length,uint64 InOffset)
```

AST · строки 36–52

```
39 Объявляет — static const uint64 Offset = 0x00000100000001b3;
40 Объявляет — static const uint64 Prime = 0xcbf29ce484222325;
42 Объявляет — const uint8* __restrict Data = (uint8*)InData;
44 Объявляет — uint64 Fnv = Offset + InOffset;
45 Цикл — for (; Length; --Length)
47   Обновляет Fnv операцией ^= с *Data++
48   Обновляет Fnv операцией *= с Prime
51 Возвращает Fnv
```

<a id="sym-1510030"></a>

## FPakFile::FIndexSettings::FIndexSettings

Source/Runtime/PakFile/Private/PakFile.cpp, строка 58 · function

```
FPakFile::FIndexSettings::FIndexSettings()
```

AST · строки 58–94

```
60 Записывает в bKeepFullDirectory значение true
61 Записывает в bValidatePruning значение false
62 Записывает в bDelayPruning значение false
63 Записывает в bWritePathHashIndex значение true
64 Записывает в bWriteFullDirectoryIndex значение true
67 Если (FPakPlatformFile::GetPakSetIndexSettingsDelegate().IsBound())
69   Вызывает FPakPlatformFile::GetPakSetIndexSettingsDelegate().Execute(bKeepFullDirectory, bValidatePruning, bDelayPruning)
73 Ветка препроцессора — #if !UE_BUILD_SHIPPING
74   Вызывает GConfig->GetBool(TEXT("Pak"), TEXT("WritePathHashIndex"), bWritePathHashIndex, GEngineIni)
75   Вызывает GConfig->GetBool(TEXT("Pak"), TEXT("WriteFullDirectoryIndex"), bWriteFullDirectoryIndex, GEngineIni)
78 Ветка препроцессора — #if IS_PROGRAM || WITH_EDITOR
80   Записывает в bKeepFullDirectory значение true
81   Ветка препроцессора — #else
82     Записывает в bKeepFullDirectory значение bKeepFullDirectory || !FPlatformProperties::RequiresCookedData()
84 Ветка препроцессора — #if !UE_BUILD_SHIPPING
85   Объявляет — const TCHAR* CommandLine = FCommandLine::Get();
86   Вызывает FParse::Bool(CommandLine, TEXT("ForcePakKeepFullDirectory="), bKeepFullDirectory)
87   Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING_VALIDATE
88     Вызывает FParse::Bool(CommandLine, TEXT("ForcePakValidatePruning="), bValidatePruning)
89     Вызывает FParse::Bool(CommandLine, TEXT("ForcePakDelayPruning="), bDelayPruning)
91   Вызывает FParse::Bool(CommandLine, TEXT("ForcePakWritePathHashIndex="), bWritePathHashIndex)
92   Вызывает FParse::Bool(CommandLine, TEXT("ForcePakWriteFullDirectoryIndex="), bWriteFullDirectoryIndex)
```

<a id="sym-1510031"></a>

## FPakFile::FPakFile

Source/Runtime/PakFile/Private/PakFile.cpp, строка 106 · function

```
FPakFile::FPakFile(const TCHAR * Filename,bool bIsSigned)
```

AST · строки 106–136

```
107 Инициализирует — : PakFilename(Filename) , PakFilenameName(Filename) , PathHashSeed(0) , NumEntries(0) , CachedTotalSize(0) , bSigned(bIsSigned) , bIsValid(false) , bHasPathHashIndex(false) , bHasFullDirectoryIndex(false) #if ENABLE_PAKFILE_RUNTIME_PRUNING , bWillPruneDirectoryIndex(false) , bNeedsLegacyPruning(false) #endif #if ENABLE_PAKFILE_USE_DIRECTORY_TREE , bUseDirectoryTree(false) #endif , PakchunkIndex(GetPakchunkIndexFromPakFile(Filename)) , MappedFileHandle(nullptr) , CacheType(FPakFile::ECacheType::Shared) , CacheIndex(-1) , UnderlyingCacheTrimDisabled(false) , bIsMounted(false)
130 Объявляет — FSharedPakReader Reader = GetSharedReader(NULL);
131 Если (Reader)
133   Записывает в Timestamp значение IFileManager::Get().GetTimeStamp(Filename)
134   Вызывает Initialize(Reader.GetArchive())
```

<a id="sym-1510032"></a>

## FPakFile::FPakFile

Source/Runtime/PakFile/Private/PakFile.cpp, строка 139 · function

```
FPakFile::FPakFile(IPlatformFile * LowerLevel,const TCHAR * Filename,bool bIsSigned,bool bLoadIndex)
```

AST · строки 139–169

```
140 Инициализирует — : PakFilename(Filename) , PakFilenameName(Filename) , PathHashSeed(0) , NumEntries(0) , CachedTotalSize(0) , bSigned(bIsSigned) , bIsValid(false) , bHasPathHashIndex(false) , bHasFullDirectoryIndex(false) #if ENABLE_PAKFILE_RUNTIME_PRUNING , bWillPruneDirectoryIndex(false) , bNeedsLegacyPruning(false) #endif #if ENABLE_PAKFILE_USE_DIRECTORY_TREE , bUseDirectoryTree(false) #endif , PakchunkIndex(GetPakchunkIndexFromPakFile(Filename)) , MappedFileHandle(nullptr) , CacheType(FPakFile::ECacheType::Shared) , CacheIndex(-1) , UnderlyingCacheTrimDisabled(false) , bIsMounted(false)
163 Объявляет — FSharedPakReader Reader = GetSharedReader(LowerLevel);
164 Если (Reader)
166   Записывает в Timestamp значение LowerLevel->GetTimeStamp(Filename)
167   Вызывает Initialize(Reader.GetArchive(), bLoadIndex)
```

<a id="sym-1510033"></a>

## FPakFile::FPakFile

Source/Runtime/PakFile/Private/PakFile.cpp, строка 172 · function

```
FPakFile::FPakFile(FArchive * Archive)
```

AST · строки 172–194

```
173 Инициализирует — : PathHashSeed(0) , NumEntries(0) , bSigned(false) , bIsValid(false) , bHasPathHashIndex(false) , bHasFullDirectoryIndex(false) #if ENABLE_PAKFILE_RUNTIME_PRUNING , bWillPruneDirectoryIndex(false) , bNeedsLegacyPruning(false) #endif #if ENABLE_PAKFILE_USE_DIRECTORY_TREE , bUseDirectoryTree(false) #endif , PakchunkIndex(INDEX_NONE) , MappedFileHandle(nullptr) , CacheType(FPakFile::ECacheType::Shared) , CacheIndex(-1) , UnderlyingCacheTrimDisabled(false) , bIsMounted(false)
193 Вызывает Initialize(*Archive)
```

<a id="sym-1510034"></a>

## FPakFile::~FPakFile

Source/Runtime/PakFile/Private/PakFile.cpp, строка 197 · function

```
FPakFile::~FPakFile()
```

AST · строки 197–199

```
198 Пустое тело функции.
```

<a id="sym-1510035"></a>

## FPakFile::PassedSignatureChecks

Source/Runtime/PakFile/Private/PakFile.cpp, строка 201 · function

```
bool FPakFile::PassedSignatureChecks() const
```

AST · строки 201–204

```
203 Возвращает Decryptor.IsValid() && Decryptor->IsValid()
```

<a id="sym-1510036"></a>

## FPakFile::CreatePakReader

Source/Runtime/PakFile/Private/PakFile.cpp, строка 206 · function

```
FArchive * FPakFile::CreatePakReader(IPlatformFile * LowerLevel,const TCHAR * Filename)
```

AST · строки 206–270

```
208 Объявляет — auto MakeArchive = [&]() -> FArchive* { if (LowerLevel) { if( IFileHandle* Handle = LowerLevel->OpenRead(Filename) ) { return new FArchiveFileReaderGeneric(Handle, Filename, Handle->Size()); } else { return nullptr; } } else { return IFileManager::Get().CreateFileReader(Filename); } };
226 Объявляет — bool bNeedsDecryptor = false;
227 Если (FPlatformProperties::RequiresCookedData())
229   Объявляет — bool bShouldCheckSignature = bSigned || FParse::Param(FCommandLine::Get(), TEXT("signedpak")) || FParse::Param(FCommandLine::Get(), TEXT("signed"));
230   Ветка препроцессора — #if !UE_BUILD_SHIPPING
231     Обновляет bShouldCheckSignature операцией &= с !FParse::Param(FCommandLine::Get(), TEXT("FileOpenLog"))
233   Если (bShouldCheckSignature)
235     Записывает в bNeedsDecryptor значение true
239 Если (bNeedsDecryptor && !Decryptor.IsValid())
241   Объявляет — TUniquePtr<FArchive> DecryptorReader{ MakeArchive() };
242   Если (DecryptorReader.IsValid())
244     Записывает в Decryptor значение MakeUnique<FChunkCacheWorker>(MoveTemp(DecryptorReader), Filename)
247   Если (!Decryptor.IsValid() || !Decryptor->IsValid())
249     Возвращает nullptr
254 Вызывает check(!bNeedsDecryptor || Decryptor.IsValid())
256 Объявляет — TUniquePtr<FArchive> Archive{ MakeArchive() };
257 Если (!Archive.IsValid())
259   Возвращает nullptr
262 Если (Decryptor.IsValid())
264   Возвращает new FSignedArchiveReader(Archive.Release(), Decryptor.Get())
266 Иначе
268   Возвращает Archive.Release()
```

<a id="sym-1510037"></a>

## FPakFile::CreatePakReader::__anon6d6dc27a0102

Source/Runtime/PakFile/Private/PakFile.cpp, строка 208 · function

```
FArchive * FPakFile::CreatePakReader::__anon6d6dc27a0102()
```

Лямбда AST · строки 208–224

```
208 Захват лямбды — [&]
209 Если (LowerLevel)
211   Если ( IFileHandle* Handle = LowerLevel->OpenRead(Filename) )
213     Возвращает new FArchiveFileReaderGeneric(Handle, Filename, Handle->Size())
215   Иначе
217     Возвращает nullptr
220 Иначе
222   Возвращает IFileManager::Get().CreateFileReader(Filename)
```

<a id="sym-1510038"></a>

## FPakFile::Initialize

Source/Runtime/PakFile/Private/PakFile.cpp, строка 272 · function

```
void FPakFile::Initialize(FArchive & Reader,bool bLoadIndex)
```

AST · строки 272–345

```
274 Записывает в CachedTotalSize значение Reader.TotalSize()
275 Объявляет — bool bShouldLoad = false;
276 Объявляет — int32 CompatibleVersion = FPakInfo::PakFile_Version_Latest;
278 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/PakFile"))
282 Операция — CompatibleVersion++
283 Объявляет — int64 FileInfoPos = -1;
284 Тело цикла — do
287   Операция — CompatibleVersion--
289   Записывает в FileInfoPos значение CachedTotalSize - Info.GetSerializedSize(CompatibleVersion)
290   Если (FileInfoPos >= 0)
292     Вызывает Reader.Seek(FileInfoPos)
293     Вызывает Reader.Precache(FileInfoPos, 0)
295     Вызывает SCOPED_BOOT_TIMING("PakFile_SerilizeTrailer")
298     Вызывает Info.Serialize(Reader, CompatibleVersion)
299     Если (Info.Magic == FPakInfo::PakFile_Magic)
301       Записывает в bShouldLoad значение true
284 Условие продолжения — (!bShouldLoad && CompatibleVersion >= FPakInfo::PakFile_Version_Initial)
306 Если (bShouldLoad)
308   Вызывает UE_CLOGF(Info.Magic != FPakInfo::PakFile_Magic, LogPakFile, Fatal, "Trailing magic number (%ud) in '%ls' is different than the expected one. Verify your installation.", Info.Magic, *PakFilename)
309   Вызывает UE_CLOG(!(Info.Version >= FPakInfo::PakFile_Version_Initial && Info.Version <= CompatibleVersion), LogPakFile, Fatal, TEXT("Invalid pak file version (%d) in '%s'. Verify your installation."), Info.Version, *PakFilename)
310   Вызывает UE_CLOG(!(Info.IndexOffset >= 0 && Info.IndexOffset < CachedTotalSize), LogPakFile, Fatal, TEXT("Index offset for pak file '%s' is invalid (%lld is bigger than file size %lld)"), *PakFilename, Info.IndexOffset, CachedTotalSize)
311   Вызывает UE_CLOG(!((Info.IndexOffset + Info.IndexSize) >= 0 && (Info.IndexOffset + Info.IndexSize) <= CachedTotalSize), LogPakFile, Fatal, TEXT("Index end offset for pak file '%s' is invalid (%lld)"), *PakFilename, Info.IndexOffset + Info.IndexSize)
314   Если (!Info.EncryptionKeyGuid.IsValid() || UE::FEncryptionKeyManager::Get().ContainsKey(Info.EncryptionKeyGuid))
316     Если (bLoadIndex)
318       Вызывает LoadIndex(Reader)
321     Если (ShouldCheckPak())
323       Вызывает ensure(Check())
327   Если (Decryptor.IsValid())
329     Объявляет — TSharedPtr<const FPakSignatureFile, ESPMode::ThreadSafe> SignatureFile = Decryptor->GetSignatures();
330     Если (SignatureFile->SignatureData.Num() == UE_ARRAY_COUNT(FSHAHash::Hash))
332       Записывает в bIsValid значение (FMemory::Memcmp(SignatureFile->SignatureData.GetData(), Info.IndexHash.Hash, SignatureFile->SignatureData.Num()) == 0)
334     Иначе
336       Записывает в bIsValid значение false
339   Иначе
342     Записывает в bIsValid значение true
```

<a id="sym-1510039"></a>

## FPakFile::LoadIndex

Source/Runtime/PakFile/Private/PakFile.cpp, строка 347 · function

```
void FPakFile::LoadIndex(FArchive & Reader)
```

AST · строки 347–402

```
349 Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
350   Записывает в bUseDirectoryTree значение GPak_UseDirectoryTreeForPakSearch
351   Объявляет — bool bStoreDirectoryTree = bUseDirectoryTree;
352   Объявляет — bool bStoreDirectoryTMap = !bUseDirectoryTree;
353   Ветка препроцессора — #if !UE_BUILD_SHIPPING
354     Обновляет bStoreDirectoryTMap операцией |= с GPak_ValidateDirectoryTreeSearchConsistency
356   Ветка препроцессора — #else // !ENABLE_PAKFILE_USE_DIRECTORY_TREE
357     Объявляет — constexpr bool bStoreDirectoryTMap = true;
358     Объявляет — constexpr bool bStoreDirectoryTree = false;
361 Если (Info.Version >= FPakInfo::PakFile_Version_PathHashIndex)
363   Если (!LoadIndexInternal(Reader, DirectoryIndex, DirectoryTreeIndex, PrunedDirectoryIndex, PrunedDirectoryTreeIndex, bStoreDirectoryTMap, bStoreDirectoryTree))
367     Если (!LoadIndexInternal(Reader, DirectoryIndex, DirectoryTreeIndex, PrunedDirectoryIndex, PrunedDirectoryTreeIndex, bStoreDirectoryTMap, bStoreDirectoryTree))
370       Вызывает UE_LOGF(LogPakFile, Fatal, "Corrupt pak index detected on pak file: %ls", *PakFilename)
374 Иначе
376   Вызывает SCOPED_BOOT_TIMING("PakFile_LoadLegacy")
377   Объявляет — FDirectoryIndex LoadedTMap;
378   Если (!LoadLegacyIndex(Reader, LoadedTMap))
381     Если (!LoadLegacyIndex(Reader, LoadedTMap))
383       Вызывает UE_LOGF(LogPakFile, Fatal, "Corrupt pak index detected on pak file: %ls", *PakFilename)
386   Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
387     Если (bStoreDirectoryTree)
389       Цикл — for (TMap<FString, FPakDirectory>::TIterator It(LoadedTMap); It; ++It)
391         Записывает в DirectoryTreeIndex.FindOrAdd(It->Key) значение bStoreDirectoryTMap ? FPakDirectory(It->Value) : MoveTemp(It->Value)
394       Вызывает DirectoryTreeIndex.Shrink()
397   Если (bStoreDirectoryTMap)
399     Записывает в DirectoryIndex значение MoveTemp(LoadedTMap)
```

<a id="sym-1510040"></a>

## FPakFile::LoadIndexInternal

Source/Runtime/PakFile/Private/PakFile.cpp, строка 404 · function

```
bool FPakFile::LoadIndexInternal(FArchive & Reader,FDirectoryIndex & OutDirectoryTMap,FDirectoryTreeIndex & OutDirectoryTree,FDirectoryIndex & OutPrunedDirectoryTMap,FDirectoryTreeIndex & OutPrunedDirectoryTree,bool bStoreDirectoryTMap,bool bStoreDirectoryTree)
```

AST с фрагментами · строки 404–697

```
408 Записывает в bHasPathHashIndex значение false
409 Записывает в bHasFullDirectoryIndex значение false
410 Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING
411   Записывает в bNeedsLegacyPruning значение false
412   Записывает в bWillPruneDirectoryIndex значение false
415 Объявляет — FGuardedInt64 IndexEndPosition = FGuardedInt64(Info.IndexOffset) + Info.IndexSize;
416 Если (Info.IndexOffset < 0 || Info.IndexSize < 0 || IndexEndPosition.InvalidOrGreaterThan(CachedTotalSize) || IntFitsIn<int32>(Info.IndexSize) == false)
421   Вызывает UE_LOGF(LogPakFile, Fatal, "Corrupted index offset in pak file.")
422   Возвращает false
425 Объявляет — TArray<uint8> PrimaryIndexData;
426 Вызывает Reader.Seek(Info.IndexOffset)
427 Вызывает PrimaryIndexData.SetNum((int32)(Info.IndexSize))
429 Вызывает SCOPED_BOOT_TIMING("PakFile_LoadPrimaryIndex")
430 Вызывает Reader.Serialize(PrimaryIndexData.GetData(), Info.IndexSize)
433 Объявляет — FSHAHash ComputedHash;
435 Вызывает SCOPED_BOOT_TIMING("PakFile_HashPrimaryIndex")
436 Если (!DecryptAndValidateIndex(Reader, PrimaryIndexData, Info.IndexHash, ComputedHash))
438   Вызывает UE_LOGF(LogPakFile, Log, "Corrupt pak PrimaryIndex detected!")
439   Вызывает UE_LOGF(LogPakFile, Log, " Filename: %ls", *PakFilename)
440   Вызывает UE_LOGF(LogPakFile, Log, " Encrypted: %d", Info.bEncryptedIndex)
441   Вызывает UE_LOGF(LogPakFile, Log, " Total Size: %lld", Reader.TotalSize())
442   Вызывает UE_LOGF(LogPakFile, Log, " Index Offset: %lld", Info.IndexOffset)
443   Вызывает UE_LOGF(LogPakFile, Log, " Index Size: %lld", Info.IndexSize)
444   Вызывает UE_LOGF(LogPakFile, Log, " Stored Index Hash: %ls", *Info.IndexHash.ToString())
445   Вызывает UE_LOGF(LogPakFile, Log, " Computed Index Hash: %ls", *ComputedHash.ToString())
446   Возвращает false
450 Объявляет — FMemoryReader PrimaryIndexReader(PrimaryIndexData);
453 Записывает в NumEntries значение 0
454 Операция — PrimaryIndexReader << MountPoint
458 Если (MountPoint.Len() > 65535)
460   Вызывает UE_LOGF(LogPakFile, Error, "Corrupt pak index data: MountPoint path is longer than 65k")
461   Возвращает false
464 Вызывает MakeDirectoryFromPath(MountPoint)
465 Операция — PrimaryIndexReader << NumEntries
466 Если (NumEntries < 0)
468   Вызывает UE_LOGF(LogPakFile, Error, "Corrupt pak index data: Negative entries count in pak file.")
469   Возвращает false
471 Операция — PrimaryIndexReader << PathHashSeed
473 Объявляет — bool bReaderHasPathHashIndex = false;
474 Объявляет — int64 PathHashIndexOffset = INDEX_NONE;
475 Объявляет — int64 PathHashIndexSize = 0;
476 Объявляет — FSHAHash PathHashIndexHash;
477 Операция — PrimaryIndexReader << bReaderHasPathHashIndex
478 Если (bReaderHasPathHashIndex)
480   Операция — PrimaryIndexReader << PathHashIndexOffset
481   Операция — PrimaryIndexReader << PathHashIndexSize
482   Операция — PrimaryIndexReader << PathHashIndexHash
483   Записывает в bReaderHasPathHashIndex значение bReaderHasPathHashIndex && PathHashIndexOffset != INDEX_NONE
486 Объявляет — bool bReaderHasFullDirectoryIndex = false;
487 Объявляет — int64 FullDirectoryIndexOffset = INDEX_NONE;
488 Объявляет — int64 FullDirectoryIndexSize = 0;
489 Объявляет — FSHAHash FullDirectoryIndexHash;
490 Операция — PrimaryIndexReader << bReaderHasFullDirectoryIndex
491 Если (bReaderHasFullDirectoryIndex)
493   Операция — PrimaryIndexReader << FullDirectoryIndexOffset
494   Операция — PrimaryIndexReader << FullDirectoryIndexSize
495   Операция — PrimaryIndexReader << FullDirectoryIndexHash
496   Записывает в bReaderHasFullDirectoryIndex значение bReaderHasFullDirectoryIndex && FullDirectoryIndexOffset != INDEX_NONE
499 Вызывает SCOPED_BOOT_TIMING("PakFile_SerializeEncodedEntries")
500 Операция — PrimaryIndexReader << EncodedPakEntries
503 Объявляет — int32 FilesNum = 0;
504 Операция — PrimaryIndexReader << FilesNum
505 Если (FilesNum < 0)
508   Вызывает UE_LOGF(LogPakFile, Log, "Corrupt pak PrimaryIndex detected!")
509   Вызывает UE_LOGF(LogPakFile, Log, " FilesNum: %d", FilesNum)
510   Возвращает false
512 Вызывает Files.SetNum(FilesNum)
513 Если (FilesNum > 0)
515   Вызывает SCOPED_BOOT_TIMING("PakFile_SerializeUnencodedEntries")
516   Объявляет — FPakEntry* FileEntries = Files.GetData();
517   Цикл — for (int32 FileIndex = 0; FileIndex < FilesNum; ++FileIndex)
519     Вызывает FileEntries[FileIndex].Serialize(PrimaryIndexReader, Info.Version)
524 Объявляет — bool bWillUseFullDirectoryIndex;
525 Объявляет — bool bWillUsePathHashIndex;
526 Объявляет — bool bReadFullDirectoryIndex;
527 Если (bReaderHasPathHashIndex && bReaderHasFullDirectoryIndex)
529   Записывает в bWillUseFullDirectoryIndex значение IsPakKeepFullDirectory()
530   Записывает в bWillUsePathHashIndex значение !bWillUseFullDirectoryIndex
531   Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING
532     Объявляет — bool bWantToReadFullDirectoryIndex = IsPakKeepFullDirectory() || IsPakValidatePruning() || IsPakDelayPruning();
533     Ветка препроцессора — #else
534       Объявляет — bool bWantToReadFullDirectoryIndex = IsPakKeepFullDirectory();
536   Записывает в bReadFullDirectoryIndex значение bReaderHasFullDirectoryIndex && bWantToReadFullDirectoryIndex
538 Иначе
538   Если (bReaderHasPathHashIndex)
540     Записывает в bWillUsePathHashIndex значение true
541     Записывает в bWillUseFullDirectoryIndex значение false
542     Записывает в bReadFullDirectoryIndex значение false
544   Иначе
544     Если (bReaderHasFullDirectoryIndex)
547       Записывает в bWillUsePathHashIndex значение false
548       Записывает в bWillUseFullDirectoryIndex значение true
549       Записывает в bReadFullDirectoryIndex значение true
551     Иначе
554       Вызывает UE_LOGF(LogPakFile, Log, "Corrupt pak PrimaryIndex detected!")
555       Вызывает UE_LOGF(LogPakFile, Log, " bReaderHasPathHashIndex: false")
556       Вызывает UE_LOGF(LogPakFile, Log, " bReaderHasFullDirectoryIndex: false")
557       Возвращает false
561 Объявляет — TArray<uint8> PathHashIndexData;
562 Объявляет — FMemoryReader PathHashIndexReader(PathHashIndexData);
563 Если (bWillUsePathHashIndex)
565   Объявляет — FGuardedInt64 PathHashIndexEndPosition = FGuardedInt64(PathHashIndexOffset) + PathHashIndexSize;
566   Если (PathHashIndexOffset < 0 || PathHashIndexSize < 0 || PathHashIndexEndPosition.InvalidOrGreaterThan(CachedTotalSize) || IntFitsIn<int32>(PathHashIndexSize) == false)
572     Вызывает UE_LOGF(LogPakFile, Log, "Corrupt pak PrimaryIndex detected!")
573     Вызывает UE_LOGF(LogPakFile, Log, " Filename: %ls", *PakFilename)
574     Вызывает UE_LOGF(LogPakFile, Log, " Total Size: %lld", Reader.TotalSize())
575     Вызывает UE_LOGF(LogPakFile, Log, " PathHashIndexOffset : %lld", PathHashIndexOffset)
576     Вызывает UE_LOGF(LogPakFile, Log, " PathHashIndexSize: %lld", PathHashIndexSize)
577     Возвращает false
579   Вызывает Reader.Seek(PathHashIndexOffset)
580   Вызывает PathHashIndexData.SetNum((int32)(PathHashIndexSize))
582   Вызывает SCOPED_BOOT_TIMING("PakFile_LoadPathHashIndex")
583   Вызывает Reader.Serialize(PathHashIndexData.GetData(), PathHashIndexSize)
587   Вызывает SCOPED_BOOT_TIMING("PakFile_HashPathHashIndex")
588   Если (!DecryptAndValidateIndex(Reader, PathHashIndexData, PathHashIndexHash, ComputedHash))
590     Вызывает UE_LOGF(LogPakFile, Log, "Corrupt pak PathHashIndex detected!")
591     Вызывает UE_LOGF(LogPakFile, Log, " Filename: %ls", *PakFilename)
592     Вызывает UE_LOGF(LogPakFile, Log, " Encrypted: %d", Info.bEncryptedIndex)
593     Вызывает UE_LOGF(LogPakFile, Log, " Total Size: %lld", Reader.TotalSize())
594     Вызывает UE_LOGF(LogPakFile, Log, " Index Offset: %lld", FullDirectoryIndexOffset)
595     Вызывает UE_LOGF(LogPakFile, Log, " Index Size: %lld", FullDirectoryIndexSize)
596     Вызывает UE_LOGF(LogPakFile, Log, " Stored Index Hash: %ls", *PathHashIndexHash.ToString())
597     Вызывает UE_LOGF(LogPakFile, Log, " Computed Index Hash: %ls", *ComputedHash.ToString())
598     Возвращает false
603   Вызывает SCOPED_BOOT_TIMING("PakFile_SerializePathHashIndex")
604   Операция — PathHashIndexReader << PathHashIndex
606   Записывает в bHasPathHashIndex значение true
609 Если (!bReadFullDirectoryIndex)
611   Вызывает check(bWillUsePathHashIndex)
614   Вызывает SCOPED_BOOT_TIMING("PakFile_SerializePrunedDirectoryIndex")
615   Вызывает LoadIndexInternal_DirectoryIndex(PathHashIndexReader, OutDirectoryTMap, OutDirectoryTree, bStoreDirectoryTMap, bStoreDirectoryTree)
618   Записывает в bHasFullDirectoryIndex значение false
619   Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING
620     Записывает в bWillPruneDirectoryIndex значение false
623 Иначе
625   Объявляет — FGuardedInt64 FullDirectoryIndexEndPosition = FGuardedInt64(FullDirectoryIndexOffset) + FullDirectoryIndexSize;
626   Если (FullDirectoryIndexOffset < 0 || FullDirectoryIndexSize < 0 || FullDirectoryIndexEndPosition.InvalidOrGreaterThan(CachedTotalSize) || IntFitsIn<int32>(FullDirectoryIndexSize) == false)
632     Вызывает UE_LOGF(LogPakFile, Log, "Corrupt pak PrimaryIndex detected!")
633     Вызывает UE_LOGF(LogPakFile, Log, " Filename: %ls", *PakFilename)
634     Вызывает UE_LOGF(LogPakFile, Log, " Total Size: %lld", Reader.TotalSize())
635     Вызывает UE_LOGF(LogPakFile, Log, " FullDirectoryIndexOffset : %lld", FullDirectoryIndexOffset )
636     Вызывает UE_LOGF(LogPakFile, Log, " FullDirectoryIndexSize: %lld", FullDirectoryIndexSize)
637     Возвращает false
639   Объявляет — TArray<uint8> FullDirectoryIndexData;
640   Вызывает Reader.Seek(FullDirectoryIndexOffset )
641   Вызывает FullDirectoryIndexData.SetNum((int32)(FullDirectoryIndexSize))
643   Вызывает SCOPED_BOOT_TIMING("PakFile_LoadDirectoryIndex")
644   Вызывает Reader.Serialize(FullDirectoryIndexData.GetData(), FullDirectoryIndexSize)
648   Вызывает SCOPED_BOOT_TIMING("PakFile_HashDirectoryIndex")
649   Если (!DecryptAndValidateIndex(Reader, FullDirectoryIndexData, FullDirectoryIndexHash, ComputedHash))
651     Вызывает UE_LOGF(LogPakFile, Log, "Corrupt pak FullDirectoryIndex detected!")
652     Вызывает UE_LOGF(LogPakFile, Log, " Filename: %ls", *PakFilename)
653     Вызывает UE_LOGF(LogPakFile, Log, " Encrypted: %d", Info.bEncryptedIndex)
654     Вызывает UE_LOGF(LogPakFile, Log, " Total Size: %lld", Reader.TotalSize())
655     Вызывает UE_LOGF(LogPakFile, Log, " Index Offset: %lld", FullDirectoryIndexOffset)
656     Вызывает UE_LOGF(LogPakFile, Log, " Index Size: %lld", FullDirectoryIndexSize)
657     Вызывает UE_LOGF(LogPakFile, Log, " Stored Index Hash: %ls", *FullDirectoryIndexHash.ToString())
658     Вызывает UE_LOGF(LogPakFile, Log, " Computed Index Hash: %ls", *ComputedHash.ToString())
659     Возвращает false
663   Объявляет — FMemoryReader SecondaryIndexReader(FullDirectoryIndexData);
665   Вызывает SCOPED_BOOT_TIMING("PakFile_SerializeDirectoryIndex")
666   Вызывает LoadIndexInternal_DirectoryIndex(SecondaryIndexReader, OutDirectoryTMap, OutDirectoryTree, bStoreDirectoryTMap, bStoreDirectoryTree)
669   Записывает в bHasFullDirectoryIndex значение true
671   Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING
672     Если (bWillUseFullDirectoryIndex)
674       Записывает в bWillPruneDirectoryIndex значение false
676     Иначе
679       Вызывает check(bWillUsePathHashIndex)
681       Вызывает SCOPED_BOOT_TIMING("PakFile_SerializePrunedDirectoryIndex")
682       Вызывает LoadIndexInternal_DirectoryIndex(PathHashIndexReader, OutPrunedDirectoryTMap, OutPrunedDirectoryTree, bStoreDirectoryTMap, bStoreDirectoryTree)
685       Записывает в bWillPruneDirectoryIndex значение true
686       Записывает в bSomePakNeedsPruning значение true
691 Вызывает UE_LOG(LogPakFile, Verbose, TEXT("PakFile PrimaryIndexSize=%" INT64_FMT), Info.IndexSize)
692 Вызывает UE_LOG(LogPakFile, Verbose, TEXT("PakFile PathHashIndexSize=%" INT64_FMT), PathHashIndexSize)
693 Вызывает UE_LOG(LogPakFile, Verbose, TEXT("PakFile FullDirectoryIndexSize=%" INT64_FMT), FullDirectoryIndexSize)
695 Вызывает check(bHasFullDirectoryIndex || bHasPathHashIndex)
696 Возвращает true
```

<a id="sym-1510041"></a>

## FPakFile::LoadIndexInternal_DirectoryIndex

Source/Runtime/PakFile/Private/PakFile.cpp, строка 699 · function

```
void FPakFile::LoadIndexInternal_DirectoryIndex(FArchive & Ar,FDirectoryIndex & OutDirectoryTMap,FDirectoryTreeIndex & OutDirectoryTree,bool bLoadIntoDirectoryTMap,bool bLoadIntoDirectoryTree)
```

AST · строки 699–762

```
702 Объявляет — FString FileName;
703 Объявляет — FString DirectoryName;
704 Объявляет — FPakEntryLocation FileData;
705 Объявляет — FPakDirectory DirectoryData;
707 Объявляет — int32 NumDirectories = 0;
708 Операция — Ar << NumDirectories
709 Вызывает OutDirectoryTMap.Reset()
710 Если (bLoadIntoDirectoryTMap)
712   Вызывает OutDirectoryTMap.Reserve(NumDirectories)
714 Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
715   Вызывает OutDirectoryTree.Empty()
717 Цикл — for (; NumDirectories > 0; --NumDirectories)
719   Операция — Ar << DirectoryName
720   Объявляет — int32 NumFiles = 0;
721   Операция — Ar << NumFiles
723   Вызывает DirectoryData.Reset()
724   Вызывает DirectoryData.Reserve(NumFiles)
726   Если (Info.Version >= FPakInfo::PakFile_Version_Utf8PakDirectory)
728     Объявляет — FUtf8String FileNameUtf8;
729     Цикл — for (; NumFiles > 0; --NumFiles)
731       Операция — Ar << FileNameUtf8
732       Операция — Ar << FileData
733       Вызывает DirectoryData.Add(MoveTemp(FileNameUtf8), FileData)
736   Иначе
738     Цикл — for (; NumFiles > 0; --NumFiles)
740       Операция — Ar << FileName
741       Операция — Ar << FileData
742       Вызывает DirectoryData.Add(FUtf8String(FileName), FileData)
746   Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
747     Если (bLoadIntoDirectoryTree)
749       Записывает в OutDirectoryTree.FindOrAdd(DirectoryName) значение bLoadIntoDirectoryTMap ? FPakDirectory(DirectoryData) : MoveTemp(DirectoryData)
754   Если (bLoadIntoDirectoryTMap)
756     Записывает в OutDirectoryTMap.FindOrAdd(DirectoryName) значение MoveTemp(DirectoryData)
759 Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
760   Вызывает OutDirectoryTree.Shrink()
```

<a id="sym-1510042"></a>

## FPakFile::SaveIndexInternal_DirectoryIndex

Source/Runtime/PakFile/Private/PakFile.cpp, строка 764 · function

```
void FPakFile::SaveIndexInternal_DirectoryIndex(FArchive & Ar,const FDirectoryIndex & DirectoryTMap)
```

AST · строки 764–780

```
766 Объявляет — int32 NumDirectories = DirectoryTMap.Num();
767 Операция — Ar << NumDirectories
768 Перебор — for (const TPair<FString, FPakDirectory>& DirPair : DirectoryTMap)
770   Операция — Ar << const_cast<FString&>(DirPair.Key)
771   Объявляет — int32 NumFiles = DirPair.Value.Num();
772   Операция — Ar << NumFiles
774   Перебор — for (const TPair<FUtf8String, FPakEntryLocation>& FilePair : DirPair.Value)
776     Операция — Ar << const_cast<FUtf8String&>(FilePair.Key)
777     Операция — Ar << const_cast<FPakEntryLocation&>(FilePair.Value)
```

<a id="sym-1510043"></a>

## FPakFile::LoadLegacyIndex

Source/Runtime/PakFile/Private/PakFile.cpp, строка 782 · function

```
bool FPakFile::LoadLegacyIndex(FArchive & Reader,FDirectoryIndex & OutDirectoryTMap)
```

AST · строки 782–892

```
784 Записывает в bHasPathHashIndex значение false
785 Записывает в bHasFullDirectoryIndex значение false
786 Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING
787   Записывает в bNeedsLegacyPruning значение false
788   Записывает в bWillPruneDirectoryIndex значение false
792 Объявляет — FGuardedInt64 IndexEndPosition = FGuardedInt64(Info.IndexOffset) + Info.IndexSize;
793 Если (Info.IndexSize < 0 || Info.IndexOffset < 0 || IndexEndPosition.InvalidOrGreaterThan(CachedTotalSize) || IntFitsIn<int32>(Info.IndexSize) == false)
798   Вызывает UE_LOGF(LogPakFile, Fatal, "Corrupted index offset/size in pak file.")
799   Возвращает false
802 Объявляет — TArray<uint8> IndexData;
803 Вызывает IndexData.SetNum((int32)(Info.IndexSize))
805 Вызывает Reader.Seek(Info.IndexOffset)
806 Вызывает Reader.Serialize(IndexData.GetData(), Info.IndexSize)
808 Объявляет — FSHAHash ComputedHash;
809 Если (!DecryptAndValidateIndex(Reader, IndexData, Info.IndexHash, ComputedHash))
811   Вызывает UE_LOGF(LogPakFile, Log, "Corrupt pak index detected!")
812   Вызывает UE_LOGF(LogPakFile, Log, " Filename: %ls", *PakFilename)
813   Вызывает UE_LOGF(LogPakFile, Log, " Encrypted: %d", Info.bEncryptedIndex)
814   Вызывает UE_LOGF(LogPakFile, Log, " Total Size: %lld", Reader.TotalSize())
815   Вызывает UE_LOGF(LogPakFile, Log, " Index Offset: %lld", Info.IndexOffset)
816   Вызывает UE_LOGF(LogPakFile, Log, " Index Size: %lld", Info.IndexSize)
817   Вызывает UE_LOGF(LogPakFile, Log, " Stored Index Hash: %ls", *Info.IndexHash.ToString())
818   Вызывает UE_LOGF(LogPakFile, Log, " Computed Index Hash: %ls", *ComputedHash.ToString())
819   Возвращает false
823 Объявляет — FMemoryReader IndexReader(IndexData);
826 Записывает в NumEntries значение 0
827 Операция — IndexReader << MountPoint
832 Если (MountPoint.Len() > 65535)
834   Вызывает UE_LOGF(LogPakFile, Error, "Corrupt pak index data: MountPoint path is longer than 65k")
835   Возвращает false
837 Операция — IndexReader << NumEntries
839 Если (NumEntries < 0)
841   Вызывает UE_LOGF(LogPakFile, Error, "Corrupt pak index data: NumEntries is negative")
842   Возвращает false
845 Вызывает MakeDirectoryFromPath(MountPoint)
847 Объявляет — FPakEntryPair PakEntryPair;
848 Объявляет — auto ReadNextEntry = [&PakEntryPair, &IndexReader, this]() -> FPakEntryPair& { IndexReader << PakEntryPair.Filename; PakEntryPair.Info.Reset(); PakEntryPair.Info.Serialize(IndexReader, this->Info.Version); return PakEntryPair; };
856 Объявляет — TMap<uint64, FString> CollisionDetection;
857 Объявляет — int32 NumEncodedEntries = 0;
858 Объявляет — int32 NumDeletedEntries = 0;
859 Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING
860   Объявляет — bool bCreatePathHash = !IsPakKeepFullDirectory();
861   Ветка препроцессора — #else
863     Объявляет — bool bCreatePathHash = false;
865 Объявляет — FPathHashIndex* PathHashToWrite = bCreatePathHash ? &PathHashIndex : nullptr;
866 Вызывает FPakFile::EncodePakEntriesIntoIndex(NumEntries, ReadNextEntry, *PakFilename, Info, MountPoint, NumEncodedEntries, NumDeletedEntries, &PathHashSeed, &OutDirectoryTMap, PathHashToWrite, EncodedPakEntries, Files, &CollisionDetection, Info.Version)
868 Вызывает check(NumEncodedEntries + Files.Num() + NumDeletedEntries == NumEntries)
869 Вызывает Files.Shrink()
870 Вызывает EncodedPakEntries.Shrink()
872 Записывает в bHasPathHashIndex значение bCreatePathHash
873 Записывает в bHasFullDirectoryIndex значение true
874 Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING
875   Если (!IsPakKeepFullDirectory())
877     Записывает в bNeedsLegacyPruning значение true
878     Записывает в bWillPruneDirectoryIndex значение true
879     Записывает в bSomePakNeedsPruning значение true
883   Иначе
885     Записывает в bNeedsLegacyPruning значение false
886     Записывает в bWillPruneDirectoryIndex значение false
890 Вызывает check(bHasFullDirectoryIndex || bHasPathHashIndex)
891 Возвращает true
```

<a id="sym-1510044"></a>

## FPakFile::LoadLegacyIndex::__anon6d6dc27a0202

Source/Runtime/PakFile/Private/PakFile.cpp, строка 849 · function

```
FPakEntryPair & FPakFile::LoadLegacyIndex::__anon6d6dc27a0202()
```

Лямбда AST · строки 849–854

```
848 Захват лямбды — [&PakEntryPair, &IndexReader, this]
850 Операция — IndexReader << PakEntryPair.Filename
851 Вызывает PakEntryPair.Info.Reset()
852 Вызывает PakEntryPair.Info.Serialize(IndexReader, this->Info.Version)
853 Возвращает PakEntryPair
```

<a id="sym-1510045"></a>

## FPakFile::DecryptAndValidateIndex

Source/Runtime/PakFile/Private/PakFile.cpp, строка 894 · function

```
bool FPakFile::DecryptAndValidateIndex(FArchive & Reader,TArray<uint8> & IndexData,FSHAHash & InExpectedHash,FSHAHash & OutActualHash)
```

AST · строки 894–905

```
897 Если (Info.bEncryptedIndex)
899   Вызывает DecryptData(IndexData.GetData(), IndexData.Num(), Info.EncryptionKeyGuid)
903 Вызывает FSHA1::HashBuffer(IndexData.GetData(), IndexData.Num(), OutActualHash.Hash)
904 Возвращает InExpectedHash == OutActualHash
```

<a id="sym-1510046"></a>

## FPakFile::HashPath

Source/Runtime/PakFile/Private/PakFile.cpp, строка 907 · function

```
uint64 FPakFile::HashPath(const TCHAR * RelativePathFromMount,uint64 Seed,int32 PakFileVersion)
```

AST · строки 907–919

```
909 Объявляет — FString LowercaseRelativePath(RelativePathFromMount);
910 Вызывает LowercaseRelativePath.ToLowerInline()
911 Если (PakFileVersion >= FPakInfo::PakFile_Version_Fnv64BugFix)
913   Возвращает FFnv::MemFnv64(*LowercaseRelativePath, LowercaseRelativePath.Len() * sizeof(TCHAR), Seed)
915 Иначе
917   Возвращает LegacyMemFnv64(*LowercaseRelativePath, LowercaseRelativePath.Len() * sizeof(TCHAR), Seed)
```

<a id="sym-1510047"></a>

## FPakFile::EncodePakEntriesIntoIndex

Source/Runtime/PakFile/Private/PakFile.cpp, строка 921 · function

```
void FPakFile::EncodePakEntriesIntoIndex(int32 InNumEntries,const ReadNextEntryFunction & InReadNextEntry,const TCHAR * InPakFilename,const FPakInfo & InPakInfo,const FString & MountPoint,int32 & OutNumEncodedEntries,int32 & OutNumDeletedEntries,uint64 * OutPathHashSeed,FDirectoryIndex * OutDirectoryIndex,FPathHashIndex * OutPathHashIndex,TArray<uint8> & OutEncodedPakEntries,TArray<FPakEntry> & OutNonEncodableEntries,TMap<uint64,FString> * InOutCollisionDetection,int32 PakFileVersion)
```

AST · строки 921–975

```
926 Объявляет — uint64 PathHashSeed = 0;
927 Если (OutPathHashSeed || OutPathHashIndex)
929   Объявляет — FString LowercasePakFilename(InPakFilename);
930   Вызывает LowercasePakFilename.ToLowerInline()
931   Записывает в PathHashSeed значение FCrc::StrCrc32(*LowercasePakFilename)
932   Если (OutPathHashSeed)
934     Записывает в *OutPathHashSeed значение PathHashSeed
938 Записывает в OutNumEncodedEntries значение 0
939 Записывает в OutNumDeletedEntries значение 0
940 Объявляет — FMemoryWriter CompressedEntryWriter(OutEncodedPakEntries);
941 Цикл — for (int32 EntryCount = 0; EntryCount < InNumEntries; ++EntryCount)
943   Объявляет — FPakEntryPair& Pair = InReadNextEntry();
945   Объявляет — const FPakEntry& PakEntry = Pair.Info;
946   Объявляет — FPakEntryLocation EntryLocation;
947   Если (!PakEntry.IsDeleteRecord())
949     Записывает в EntryLocation значение FPakEntryLocation::CreateFromOffsetIntoEncoded(OutEncodedPakEntries.Num())
950     Если (EncodePakEntry(CompressedEntryWriter, PakEntry, InPakInfo))
952       Операция — ++OutNumEncodedEntries
954     Иначе
956       Объявляет — int32 ListIndex = OutNonEncodableEntries.Num();
957       Записывает в EntryLocation значение FPakEntryLocation::CreateFromListIndex(ListIndex)
958       Вызывает OutNonEncodableEntries.Add(PakEntry)
961       Объявляет — FPakEntry& StoredPakEntry = OutNonEncodableEntries[ListIndex];
962       Вызывает FMemory::Memset(StoredPakEntry.Hash, 0)
963       Записывает в StoredPakEntry.Verified значение true
966   Иначе
968     Операция — ++OutNumDeletedEntries
972   Вызывает AddEntryToIndex(Pair.Filename, EntryLocation, MountPoint, PathHashSeed, OutDirectoryIndex, nullptr /* DirectoryTreeIndex */, OutPathHashIndex, InOutCollisionDetection, PakFileVersion)
```

<a id="sym-1510048"></a>

## FPakFile::PruneDirectoryIndex

Source/Runtime/PakFile/Private/PakFile.cpp, строка 977 · function

```
void FPakFile::PruneDirectoryIndex(FDirectoryIndex & InOutDirectoryIndex,FDirectoryIndex * InPrunedDirectoryIndex,const FString & MountPoint)
```

Передаёт управление PruneDirectoryIndexInternal с аргументами &InOutDirectoryIndex, nullptr, InPrunedDirectoryIndex, nullptr, MountPoint. Сам вызов записан как отдельная инструкция.

AST · строки 977–981

```
980 Вызывает PruneDirectoryIndexInternal(&InOutDirectoryIndex, nullptr, InPrunedDirectoryIndex, nullptr, MountPoint)
```

<a id="sym-1510049"></a>

## FPakFile::PruneDirectoryIndexInternal

Source/Runtime/PakFile/Private/PakFile.cpp, строка 983 · function

```
void FPakFile::PruneDirectoryIndexInternal(FDirectoryIndex * InOutDirectoryIndex,FDirectoryTreeIndex * InOutDirectoryTreeIndex,FDirectoryIndex * InPrunedDirectoryIndex,FDirectoryTreeIndex * InPrunedDirectoryTreeIndex,const FString & MountPoint)
```

AST · строки 983–1293

```
987 Объявляет — TArray<FString> FileWildCards, DirectoryWildCards, OldWildCards;
988 Вызывает GConfig->GetArray(TEXT("Pak"), TEXT("DirectoryIndexKeepFiles"), FileWildCards, GEngineIni)
989 Вызывает GConfig->GetArray(TEXT("Pak"), TEXT("DirectoryIndexKeepEmptyDirectories"), DirectoryWildCards, GEngineIni)
990 Вызывает GConfig->GetArray(TEXT("Pak"), TEXT("DirectoryRootsToKeepInMemoryWhenUnloadingPakEntryFilenames"), OldWildCards, GEngineIni)
991 Вызывает DirectoryWildCards.Append(OldWildCards)
992 Вызывает FileWildCards.Append(OldWildCards)
993 Объявляет — int32 NumKeptEntries = 0;
995 Если (InPrunedDirectoryIndex)
997   Вызывает InPrunedDirectoryIndex->Empty()
999 Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
1000   Если (InPrunedDirectoryTreeIndex)
1002     Вызывает InPrunedDirectoryTreeIndex->Empty()
1006 Объявляет — TMap<FString, bool> KeepDirectory;
1009 Если (DirectoryWildCards.Num() > 0 || FileWildCards.Num() > 0)
1011   Если (InOutDirectoryIndex)
1013     Цикл — for (FDirectoryIndex::TIterator It = InOutDirectoryIndex->CreateIterator(); It; ++It)
1015       Объявляет — const FString& DirectoryName = It.Key();
1016       Объявляет — FPakDirectory& OriginalDirectory = It.Value();
1017       Объявляет — const FString FullDirectoryName = PakPathCombine(MountPoint, DirectoryName);
1018       Вызывает check(IsPathInDirectoryFormat(FullDirectoryName))
1019       Объявляет — FPakDirectory* PrunedDirectory = nullptr;
1020       Объявляет — bool bKeepDirectory = false;
1022       Объявляет — TArray<FUtf8String> RemoveFilenames;
1023       Цикл — for (auto FileIt = It->Value.CreateIterator(); FileIt; ++FileIt)
1025         Объявляет — const FUtf8String& FileNameWithoutPath = FileIt->Key;
1026         Объявляет — const FString FullFilename = PakPathCombine(FullDirectoryName, FileNameWithoutPath);
1027         Объявляет — bool bKeepFile = false;
1029         Перебор — for (const FString& WildCard : FileWildCards)
1031           Если (FullFilename.MatchesWildcard(WildCard))
1033             Записывает в bKeepFile значение true
1034             Выходит из ближайшего цикла или switch — break;
1038         Если (bKeepFile)
1040           Записывает в bKeepDirectory значение true
1041           Если (InPrunedDirectoryIndex)
1043             Если (!PrunedDirectory)
1045               Записывает в PrunedDirectory значение &InPrunedDirectoryIndex->Add(DirectoryName)
1047             Вызывает PrunedDirectory->Add(FileNameWithoutPath, FileIt->Value)
1050         Иначе
1052           Если (!InPrunedDirectoryIndex)
1054             Вызывает RemoveFilenames.Add(FileNameWithoutPath)
1058       Если (!InPrunedDirectoryIndex)
1060         Перебор — for (const FUtf8String& FileNameWithoutPath : RemoveFilenames)
1062           Вызывает OriginalDirectory.Remove(FileNameWithoutPath)
1066       Если (!bKeepDirectory)
1068         Перебор — for (const FString& WildCard : DirectoryWildCards)
1070           Если (FullDirectoryName.MatchesWildcard(WildCard))
1072             Записывает в bKeepDirectory значение true
1073             Выходит из ближайшего цикла или switch — break;
1077       Записывает в KeepDirectory.FindOrAdd(DirectoryName) значение bKeepDirectory
1084     Объявляет — TArray<FStringView> KeptDirectories;
1085     Перебор — for (const TPair<FString, bool>& Pair : KeepDirectory)
1087       Если (Pair.Value)
1089         Вызывает KeptDirectories.Add(Pair.Key)
1093     Перебор — for (const FStringView& KeptDirectory : KeptDirectories)
1095       Объявляет — FStringView CurrentDirectory = KeptDirectory;
1096       Объявляет — FStringView UnusedCleanFileName;
1097       Цикл с условием — while (CurrentDirectory != MountPoint)
1099         Если (!SplitPathInline(CurrentDirectory, UnusedCleanFileName))
1101           Выходит из ближайшего цикла или switch — break;
1103         Объявляет — const uint32 CurrentDirectoryHash = GetTypeHash(CurrentDirectory);
1104         Объявляет — bool* bOldValue = KeepDirectory.FindByHash(CurrentDirectoryHash, CurrentDirectory);
1105         Если (!bOldValue)
1107           Записывает в bOldValue значение &KeepDirectory.AddByHash(CurrentDirectoryHash, FString(CurrentDirectory))
1109         Если (*bOldValue)
1111           Выходит из ближайшего цикла или switch — break;
1113         Записывает в *bOldValue значение true
1119     Перебор — for (const TPair<FString, bool>& Pair : KeepDirectory)
1121       Объявляет — const FString& DirectoryName = Pair.Key;
1122       Объявляет — bool bKeep = Pair.Value;
1123       Если (bKeep)
1125         Если (InPrunedDirectoryIndex)
1127           Вызывает InPrunedDirectoryIndex->FindOrAdd(DirectoryName)
1130       Иначе
1132         Если (!InPrunedDirectoryIndex)
1134           Вызывает InOutDirectoryIndex->Remove(DirectoryName)
1139   Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
1140     Если (InOutDirectoryTreeIndex)
1142       Цикл — for (FDirectoryTreeIndex::FIterator It(InOutDirectoryTreeIndex->CreateIterator()); It; ++It)
1144         Объявляет — FString DirectoryName = FString(It->Key);
1145         Объявляет — FPakDirectory& OriginalDirectory = It->Value;
1146         Объявляет — FString FullDirectoryName = PakPathCombine(MountPoint, DirectoryName);
1147         Если (!FullDirectoryName.EndsWith(TEXT("/")))
1149           Обновляет FullDirectoryName операцией += с '/'
1151         Вызывает check(IsPathInDirectoryFormat(FullDirectoryName))
1152         Объявляет — FPakDirectory* PrunedDirectory = nullptr;
1153         Объявляет — bool bKeepDirectory = false;
1155         Объявляет — TArray<FUtf8String> RemoveFilenames;
1156         Цикл — for (FPakDirectory::TIterator FileIt = OriginalDirectory.CreateIterator(); FileIt; ++FileIt)
1158           Объявляет — const FUtf8String& FileNameWithoutPath = FileIt->Key;
1159           Объявляет — const FString FullFilename = PakPathCombine(FullDirectoryName, FileNameWithoutPath);
1160           Объявляет — bool bKeepFile = false;
1162           Перебор — for (const FString& WildCard : FileWildCards)
1164             Если (FullFilename.MatchesWildcard(WildCard))
1166               Записывает в bKeepFile значение true
1167               Выходит из ближайшего цикла или switch — break;
1171           Если (bKeepFile)
1173             Записывает в bKeepDirectory значение true
1174             Если (InPrunedDirectoryTreeIndex)
1176               Если (!PrunedDirectory)
1178                 Записывает в PrunedDirectory значение &InPrunedDirectoryTreeIndex->FindOrAdd(DirectoryName)
1180               Вызывает PrunedDirectory->Add(FileNameWithoutPath, FileIt->Value)
1183           Иначе
1185             Если (!InPrunedDirectoryTreeIndex)
1187               Вызывает RemoveFilenames.Add(FileNameWithoutPath)
1191         Если (!InPrunedDirectoryTreeIndex)
1193           Перебор — for (const FUtf8String& FileNameWithoutPath : RemoveFilenames)
1195             Вызывает OriginalDirectory.Remove(FileNameWithoutPath)
1199         Если (!bKeepDirectory)
1201           Перебор — for (const FString& WildCard : DirectoryWildCards)
1203             Если (FullDirectoryName.MatchesWildcard(WildCard))
1205               Записывает в bKeepDirectory значение true
1206               Выходит из ближайшего цикла или switch — break;
1210         Записывает в KeepDirectory.FindOrAdd(DirectoryName) значение bKeepDirectory
1217       Объявляет — TArray<FStringView> KeptDirectories;
1218       Перебор — for (const TPair<FString, bool>& Pair : KeepDirectory)
1220         Если (Pair.Value)
1222           Вызывает KeptDirectories.Add(Pair.Key)
1226       Перебор — for (const FStringView& KeptDirectory : KeptDirectories)
1228         Объявляет — FStringView CurrentDirectory = KeptDirectory;
1229         Объявляет — FStringView UnusedCleanFileName;
1230         Цикл с условием — while (CurrentDirectory != MountPoint)
1232           Если (!SplitPathInline(CurrentDirectory, UnusedCleanFileName))
1234             Выходит из ближайшего цикла или switch — break;
1236           Объявляет — const uint32 CurrentDirectoryHash = GetTypeHash(CurrentDirectory);
1237           Объявляет — bool* bOldValue = KeepDirectory.FindByHash(CurrentDirectoryHash, CurrentDirectory);
1238           Если (!bOldValue)
1240             Записывает в bOldValue значение &KeepDirectory.AddByHash(CurrentDirectoryHash, FString(CurrentDirectory))
1242           Если (*bOldValue)
1244             Выходит из ближайшего цикла или switch — break;
1246           Записывает в *bOldValue значение true
1252       Перебор — for (const TPair<FString, bool>& Pair : KeepDirectory)
1254         Объявляет — const FString& DirectoryName = Pair.Key;
1255         Объявляет — bool bKeep = Pair.Value;
1256         Если (bKeep)
1258           Если (InPrunedDirectoryTreeIndex)
1260             Вызывает InPrunedDirectoryTreeIndex->FindOrAdd(DirectoryName)
1263         Иначе
1265           Если (!InPrunedDirectoryTreeIndex)
1267             Вызывает InOutDirectoryIndex->Remove(DirectoryName)
1274 Иначе
1276   Если (InOutDirectoryIndex)
1278     Если (!InPrunedDirectoryIndex)
1280       Вызывает InOutDirectoryIndex->Empty()
1283   Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
1284     Если (InOutDirectoryTreeIndex)
1286       Если (!InPrunedDirectoryTreeIndex)
1288         Вызывает InOutDirectoryTreeIndex->Empty()
```

<a id="sym-1510050"></a>

## PakPathCombineInternal

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1296 · function

```
FString PakPathCombineInternal(FStringView Parent,TStringView<CharType> Child)
```

AST · строки 1296–1317

```
1299 Вызывает check(Parent.Len() > 0 && Parent[Parent.Len() - 1] == TEXT('/'))
1300 Если (Parent.Len() == 1)
1302   Возвращает FString(Child)
1304 Иначе
1304   Если (Child.Len() == 1 && Child[0] == CharType('/'))
1306     Возвращает FString(Parent)
1308   Иначе
1310     Вызывает check(Child.Len() == 0 || Child[0] != CharType('/'))
1311     Объявляет — FString Result;
1312     Вызывает Result.Reserve(Parent.Len() + Child.Len())
1313     Обновляет Result операцией += с Parent
1314     Обновляет Result операцией += с Child
1315     Возвращает Result
```

<a id="sym-1510051"></a>

## FPakFile::PakPathCombine

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1319 · function

```
FString FPakFile::PakPathCombine(FStringView Parent,FStringView Child)
```

Возвращает результат PakPathCombineInternal с аргументами Parent, Child. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1319–1322

```
1321 Возвращает PakPathCombineInternal(Parent, Child)
```

<a id="sym-1510052"></a>

## FPakFile::PakPathCombine

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1324 · function

```
FString FPakFile::PakPathCombine(FStringView Parent,FUtf8StringView Child)
```

Возвращает результат PakPathCombineInternal с аргументами Parent, Child. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1324–1327

```
1326 Возвращает PakPathCombineInternal(Parent, Child)
```

<a id="sym-1510053"></a>

## FPakFile::SplitPathInline

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1329 · function

```
bool FPakFile::SplitPathInline(FStringView & InOutPath,FStringView & OutFilename)
```

AST · строки 1329–1377

```
1333 Если (InOutPath.Len() == 0)
1335   Вызывает check(false)
1336   Возвращает false
1338 Иначе
1338   Если (InOutPath.Len() == 1)
1340     Если (InOutPath[0] == TEXT('/'))
1343       Записывает в OutFilename значение FStringView()
1344       Возвращает false
1346     Иначе
1349       Записывает в OutFilename значение TEXT("/")
1350       Вызывает Swap(OutFilename, InOutPath)
1351       Возвращает true
1354   Иначе
1356     Если (InOutPath[InOutPath.Len() - 1] == TEXT('/'))
1359       Вызывает InOutPath.LeftChopInline(1)
1362     Объявляет — int32 Offset = 0;
1363     Если (InOutPath.FindLastChar(TEXT('/'), Offset))
1365       Объявляет — int32 FilenameStart = Offset + 1;
1366       Записывает в OutFilename значение InOutPath.Mid(FilenameStart)
1367       Вызывает InOutPath.LeftInline(FilenameStart)
1369     Иначе
1372       Записывает в OutFilename значение TEXT("/")
1373       Вызывает Swap(OutFilename, InOutPath)
1375     Возвращает true
```

<a id="sym-1510054"></a>

## FPakFile::GetPakEntry

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1379 · function

```
FPakFile::EFindResult FPakFile::GetPakEntry(const FPakEntryLocation & PakEntryLocation,FPakEntry * OutEntry) const
```

Возвращает результат GetPakEntry с аргументами PakEntryLocation, OutEntry, EncodedPakEntries, Files, Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1379–1382

```
1381 Возвращает GetPakEntry(PakEntryLocation, OutEntry, EncodedPakEntries, Files, Info)
```

<a id="sym-1510055"></a>

## FPakFile::GetPakEntry

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1384 · function

```
FPakFile::EFindResult FPakFile::GetPakEntry(const FPakEntryLocation & PakEntryLocation,FPakEntry * OutEntry,const TArray<uint8> & EncodedPakEntries,const TArray<FPakEntry> & Files,const FPakInfo & Info)
```

AST · строки 1384–1429

```
1386 Объявляет — bool bDeleted = PakEntryLocation.IsInvalid();
1387 Если (OutEntry != NULL)
1389   Если (!bDeleted)
1392     Объявляет — int32 EncodedOffset = PakEntryLocation.GetAsOffsetIntoEncoded();
1393     Если (EncodedOffset >= 0)
1395       Вызывает check(EncodedOffset < EncodedPakEntries.Num())
1396       Вызывает DecodePakEntry(EncodedPakEntries.GetData() + EncodedOffset, *OutEntry, Info)
1398     Иначе
1400       Объявляет — int32 ListIndex = PakEntryLocation.GetAsListIndex();
1401       Вызывает check(ListIndex >= 0)
1402       Объявляет — const FPakEntry& FoundEntry = Files[ListIndex];
1404       Записывает в OutEntry->Offset значение FoundEntry.Offset
1405       Записывает в OutEntry->Size значение FoundEntry.Size
1406       Записывает в OutEntry->UncompressedSize значение FoundEntry.UncompressedSize
1407       Записывает в OutEntry->CompressionMethodIndex значение FoundEntry.CompressionMethodIndex
1408       Записывает в OutEntry->CompressionBlocks значение FoundEntry.CompressionBlocks
1409       Записывает в OutEntry->CompressionBlockSize значение FoundEntry.CompressionBlockSize
1410       Записывает в OutEntry->Flags значение FoundEntry.Flags
1413   Иначе
1416     Записывает в (*OutEntry) значение FPakEntry()
1417     Вызывает OutEntry->SetDeleteRecord(true)
1424   Вызывает FMemory::Memset(OutEntry->Hash, 0)
1425   Записывает в OutEntry->Verified значение true
1428 Возвращает bDeleted ? EFindResult::FoundDeleted : EFindResult::Found
```

<a id="sym-1510056"></a>

## FPakFile::GetIndexSettings

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1431 · function

```
FPakFile::FIndexSettings & FPakFile::GetIndexSettings()
```

Границы Ctags · строки 1431–1435

```
1433 Объявляет — static FIndexSettings IndexLoadParams;
1434 Возвращает IndexLoadParams
```

<a id="sym-1510057"></a>

## FPakFile::IsPakKeepFullDirectory

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1437 · function

```
bool FPakFile::IsPakKeepFullDirectory()
```

AST · строки 1437–1441

```
1439 Объявляет — FIndexSettings& IndexLoadParams = GetIndexSettings();
1440 Возвращает IndexLoadParams.bKeepFullDirectory
```

<a id="sym-1510058"></a>

## FPakFile::IsPakValidatePruning

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1443 · function

```
bool FPakFile::IsPakValidatePruning()
```

AST · строки 1443–1451

```
1445 Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING_VALIDATE
1446   Объявляет — FIndexSettings& IndexLoadParams = GetIndexSettings();
1447   Возвращает IndexLoadParams.bValidatePruning
1448   Ветка препроцессора — #else
1449     Возвращает false
```

<a id="sym-1510059"></a>

## FPakFile::IsPakDelayPruning

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1453 · function

```
bool FPakFile::IsPakDelayPruning()
```

AST · строки 1453–1457

```
1455 Объявляет — FIndexSettings& IndexLoadParams = GetIndexSettings();
1456 Возвращает IndexLoadParams.bDelayPruning
```

<a id="sym-1510060"></a>

## FPakFile::IsPakWritePathHashIndex

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1459 · function

```
bool FPakFile::IsPakWritePathHashIndex()
```

AST · строки 1459–1463

```
1461 Объявляет — FIndexSettings& IndexLoadParams = GetIndexSettings();
1462 Возвращает IndexLoadParams.bWritePathHashIndex
```

<a id="sym-1510061"></a>

## FPakFile::IsPakWriteFullDirectoryIndex

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1465 · function

```
bool FPakFile::IsPakWriteFullDirectoryIndex()
```

AST · строки 1465–1469

```
1467 Объявляет — FIndexSettings& IndexLoadParams = GetIndexSettings();
1468 Возвращает IndexLoadParams.bWriteFullDirectoryIndex
```

<a id="sym-1510062"></a>

## FPakFile::RequiresDirectoryIndexLock

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1471 · function

```
bool FPakFile::RequiresDirectoryIndexLock() const
```

AST · строки 1471–1478

```
1473 Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING
1474   Возвращает bWillPruneDirectoryIndex
1475   Ветка препроцессора — #else
1476     Возвращает false
```

<a id="sym-1510063"></a>

## FPakFile::ShouldValidatePrunedDirectory

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1480 · function

```
bool FPakFile::ShouldValidatePrunedDirectory() const
```

AST · строки 1480–1487

```
1482 Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING_VALIDATE
1483   Возвращает IsPakValidatePruning() && bWillPruneDirectoryIndex && !bNeedsLegacyPruning
1484   Ветка препроцессора — #else
1485     Возвращает false
```

<a id="sym-1510064"></a>

## FPakFile::ShouldUseDirectoryTree

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1489 · function

```
bool FPakFile::ShouldUseDirectoryTree() const
```

AST · строки 1489–1496

```
1491 Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
1492   Возвращает bUseDirectoryTree
1493   Ветка препроцессора — #else
1494     Возвращает false
```

<a id="sym-1510065"></a>

## FPakFile::AddEntryToIndex

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1498 · function

```
void FPakFile::AddEntryToIndex(const FString & Filename,const FPakEntryLocation & EntryLocation,const FString & MountPoint,uint64 PathHashSeed,FDirectoryIndex * DirectoryIndex,FDirectoryTreeIndex * DirectoryTreeIndex,FPathHashIndex * PathHashIndex,TMap<uint64,FString> * CollisionDetection,int32 PakFileVersion)
```

AST с фрагментами · строки 1498–1591

```
1503 Объявляет — FString RelativePathFromMount;
1504 Если (FPaths::IsRelative(Filename))
1506   Записывает в RelativePathFromMount значение Filename
1508 Иначе
1510   Вызывает check(IsPathInDirectoryFormat(MountPoint))
1511   Записывает в RelativePathFromMount значение Filename
1512   Вызывает check(Filename.Len() > MountPoint.Len())
1513   Объявляет — bool bSucceeded = GetRelativePathFromMountInline(RelativePathFromMount, MountPoint);
1514   Вызывает check(bSucceeded)
1517 Если (DirectoryIndex)
1519   Объявляет — FStringView RelativeDirectoryFromMount = RelativePathFromMount;
1520   Объявляет — FStringView CleanFileName;
1521   Вызывает SplitPathInline(RelativeDirectoryFromMount, CleanFileName)
1522   Объявляет — const uint32 RelativeDirectoryFromMountHash = GetTypeHash(RelativeDirectoryFromMount);
1523   Объявляет — FPakDirectory* Directory = DirectoryIndex->FindByHash(RelativeDirectoryFromMountHash, RelativeDirectoryFromMount);
1524   Если (Directory == nullptr)
1527     Объявляет — FStringView CurrentDirectory(RelativeDirectoryFromMount);
1528     Объявляет — FStringView UnusedCleanFileName;
1529     Цикл с условием — while (!CurrentDirectory.IsEmpty())
1531       Если (!SplitPathInline(CurrentDirectory, UnusedCleanFileName))
1533         Выходит из ближайшего цикла или switch — break;
1535       Объявляет — const uint32 CurrentDirectoryHash = GetTypeHash(CurrentDirectory);
1536       Если (!DirectoryIndex->FindByHash(CurrentDirectoryHash, CurrentDirectory))
1538         Вызывает DirectoryIndex->AddByHash(CurrentDirectoryHash, FString(CurrentDirectory))
1543     Записывает в Directory значение &DirectoryIndex->AddByHash(RelativeDirectoryFromMountHash, FString(RelativeDirectoryFromMount))
1545   Вызывает Directory->Add(FUtf8String(CleanFileName), EntryLocation)
1547 Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
1548   Если (DirectoryTreeIndex)
1550     Объявляет — FStringView RelativeDirectoryFromMount = RelativePathFromMount;
1551     Объявляет — FStringView CleanFileName;
1552     Вызывает SplitPathInline(RelativeDirectoryFromMount, CleanFileName)
1553     Объявляет — FPakDirectory* Directory = DirectoryTreeIndex->Find(RelativeDirectoryFromMount);
1554     Если (Directory == nullptr)
1557       Объявляет — FStringView CurrentDirectory(RelativeDirectoryFromMount);
1558       Объявляет — FStringView UnusedCleanFileName;
1559       Цикл с условием — while (!CurrentDirectory.IsEmpty())
1561         Если (!SplitPathInline(CurrentDirectory, UnusedCleanFileName))
1563           Выходит из ближайшего цикла или switch — break;
1565         Вызывает DirectoryTreeIndex->FindOrAdd(CurrentDirectory)
1569       Записывает в Directory значение &DirectoryTreeIndex->FindOrAdd(RelativeDirectoryFromMount)
1571     Вызывает Directory->Add(FUtf8String(CleanFileName), EntryLocation)
1576 Если (CollisionDetection || PathHashIndex)
1578   Объявляет — uint64 PathHash = FPakFile::HashPath(*RelativePathFromMount, PathHashSeed, PakFileVersion);
1579   Если (CollisionDetection)
1581     Объявляет — FString* ExistingFilename = CollisionDetection->Find(PathHash);
1582     Вызывает checkf(!ExistingFilename || ExistingFilename->Equals(RelativePathFromMount), TEXT("Hash collision for two Filenames within a PakFile.  Filename1 == '%s'.  Filename2 == '%s'.  Hash='0x%" UINT64_x_FMT "'.") TEXT(" Collision handling is not yet implemented; to resolve the conflict, modify one of the Filenames."), **ExistingFilename, *RelativePathFromMount, PathHash)
1584     Вызывает CollisionDetection->Add(PathHash, RelativePathFromMount)
1586   Если (PathHashIndex)
1588     Вызывает PathHashIndex->Add(PathHash, EntryLocation)
```

<a id="sym-1510066"></a>

## FPakFile::EncodePakEntry

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1594 · function

```
bool FPakFile::EncodePakEntry(FArchive & Ar,const FPakEntry & InPakEntry,const FPakInfo & InInfo)
```

AST · строки 1594–1732

```
1598 Вызывает check(Ar.IsSaving())
1599 Вызывает check(!InPakEntry.IsDeleteRecord())
1600 Объявляет — FPakEntry& PakEntry = const_cast<FPakEntry&>(InPakEntry);
1602 Объявляет — const uint32 CompressedBlockAlignment = PakEntry.IsEncrypted() ? FAES::AESBlockSize : 1;
1603 Объявляет — const int64 HeaderSize = PakEntry.GetSerializedSize(InInfo.Version);
1607 Если (PakEntry.CompressionMethodIndex >= (1 << 6))
1609   Возвращает false
1611 Если (PakEntry.CompressionBlocks.Num() >= (1 << 16))
1613   Возвращает false
1615 Если (PakEntry.CompressionMethodIndex != 0)
1617   Если (PakEntry.CompressionBlocks.Num() > 0 && ((InInfo.HasRelativeCompressedChunkOffsets() ? 0 : PakEntry.Offset) + HeaderSize != PakEntry.CompressionBlocks[0].CompressedStart))
1619     Возвращает false
1621   Если (PakEntry.CompressionBlocks.Num() == 1)
1623     Объявляет — uint64 Base = InInfo.HasRelativeCompressedChunkOffsets() ? 0 : PakEntry.Offset;
1624     Объявляет — uint64 AlignedBlockSize = Align(PakEntry.CompressionBlocks[0].CompressedEnd - PakEntry.CompressionBlocks[0].CompressedStart, CompressedBlockAlignment);
1625     Если ((Base + HeaderSize + PakEntry.Size) != (PakEntry.CompressionBlocks[0].CompressedStart + AlignedBlockSize))
1627       Возвращает false
1630   Если (PakEntry.CompressionBlocks.Num() > 1)
1632     Цикл — for (int i = 1; i < PakEntry.CompressionBlocks.Num(); ++i)
1634       Объявляет — uint64 PrevBlockSize = PakEntry.CompressionBlocks[i - 1].CompressedEnd - PakEntry.CompressionBlocks[i - 1].CompressedStart;
1635       Записывает в PrevBlockSize значение Align(PrevBlockSize, CompressedBlockAlignment)
1636       Если (PakEntry.CompressionBlocks[i].CompressedStart != (PakEntry.CompressionBlocks[i - 1].CompressedStart + PrevBlockSize))
1638         Возвращает false
1646 Объявляет — bool bIsOffset32BitSafe = PakEntry.Offset <= MAX_uint32;
1647 Объявляет — bool bIsSize32BitSafe = PakEntry.Size <= MAX_uint32;
1648 Объявляет — bool bIsUncompressedSize32BitSafe = PakEntry.UncompressedSize <= MAX_uint32;
1654 Объявляет — uint32 CompressionBlockSizePacked = 0;
1655 Если (PakEntry.CompressionBlocks.Num() > 1)
1657   Записывает в CompressionBlockSizePacked значение (PakEntry.CompressionBlockSize >> 11) & 0x3F
1658   Если ((CompressionBlockSizePacked << 11) != PakEntry.CompressionBlockSize)
1660     Записывает в CompressionBlockSizePacked значение 0x3F
1665 Объявляет — uint32 Flags = (bIsOffset32BitSafe ? (1 << 31) : 0) | (bIsUncompressedSize32BitSafe ? (1 << 30) : 0) | (bIsSize32BitSafe ? (1 << 29) : 0) | (PakEntry.CompressionMethodIndex << 23) | (PakEntry.IsEncrypted() ? (1 << 22) : 0) | (PakEntry.CompressionBlocks.Num() << 6) | CompressionBlockSizePacked ;
1675 Операция — Ar << Flags
1678 Если ( CompressionBlockSizePacked == 0x3F )
1680   Объявляет — uint32 Value = (uint32)PakEntry.CompressionBlockSize;
1681   Операция — Ar << Value
1685 Если (bIsOffset32BitSafe)
1687   Объявляет — uint32 Value = (uint32)PakEntry.Offset;
1688   Операция — Ar << Value
1690 Иначе
1692   Операция — Ar << PakEntry.Offset
1696 Если (bIsUncompressedSize32BitSafe)
1698   Объявляет — uint32 Value = (uint32)PakEntry.UncompressedSize;
1699   Операция — Ar << Value
1701 Иначе
1703   Операция — Ar << PakEntry.UncompressedSize
1707 Если (PakEntry.CompressionMethodIndex != 0)
1710   Если (bIsSize32BitSafe)
1712     Объявляет — uint32 Value = (uint32)PakEntry.Size;
1713     Операция — Ar << Value
1715   Иначе
1717     Операция — Ar << PakEntry.Size
1721   Если (PakEntry.CompressionBlocks.Num() > 1 || (PakEntry.CompressionBlocks.Num() == 1 && PakEntry.IsEncrypted()))
1723     Цикл — for (int CompressionBlockIndex = 0; CompressionBlockIndex < PakEntry.CompressionBlocks.Num(); ++CompressionBlockIndex)
1725       Объявляет — uint32 Value = IntCastChecked<uint32>(PakEntry.CompressionBlocks[CompressionBlockIndex].CompressedEnd - PakEntry.CompressionBlocks[CompressionBlockIndex].CompressedStart);
1726       Операция — Ar << Value
1731 Возвращает true
```

<a id="sym-1510067"></a>

## FPakFile::DecodePakEntry

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1734 · function

```
void FPakFile::DecodePakEntry(const uint8 * SourcePtr,FPakEntry & OutEntry,const FPakInfo & InInfo)
```

AST · строки 1734–1869

```
1744 Объявляет — uint32 Value = *(uint32*)SourcePtr;
1745 Обновляет SourcePtr операцией += с sizeof(uint32)
1747 Объявляет — uint32 CompressionBlockSize = 0;
1748 Если ( (Value & 0x3f) == 0x3f )
1750   Записывает в CompressionBlockSize значение *(uint32*)SourcePtr
1751   Обновляет SourcePtr операцией += с sizeof(uint32)
1753 Иначе
1756   Записывает в CompressionBlockSize значение ((Value & 0x3f) << 11)
1760 Записывает в OutEntry.CompressionMethodIndex значение (Value >> 23) & 0x3f
1767 Объявляет — bool bIsOffset32BitSafe = (Value & (1 << 31)) != 0;
1768 Если (bIsOffset32BitSafe)
1770   Записывает в OutEntry.Offset значение *(uint32*)SourcePtr
1771   Обновляет SourcePtr операцией += с sizeof(uint32)
1773 Иначе
1775   Вызывает FMemory::Memcpy(&OutEntry.Offset, SourcePtr, sizeof(int64))
1776   Обновляет SourcePtr операцией += с sizeof(int64)
1780 Объявляет — bool bIsUncompressedSize32BitSafe = (Value & (1 << 30)) != 0;
1781 Если (bIsUncompressedSize32BitSafe)
1783   Записывает в OutEntry.UncompressedSize значение *(uint32*)SourcePtr
1784   Обновляет SourcePtr операцией += с sizeof(uint32)
1786 Иначе
1788   Вызывает FMemory::Memcpy(&OutEntry.UncompressedSize, SourcePtr, sizeof(int64))
1789   Обновляет SourcePtr операцией += с sizeof(int64)
1793 Если (OutEntry.CompressionMethodIndex != 0)
1796   Объявляет — bool bIsSize32BitSafe = (Value & (1 << 29)) != 0;
1797   Если (bIsSize32BitSafe)
1799     Записывает в OutEntry.Size значение *(uint32*)SourcePtr
1800     Обновляет SourcePtr операцией += с sizeof(uint32)
1802   Иначе
1804     Вызывает FMemory::Memcpy(&OutEntry.Size, SourcePtr, sizeof(int64))
1805     Обновляет SourcePtr операцией += с sizeof(int64)
1808 Иначе
1812   Записывает в OutEntry.Size значение OutEntry.UncompressedSize
1816 Вызывает OutEntry.SetEncrypted((Value & (1 << 22)) != 0)
1820 Объявляет — uint32 CompressionBlocksCount = (Value >> 6) & 0xffff;
1821 Вызывает OutEntry.CompressionBlocks.Empty(CompressionBlocksCount)
1822 Вызывает OutEntry.CompressionBlocks.SetNum(CompressionBlocksCount)
1824 Записывает в OutEntry.CompressionBlockSize значение 0
1825 Если (CompressionBlocksCount > 0)
1827   Записывает в OutEntry.CompressionBlockSize значение CompressionBlockSize
1829   Если (CompressionBlocksCount == 1)
1831     Записывает в OutEntry.CompressionBlockSize значение IntCastChecked<uint32>(OutEntry.UncompressedSize)
1833   Вызывает ensure(OutEntry.CompressionBlockSize != 0)
1837 Вызывает OutEntry.SetDeleteRecord(false)
1840 Объявляет — int64 BaseOffset = InInfo.HasRelativeCompressedChunkOffsets() ? 0 : OutEntry.Offset;
1843 Если (OutEntry.CompressionBlocks.Num() == 1 && !OutEntry.IsEncrypted())
1847   Объявляет — FPakCompressedBlock& CompressedBlock = OutEntry.CompressionBlocks[0];
1848   Записывает в CompressedBlock.CompressedStart значение BaseOffset + OutEntry.GetSerializedSize(InInfo.Version)
1849   Записывает в CompressedBlock.CompressedEnd значение CompressedBlock.CompressedStart + OutEntry.Size
1851 Иначе
1851   Если (OutEntry.CompressionBlocks.Num() > 0)
1854     Объявляет — uint32* CompressionBlockSizePtr = (uint32*)SourcePtr;
1857     Объявляет — uint64 CompressedBlockAlignment = OutEntry.IsEncrypted() ? FAES::AESBlockSize : 1;
1860     Объявляет — int64 CompressedBlockOffset = BaseOffset + OutEntry.GetSerializedSize(InInfo.Version);
1861     Цикл — for (int CompressionBlockIndex = 0; CompressionBlockIndex < OutEntry.CompressionBlocks.Num(); ++CompressionBlockIndex)
1863       Объявляет — FPakCompressedBlock& CompressedBlock = OutEntry.CompressionBlocks[CompressionBlockIndex];
1864       Записывает в CompressedBlock.CompressedStart значение CompressedBlockOffset
1865       Записывает в CompressedBlock.CompressedEnd значение CompressedBlockOffset + *CompressionBlockSizePtr++
1866       Обновляет CompressedBlockOffset операцией += с Align(CompressedBlock.CompressedEnd - CompressedBlock.CompressedStart, CompressedBlockAlignment)
```

<a id="sym-1510068"></a>

## FPakFile::NormalizeDirectoryQuery

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1871 · function

```
bool FPakFile::NormalizeDirectoryQuery(const TCHAR * InPath,FString & OutRelativePathFromMount) const
```

AST · строки 1871–1876

```
1873 Записывает в OutRelativePathFromMount значение InPath
1874 Вызывает MakeDirectoryFromPath(OutRelativePathFromMount)
1875 Возвращает GetRelativePathFromMountInline(OutRelativePathFromMount, MountPoint)
```

<a id="sym-1510069"></a>

## FPakFile::FindPrunedDirectoryInternal

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1878 · function

```
const FPakDirectory * FPakFile::FindPrunedDirectoryInternal(const FString & RelativePathFromMount) const
```

AST с фрагментами · строки 1878–1910

```
1881 Объявляет — const FPakDirectory* PakDirectory = nullptr;
1883 Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING_VALIDATE
1884   Если (ShouldValidatePrunedDirectory())
1886     Записывает в PakDirectory значение FindPrunedDirectoryInIndexInternal(RelativePathFromMount, DirectoryIndex, DirectoryTreeIndex)
1887     Объявляет — const FPakDirectory* PrunedPakDirectory = FindPrunedDirectoryInIndexInternal(RelativePathFromMount, PrunedDirectoryIndex, PrunedDirectoryTreeIndex);
1889     Если ((PakDirectory != nullptr) != (PrunedPakDirectory != nullptr))
1891       Объявляет — TSet<FString> FullFoundFiles, PrunedFoundFiles;
1892       Объявляет — FString ReportedDirectoryName = MountPoint + RelativePathFromMount;
1893       Если (PakDirectory)
1895         Вызывает FullFoundFiles.Add(ReportedDirectoryName)
1897       Если (PrunedPakDirectory)
1899         Вызывает PrunedFoundFiles.Add(ReportedDirectoryName)
1901       Вызывает ValidateDirectorySearch(FullFoundFiles, PrunedFoundFiles, *ReportedDirectoryName)
1904   Фрагмент с неоднозначным синтаксисом — else
1907 Записывает в PakDirectory значение FindPrunedDirectoryInIndexInternal(RelativePathFromMount, DirectoryIndex, DirectoryTreeIndex)
1909 Возвращает PakDirectory
```

<a id="sym-1510070"></a>

## FPakFile::FindPrunedDirectoryInIndexInternal

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1912 · function

```
const FPakDirectory * FPakFile::FindPrunedDirectoryInIndexInternal(const FString & RelativePathFromMount,const FDirectoryIndex & InDirectoryIndex,const FDirectoryTreeIndex & InTreeIndex) const
```

AST с фрагментами · строки 1912–1939

```
1915 Объявляет — const FPakDirectory* PakDirectory = nullptr;
1916 Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
1917   Если (ShouldUseDirectoryTree())
1919     Записывает в PakDirectory значение InTreeIndex.Find(RelativePathFromMount)
1920     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1921       Если (GPak_ValidateDirectoryTreeSearchConsistency)
1923         Объявляет — const FPakDirectory* IndexedResult = InDirectoryIndex.Find(RelativePathFromMount);
1924         Если ((PakDirectory != nullptr) != (IndexedResult != nullptr) || (PakDirectory && PakDirectory->Num() != IndexedResult->Num()))
1927           Вызывает UE_LOGF(LogPakFile, Fatal, "Mismatch between directoryindex and directorytreeindex search when searching for [%ls] in pak [%ls]", *FString(RelativePathFromMount), *GetFilename())
1933   Фрагмент с неоднозначным синтаксисом — else
1936 Записывает в PakDirectory значение InDirectoryIndex.Find(RelativePathFromMount)
1938 Возвращает PakDirectory
```

<a id="sym-1510071"></a>

## FPakFile::Check

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1941 · function

```
bool FPakFile::Check()
```

AST · строки 1941–2048

```
1943 Вызывает UE_LOGF(LogPakFile, Display, "Checking pak file \"%ls\". This may take a while...", *PakFilename)
1944 Объявляет — double StartTime = FPlatformTime::Seconds();
1946 Объявляет — FSharedPakReader PakReader = GetSharedReader(nullptr);
1947 Объявляет — int32 ErrorCount = 0;
1948 Объявляет — int32 FileCount = 0;
1953 Если (bSigned)
1955   Объявляет — FDelegateHandle DelegateHandle;
1956   Объявляет — FPakPlatformFile::FPakSigningFailureHandlerData& HandlerData = FPakPlatformFile::GetPakSigningFailureHandlerData();
1959   Объявляет — FScopeLock Lock(&HandlerData.GetLock());
1960   Записывает в DelegateHandle значение HandlerData.GetPakChunkSignatureCheckFailedDelegate().AddLambda([&ErrorCount](const FPakChunkSignatureCheckFailedData&) { ++ErrorCount; })
1966   Объявляет — int64 CurrentPos = 0;
1967   Объявляет — const int64 Size = PakReader->TotalSize();
1968   Цикл с условием — while (CurrentPos < Size)
1970     Вызывает PakReader->Seek(CurrentPos)
1971     Объявляет — uint8 Byte = 0;
1972     Операция — PakReader.GetArchive() << Byte
1973     Обновляет CurrentPos операцией += с FPakInfo::MaxChunkDataSize
1976   Если (DelegateHandle.IsValid())
1978     Объявляет — FScopeLock Lock(&HandlerData.GetLock());
1979     Вызывает HandlerData.GetPakChunkSignatureCheckFailedDelegate().Remove(DelegateHandle)
1982 Иначе
1984   Объявляет — const bool bIncludeDeleted = true;
1985   Объявляет — TCHAR EntryNameBuffer[256];
1986   Объявляет — auto GetEntryName = [&EntryNameBuffer](const FPakFile::FPakEntryIterator& It) { const FString* EntryFilename = It.TryGetFilename(); if (EntryFilename) { TCString<TCHAR>::Snprintf(EntryNameBuffer, sizeof(EntryNameBuffer), TEXT("\"%s\""), **EntryFilename); } else { TCString<TCHAR>::Snprintf(EntryNameBuffer, sizeof(EntryNameBuffer), TEXT("file at offset %u"), It.Info().Offset); } return EntryNameBuffer; };
1999   Цикл — for (FPakFile::FPakEntryIterator It(*this, bIncludeDeleted); It; ++It, ++FileCount)
2001     Объявляет — const FPakEntry& EntryFromIndex = It.Info();
2002     Если (EntryFromIndex.IsDeleteRecord())
2004       Вызывает UE_LOGF(LogPakFile, Verbose, "%ls Deleted.", GetEntryName(It))
2005       Переходит к следующей итерации — continue;
2008     Объявляет — void* FileContents = FMemory::Malloc(EntryFromIndex.Size);
2009     Вызывает PakReader->Seek(EntryFromIndex.Offset)
2010     Объявляет — uint32 SerializedCrcTest = 0;
2011     Объявляет — FPakEntry EntryFromPayload;
2012     Вызывает EntryFromPayload.Serialize(PakReader.GetArchive(), GetInfo().Version)
2013     Если (!EntryFromPayload.IndexDataEquals(EntryFromIndex))
2015       Вызывает UE_LOGF(LogPakFile, Error, "Index FPakEntry does not match Payload FPakEntry for %ls.", GetEntryName(It))
2016       Операция — ErrorCount++
2018     Вызывает PakReader->Serialize(FileContents, EntryFromIndex.Size)
2020     Объявляет — uint8 TestHash[20];
2021     Вызывает FSHA1::HashBuffer(FileContents, EntryFromIndex.Size, TestHash)
2022     Если (FMemory::Memcmp(TestHash, EntryFromPayload.Hash, sizeof(TestHash)) != 0)
2024       Вызывает UE_LOGF(LogPakFile, Error, "Hash mismatch for %ls.", GetEntryName(It))
2025       Операция — ErrorCount++
2027     Иначе
2029       Вызывает UE_LOGF(LogPakFile, Verbose, "%ls OK. [%ls]", GetEntryName(It), *Info.GetCompressionMethod(EntryFromIndex.CompressionMethodIndex).ToString())
2031     Вызывает FMemory::Free(FileContents)
2033   Если (ErrorCount == 0)
2035     Вызывает UE_LOGF(LogPakFile, Display, "Pak file \"%ls\" healthy, %d files checked.", *PakFilename, FileCount)
2037   Иначе
2039     Вызывает UE_LOGF(LogPakFile, Display, "Pak file \"%ls\" corrupted (%d errors out of %d files checked.).", *PakFilename, ErrorCount, FileCount)
2043 Объявляет — double EndTime = FPlatformTime::Seconds();
2044 Объявляет — double ElapsedTime = EndTime - StartTime;
2045 Вызывает UE_LOGF(LogPakFile, Display, "Pak file \"%ls\" checked in %.2fs", *PakFilename, ElapsedTime)
2047 Возвращает ErrorCount == 0
```

<a id="sym-1510072"></a>

## FPakFile::Check::__anon6d6dc27a0302

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1961 · function

```
FPakFile::Check::__anon6d6dc27a0302(const FPakChunkSignatureCheckFailedData&)
```

Лямбда AST · строки 1961–1963

```
1960 Захват лямбды — [&ErrorCount]
1962 Операция — ++ErrorCount
```

<a id="sym-1510073"></a>

## FPakFile::Check::__anon6d6dc27a0402

Source/Runtime/PakFile/Private/PakFile.cpp, строка 1987 · function

```
FPakFile::Check::__anon6d6dc27a0402(const FPakFile::FPakEntryIterator& It)
```

Лямбда AST · строки 1987–1998

```
1986 Захват лямбды — [&EntryNameBuffer]
1988 Объявляет — const FString* EntryFilename = It.TryGetFilename();
1989 Если (EntryFilename)
1991   Вызывает TCString<TCHAR>::Snprintf(EntryNameBuffer, sizeof(EntryNameBuffer), TEXT("\"%s\""), **EntryFilename)
1993 Иначе
1995   Вызывает TCString<TCHAR>::Snprintf(EntryNameBuffer, sizeof(EntryNameBuffer), TEXT("file at offset %u"), It.Info().Offset)
1997 Возвращает EntryNameBuffer
```

<a id="sym-1510074"></a>

## FPakFile::GetPrunedFilenames

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2050 · function

```
void FPakFile::GetPrunedFilenames(TArray<FString> & OutFileList) const
```

AST · строки 2050–2056

```
2052 Цикл — for (FFilenameIterator It(*this, true /* bIncludeDeleted */); It; ++It)
2054   Вызывает OutFileList.Add(PakPathCombine(MountPoint, It.Filename()))
```

<a id="sym-1510075"></a>

## FPakFile::GetPrunedFilenamesInChunk

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2058 · function

```
void FPakFile::GetPrunedFilenamesInChunk(const TArray<int32> & InChunkIDs,TArray<FString> & OutFileList) const
```

AST · строки 2058–2078

```
2060 Цикл — for (FFilenameIterator It(*this, true /* bIncludeDeleted */); It; ++It)
2062   Объявляет — const FPakEntry& File = It.Info();
2063   Объявляет — int64 FileStart = File.Offset;
2064   Объявляет — int64 FileEnd = File.Offset + File.Size;
2066   Перебор — for (int64 LocalChunkID : InChunkIDs)
2068     Объявляет — int64 ChunkStart = LocalChunkID * FPakInfo::MaxChunkDataSize;
2069     Объявляет — int64 ChunkEnd = ChunkStart + FPakInfo::MaxChunkDataSize;
2071     Если (FileStart < ChunkEnd && FileEnd > ChunkStart)
2073       Вызывает OutFileList.Add(It.Filename())
2074       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1510076"></a>

## FPakFile::FindPrunedFilesAtPath

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2080 · function

```
void FPakFile::FindPrunedFilesAtPath(const TCHAR * InPath,TArray<FString> & OutFiles,bool bIncludeFiles,bool bIncludeDirectories,bool bRecursive) const
```

AST · строки 2080–2085

```
2083 Объявляет — auto ShouldVisit = [](FStringView Path) { return true; };
2084 Вызывает FindPrunedFilesAtPathInternal(InPath, OutFiles, FVisitFilter(ShouldVisit, bIncludeFiles, bIncludeDirectories, bRecursive))
```

<a id="sym-1510077"></a>

## FPakFile::FindPrunedFilesAtPath::__anon6d6dc27a0502

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2083 · function

```
FPakFile::FindPrunedFilesAtPath::__anon6d6dc27a0502(FStringView Path)
```

Лямбда AST · строки 2083–2083

```
2083 Захват лямбды — []
2083 Возвращает true
```

<a id="sym-1510078"></a>

## FPakFile::ValidateDirectorySearch

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2089 · function

```
void FPakFile::ValidateDirectorySearch(const TSet<FString> & FullFoundFiles,const TSet<FString> & PrunedFoundFiles,const TCHAR * InPath) const
```

AST · строки 2089–2191

```
2091 Объявляет — TArray<FString> MissingFromPruned;
2092 Перебор — for (const FString& FileInFull : FullFoundFiles)
2094   Если (!PrunedFoundFiles.Contains(FileInFull))
2096     Вызывает MissingFromPruned.Add(FileInFull)
2099 Объявляет — TArray<FString> MissingFromFull;
2100 Перебор — for (const FString& FileInPruned : PrunedFoundFiles)
2102   Если (!FullFoundFiles.Contains(FileInPruned))
2104     Вызывает MissingFromFull.Add(FileInPruned)
2108 Если (MissingFromPruned.Num() == 0 && MissingFromFull.Num() == 0)
2110   Завершает вызов без значения
2113 Объявляет — TArray<FString> WildCards, OldWildCards;
2114 Вызывает GConfig->GetArray(TEXT("Pak"), TEXT("IndexValidationIgnore"), WildCards, GEngineIni)
2115 Объявляет — auto IsIgnore = [&WildCards](const FString& FilePath) { for (const FString& WildCard : WildCards) { if (FilePath.MatchesWildcard(WildCard)) { return true; } } return false; };
2126 Объявляет — auto StripIgnores = [&IsIgnore](TArray<FString>& FilePaths) { for (int Idx = FilePaths.Num() - 1; Idx >= 0; --Idx) { if (IsIgnore(FilePaths[Idx])) { FilePaths.RemoveAtSwap(Idx); } } };
2137 Вызывает StripIgnores(MissingFromPruned)
2138 Вызывает StripIgnores(MissingFromFull)
2140 Если (MissingFromPruned.Num() == 0 && MissingFromFull.Num() == 0)
2142   Завершает вызов без значения
2144 Вызывает MissingFromPruned.Sort()
2145 Вызывает MissingFromFull.Sort()
2149 Вызывает UE_LOGF(LogPakFile, Error, "FindPrunedFilesAtPath('%ls') for PakFile '%ls' found a different list in the FullDirectory than in the PrunedDirectory. " "Change the calling code or add the files to Engine:[Pak]:WildcardsToKeepInPakStringIndex or Engine:[Pak]:IndexValidationIgnore.", InPath, *PakFilename)
2152 Ветка препроцессора — #if !NO_LOGGING && !UE_BUILD_SHIPPING
2155   Объявляет — static TSet<FString> AlreadyLoggedCallstack;
2156   Объявляет — static FCriticalSection AlreadyLoggedCallstackLock;
2157   Объявляет — constexpr int32 CallstackLogDirsMax = 10;
2158   Объявляет — bool bShouldLogCallstack = false;
2159   Если (AlreadyLoggedCallstack.Num() < CallstackLogDirsMax)
2161     Объявляет — FScopeLock AlreadyLoggedCallstackScopeLock(&AlreadyLoggedCallstackLock);
2162     Если (AlreadyLoggedCallstack.Num() < CallstackLogDirsMax)
2164       Объявляет — bool bAlreadyLogged;
2165       Вызывает AlreadyLoggedCallstack.Add(FString(InPath), &bAlreadyLogged)
2166       Записывает в bShouldLogCallstack значение !bAlreadyLogged
2169   Если (bShouldLogCallstack)
2171     Вызывает UE_LOGF(LogPakFile, Warning, "Callstack of FindPrunedFilesAtPath('%ls'):", InPath)
2172     Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
2176 Если (MissingFromPruned.Num() > 0)
2178   Перебор — for (const FString& Missing : MissingFromPruned)
2180     Вызывает UE_LOGF(LogPakFile, Warning, "MissingPrunedPakFile: %ls", *Missing)
2183 Если (MissingFromFull.Num() > 0)
2185   Вызывает UE_LOGF(LogPakFile, Error, "Some files in the PrunedDirectory are missing from the FullDirectory.  This is a logic error in FPakFile since the PrunedDirectory should be a subset of the FullDirectory.")
2186   Перебор — for (const FString& Missing : MissingFromFull)
2188     Вызывает UE_LOGF(LogPakFile, Warning, "MissingFullPakFile: %ls", *Missing)
```

<a id="sym-1510079"></a>

## FPakFile::ValidateDirectorySearch::__anon6d6dc27a0602

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2116 · function

```
FPakFile::ValidateDirectorySearch::__anon6d6dc27a0602(const FString& FilePath)
```

Лямбда AST · строки 2116–2125

```
2115 Захват лямбды — [&WildCards]
2117 Перебор — for (const FString& WildCard : WildCards)
2119   Если (FilePath.MatchesWildcard(WildCard))
2121     Возвращает true
2124 Возвращает false
```

<a id="sym-1510080"></a>

## FPakFile::ValidateDirectorySearch::__anon6d6dc27a0702

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2127 · function

```
FPakFile::ValidateDirectorySearch::__anon6d6dc27a0702(TArray<FString>& FilePaths)
```

Лямбда AST · строки 2127–2135

```
2126 Захват лямбды — [&IsIgnore]
2128 Цикл — for (int Idx = FilePaths.Num() - 1; Idx >= 0; --Idx)
2130   Если (IsIgnore(FilePaths[Idx]))
2132     Вызывает FilePaths.RemoveAtSwap(Idx)
```

<a id="sym-1510081"></a>

## FPakFile::RecreatePakReaders

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2194 · function

```
bool FPakFile::RecreatePakReaders(IPlatformFile * LowerLevel)
```

AST · строки 2194–2224

```
2196 Объявляет — FScopeLock ScopedLock(&ReadersCriticalSection);
2198 Если (CurrentlyUsedReaders > 0)
2200   Вызывает UE_LOGF(LogPakFile, Error, "Recreating pak readers while we have readers loaned out, this may be lead to crashes or decryption problems.")
2204 Вызывает Decryptor.Reset()
2206 Объявляет — TArray<FArchiveAndLastAccessTime> TempReaders;
2209 Перебор — for (const FArchiveAndLastAccessTime& Reader : Readers)
2211   Объявляет — TUniquePtr<FArchive> PakReader = TUniquePtr<FArchive>(CreatePakReader(LowerLevel, *GetFilename()));
2212   Если (!PakReader)
2214     Вызывает UE_LOGF(LogPakFile, Warning, "Unable to re-create pak \"%ls\" handle", *GetFilename())
2215     Возвращает false
2217   Вызывает TempReaders.Add(FArchiveAndLastAccessTime{ MoveTemp(PakReader), Reader.LastAccessTime })
2221 Записывает в Readers значение MoveTemp(TempReaders)
2223 Возвращает true
```

<a id="sym-1510082"></a>

## FPakFile::GetSharedReader

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2226 · function

```
FSharedPakReader FPakFile::GetSharedReader(IPlatformFile * LowerLevel)
```

AST · строки 2226–2251

```
2228 Вызывает LLM_SCOPE_BYTAG(PakSharedReaders)
2229 Объявляет — FArchive* PakReader = nullptr;
2231 Объявляет — FScopeLock ScopedLock(&ReadersCriticalSection);
2232 Если (Readers.Num())
2234   Объявляет — FArchiveAndLastAccessTime Reader = Readers.Pop();
2235   Записывает в PakReader значение Reader.Archive.Release()
2237 Иначе
2240   Записывает в PakReader значение CreatePakReader(LowerLevel, *GetFilename())
2242   Если (!PakReader)
2244     Вызывает UE_LOGF(LogPakFile, Warning, "Unable to create pak \"%ls\" handle", *GetFilename())
2247 Операция — ++CurrentlyUsedReaders
2250 Возвращает FSharedPakReader(PakReader, this)
```

<a id="sym-1510083"></a>

## FPakFile::ReturnSharedReader

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2253 · function

```
void FPakFile::ReturnSharedReader(FArchive * Archive)
```

AST · строки 2253–2258

```
2255 Объявляет — FScopeLock ScopedLock(&ReadersCriticalSection);
2256 Операция — --CurrentlyUsedReaders
2257 Вызывает Readers.Push(FArchiveAndLastAccessTime{ TUniquePtr<FArchive>{Archive }, FPlatformTime::Seconds()})
```

<a id="sym-1510084"></a>

## FPakFile::ReleaseOldReaders

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2260 · function

```
void FPakFile::ReleaseOldReaders(double MaxAgeSeconds)
```

AST с фрагментами · строки 2260–2285

```
2262 Если (ReadersCriticalSection.TryLock())
2264   Операция — ON_SCOPE_EXIT { ReadersCriticalSection.Unlock(); }
2268   Объявляет — double SearchTime = FPlatformTime::Seconds() - MaxAgeSeconds;
2269   Цикл — for (int32 i = Readers.Num() - 1; i >= 0; --i)
2271     Объявляет — const FArchiveAndLastAccessTime& Reader = Readers[i];
2272     Если (Reader.LastAccessTime <= SearchTime)
2275       Вызывает Readers.RemoveAt(0, i + 1)
2276       Выходит из ближайшего цикла или switch — break;
2280   Если (Readers.Num() == 0 && CurrentlyUsedReaders == 0)
2282     Вызывает Decryptor.Reset()
```

<a id="sym-1510085"></a>

## FPakFile::FindLocationFromIndex

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2287 · function

```
const FPakEntryLocation * FPakFile::FindLocationFromIndex(const FString & FullPath,const FString & MountPoint,const FPathHashIndex & PathHashIndex,uint64 PathHashSeed,int32 PakFileVersion)
```

AST · строки 2287–2296

```
2289 Объявляет — const TCHAR* RelativePathFromMount = GetRelativeFilePathFromMountPointer(FullPath, MountPoint);
2290 Если (!RelativePathFromMount)
2292   Возвращает nullptr
2294 Объявляет — uint64 PathHash = HashPath(RelativePathFromMount, PathHashSeed, PakFileVersion);
2295 Возвращает PathHashIndex.Find(PathHash)
```

<a id="sym-1510086"></a>

## FPakFile::FindLocationFromIndex

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2298 · function

```
const FPakEntryLocation * FPakFile::FindLocationFromIndex(const FString & FullPath,const FString & MountPoint,const FDirectoryIndex & DirectoryIndex)
```

AST · строки 2298–2318

```
2300 Если (!FullPath.StartsWith(MountPoint))
2302   Возвращает nullptr
2304 Объявляет — FStringView RelativePathFromMount = FStringView(FullPath).Mid(MountPoint.Len());
2305 Объявляет — FStringView RelativeDirName(RelativePathFromMount);
2306 Объявляет — FStringView CleanFileName;
2307 Если (RelativeDirName.IsEmpty())
2309   Возвращает nullptr
2311 Вызывает SplitPathInline(RelativeDirName, CleanFileName)
2312 Объявляет — const FPakDirectory* PakDirectory = DirectoryIndex.FindByHash(GetTypeHash(RelativeDirName), RelativeDirName);
2313 Если (PakDirectory)
2315   Возвращает PakDirectory->FindByHash(GetTypeHash(CleanFileName), FUtf8String(CleanFileName))
2317 Возвращает nullptr
```

<a id="sym-1510087"></a>

## FPakFile::FindLocationFromIndex

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2320 · function

```
const FPakEntryLocation * FPakFile::FindLocationFromIndex(const FString & FullPath,const FDirectoryIndex & InDirectoryIndex,const FDirectoryTreeIndex & InDirectoryTreeIndex) const
```

AST с фрагментами · строки 2320–2361

```
2323 Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
2324   Если (ShouldUseDirectoryTree())
2326     Объявляет — const FPakEntryLocation* Result = nullptr;
2327     Если (FullPath.StartsWith(MountPoint))
2329       Объявляет — FStringView RelativePathFromMount = FStringView(FullPath).Mid(MountPoint.Len());
2330       Объявляет — FStringView RelativeDirName(RelativePathFromMount);
2331       Объявляет — FStringView CleanFileName;
2332       Если (!RelativeDirName.IsEmpty())
2334         Вызывает SplitPathInline(RelativeDirName, CleanFileName)
2335         Объявляет — const FPakDirectory* PakDirectory = InDirectoryTreeIndex.Find(RelativeDirName);
2336         Если (PakDirectory)
2338           Записывает в Result значение PakDirectory->FindByHash(GetTypeHash(CleanFileName), FUtf8String(CleanFileName))
2343     Ветка препроцессора — #if !UE_BUILD_SHIPPING
2344       Если (GPak_ValidateDirectoryTreeSearchConsistency)
2346         Объявляет — const FPakEntryLocation* IndexedResult = FindLocationFromIndex(FullPath, MountPoint, InDirectoryIndex);
2347         Если ((Result != nullptr) != (IndexedResult != nullptr))
2349           Вызывает UE_LOGF(LogPakFile, Fatal, "Mismatch between directoryindex and directorytreeindex search when searching for [%ls] in pak [%ls]", *FullPath, *GetFilename())
2354     Возвращает Result
2356   Фрагмент с неоднозначным синтаксисом — else
2359 Возвращает FindLocationFromIndex(FullPath, MountPoint, InDirectoryIndex)
```

<a id="sym-1510088"></a>

## FPakFile::Find

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2363 · function

```
FPakFile::EFindResult FPakFile::Find(const FString & FullPath,FPakEntry * OutEntry) const
```

AST с фрагментами · строки 2363–2417

```
2367 Объявляет — const FPakEntryLocation* PakEntryLocation;
2368 Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING_VALIDATE
2369   Если (IsPakValidatePruning() && bHasPathHashIndex && bHasFullDirectoryIndex)
2371     Объявляет — const FPakEntryLocation* PathHashLocation = nullptr;
2372     Записывает в PathHashLocation значение FindLocationFromIndex(FullPath, MountPoint, PathHashIndex, PathHashSeed, Info.Version)
2374     Объявляет — const FPakEntryLocation* DirectoryLocation = nullptr;
2377     Объявляет — FScopedPakDirectoryIndexAccess ScopeAccess(*this);
2378     Записывает в DirectoryLocation значение FindLocationFromIndex(FullPath, DirectoryIndex, DirectoryTreeIndex)
2381     Если ((PathHashLocation != nullptr) != (DirectoryLocation != nullptr))
2383       Объявляет — const TCHAR* FoundName = TEXT("PathHashIndex");
2384       Объявляет — const TCHAR* NotFoundName = TEXT("FullDirectoryIndex");
2385       Если (!PathHashLocation)
2387         Вызывает Swap(FoundName, NotFoundName)
2389       Вызывает UE_LOGF(LogPakFile, Error, "PathHashIndex does not match FullDirectoryIndex. Pakfile '%ls' has '%ls' in its %ls but not in its %ls.", *PakFilename, *FullPath, FoundName, NotFoundName)
2392     Записывает в PakEntryLocation значение PathHashLocation ? PathHashLocation : DirectoryLocation
2394   Фрагмент с неоднозначным синтаксисом — else
2397 Если (bHasPathHashIndex)
2399   Записывает в PakEntryLocation значение FindLocationFromIndex(FullPath, MountPoint, PathHashIndex, PathHashSeed, Info.Version)
2401 Иначе
2406   Вызывает check(Files.IsEmpty() || bHasFullDirectoryIndex)
2407   Объявляет — FScopedPakDirectoryIndexAccess ScopeAccess(*this);
2408   Записывает в PakEntryLocation значение FindLocationFromIndex(FullPath, DirectoryIndex, DirectoryTreeIndex)
2411 Если (!PakEntryLocation)
2413   Возвращает EFindResult::NotFound
2416 Возвращает GetPakEntry(*PakEntryLocation, OutEntry)
```

<a id="sym-1510089"></a>

## FPakFile::AddSpecialFile

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2419 · function

```
void FPakFile::AddSpecialFile(const FPakEntry & Entry,const FString & Filename)
```

AST с фрагментами · строки 2419–2466

```
2421 Вызывает MakeDirectoryFromPath(MountPoint)
2426 Объявляет — FPakEntryLocation EntryLocation;
2427 Если (!Entry.IsDeleteRecord())
2430   Объявляет — TArray<uint8> NewEncodedPakEntries;
2431   Объявляет — FMemoryWriter MemoryWriter(NewEncodedPakEntries);
2432   Записывает в EntryLocation значение FPakEntryLocation::CreateFromOffsetIntoEncoded(EncodedPakEntries.Num())
2433   Если (EncodePakEntry(MemoryWriter, Entry, Info))
2435     Вызывает EncodedPakEntries.Append(NewEncodedPakEntries)
2436     Вызывает EncodedPakEntries.Shrink()
2438   Иначе
2440     Записывает в EntryLocation значение FPakEntryLocation::CreateFromListIndex(Files.Num())
2441     Вызывает Files.Add(Entry)
2442     Вызывает Files.Shrink()
2444   Операция — NumEntries++
2447 Объявляет — FPathHashIndex* PathHashToWrite = bHasPathHashIndex ? &PathHashIndex : nullptr;
2448 Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
2449   Если (ShouldUseDirectoryTree())
2451     Вызывает AddEntryToIndex(Filename, EntryLocation, MountPoint, PathHashSeed, #if !UE_BUILD_SHIPPING GPak_ValidateDirectoryTreeSearchConsistency ? &DirectoryIndex : nullptr, #else nullptr, #endif // !UE_BUILD_SHIPPING &DirectoryTreeIndex, PathHashToWrite, nullptr /* CollisionDetection */, Info.Version)
2460   Фрагмент с неоднозначным синтаксисом — else
2463 Вызывает AddEntryToIndex(Filename, EntryLocation, MountPoint, PathHashSeed, &DirectoryIndex, nullptr, PathHashToWrite, nullptr /* CollisionDetection */, Info.Version)
```

<a id="sym-1510090"></a>

## FPakFile::FBaseIterator::operator ++

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2468 · function

```
FPakFile::FBaseIterator & FPakFile::FBaseIterator::operator ++()
```

Границы Ctags · строки 2468–2486

```
2470 Выбор ветви — switch (IteratorType)
2472   Ветка EIteratorType::PathHash
2473     Операция — ++GetPathHashIt()
2474     Выходит из ближайшего цикла или switch — break;
2475   Ветка EIteratorType::DirectoryTree
2476     Операция — [[fallthrough]];
2477   Ветка EIteratorType::DirectoryIndex
2478     Операция — ++GetFileIt()
2479     Выходит из ближайшего цикла или switch — break;
2480   Ветка default
2481     Вызывает checkNoEntry()
2482     Выходит из ближайшего цикла или switch — break;
2484 Вызывает AdvanceToValid()
2485 Возвращает *this
```

<a id="sym-1510091"></a>

## FPakFile::FBaseIterator::operator bool

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2488 · function

```
FPakFile::FBaseIterator::operator bool() const
```

Границы Ctags · строки 2488–2507

```
2490 Выбор ветви — switch (IteratorType)
2492   Ветка EIteratorType::PathHash
2493     Возвращает (bool)GetPathHashIt()
2494   Ветка EIteratorType::DirectoryTree
2495   Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
2496     Возвращает (bool)GetTreeIt()
2497     Ветка препроцессора — #else
2498       Вызывает check(false)
2499       Возвращает false
2501   Ветка EIteratorType::DirectoryIndex
2502     Возвращает (bool)GetDirectoryIndexIt()
2503   Ветка default
2504     Вызывает checkNoEntry()
2505     Возвращает false
```

<a id="sym-1510092"></a>

## FPakFile::FBaseIterator::operator !

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2509 · function

```
bool FPakFile::FBaseIterator::operator !() const
```

Границы Ctags · строки 2509–2512

```
2511 Возвращает !(bool)*this
```

<a id="sym-1510093"></a>

## FPakFile::FBaseIterator::Info

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2514 · function

```
const FPakEntry & FPakFile::FBaseIterator::Info() const
```

Границы Ctags · строки 2514–2518

```
2516 Вызывает PakFile->GetPakEntry(GetPakEntryIndex(), &PakEntry)
2517 Возвращает PakEntry
```

<a id="sym-1510094"></a>

## FPakFile::FBaseIterator::HasFilename

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2520 · function

```
bool FPakFile::FBaseIterator::HasFilename() const
```

Границы Ctags · строки 2520–2523

```
2522 Возвращает (IteratorType == EIteratorType::DirectoryIndex) | (IteratorType == EIteratorType::DirectoryTree)
```

<a id="sym-1510095"></a>

## FPakFile::FBaseIterator::FBaseIterator

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2525 · function

```
FPakFile::FBaseIterator::FBaseIterator(const FPakFile & InPakFile,bool bInIncludeDeleted,bool bInUsePathHash)
```

Границы Ctags с фрагментами · строки 2525–2566

```
2532 Если (bInUsePathHash)
2534   Вызывает check(PakFile->bHasPathHashIndex)
2535   Записывает в IteratorType значение EIteratorType::PathHash
2536   Вызывает PathHashIt.Emplace(PakFile->PathHashIndex)
2538 Иначе
2540   Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING
2541     Записывает в bRequiresDirectoryIndexLock значение PakFile->RequiresDirectoryIndexLock()
2542     Если (bRequiresDirectoryIndexLock)
2544       Вызывает PakFile->DirectoryIndexLock.ReadLock()
2547   Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
2548     Если (PakFile->ShouldUseDirectoryTree())
2550       Записывает в IteratorType значение EIteratorType::DirectoryTree
2551       Вызывает TreeIt.Reset(new FDirectoryTreeIndex::FConstIterator(PakFile->DirectoryTreeIndex.CreateConstIterator()))
2553     Фрагмент с неоднозначным синтаксисом — else
2556   Записывает в IteratorType значение EIteratorType::DirectoryIndex
2557   Вызывает DirectoryIndexIt.Emplace(PakFile->DirectoryIndex)
2559   Если (IsDirectoryItValid())
2561     Вызывает FileIt.Emplace(GetDirectoryItValue())
2565 Вызывает AdvanceToValid()
```

<a id="sym-1510096"></a>

## FPakFile::FBaseIterator::~FBaseIterator

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2569 · function

```
FPakFile::FBaseIterator::~FBaseIterator()
```

Границы Ctags · строки 2569–2575

```
2571 Если (bRequiresDirectoryIndexLock)
2573   Вызывает PakFile->DirectoryIndexLock.ReadUnlock()
```

<a id="sym-1510097"></a>

## FPakFile::FBaseIterator::Filename

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2578 · function

```
const FString & FPakFile::FBaseIterator::Filename() const
```

Границы Ctags · строки 2578–2593

```
2580 Если (IteratorType == EIteratorType::PathHash)
2584 Иначе
2586   Вызывает checkf((bool)*this, TEXT("It is not legal to call Filename() on an invalid iterator"))
2587   Если (CachedFilename.IsEmpty())
2589     Записывает в CachedFilename значение PakPathCombine(GetDirectoryItKey(), GetFileIt()->Key)
2592 Возвращает CachedFilename
```

<a id="sym-1510098"></a>

## FPakFile::FBaseIterator::GetPakEntryIndex

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2595 · function

```
FPakEntryLocation FPakFile::FBaseIterator::GetPakEntryIndex() const
```

Границы Ctags · строки 2595–2609

```
2597 Выбор ветви — switch (IteratorType)
2599   Ветка EIteratorType::PathHash
2600     Возвращает GetPathHashIt().Value()
2601   Ветка EIteratorType::DirectoryTree
2602     Операция — [[fallthrough]];
2603   Ветка EIteratorType::DirectoryIndex
2604     Возвращает GetFileIt().Value()
2605   Ветка default
2606     Вызывает checkNoEntry()
2607     Возвращает FPakEntryLocation()
```

<a id="sym-1510099"></a>

## FPakFile::FBaseIterator::AdvanceToValid

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2611 · function

```
void FPakFile::FBaseIterator::AdvanceToValid()
```

Границы Ctags · строки 2611–2641

```
2613 Если (IteratorType == EIteratorType::PathHash)
2615   Цикл с условием — while (GetPathHashIt() && !bIncludeDeleted && Info().IsDeleteRecord())
2617     Операция — ++GetPathHashIt()
2620 Иначе
2622   Вызывает check((IteratorType == EIteratorType::DirectoryTree) | (IteratorType == EIteratorType::DirectoryIndex))
2623   Цикл с условием — while (IsDirectoryItValid() && (!GetFileIt() || (!bIncludeDeleted && Info().IsDeleteRecord())))
2625     Если (GetFileIt())
2627       Операция — ++GetFileIt()
2629     Иначе
2632       Вызывает IncrementDirectoryIt()
2633       Если (IsDirectoryItValid())
2635         Вызывает FileIt.Emplace(GetDirectoryItValue())
2639   Вызывает CachedFilename.Reset()
```

<a id="sym-1510100"></a>

## FPakFile::FBaseIterator::GetPathHashIt

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2643 · function

```
FPakFile::FPathHashIndex::TConstIterator & FPakFile::FBaseIterator::GetPathHashIt()
```

Границы Ctags · строки 2643–2647

```
2645 Вызывает check(IteratorType == EIteratorType::PathHash)
2646 Возвращает *PathHashIt
```

<a id="sym-1510101"></a>

## FPakFile::FBaseIterator::GetPathHashIt

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2648 · function

```
const FPakFile::FPathHashIndex::TConstIterator & FPakFile::FBaseIterator::GetPathHashIt() const
```

Границы Ctags · строки 2648–2651

```
2650 Возвращает const_cast<FBaseIterator*>(this)->GetPathHashIt()
```

<a id="sym-1510102"></a>

## FPakFile::FBaseIterator::IsDirectoryItValid

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2653 · function

```
bool FPakFile::FBaseIterator::IsDirectoryItValid() const
```

Границы Ctags с фрагментами · строки 2653–2666

```
2655 Вызывает check((IteratorType == EIteratorType::DirectoryIndex) | (IteratorType == EIteratorType::DirectoryTree))
2656 Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
2657   Если (IteratorType == EIteratorType::DirectoryTree)
2659     Возвращает (bool)GetTreeIt()
2661   Фрагмент с неоднозначным синтаксисом — else
2664 Возвращает (bool)GetDirectoryIndexIt()
```

<a id="sym-1510103"></a>

## FPakFile::FBaseIterator::IncrementDirectoryIt

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2668 · function

```
void FPakFile::FBaseIterator::IncrementDirectoryIt()
```

Границы Ctags с фрагментами · строки 2668–2681

```
2670 Вызывает check((IteratorType == EIteratorType::DirectoryIndex) | (IteratorType == EIteratorType::DirectoryTree))
2671 Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
2672   Если (IteratorType == EIteratorType::DirectoryTree)
2674     Операция — ++GetTreeIt()
2676   Фрагмент с неоднозначным синтаксисом — else
2679 Операция — ++GetDirectoryIndexIt()
```

<a id="sym-1510104"></a>

## FPakFile::FBaseIterator::GetDirectoryItKey

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2683 · function

```
FStringView FPakFile::FBaseIterator::GetDirectoryItKey() const
```

Границы Ctags с фрагментами · строки 2683–2696

```
2685 Вызывает check((IteratorType == EIteratorType::DirectoryIndex) | (IteratorType == EIteratorType::DirectoryTree))
2686 Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
2687   Если (IteratorType == EIteratorType::DirectoryTree)
2689     Возвращает GetTreeIt()->Key
2691   Фрагмент с неоднозначным синтаксисом — else
2694 Возвращает GetDirectoryIndexIt()->Key
```

<a id="sym-1510105"></a>

## FPakFile::FBaseIterator::GetDirectoryItValue

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2698 · function

```
const FPakDirectory & FPakFile::FBaseIterator::GetDirectoryItValue() const
```

Границы Ctags с фрагментами · строки 2698–2711

```
2700 Вызывает check((IteratorType == EIteratorType::DirectoryIndex) | (IteratorType == EIteratorType::DirectoryTree))
2701 Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
2702   Если (IteratorType == EIteratorType::DirectoryTree)
2704     Возвращает GetTreeIt()->Value
2706   Фрагмент с неоднозначным синтаксисом — else
2709 Возвращает GetDirectoryIndexIt()->Value
```

<a id="sym-1510106"></a>

## FPakFile::FBaseIterator::GetFileIt

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2713 · function

```
FPakDirectory::TConstIterator & FPakFile::FBaseIterator::GetFileIt()
```

Границы Ctags · строки 2713–2717

```
2715 Вызывает check((IteratorType == EIteratorType::DirectoryIndex) | (IteratorType == EIteratorType::DirectoryTree))
2716 Возвращает *FileIt
```

<a id="sym-1510107"></a>

## FPakFile::FBaseIterator::GetFileIt

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2719 · function

```
const FPakDirectory::TConstIterator & FPakFile::FBaseIterator::GetFileIt() const
```

Границы Ctags · строки 2719–2722

```
2721 Возвращает const_cast<FBaseIterator*>(this)->GetFileIt()
```

<a id="sym-1510108"></a>

## FPakFile::FBaseIterator::GetDirectoryIndexIt

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2724 · function

```
FPakFile::FDirectoryIndex::TConstIterator & FPakFile::FBaseIterator::GetDirectoryIndexIt()
```

Границы Ctags · строки 2724–2728

```
2726 Вызывает check(IteratorType == EIteratorType::DirectoryIndex)
2727 Возвращает *DirectoryIndexIt
```

<a id="sym-1510109"></a>

## FPakFile::FBaseIterator::GetDirectoryIndexIt

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2730 · function

```
const FPakFile::FDirectoryIndex::TConstIterator & FPakFile::FBaseIterator::GetDirectoryIndexIt() const
```

Границы Ctags · строки 2730–2733

```
2732 Возвращает const_cast<FBaseIterator*>(this)->GetDirectoryIndexIt()
```

<a id="sym-1510110"></a>

## FPakFile::FBaseIterator::GetTreeIt

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2736 · function

```
FPakFile::FDirectoryTreeIndex::FConstIterator & FPakFile::FBaseIterator::GetTreeIt()
```

Границы Ctags · строки 2736–2740

```
2738 Вызывает check(IteratorType == EIteratorType::DirectoryTree)
2739 Возвращает *TreeIt
```

<a id="sym-1510111"></a>

## FPakFile::FBaseIterator::GetTreeIt

Source/Runtime/PakFile/Private/PakFile.cpp, строка 2742 · function

```
const FPakFile::FDirectoryTreeIndex::FConstIterator & FPakFile::FBaseIterator::GetTreeIt() const
```

Границы Ctags · строки 2742–2745

```
2744 Возвращает const_cast<FBaseIterator*>(this)->GetTreeIt()
```

<a id="sym-1510112"></a>

## FPakFile::FindFilesAtPathInIndex

Source/Runtime/PakFile/Private/PakFile.inl, строка 11 · function

```
void FPakFile::FindFilesAtPathInIndex(const FDirectoryIndex & TargetIndex,const FDirectoryTreeIndex & TargetTreeIndex,ContainerType & OutFiles,const FString & FullSearchPath,const FVisitFilter<ShouldVisitFunc> & VisitFilter) const
```

AST с фрагментами · строки 11–64

```
14 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FindFilesAtPathInIndex)
16 Объявляет — FStringView RelSearchPath;
17 Если (FullSearchPath.StartsWith(MountPoint))
19   Записывает в RelSearchPath значение FStringView(FullSearchPath).RightChop(MountPoint.Len())
21 Иначе
25   Если (FStringView(FullSearchPath).StartsWith(FStringView(MountPoint).LeftChop(1)))
27     Записывает в RelSearchPath значение FStringView()
29   Иначе
32     Завершает вызов без значения
36 Объявляет — TArray<FString> DirectoriesInPak;
38 Ветка препроцессора — #if ENABLE_PAKFILE_USE_DIRECTORY_TREE
39   Если (ShouldUseDirectoryTree())
41     Вызывает FindFilesAtPathInTreeIndexInternal(RelSearchPath, TargetTreeIndex, OutFiles, DirectoriesInPak, FullSearchPath, VisitFilter)
43     Ветка препроцессора — #if !UE_BUILD_SHIPPING
44       Если (GPak_ValidateDirectoryTreeSearchConsistency)
46         Объявляет — ContainerType OutFilesIndexed;
47         Объявляет — TArray<FString> OutDirectoriesInPakIndexed;
48         Вызывает FindFilesAtPathInIndexInternal(RelSearchPath, TargetIndex, OutFilesIndexed, OutDirectoriesInPakIndexed, FullSearchPath, VisitFilter)
49         Если (!ValidateDirectoryTreeSearchConsistency(OutFiles, DirectoriesInPak, OutFilesIndexed, OutDirectoriesInPakIndexed))
51           Вызывает UE_LOGF(LogPakFile, Fatal, "Mismatch between directoryindex and directorytreeindex search when searching for [%ls] in pak [%ls]", *FString(RelSearchPath), *GetFilename())
58   Фрагмент с неоднозначным синтаксисом — else
61 Вызывает FindFilesAtPathInIndexInternal(RelSearchPath, TargetIndex, OutFiles, DirectoriesInPak, FullSearchPath, VisitFilter)
63 Вызывает OutFiles.Append(MoveTemp(DirectoriesInPak))
```

<a id="sym-1510113"></a>

## FPakFile::FindFilesAtPathInTreeIndexInternal

Source/Runtime/PakFile/Private/PakFile.inl, строка 68 · function

```
void FPakFile::FindFilesAtPathInTreeIndexInternal(FStringView RelSearchPath,const FDirectoryTreeIndex & TargetTreeIndex,ContainerType & OutFiles,TArray<FString> & OutDirectories,const FString & FullSearchPath,const FVisitFilter<ShouldVisitFunc> & VisitFilter) const
```

AST · строки 68–108

```
72 Если (RelSearchPath.IsEmpty())
74   Перебор — for (TPair<FStringView, const FPakDirectory&> Pair : TargetTreeIndex)
76     Вызывает FindFilesAtPathInPakDirectoryInternal(MountPoint, Pair.Key, Pair.Value, OutFiles, OutDirectories, FullSearchPath, VisitFilter)
80 Иначе
82   Объявляет — const FPakDirectory* PakDirectory = TargetTreeIndex.Find(RelSearchPath);
83   Если (PakDirectory)
85     Вызывает FindFilesAtPathInPakDirectoryInternal(MountPoint, RelSearchPath, *PakDirectory, OutFiles, OutDirectories, FullSearchPath, VisitFilter)
88     Если (VisitFilter.bRecursive || VisitFilter.bIncludeDirectories)
92       Объявляет — TArray<FString> OutChildDirectories;
93       Вызывает TargetTreeIndex.TryGetChildren(RelSearchPath, OutChildDirectories, VisitFilter.bRecursive ? EDirectoryTreeGetFlags::Recursive : EDirectoryTreeGetFlags::None)
95       Перебор — for (const FString& ChildDirectoryPath : OutChildDirectories)
97         Объявляет — FString RelChildPath = PakPathCombine(RelSearchPath, ChildDirectoryPath);
98         Вызывает MakeDirectoryFromPath(RelChildPath)
99         Если (const FPakDirectory* PakDirectoryChild = TargetTreeIndex.Find(RelChildPath))
101           Вызывает FindFilesAtPathInPakDirectoryInternal(MountPoint, RelChildPath, *PakDirectoryChild, OutFiles, OutDirectories, FullSearchPath, VisitFilter)
```

<a id="sym-1510114"></a>

## FPakFile::ValidateDirectoryTreeSearchConsistency

Source/Runtime/PakFile/Private/PakFile.inl, строка 112 · function

```
bool FPakFile::ValidateDirectoryTreeSearchConsistency(const ContainerType & FilesTree,const TArray<FString> & DirectoriesInPakTree,const ContainerType & FilesIndexed,const TArray<FString> & DirectoriesInPakIndexed) const
```

AST · строки 112–145

```
114 Если (FilesTree.Num() == FilesIndexed.Num())
116   Перебор — for (const FString& File : FilesTree)
118     Если (!FilesIndexed.Contains(File))
120       Возвращает false
124 Иначе
126   Возвращает false
129 Если (DirectoriesInPakTree.Num() == DirectoriesInPakIndexed.Num())
131   Перебор — for (const FString& Dir : DirectoriesInPakTree)
133     Если (!DirectoriesInPakIndexed.Contains(Dir))
135       Возвращает false
139 Иначе
141   Возвращает false
144 Возвращает true
```

<a id="sym-1510115"></a>

## FPakFile::FindFilesAtPathInIndexInternal

Source/Runtime/PakFile/Private/PakFile.inl, строка 151 · function

```
void FPakFile::FindFilesAtPathInIndexInternal(const FStringView & RelSearchPath,const FDirectoryIndex & TargetIndex,ContainerType & OutFiles,TArray<FString> & OutDirectories,const FString & FullSearchPath,const FVisitFilter<ShouldVisitFunc> & VisitFilter) const
```

AST · строки 151–164

```
155 Цикл — for (TMap<FString, FPakDirectory>::TConstIterator It(TargetIndex); It; ++It)
158   Если (FStringView(It.Key()).StartsWith(RelSearchPath))
160     Вызывает FindFilesAtPathInPakDirectoryInternal(MountPoint, It.Key(), It.Value(), OutFiles, OutDirectories, FullSearchPath, VisitFilter)
```

<a id="sym-1510116"></a>

## FPakFile::FindFilesAtPathInPakDirectoryInternal

Source/Runtime/PakFile/Private/PakFile.inl, строка 167 · function

```
void FPakFile::FindFilesAtPathInPakDirectoryInternal(const FString & MountPoint,FStringView RelPathInIndex,const FPakDirectory & PakDirectory,ContainerType & OutFiles,TArray<FString> & OutDirectoriesInPak,const FString & FullSearchPath,const FVisitFilter<ShouldVisitFunc> & VisitFilter)
```

AST · строки 167–230

```
171 Объявляет — FString FullPathInIndex = PakPathCombine(MountPoint, RelPathInIndex);
172 Если (VisitFilter.bRecursive == true)
175   Если (VisitFilter.bIncludeFiles)
177     Объявляет — TStringBuilder<1024> FilePathUnderDirectory;
178     Цикл — for (FPakDirectory::TConstIterator FileIt(PakDirectory); FileIt; ++FileIt)
180       Операция — FilePathUnderDirectory << FileIt.Key()
181       Если (VisitFilter.ShouldVisit(FilePathUnderDirectory.ToView()))
183         Вызывает OutFiles.Add(PakPathCombine(FullPathInIndex, FilePathUnderDirectory.ToView()))
186       Вызывает FilePathUnderDirectory.Reset()
189   Если (VisitFilter.bIncludeDirectories)
191     Если (FullSearchPath != FullPathInIndex)
193       Если (VisitFilter.ShouldVisit(FullPathInIndex))
195         Вызывает OutDirectoriesInPak.Add(MoveTemp(FullPathInIndex))
200 Иначе
202   Объявляет — int32 SubDirIndex = FullPathInIndex.Len() > FullSearchPath.Len() ? FullPathInIndex.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromStart, FullSearchPath.Len() + 1) : INDEX_NONE;
206   Если (VisitFilter.bIncludeFiles && SubDirIndex == INDEX_NONE)
208     Объявляет — TStringBuilder<1024> FilePathUnderDirectory;
209     Цикл — for (FPakDirectory::TConstIterator FileIt(PakDirectory); FileIt; ++FileIt)
211       Операция — FilePathUnderDirectory << FileIt.Key()
212       Если (VisitFilter.ShouldVisit(FilePathUnderDirectory.ToView()))
214         Вызывает OutFiles.Add(PakPathCombine(FullPathInIndex, FilePathUnderDirectory.ToView()))
217       Вызывает FilePathUnderDirectory.Reset()
221   Если (VisitFilter.bIncludeDirectories && SubDirIndex >= 0)
223     Объявляет — FString SubDirPath = FullPathInIndex.Left(SubDirIndex + 1);
224     Если (VisitFilter.ShouldVisit(SubDirPath))
226       Вызывает OutDirectoriesInPak.AddUnique(MoveTemp(SubDirPath))
```

<a id="sym-1510117"></a>

## FPakFile::FVisitFilter::FVisitFilter

Source/Runtime/PakFile/Private/PakFile.inl, строка 233 · function

```
FPakFile::FVisitFilter::FVisitFilter(const ShouldVisitFunc & InShouldVisit,bool bInIncludeFiles,bool bInIncludeDirectories,bool bInRecursive)
```

Границы Ctags · строки 233–240

```
238 Пустое тело функции.
```

<a id="sym-1510118"></a>

## FPakFile::FindPrunedFilesAtPathInternal

Source/Runtime/PakFile/Private/PakFile.inl, строка 243 · function

```
void FPakFile::FindPrunedFilesAtPathInternal(const TCHAR * InPath,ContainerType & OutFiles,const FVisitFilter<ShouldVisitFunc> & VisitFilter) const
```

AST с фрагментами · строки 243–276

```
246 Объявляет — FString FullSearchPath(InPath);
247 Вызывает MakeDirectoryFromPath(FullSearchPath)
252 Если (!FullSearchPath.StartsWith(MountPoint) && !MountPoint.StartsWith(FullSearchPath))
254   Завершает вызов без значения
257 Объявляет — FScopedPakDirectoryIndexAccess ScopeAccess(*this);
258 Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING_VALIDATE
259   Если (ShouldValidatePrunedDirectory())
261     Объявляет — TSet<FString> FullFoundFiles, PrunedFoundFiles;
262     Вызывает FindFilesAtPathInIndex(DirectoryIndex, DirectoryTreeIndex, FullFoundFiles, FullSearchPath, VisitFilter)
263     Вызывает FindFilesAtPathInIndex(PrunedDirectoryIndex, PrunedDirectoryTreeIndex, PrunedFoundFiles, FullSearchPath, VisitFilter)
264     Вызывает ValidateDirectorySearch(FullFoundFiles, PrunedFoundFiles, InPath)
266     Перебор — for (const FString& FoundFile : FullFoundFiles)
268       Вызывает OutFiles.Add(FoundFile)
271   Фрагмент с неоднозначным синтаксисом — else
274 Вызывает FindFilesAtPathInIndex(DirectoryIndex, DirectoryTreeIndex, OutFiles, FullSearchPath, VisitFilter)
```

<a id="sym-1510119"></a>

## FPakFileModule::GetPlatformFile

Source/Runtime/PakFile/Private/PakFileModule.cpp, строка 14 · function

```
IPlatformFile * FPakFileModule::GetPlatformFile()
```

AST · строки 14–18

```
16 Вызывает check(Singleton.IsValid())
17 Возвращает Singleton.Get()
```

<a id="sym-1510120"></a>

## FPakFileModule::StartupModule

Source/Runtime/PakFile/Private/PakFileModule.cpp, строка 20 · function

```
void FPakFileModule::StartupModule()
```

AST · строки 20–24

```
22 Записывает в Singleton значение MakeUnique<FPakPlatformFile>()
23 Вызывает FModuleManager::LoadModuleChecked<IModuleInterface>(TEXT("RSA"))
```

<a id="sym-1510121"></a>

## FPakFileModule::ShutdownModule

Source/Runtime/PakFile/Private/PakFileModule.cpp, строка 26 · function

```
void FPakFileModule::ShutdownModule()
```

AST · строки 26–38

```
29 Если (Singleton.IsValid())
31   Если (FPlatformFileManager::Get().FindPlatformFile(Singleton.Get()->GetName()))
33     Вызывает FPlatformFileManager::Get().RemovePlatformFile(Singleton.Get())
37 Вызывает Singleton.Reset()
```

<a id="sym-1510122"></a>

## IMPLEMENT_MODULE

Source/Runtime/PakFile/Private/PakFileModule.cpp, строка 43 · prototype

```
IMPLEMENT_MODULE(FPakFileModule,PakFile)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1510123"></a>

## GetRequestPakIndexLow

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 14 · function

```
uint16 GetRequestPakIndexLow(FJoinedOffsetAndPakIndex Joined)
```

AST · строки 14–17

```
16 Возвращает uint16((Joined >> 48) & 0xffff)
```

<a id="sym-1510124"></a>

## GetRequestOffset

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 19 · function

```
int64 GetRequestOffset(FJoinedOffsetAndPakIndex Joined)
```

Возвращает результат int64 с аргументами Joined & 0xffffffffffffll. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает int64(Joined & 0xffffffffffffll)
```

<a id="sym-1510125"></a>

## MakeJoinedRequest

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 24 · function

```
FJoinedOffsetAndPakIndex MakeJoinedRequest(uint16 PakIndex,int64 Offset)
```

AST · строки 24–28

```
26 Вызывает check(Offset >= 0)
27 Возвращает (FJoinedOffsetAndPakIndex(PakIndex) << 48) | Offset
```

<a id="sym-1510126"></a>

## TIntervalTreeAllocator::TIntervalTreeAllocator

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 41 · function

```
TIntervalTreeAllocator::TIntervalTreeAllocator()
```

AST · строки 41–47

```
43 Вызывает check(GNextSalt < 4)
44 Записывает в Salt значение (GNextSalt++) << 30
45 Записывает в SaltMask значение MAX_uint32 << 30
46 Вызывает verify((Alloc() & ~SaltMask) == IntervalTreeInvalidIndex)
```

<a id="sym-1510127"></a>

## TIntervalTreeAllocator::Alloc

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 48 · function

```
TIntervalTreeIndex TIntervalTreeAllocator::Alloc()
```

AST · строки 48–63

```
50 Объявляет — int32 Result;
51 Если (FreeItems.Num())
53   Записывает в Result значение FreeItems.Pop()
55 Иначе
57   Записывает в Result значение Items.Num()
58   Вызывает Items.AddUninitialized()
61 Операция — new ((void*)&Items[Result]) TItem()
62 Возвращает Result | Salt
62 Операция — ;
```

<a id="sym-1510128"></a>

## TIntervalTreeAllocator::EnsureNoRealloc

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 64 · function

```
void TIntervalTreeAllocator::EnsureNoRealloc(int32 NeededNewNum)
```

AST · строки 64–70

```
66 Если (FreeItems.Num() + Items.GetSlack() < NeededNewNum)
68   Вызывает Items.Reserve(Items.Num() + NeededNewNum)
```

<a id="sym-1510129"></a>

## TIntervalTreeAllocator::Get

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 71 · function

```
TItem & TIntervalTreeAllocator::Get(TIntervalTreeIndex InIndex)
```

Границы Ctags · строки 71–76

```
73 Объявляет — TIntervalTreeIndex Index = InIndex & ~SaltMask;
74 Вызывает check((InIndex & SaltMask) == Salt && Index != IntervalTreeInvalidIndex && Index >= 0 && Index < (uint32)Items.Num())
75 Возвращает Items[Index]
```

<a id="sym-1510130"></a>

## TIntervalTreeAllocator::Free

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 77 · function

```
void TIntervalTreeAllocator::Free(TIntervalTreeIndex InIndex)
```

AST · строки 77–90

```
79 Объявляет — TIntervalTreeIndex Index = InIndex & ~SaltMask;
80 Вызывает check((InIndex & SaltMask) == Salt && Index != IntervalTreeInvalidIndex && Index >= 0 && Index < (uint32)Items.Num())
81 Вызывает Items[Index].~TItem()
82 Вызывает FreeItems.Push(Index)
83 Если (FreeItems.Num() + 1 == Items.Num())
86   Вызывает Items.Empty()
87   Вызывает FreeItems.Empty()
88   Вызывает verify((Alloc() & ~SaltMask) == IntervalTreeInvalidIndex)
```

<a id="sym-1510131"></a>

## TIntervalTreeAllocator::CheckIndex

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 91 · function

```
void TIntervalTreeAllocator::CheckIndex(TIntervalTreeIndex InIndex)
```

AST · строки 91–95

```
93 Объявляет — TIntervalTreeIndex Index = InIndex & ~SaltMask;
94 Вызывает check((InIndex & SaltMask) == Salt && Index != IntervalTreeInvalidIndex && Index >= 0 && Index < (uint32)Items.Num())
```

<a id="sym-1510132"></a>

## FIntervalTreeNode::FIntervalTreeNode

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 105 · function

```
FIntervalTreeNode::FIntervalTreeNode()
```

AST · строки 105–110

```
106 Инициализирует — : LeftChildOrRootOfLeftList(IntervalTreeInvalidIndex) , RootOfOnList(IntervalTreeInvalidIndex) , RightChildOrRootOfRightList(IntervalTreeInvalidIndex)
109 Пустое тело функции.
```

<a id="sym-1510133"></a>

## FIntervalTreeNode::~FIntervalTreeNode

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 111 · function

```
FIntervalTreeNode::~FIntervalTreeNode()
```

Передаёт управление check с аргументами LeftChildOrRootOfLeftList == IntervalTreeInvalidIndex && RootOfOnList == IntervalTreeInvalidIndex && RightChildOrRootOfRightList == IntervalTreeInvalidIndex. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает check(LeftChildOrRootOfLeftList == IntervalTreeInvalidIndex && RootOfOnList == IntervalTreeInvalidIndex && RightChildOrRootOfRightList == IntervalTreeInvalidIndex)
```

<a id="sym-1510134"></a>

## HighBit

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 119 · function

```
uint64 HighBit(uint64 x)
```

AST · строки 119–122

```
121 Возвращает x & (1ull << 63)
```

<a id="sym-1510135"></a>

## IntervalsIntersect

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 124 · function

```
bool IntervalsIntersect(uint64 Min1,uint64 Max1,uint64 Min2,uint64 Max2)
```

AST · строки 124–127

```
126 Возвращает !(Max2 < Min1 || Max1 < Min2)
```

<a id="sym-1510136"></a>

## AddToIntervalTree_Dangerous

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 131 · function

```
void AddToIntervalTree_Dangerous(TIntervalTreeIndex * RootNode,TIntervalTreeAllocator<TItem> & Allocator,TIntervalTreeIndex Index,uint64 MinInterval,uint64 MaxInterval,uint32 CurrentShift,uint32 MaxShift)
```

AST · строки 131–181

```
141 Цикл с условием — while (true)
143   Если (*RootNode == IntervalTreeInvalidIndex)
145     Записывает в *RootNode значение GIntervalTreeNodeNodeAllocator.Alloc()
148   Объявляет — int64 MinShifted = HighBit(MinInterval << CurrentShift);
149   Объявляет — int64 MaxShifted = HighBit(MaxInterval << CurrentShift);
150   Объявляет — FIntervalTreeNode& Root = GIntervalTreeNodeNodeAllocator.Get(*RootNode);
152   Если (MinShifted == MaxShifted && CurrentShift < MaxShift)
154     Операция — CurrentShift++
155     Записывает в RootNode значение (!MinShifted) ? &Root.LeftChildOrRootOfLeftList : &Root.RightChildOrRootOfRightList
157   Иначе
159     Объявляет — TItem& Item = Allocator.Get(Index);
160     Если (MinShifted != MaxShifted)
162       Записывает в Item.Next значение Root.RootOfOnList
163       Записывает в Root.RootOfOnList значение Index
165     Иначе
167       Если (!MinShifted)
169         Записывает в Item.Next значение Root.LeftChildOrRootOfLeftList
170         Записывает в Root.LeftChildOrRootOfLeftList значение Index
172       Иначе
174         Записывает в Item.Next значение Root.RightChildOrRootOfRightList
175         Записывает в Root.RightChildOrRootOfRightList значение Index
178     Завершает вызов без значения
```

<a id="sym-1510137"></a>

## AddToIntervalTree

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 184 · function

```
void AddToIntervalTree(TIntervalTreeIndex * RootNode,TIntervalTreeAllocator<TItem> & Allocator,TIntervalTreeIndex Index,uint32 StartShift,uint32 MaxShift)
```

AST · строки 184–199

```
192 Вызывает GIntervalTreeNodeNodeAllocator.EnsureNoRealloc(1 + MaxShift - StartShift)
193 Объявляет — TItem& Item = Allocator.Get(Index);
194 Вызывает check(Item.Next == IntervalTreeInvalidIndex)
195 Объявляет — uint64 MinInterval = GetRequestOffset(Item.OffsetAndPakIndex);
196 Объявляет — uint64 MaxInterval = MinInterval + Item.Size - 1;
197 Вызывает AddToIntervalTree_Dangerous(RootNode, Allocator, Index, MinInterval, MaxInterval, StartShift, MaxShift)
```

<a id="sym-1510138"></a>

## ScanNodeListForRemoval

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 202 · function

```
bool ScanNodeListForRemoval(TIntervalTreeIndex * Iter,TIntervalTreeAllocator<TItem> & Allocator,TIntervalTreeIndex Index,uint64 MinInterval,uint64 MaxInterval)
```

AST · строки 202–223

```
210 Цикл с условием — while (*Iter != IntervalTreeInvalidIndex)
213   Объявляет — TItem& Item = Allocator.Get(*Iter);
214   Если (*Iter == Index)
216     Записывает в *Iter значение Item.Next
217     Записывает в Item.Next значение IntervalTreeInvalidIndex
218     Возвращает true
220   Записывает в Iter значение &Item.Next
222 Возвращает false
```

<a id="sym-1510139"></a>

## RemoveFromIntervalTree

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 226 · function

```
bool RemoveFromIntervalTree(TIntervalTreeIndex * RootNode,TIntervalTreeAllocator<TItem> & Allocator,TIntervalTreeIndex Index,uint64 MinInterval,uint64 MaxInterval,uint32 CurrentShift,uint32 MaxShift)
```

AST · строки 226–280

```
236 Объявляет — bool bResult = false;
237 Если (*RootNode != IntervalTreeInvalidIndex)
239   Объявляет — int64 MinShifted = HighBit(MinInterval << CurrentShift);
240   Объявляет — int64 MaxShifted = HighBit(MaxInterval << CurrentShift);
241   Объявляет — FIntervalTreeNode& Root = GIntervalTreeNodeNodeAllocator.Get(*RootNode);
243   Если (!MinShifted && !MaxShifted)
245     Если (CurrentShift == MaxShift)
247       Записывает в bResult значение ScanNodeListForRemoval(&Root.LeftChildOrRootOfLeftList, Allocator, Index, MinInterval, MaxInterval)
249     Иначе
251       Записывает в bResult значение RemoveFromIntervalTree(&Root.LeftChildOrRootOfLeftList, Allocator, Index, MinInterval, MaxInterval, CurrentShift + 1, MaxShift)
254   Иначе
254     Если (!MinShifted && MaxShifted)
256       Записывает в bResult значение ScanNodeListForRemoval(&Root.RootOfOnList, Allocator, Index, MinInterval, MaxInterval)
258     Иначе
260       Если (CurrentShift == MaxShift)
262         Записывает в bResult значение ScanNodeListForRemoval(&Root.RightChildOrRootOfRightList, Allocator, Index, MinInterval, MaxInterval)
264       Иначе
266         Записывает в bResult значение RemoveFromIntervalTree(&Root.RightChildOrRootOfRightList, Allocator, Index, MinInterval, MaxInterval, CurrentShift + 1, MaxShift)
269   Если (bResult)
271     Если (Root.LeftChildOrRootOfLeftList == IntervalTreeInvalidIndex && Root.RootOfOnList == IntervalTreeInvalidIndex && Root.RightChildOrRootOfRightList == IntervalTreeInvalidIndex)
273       Вызывает check(&Root == &GIntervalTreeNodeNodeAllocator.Get(*RootNode))
274       Вызывает GIntervalTreeNodeNodeAllocator.Free(*RootNode)
275       Записывает в *RootNode значение IntervalTreeInvalidIndex
279 Возвращает bResult
```

<a id="sym-1510140"></a>

## RemoveFromIntervalTree

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 283 · function

```
bool RemoveFromIntervalTree(TIntervalTreeIndex * RootNode,TIntervalTreeAllocator<TItem> & Allocator,TIntervalTreeIndex Index,uint32 StartShift,uint32 MaxShift)
```

AST · строки 283–295

```
291 Объявляет — TItem& Item = Allocator.Get(Index);
292 Объявляет — uint64 MinInterval = GetRequestOffset(Item.OffsetAndPakIndex);
293 Объявляет — uint64 MaxInterval = MinInterval + Item.Size - 1;
294 Возвращает RemoveFromIntervalTree(RootNode, Allocator, Index, MinInterval, MaxInterval, StartShift, MaxShift)
```

<a id="sym-1510141"></a>

## ScanNodeListForRemovalFunc

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 298 · function

```
void ScanNodeListForRemovalFunc(TIntervalTreeIndex * Iter,TIntervalTreeAllocator<TItem> & Allocator,uint64 MinInterval,uint64 MaxInterval,TFunctionRef<bool (TIntervalTreeIndex)> Func)
```

AST · строки 298–323

```
306 Цикл с условием — while (*Iter != IntervalTreeInvalidIndex)
308   Объявляет — TItem& Item = Allocator.Get(*Iter);
309   Объявляет — uint64 Offset = uint64(GetRequestOffset(Item.OffsetAndPakIndex));
310   Объявляет — uint64 LastByte = Offset + uint64(Item.Size) - 1;
313   Объявляет — TIntervalTreeIndex NextIndex = Item.Next;
314   Если (IntervalsIntersect(MinInterval, MaxInterval, Offset, LastByte) && Func(*Iter))
316     Записывает в *Iter значение NextIndex
318   Иначе
320     Записывает в Iter значение &Item.Next
```

<a id="sym-1510142"></a>

## MaybeRemoveOverlappingNodesInIntervalTree

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 326 · function

```
void MaybeRemoveOverlappingNodesInIntervalTree(TIntervalTreeIndex * RootNode,TIntervalTreeAllocator<TItem> & Allocator,uint64 MinInterval,uint64 MaxInterval,uint64 MinNode,uint64 MaxNode,uint32 CurrentShift,uint32 MaxShift,TFunctionRef<bool (TIntervalTreeIndex)> Func)
```

AST · строки 326–388

```
338 Если (*RootNode != IntervalTreeInvalidIndex)
340   Объявляет — int64 MinShifted = HighBit(MinInterval << CurrentShift);
341   Объявляет — int64 MaxShifted = HighBit(MaxInterval << CurrentShift);
342   Объявляет — FIntervalTreeNode& Root = GIntervalTreeNodeNodeAllocator.Get(*RootNode);
343   Объявляет — uint64 Center = (MinNode + MaxNode + 1) >> 1;
348   Если (!MinShifted)
350     Если (CurrentShift == MaxShift)
353       Вызывает ScanNodeListForRemovalFunc(&Root.LeftChildOrRootOfLeftList, Allocator, MinInterval, MaxInterval, Func)
355     Иначе
358       Вызывает MaybeRemoveOverlappingNodesInIntervalTree(&Root.LeftChildOrRootOfLeftList, Allocator, MinInterval, FMath::Min(MaxInterval, Center - 1), MinNode, Center - 1, CurrentShift + 1, MaxShift, Func)
363   Вызывает ScanNodeListForRemovalFunc(&Root.RootOfOnList, Allocator, MinInterval, MaxInterval, Func)
365   Если (MaxShifted)
367     Если (CurrentShift == MaxShift)
370       Вызывает ScanNodeListForRemovalFunc(&Root.RightChildOrRootOfRightList, Allocator, MinInterval, MaxInterval, Func)
372     Иначе
375       Вызывает MaybeRemoveOverlappingNodesInIntervalTree(&Root.RightChildOrRootOfRightList, Allocator, FMath::Max(MinInterval, Center), MaxInterval, Center, MaxNode, CurrentShift + 1, MaxShift, Func)
381   Если (Root.LeftChildOrRootOfLeftList == IntervalTreeInvalidIndex && Root.RootOfOnList == IntervalTreeInvalidIndex && Root.RightChildOrRootOfRightList == IntervalTreeInvalidIndex)
383     Вызывает check(&Root == &GIntervalTreeNodeNodeAllocator.Get(*RootNode))
384     Вызывает GIntervalTreeNodeNodeAllocator.Free(*RootNode)
385     Записывает в *RootNode значение IntervalTreeInvalidIndex
```

<a id="sym-1510143"></a>

## ScanNodeList

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 392 · function

```
bool ScanNodeList(TIntervalTreeIndex Iter,TIntervalTreeAllocator<TItem> & Allocator,uint64 MinInterval,uint64 MaxInterval,TFunctionRef<bool (TIntervalTreeIndex)> Func)
```

AST · строки 392–415

```
400 Цикл с условием — while (Iter != IntervalTreeInvalidIndex)
402   Объявляет — TItem& Item = Allocator.Get(Iter);
403   Объявляет — uint64 Offset = uint64(GetRequestOffset(Item.OffsetAndPakIndex));
404   Объявляет — uint64 LastByte = Offset + uint64(Item.Size) - 1;
405   Если (IntervalsIntersect(MinInterval, MaxInterval, Offset, LastByte))
407     Если (!Func(Iter))
409       Возвращает false
412   Записывает в Iter значение Item.Next
414 Возвращает true
```

<a id="sym-1510144"></a>

## OverlappingNodesInIntervalTree

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 418 · function

```
bool OverlappingNodesInIntervalTree(TIntervalTreeIndex RootNode,TIntervalTreeAllocator<TItem> & Allocator,uint64 MinInterval,uint64 MaxInterval,uint64 MinNode,uint64 MaxNode,uint32 CurrentShift,uint32 MaxShift,TFunctionRef<bool (TIntervalTreeIndex)> Func)
```

AST · строки 418–477

```
430 Если (RootNode != IntervalTreeInvalidIndex)
432   Объявляет — int64 MinShifted = HighBit(MinInterval << CurrentShift);
433   Объявляет — int64 MaxShifted = HighBit(MaxInterval << CurrentShift);
434   Объявляет — FIntervalTreeNode& Root = GIntervalTreeNodeNodeAllocator.Get(RootNode);
435   Объявляет — uint64 Center = (MinNode + MaxNode + 1) >> 1;
437   Если (!MinShifted)
439     Если (CurrentShift == MaxShift)
441       Если (!ScanNodeList(Root.LeftChildOrRootOfLeftList, Allocator, MinInterval, MaxInterval, Func))
443         Возвращает false
446     Иначе
448       Если (!OverlappingNodesInIntervalTree(Root.LeftChildOrRootOfLeftList, Allocator, MinInterval, FMath::Min(MaxInterval, Center - 1), MinNode, Center - 1, CurrentShift + 1, MaxShift, Func))
450         Возвращает false
454   Если (!ScanNodeList(Root.RootOfOnList, Allocator, MinInterval, MaxInterval, Func))
456     Возвращает false
458   Если (MaxShifted)
460     Если (CurrentShift == MaxShift)
462       Если (!ScanNodeList(Root.RightChildOrRootOfRightList, Allocator, MinInterval, MaxInterval, Func))
464         Возвращает false
467     Иначе
469       Если (!OverlappingNodesInIntervalTree(Root.RightChildOrRootOfRightList, Allocator, FMath::Max(MinInterval, Center), MaxInterval, Center, MaxNode, CurrentShift + 1, MaxShift, Func))
471         Возвращает false
476 Возвращает true
```

<a id="sym-1510145"></a>

## ScanNodeListWithShrinkingInterval

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 480 · function

```
bool ScanNodeListWithShrinkingInterval(TIntervalTreeIndex Iter,TIntervalTreeAllocator<TItem> & Allocator,uint64 MinInterval,uint64 & MaxInterval,TFunctionRef<bool (TIntervalTreeIndex)> Func)
```

AST · строки 480–505

```
488 Цикл с условием — while (Iter != IntervalTreeInvalidIndex)
490   Объявляет — TItem& Item = Allocator.Get(Iter);
491   Объявляет — uint64 Offset = uint64(GetRequestOffset(Item.OffsetAndPakIndex));
492   Объявляет — uint64 LastByte = Offset + uint64(Item.Size) - 1;
494   Если (IntervalsIntersect(MinInterval, MaxInterval, Offset, LastByte))
497     Если (!Func(Iter))
499       Возвращает false
502   Записывает в Iter значение Item.Next
504 Возвращает true
```

<a id="sym-1510146"></a>

## OverlappingNodesInIntervalTreeWithShrinkingInterval

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 508 · function

```
bool OverlappingNodesInIntervalTreeWithShrinkingInterval(TIntervalTreeIndex RootNode,TIntervalTreeAllocator<TItem> & Allocator,uint64 MinInterval,uint64 & MaxInterval,uint64 MinNode,uint64 MaxNode,uint32 CurrentShift,uint32 MaxShift,TFunctionRef<bool (TIntervalTreeIndex)> Func)
```

AST · строки 508–569

```
520 Если (RootNode != IntervalTreeInvalidIndex)
523   Объявляет — int64 MinShifted = HighBit(MinInterval << CurrentShift);
524   Объявляет — int64 MaxShifted = HighBit(FMath::Min(MaxInterval, MaxNode) << CurrentShift);
525   Объявляет — FIntervalTreeNode& Root = GIntervalTreeNodeNodeAllocator.Get(RootNode);
526   Объявляет — uint64 Center = (MinNode + MaxNode + 1) >> 1;
528   Если (!MinShifted)
530     Если (CurrentShift == MaxShift)
532       Если (!ScanNodeListWithShrinkingInterval(Root.LeftChildOrRootOfLeftList, Allocator, MinInterval, MaxInterval, Func))
534         Возвращает false
537     Иначе
539       Если (!OverlappingNodesInIntervalTreeWithShrinkingInterval(Root.LeftChildOrRootOfLeftList, Allocator, MinInterval, MaxInterval, MinNode, Center - 1, CurrentShift + 1, MaxShift, Func))
541         Возвращает false
545   Если (!ScanNodeListWithShrinkingInterval(Root.RootOfOnList, Allocator, MinInterval, MaxInterval, Func))
547     Возвращает false
549   Записывает в MaxShifted значение HighBit(FMath::Min(MaxInterval, MaxNode) << CurrentShift)
550   Если (MaxShifted)
552     Если (CurrentShift == MaxShift)
554       Если (!ScanNodeListWithShrinkingInterval(Root.RightChildOrRootOfRightList, Allocator, MinInterval, MaxInterval, Func))
556         Возвращает false
559     Иначе
561       Если (!OverlappingNodesInIntervalTreeWithShrinkingInterval(Root.RightChildOrRootOfRightList, Allocator, FMath::Max(MinInterval, Center), MaxInterval, Center, MaxNode, CurrentShift + 1, MaxShift, Func))
563         Возвращает false
568 Возвращает true
```

<a id="sym-1510147"></a>

## MaskInterval

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 573 · function

```
void MaskInterval(TIntervalTreeIndex Index,TIntervalTreeAllocator<TItem> & Allocator,uint64 MinInterval,uint64 MaxInterval,uint32 BytesToBitsShift,uint64 * Bits)
```

AST · строки 573–609

```
582 Объявляет — TItem& Item = Allocator.Get(Index);
583 Объявляет — uint64 Offset = uint64(GetRequestOffset(Item.OffsetAndPakIndex));
584 Объявляет — uint64 LastByte = Offset + uint64(Item.Size) - 1;
585 Объявляет — uint64 InterMinInterval = FMath::Max(MinInterval, Offset);
586 Объявляет — uint64 InterMaxInterval = FMath::Min(MaxInterval, LastByte);
587 Если (InterMinInterval <= InterMaxInterval)
589   Объявляет — uint32 FirstBit = uint32((InterMinInterval - MinInterval) >> BytesToBitsShift);
590   Объявляет — uint32 LastBit = uint32((InterMaxInterval - MinInterval) >> BytesToBitsShift);
591   Объявляет — uint32 FirstQWord = FirstBit >> 6;
592   Объявляет — uint32 LastQWord = LastBit >> 6;
593   Объявляет — uint32 FirstBitQWord = FirstBit & 63;
594   Объявляет — uint32 LastBitQWord = LastBit & 63;
595   Если (FirstQWord == LastQWord)
597     Обновляет Bits[FirstQWord] операцией |= с ((MAX_uint64 << FirstBitQWord) & (MAX_uint64 >> (63 - LastBitQWord)))
599   Иначе
601     Обновляет Bits[FirstQWord] операцией |= с (MAX_uint64 << FirstBitQWord)
602     Цикл — for (uint32 QWordIndex = FirstQWord + 1; QWordIndex < LastQWord; QWordIndex++)
604       Записывает в Bits[QWordIndex] значение MAX_uint64
606     Обновляет Bits[LastQWord] операцией |= с (MAX_uint64 >> (63 - LastBitQWord))
```

<a id="sym-1510148"></a>

## OverlappingNodesInIntervalTreeMask

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 614 · function

```
void OverlappingNodesInIntervalTreeMask(TIntervalTreeIndex RootNode,TIntervalTreeAllocator<TItem> & Allocator,uint64 MinInterval,uint64 MaxInterval,uint64 MinNode,uint64 MaxNode,uint32 CurrentShift,uint32 MaxShift,uint32 BytesToBitsShift,uint64 * Bits)
```

AST · строки 614–642

```
627 Вызывает OverlappingNodesInIntervalTree( RootNode, Allocator, MinInterval, MaxInterval, MinNode, MaxNode, CurrentShift, MaxShift, [&Allocator, MinInterval, MaxInterval, BytesToBitsShift, Bits](TIntervalTreeIndex Index) -> bool { MaskInterval(Index, Allocator, MinInterval, MaxInterval, BytesToBitsShift, Bits); return true; } )
```

<a id="sym-1510149"></a>

## OverlappingNodesInIntervalTreeMask::__anon223a9d6f0202

Source/Runtime/PakFile/Private/PakIntervalTree.inl, строка 637 · function

```
bool OverlappingNodesInIntervalTreeMask::__anon223a9d6f0202(TIntervalTreeIndex Index)
```

Лямбда AST · строки 637–640

```
636 Захват лямбды — [&Allocator, MinInterval, MaxInterval, BytesToBitsShift, Bits]
638 Вызывает MaskInterval(Index, Allocator, MinInterval, MaxInterval, BytesToBitsShift, Bits)
639 Возвращает true
```

<a id="sym-1510150"></a>

## FChunkCacheWorker::FChunkCacheWorker

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 33 · function

```
FChunkCacheWorker::FChunkCacheWorker(TUniquePtr<FArchive> InReader,const TCHAR * Filename)
```

AST · строки 33–49

```
34 Инициализирует — : Thread(nullptr) , Reader(MoveTemp(InReader)) , QueuedRequestsEvent(nullptr)
38 Записывает в Signatures значение FPakPlatformFile::GetPakSignatureFile(Filename)
40 Если (Signatures.IsValid())
42   Объявляет — const bool bEnableMultithreading = FPlatformProcess::SupportsMultithreading();
43   Если (bEnableMultithreading)
45     Записывает в QueuedRequestsEvent значение FPlatformProcess::GetSynchEventFromPool()
46     Записывает в Thread значение FRunnableThread::Create(this, TEXT("FChunkCacheWorker"), 0, TPri_BelowNormal)
```

<a id="sym-1510151"></a>

## FChunkCacheWorker::~FChunkCacheWorker

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 51 · function

```
FChunkCacheWorker::~FChunkCacheWorker()
```

AST · строки 51–60

```
53 Операция — delete Thread
54 Записывает в Thread значение nullptr
55 Если (QueuedRequestsEvent != nullptr)
57   Вызывает FPlatformProcess::ReturnSynchEventToPool(QueuedRequestsEvent)
58   Записывает в QueuedRequestsEvent значение nullptr
```

<a id="sym-1510152"></a>

## FChunkCacheWorker::Init

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 62 · function

```
bool FChunkCacheWorker::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–65

```
64 Возвращает true
```

<a id="sym-1510153"></a>

## FChunkCacheWorker::Run

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 67 · function

```
uint32 FChunkCacheWorker::Run()
```

AST · строки 67–78

```
69 Вызывает check(QueuedRequestsEvent)
70 Цикл с условием — while (StopTaskCounter.GetValue() == 0)
72   Если (QueuedRequestsEvent->Wait())
74     Вызывает ProcessQueue()
77 Возвращает 0
```

<a id="sym-1510154"></a>

## FChunkCacheWorker::Stop

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 80 · function

```
void FChunkCacheWorker::Stop()
```

AST · строки 80–87

```
82 Вызывает StopTaskCounter.Increment()
83 Если (QueuedRequestsEvent)
85   Вызывает QueuedRequestsEvent->Trigger()
```

<a id="sym-1510155"></a>

## FChunkCacheWorker::GetCachedChunkBuffer

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 89 · function

```
FChunkBuffer * FChunkCacheWorker::GetCachedChunkBuffer(int32 ChunkIndex)
```

AST · строки 89–102

```
91 Цикл — for (int32 BufferIndex = 0; BufferIndex < MaxCachedChunks; ++BufferIndex)
93   Если (CachedChunks[BufferIndex].ChunkIndex == ChunkIndex)
96     Операция — CachedChunks[BufferIndex].LockCount++
97     Записывает в CachedChunks[BufferIndex].LastAccessTime значение FPlatformTime::Seconds()
98     Возвращает &CachedChunks[BufferIndex]
101 Возвращает NULL
```

<a id="sym-1510156"></a>

## FChunkCacheWorker::GetFreeBuffer

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 104 · function

```
FChunkBuffer * FChunkCacheWorker::GetFreeBuffer()
```

AST · строки 104–125

```
106 Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_FChunkCacheWorker_GetFreeBuffer)
109 Объявляет — FChunkBuffer* LeastRecentFreeBuffer = NULL;
110 Цикл — for (int32 BufferIndex = 0; BufferIndex < MaxCachedChunks; ++BufferIndex)
112   Если (CachedChunks[BufferIndex].LockCount == 0 && (LeastRecentFreeBuffer == NULL || LeastRecentFreeBuffer->LastAccessTime > CachedChunks[BufferIndex].LastAccessTime))
115     Записывает в LeastRecentFreeBuffer значение &CachedChunks[BufferIndex]
118 Если (LeastRecentFreeBuffer)
121   Операция — LeastRecentFreeBuffer->LockCount++
122   Записывает в LeastRecentFreeBuffer->LastAccessTime значение FPlatformTime::Seconds()
124 Возвращает LeastRecentFreeBuffer
```

<a id="sym-1510157"></a>

## FChunkCacheWorker::ReleaseBuffer

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 127 · function

```
void FChunkCacheWorker::ReleaseBuffer(int32 ChunkIndex)
```

AST · строки 127–139

```
129 Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_FChunkCacheWorker_ReleaseBuffer)
131 Цикл — for (int32 BufferIndex = 0; BufferIndex < MaxCachedChunks; ++BufferIndex)
133   Если (CachedChunks[BufferIndex].ChunkIndex == ChunkIndex)
135     Операция — CachedChunks[BufferIndex].LockCount--
136     Вызывает check(CachedChunks[BufferIndex].LockCount >= 0)
```

<a id="sym-1510158"></a>

## FChunkCacheWorker::AcquireNotificationEvent

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 141 · function

```
FEvent * FChunkCacheWorker::AcquireNotificationEvent() const
```

Возвращает результат FPlatformProcess::GetSynchEventFromPool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает FPlatformProcess::GetSynchEventFromPool()
```

<a id="sym-1510159"></a>

## FChunkCacheWorker::ReleaseNotificationEvent

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 146 · function

```
void FChunkCacheWorker::ReleaseNotificationEvent(FEvent * Event)
```

AST · строки 146–157

```
148 Вызывает check(Event != nullptr)
150 Вызывает EventsToRelease.Push(Event)
153 Если (QueuedRequestsEvent)
155   Вызывает QueuedRequestsEvent->Trigger()
```

<a id="sym-1510160"></a>

## FChunkCacheWorker::ProcessQueue

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 159 · function

```
int32 FChunkCacheWorker::ProcessQueue()
```

AST · строки 159–251

```
161 Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_FChunkCacheWorker_ProcessQueue)
162 Вызывает INC_DWORD_STAT(STAT_FChunkCacheWorker_NumProcessQueue)
165 Если (PendingQueueCounter.GetValue() > 0)
167   Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_FChunkCacheWorker_RequestQueueUpdate)
169   Объявляет — FScopeLock LockQueue(&QueueLock);
170   Вызывает ActiveRequests.Append(RequestQueue)
171   Вызывает PendingQueueCounter.Subtract(RequestQueue.Num())
172   Вызывает RequestQueue.Empty()
176 Объявляет — int32 ProcessedRequests = ActiveRequests.Num();
178 Если (ProcessedRequests)
180   Вызывает INC_DWORD_STAT(STAT_FChunkCacheWorker_NumProcessQueueWithWork)
183 Объявляет — bool bFreedUpResourceWithoutHandingItOut = false;
184 Цикл — for (int32 RequestIndex = 0; RequestIndex < ActiveRequests.Num(); ++RequestIndex)
186   Объявляет — FChunkRequest& Request = *ActiveRequests[RequestIndex];
187   Если (Request.RefCount.GetValue() == 0)
191     Вызывает ReleaseBuffer(Request.Index)
192     Вызывает ActiveRequests.RemoveAt(RequestIndex--)
193     Вызывает FreeChunkRequests.Push(&Request)
197     Записывает в bFreedUpResourceWithoutHandingItOut значение true
199   Иначе
199     Если (Request.Buffer == NULL)
202       Объявляет — FChunkBuffer* CachedBuffer = GetCachedChunkBuffer(Request.Index);
203       Если (!CachedBuffer)
206         Записывает в CachedBuffer значение GetFreeBuffer()
207         Если (!!CachedBuffer)
210           Записывает в bFreedUpResourceWithoutHandingItOut значение false
211           Записывает в CachedBuffer->ChunkIndex значение Request.Index
212           Записывает в Request.Buffer значение CachedBuffer
213           Вызывает CheckSignature(Request)
216       Иначе
218         Записывает в Request.Buffer значение CachedBuffer
221       Если (!!CachedBuffer)
223         Вызывает check(Request.Buffer == CachedBuffer)
226         Вызывает Request.RefCount.Decrement()
227         Вызывает Request.IsTrusted.Increment()
229         Если (Request.Event != nullptr)
231           Вызывает Request.Event->Trigger()
236 Если (bFreedUpResourceWithoutHandingItOut && QueuedRequestsEvent)
238   Вызывает QueuedRequestsEvent->Trigger()
242 Если (!EventsToRelease.IsEmpty())
244   Цикл с условием — while (FEvent* EventToRelease = EventsToRelease.Pop())
246     Вызывает FPlatformProcess::ReturnSynchEventToPool(EventToRelease)
250 Возвращает ProcessedRequests
```

<a id="sym-1510161"></a>

## FChunkCacheWorker::CheckSignature

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 253 · function

```
bool FChunkCacheWorker::CheckSignature(const FChunkRequest & ChunkInfo)
```

AST · строки 253–295

```
255 Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_FChunkCacheWorker_CheckSignature)
257 Объявляет — bool bChunkHashesMatch = false;
258 Вызывает check(Signatures.IsValid())
261 Если (ensure(IsValid()))
263   Объявляет — TPakChunkHash ChunkHash;
266   Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_FChunkCacheWorker_Serialize)
267   Вызывает Reader->Seek(ChunkInfo.Offset)
268   Вызывает Reader->Serialize(ChunkInfo.Buffer->Data, ChunkInfo.Size)
271   Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_FChunkCacheWorker_HashBuffer)
272   Записывает в ChunkHash значение ComputePakChunkHash(ChunkInfo.Buffer->Data, ChunkInfo.Size)
275   Записывает в bChunkHashesMatch значение IsValid() && (ChunkHash == Signatures->ChunkHashes[ChunkInfo.Index])
276   Если (!bChunkHashesMatch)
278     Вызывает UE_LOGF(LogPakFile, Warning, "Pak chunk signing mismatch on chunk [%i/%i]! Expected %ls, Received %ls", ChunkInfo.Index, Signatures->ChunkHashes.Num() - 1, *ChunkHashToString(Signatures->ChunkHashes[ChunkInfo.Index]), *ChunkHashToString(ChunkHash))
280     Если (Signatures->DecryptedHash != Signatures->ComputeCurrentPrincipalHash())
282       Вызывает UE_LOGF(LogPakFile, Warning, "Principal signature table has changed since initialization!")
285     Объявляет — const FPakChunkSignatureCheckFailedData Data(Reader->GetArchiveName(), Signatures->ChunkHashes[ChunkInfo.Index], ChunkHash, ChunkInfo.Index);
286     Вызывает FPakPlatformFile::BroadcastPakChunkSignatureCheckFailure(Data)
289 Иначе
291   Вызывает FMemory::Memset(ChunkInfo.Buffer->Data, 0xcd, ChunkInfo.Size)
294 Возвращает bChunkHashesMatch
```

<a id="sym-1510162"></a>

## FChunkCacheWorker::RequestChunk

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 297 · function

```
FChunkRequest & FChunkCacheWorker::RequestChunk(int32 ChunkIndex,int64 StartOffset,int64 ChunkSize,FEvent * Event)
```

Границы Ctags · строки 297–323

```
299 Объявляет — FChunkRequest* NewChunk = FreeChunkRequests.Pop();
300 Если (NewChunk == NULL)
302   Записывает в NewChunk значение new FChunkRequest()
304 Записывает в NewChunk->Index значение ChunkIndex
305 Записывает в NewChunk->Offset значение StartOffset
306 Записывает в NewChunk->Size значение ChunkSize
307 Записывает в NewChunk->Buffer значение NULL
308 Вызывает NewChunk->IsTrusted.Set(0)
310 Вызывает NewChunk->RefCount.Set(2)
311 Записывает в NewChunk->Event значение Event
313 Вызывает QueueLock.Lock()
314 Вызывает RequestQueue.Add(NewChunk)
315 Вызывает PendingQueueCounter.Increment()
316 Вызывает QueueLock.Unlock()
317 Если (QueuedRequestsEvent)
319   Вызывает QueuedRequestsEvent->Trigger()
322 Возвращает *NewChunk
```

<a id="sym-1510163"></a>

## FChunkCacheWorker::IsValid

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 325 · function

```
bool FChunkCacheWorker::IsValid() const
```

AST · строки 325–328

```
327 Возвращает Signatures.IsValid() && (Signatures->ChunkHashes.Num() > 0)
```

<a id="sym-1510164"></a>

## FChunkCacheWorker::ReleaseChunk

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 330 · function

```
void FChunkCacheWorker::ReleaseChunk(FChunkRequest & Chunk)
```

AST · строки 330–336

```
332 Если (Chunk.RefCount.Decrement() == 0 && QueuedRequestsEvent != nullptr)
334   Вызывает QueuedRequestsEvent->Trigger()
```

<a id="sym-1510165"></a>

## FSignedArchiveReader::FSignedArchiveReader

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 338 · function

```
FSignedArchiveReader::FSignedArchiveReader(FArchive * InPakReader,FChunkCacheWorker * InSignatureChecker)
```

AST · строки 338–351

```
339 Инициализирует — : ChunkCount(0) , PakReader(InPakReader) , SizeOnDisk(0) , PakSize(0) , PakOffset(0) , SignatureChecker(InSignatureChecker)
347 Вызывает this->SetIsLoading(true)
348 Записывает в SizeOnDisk значение PakReader->TotalSize()
349 Записывает в ChunkCount значение SizeOnDisk / FPakInfo::MaxChunkDataSize + ((SizeOnDisk % FPakInfo::MaxChunkDataSize) ? 1 : 0)
350 Записывает в PakSize значение SizeOnDisk
```

<a id="sym-1510166"></a>

## FSignedArchiveReader::~FSignedArchiveReader

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 353 · function

```
FSignedArchiveReader::~FSignedArchiveReader()
```

AST · строки 353–357

```
355 Операция — delete PakReader
356 Записывает в PakReader значение NULL
```

<a id="sym-1510167"></a>

## FSignedArchiveReader::CalculateChunkSize

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 359 · function

```
int64 FSignedArchiveReader::CalculateChunkSize(int64 ChunkIndex) const
```

AST · строки 359–379

```
361 Если (ChunkIndex == (ChunkCount - 1))
363   Объявляет — const int64 MaxChunkSize = FPakInfo::MaxChunkDataSize;
364   Объявляет — int64 Slack = SizeOnDisk % MaxChunkSize;
365   Если (!Slack)
367     Возвращает FPakInfo::MaxChunkDataSize
369   Иначе
371     Вызывает check(Slack > 0)
372     Возвращает Slack
375 Иначе
377   Возвращает FPakInfo::MaxChunkDataSize
```

<a id="sym-1510168"></a>

## FSignedArchiveReader::PrecacheChunks

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 381 · function

```
int64 FSignedArchiveReader::PrecacheChunks(TArray<FSignedArchiveReader::FReadInfo> & Chunks,int64 Length,FEvent * Event)
```

AST · строки 381–431

```
383 Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_SignedArchiveReader_PreCacheChunks)
386 Объявляет — int64 DataOffset = 0;
387 Объявляет — int64 DestOffset = 0;
388 Объявляет — const int64 FirstChunkIndex = CalculateChunkIndex(PakOffset);
389 Объявляет — const int64 LastChunkIndex = CalculateChunkIndex(PakOffset + Length - 1);
390 Объявляет — const int64 NumChunks = LastChunkIndex - FirstChunkIndex + 1;
391 Объявляет — int64 ChunkStartOffset = 0;
392 Объявляет — int64 RemainingLength = Length;
393 Объявляет — int64 ArchiveOffset = PakOffset;
395 Вызывает Chunks.Empty(IntCastChecked<int32>(NumChunks))
396 Цикл — for (int32 ChunkIndex = IntCastChecked<int32>(FirstChunkIndex); ChunkIndex <= LastChunkIndex; ++ChunkIndex)
398   Записывает в ChunkStartOffset значение RemainingLength > 0 ? CalculateChunkOffset(ArchiveOffset, DataOffset) : CalculateChunkOffsetFromIndex(ChunkIndex)
399   Объявляет — int64 SizeToReadFromBuffer = RemainingLength;
400   Если (DataOffset + SizeToReadFromBuffer > ChunkStartOffset + FPakInfo::MaxChunkDataSize)
402     Записывает в SizeToReadFromBuffer значение ChunkStartOffset + FPakInfo::MaxChunkDataSize - DataOffset
405   Объявляет — FReadInfo ChunkInfo;
406   Записывает в ChunkInfo.SourceOffset значение DataOffset - ChunkStartOffset
407   Записывает в ChunkInfo.DestOffset значение DestOffset
408   Записывает в ChunkInfo.Size значение SizeToReadFromBuffer
410   Если (LastCachedChunk.ChunkIndex == ChunkIndex)
412     Записывает в ChunkInfo.Request значение NULL
413     Записывает в ChunkInfo.PreCachedChunk значение &LastCachedChunk
415   Иначе
417     Объявляет — const int64 ChunkSize = CalculateChunkSize(ChunkIndex);
418     Записывает в ChunkInfo.Request значение &SignatureChecker->RequestChunk(ChunkIndex, ChunkStartOffset, ChunkSize, Event)
419     Вызывает INC_DWORD_STAT(STAT_SignedArchiveReader_NumChunkRequests)
420     Записывает в ChunkInfo.PreCachedChunk значение NULL
423   Вызывает Chunks.Add(ChunkInfo)
425   Обновляет ArchiveOffset операцией += с SizeToReadFromBuffer
426   Обновляет DestOffset операцией += с SizeToReadFromBuffer
427   Обновляет RemainingLength операцией -= с SizeToReadFromBuffer
430 Возвращает NumChunks
```

<a id="sym-1510169"></a>

## FSignedArchiveReader::Serialize

Source/Runtime/PakFile/Private/SignedArchiveReader.cpp, строка 433 · function

```
void FSignedArchiveReader::Serialize(void * Data,int64 Length)
```

AST · строки 433–532

```
435 Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_SignedArchiveReader_Serialize)
436 Вызывает INC_DWORD_STAT(STAT_SignedArchiveReader_NumSerializes)
438 Объявляет — FEvent* ChunkReadEvent = SignatureChecker->IsMultithreaded() ? SignatureChecker->AcquireNotificationEvent() : nullptr;
441 Объявляет — TArray<FReadInfo> QueuedChunks;
442 Объявляет — int32 ChunksToRead = IntCastChecked<int32>(PrecacheChunks(QueuedChunks, Length, ChunkReadEvent));
443 Объявляет — int32 FirstPrecacheChunkIndex = ChunksToRead;
447 Если (!SignatureChecker->IsMultithreaded())
449   Вызывает SignatureChecker->ProcessQueue()
453 Объявляет — int64 RemainingLength = Length;
454 Объявляет — uint8* DestData = (uint8*)Data;
457 Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_SignedArchiveReader_ProcessChunkRequests)
458 Объявляет — const int32 LastRequestIndex = ChunksToRead - 1;
459 Тело цикла — do
461   Объявляет — int32 ChunksReadThisLoop = 0;
464   Цикл — for (int32 QueueIndex = 0; QueueIndex <= LastRequestIndex; ++QueueIndex)
466     Объявляет — FReadInfo& ChunkInfo = QueuedChunks[QueueIndex];
467     Если (ChunkInfo.Request && ChunkInfo.Request->IsReady())
469       Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_SignedArchiveReader_CopyFromNewCache)
472       Вызывает FMemory::Memcpy(DestData + ChunkInfo.DestOffset, ChunkInfo.Request->Buffer->Data + ChunkInfo.SourceOffset, ChunkInfo.Size)
474       Если (LastRequestIndex == QueueIndex && ChunkInfo.Request->Index != LastCachedChunk.ChunkIndex)
476         Записывает в LastCachedChunk.ChunkIndex значение ChunkInfo.Request->Index
477         Вызывает FMemory::Memcpy(LastCachedChunk.Data, ChunkInfo.Request->Buffer->Data, FPakInfo::MaxChunkDataSize)
480       Вызывает SignatureChecker->ReleaseChunk(*ChunkInfo.Request)
481       Записывает в ChunkInfo.Request значение NULL
483       Операция — ChunksToRead--
484       Операция — ChunksReadThisLoop++
486     Иначе
486       Если (ChunkInfo.PreCachedChunk)
488         Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_SignedArchiveReader_CopyFromExistingCache)
491         Вызывает FMemory::Memcpy(DestData + ChunkInfo.DestOffset, ChunkInfo.PreCachedChunk->Data + ChunkInfo.SourceOffset, ChunkInfo.Size)
492         Записывает в ChunkInfo.PreCachedChunk значение NULL
494         Операция — ChunksToRead--
495         Операция — ChunksReadThisLoop++
499   Если (ChunksReadThisLoop == 0)
501     Если (ChunkReadEvent != nullptr)
503       Вызывает ChunkReadEvent->Wait()
505     Иначе
508       Вызывает SignatureChecker->ProcessQueue()
459 Условие продолжения — (ChunksToRead > 0)
515 Если (ChunkReadEvent != nullptr)
517   Вызывает SignatureChecker->ReleaseNotificationEvent(ChunkReadEvent)
518   Записывает в ChunkReadEvent значение nullptr
521 Обновляет PakOffset операцией += с Length
524 Цикл — for (int32 QueueIndex = FirstPrecacheChunkIndex; QueueIndex < QueuedChunks.Num(); ++QueueIndex)
526   Объявляет — FReadInfo& CachedChunk = QueuedChunks[QueueIndex];
527   Если (CachedChunk.Request)
529     Вызывает SignatureChecker->ReleaseChunk(*CachedChunk.Request)
```

<a id="sym-1510170"></a>

## FChunkBuffer::FChunkBuffer

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 28 · function

```
FChunkBuffer::FChunkBuffer()
```

AST · строки 28–35

```
29 Инициализирует — : Data(NULL) , LockCount(0) , ChunkIndex(INDEX_NONE) , LastAccessTime(0.0)
34 Записывает в Data значение (uint8*)FMemory::Malloc(FPakInfo::MaxChunkDataSize)
```

<a id="sym-1510171"></a>

## FChunkBuffer::~FChunkBuffer

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 37 · function

```
FChunkBuffer::~FChunkBuffer()
```

AST · строки 37–41

```
39 Вызывает FMemory::Free(Data)
40 Записывает в Data значение NULL
```

<a id="sym-1510172"></a>

## FChunkRequest::FChunkRequest

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 68 · function

```
FChunkRequest::FChunkRequest()
```

AST · строки 68–76

```
69 Инициализирует — : Index(INDEX_NONE) , Offset(0) , Size(0) , Buffer(nullptr) , IsTrusted(0) , RefCount(0) , Event(nullptr)
76 Пустое тело функции.
```

<a id="sym-1510173"></a>

## FChunkRequest::WaitUntilReady

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 81 · function

```
void FChunkRequest::WaitUntilReady() const
```

AST · строки 81–87

```
83 Цикл с условием — while (IsTrusted.GetValue() == 0)
85   Вызывает FPlatformProcess::Sleep(0.0f)
```

<a id="sym-1510174"></a>

## FChunkRequest::IsReady

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 91 · function

```
bool FChunkRequest::IsReady() const
```

AST · строки 91–94

```
93 Возвращает IsTrusted.GetValue() != 0
```

<a id="sym-1510175"></a>

## FChunkCacheWorker::ProcessQueue

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 142 · prototype

```
int32 FChunkCacheWorker::ProcessQueue()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510160)

Комментарий исходника

```
Process requested chunks 

@return Number of chunks processed this loop.
```

<a id="sym-1510176"></a>

## FChunkCacheWorker::CheckSignature

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 146 · prototype

```
bool FChunkCacheWorker::CheckSignature(const FChunkRequest & ChunkInfo)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510161)

Комментарий исходника

```
Verifies chunk signature [*]
```

<a id="sym-1510177"></a>

## FChunkCacheWorker::GetCachedChunkBuffer

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 150 · prototype

```
FChunkBuffer * FChunkCacheWorker::GetCachedChunkBuffer(int32 ChunkIndex)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510155)

Комментарий исходника

```
Tries to get a pre-cached chunk buffer
```

<a id="sym-1510178"></a>

## FChunkCacheWorker::GetFreeBuffer

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 154 · prototype

```
FChunkBuffer * FChunkCacheWorker::GetFreeBuffer()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510156)

Комментарий исходника

```
Tries to get the least recent free buffer
```

<a id="sym-1510179"></a>

## FChunkCacheWorker::ReleaseBuffer

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 158 · prototype

```
void FChunkCacheWorker::ReleaseBuffer(int32 ChunkIndex)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510157)

Комментарий исходника

```
Decrements a ref count on a buffer for the specified chunk
```

<a id="sym-1510180"></a>

## FChunkCacheWorker::IsMultithreaded

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 162 · function

```
bool FChunkCacheWorker::IsMultithreaded() const
```

Результат определяет оператор != для левого операнда Thread и правого операнда nullptr.

AST · строки 162–165

```
164 Возвращает Thread != nullptr
```

<a id="sym-1510181"></a>

## FChunkCacheWorker::AcquireNotificationEvent

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 169 · prototype

```
FEvent * FChunkCacheWorker::AcquireNotificationEvent() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510158)

Комментарий исходника

```
Returns a FEvent that can later be released via ReleaseNotificationEvent
```

<a id="sym-1510182"></a>

## FChunkCacheWorker::ReleaseNotificationEvent

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 173 · prototype

```
void FChunkCacheWorker::ReleaseNotificationEvent(FEvent * Event)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510159)

Комментарий исходника

```
Queues the event to be released safely on the FChunkCacheWorker thread
```

<a id="sym-1510183"></a>

## FChunkCacheWorker::FChunkCacheWorker

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 177 · prototype

```
FChunkCacheWorker::FChunkCacheWorker(TUniquePtr<FArchive> InReader,const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510150)

<a id="sym-1510184"></a>

## FChunkCacheWorker::~FChunkCacheWorker

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 178 · prototype

```
FChunkCacheWorker::~FChunkCacheWorker()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510151)

<a id="sym-1510185"></a>

## FChunkCacheWorker::Init

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 181 · prototype

```
bool FChunkCacheWorker::Init()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510152)

Комментарий исходника

```
~ Begin FRunnable Interface.
```

<a id="sym-1510186"></a>

## FChunkCacheWorker::Run

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 182 · prototype

```
uint32 FChunkCacheWorker::Run()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510153)

<a id="sym-1510187"></a>

## FChunkCacheWorker::Stop

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 183 · prototype

```
void FChunkCacheWorker::Stop()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510154)

<a id="sym-1510188"></a>

## FChunkCacheWorker::GetSignatures

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 186 · function

```
TSharedPtr<const FPakSignatureFile,ESPMode::ThreadSafe> FChunkCacheWorker::GetSignatures() const
```

AST · строки 186–189

```
188 Возвращает Signatures
```

<a id="sym-1510189"></a>

## FChunkCacheWorker::RequestChunk

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 200 · prototype

```
FChunkRequest & FChunkCacheWorker::RequestChunk(int32 ChunkIndex,int64 StartOffset,int64 ChunkSize,FEvent * Event)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510162)

Комментарий исходника

```
Requests a chunk to be loaded and verified

@param ChunkIndex Index of a chunk to load
@param StartOffset Offset to the beginning of the chunk
@param ChunkSize Chunk size
@param Event Optional FEvent that will signal when the request is ready, nullptr is valid if the calling code does not want this signal
@return Handle to the request.
```

<a id="sym-1510190"></a>

## FChunkCacheWorker::ReleaseChunk

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 204 · prototype

```
void FChunkCacheWorker::ReleaseChunk(FChunkRequest & Chunk)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510164)

Комментарий исходника

```
Releases the requested chunk buffer
```

<a id="sym-1510191"></a>

## FChunkCacheWorker::IsValid

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 211 · prototype

```
bool FChunkCacheWorker::IsValid() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510163)

Комментарий исходника

```
Indicates that this chunk worker is valid. If the signature file couldn't be loaded or if it failed
the principal table check, this will be false
```

<a id="sym-1510192"></a>

## FSignedArchiveReader::CalculateChunkIndex

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 250 · function

```
int64 FSignedArchiveReader::CalculateChunkIndex(int64 ReadOffset) const
```

AST · строки 250–253

```
252 Возвращает (ReadOffset / FPakInfo::MaxChunkDataSize)
```

<a id="sym-1510193"></a>

## FSignedArchiveReader::CalculateChunkOffsetFromIndex

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 258 · function

```
int64 FSignedArchiveReader::CalculateChunkOffsetFromIndex(int64 BufferIndex) const
```

AST · строки 258–261

```
260 Возвращает BufferIndex * FPakInfo::MaxChunkDataSize
```

<a id="sym-1510194"></a>

## FSignedArchiveReader::CalculateChunkOffset

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 270 · function

```
int64 FSignedArchiveReader::CalculateChunkOffset(int64 ReadOffset,int64 & OutDataOffset) const
```

AST · строки 270–275

```
272 Объявляет — const int64 ChunkIndex = CalculateChunkIndex(ReadOffset);
273 Записывает в OutDataOffset значение ReadOffset
274 Возвращает CalculateChunkOffsetFromIndex(ChunkIndex)
```

<a id="sym-1510195"></a>

## FSignedArchiveReader::CalculateChunkSize

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 280 · prototype

```
int64 FSignedArchiveReader::CalculateChunkSize(int64 ChunkIndex) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510167)

Комментарий исходника

```
Calculates chunk size based on its index (most chunks have the same size, except the last one
```

<a id="sym-1510196"></a>

## FSignedArchiveReader::PrecacheChunks

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 289 · prototype

```
int64 FSignedArchiveReader::PrecacheChunks(TArray<FReadInfo> & Chunks,int64 Length,FEvent * Event)
```

Комментарий исходника

```
Queues chunks on the worker thread 
@param Chunks This array will contain info about each chunk created by the call.
@param Length The length of data to precache
@param Event Optional FEvent that will signal as each request becomes ready, nullptr is valid if the calling code does not want this signal
@return Number of chunks in the output array which are actually required for the requested length. The rest are precache chunks
```

<a id="sym-1510197"></a>

## FSignedArchiveReader::FSignedArchiveReader

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 293 · prototype

```
FSignedArchiveReader::FSignedArchiveReader(FArchive * InPakReader,FChunkCacheWorker * InSignatureChecker)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510165)

<a id="sym-1510198"></a>

## FSignedArchiveReader::~FSignedArchiveReader

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 294 · prototype

```
FSignedArchiveReader::~FSignedArchiveReader()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510166)

<a id="sym-1510199"></a>

## FSignedArchiveReader::Serialize

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 297 · prototype

```
void FSignedArchiveReader::Serialize(void * Data,int64 Length)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510169)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-1510200"></a>

## FSignedArchiveReader::Tell

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 298 · function

```
int64 FSignedArchiveReader::Tell()
```

AST · строки 298–301

```
300 Возвращает PakOffset
```

<a id="sym-1510201"></a>

## FSignedArchiveReader::TotalSize

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 302 · function

```
int64 FSignedArchiveReader::TotalSize()
```

AST · строки 302–305

```
304 Возвращает PakSize
```

<a id="sym-1510202"></a>

## FSignedArchiveReader::Seek

Source/Runtime/PakFile/Private/SignedArchiveReader.h, строка 306 · function

```
void FSignedArchiveReader::Seek(int64 InPos)
```

Выполняет присваивание PakOffset из InPos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 306–309

```
308 Записывает в PakOffset значение InPos
```

<a id="sym-1510203"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 86 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPakFile,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1510204"></a>

## ComputePakChunkHash

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 108 · prototype

```
TPakChunkHash ComputePakChunkHash(const void * InData,int64 InDataSizeInBytes)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509551)

<a id="sym-1510205"></a>

## ChunkHashToString

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 109 · function

```
FString ChunkHashToString(const TPakChunkHash & InHash)
```

AST · строки 109–116

```
111 Ветка препроцессора — #if PAKHASH_USE_CRC
112   Возвращает FString::Printf(TEXT("%08X"), InHash)
113   Ветка препроцессора — #else
114     Возвращает LexToString(InHash)
```

<a id="sym-1510206"></a>

## FPakChunkSignatureCheckFailedData::FPakChunkSignatureCheckFailedData

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 120 · function

```
FPakChunkSignatureCheckFailedData::FPakChunkSignatureCheckFailedData(const FString & InPakFilename,const TPakChunkHash & InExpectedHash,const TPakChunkHash & InReceivedHash,int32 InChunkIndex)
```

AST · строки 120–126

```
121 Инициализирует — : PakFilename(InPakFilename) , ChunkIndex(InChunkIndex) , ExpectedHash(InExpectedHash) , ReceivedHash(InReceivedHash)
125 Пустое тело функции.
```

<a id="sym-1510207"></a>

## FPakChunkSignatureCheckFailedData::FPakChunkSignatureCheckFailedData

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 132 · function

```
FPakChunkSignatureCheckFailedData::FPakChunkSignatureCheckFailedData()
```

AST · строки 132–132

```
132 Инициализирует — : ChunkIndex(0)
132 Пустое тело функции.
```

<a id="sym-1510208"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 135 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FFilenameSecurityDelegate,const TCHAR *)
```

Явное объявление · строки 135–135

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FFilenameSecurityDelegate,const TCHAR *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1510209"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 136 · prototype

```
DECLARE_DELEGATE_ThreeParams(FPakCustomEncryptionDelegate,uint8 *,uint32,FGuid)
```

Явное объявление · строки 136–136

```
Объявляет одноадресный делегат. Аргументы объявления — (FPakCustomEncryptionDelegate,uint8 *,uint32,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1510210"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 137 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FPakChunkSignatureCheckFailedHandler,const FPakChunkSignatureCheckFailedData &)
```

Явное объявление · строки 137–137

```
Объявляет многоадресный делегат. Аргументы объявления — (FPakChunkSignatureCheckFailedHandler,const FPakChunkSignatureCheckFailedData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1510211"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 138 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FPakPrincipalSignatureTableCheckFailureHandler,const FString &)
```

Явное объявление · строки 138–138

```
Объявляет многоадресный делегат. Аргументы объявления — (FPakPrincipalSignatureTableCheckFailureHandler,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1510212"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 140 · prototype

```
DECLARE_DELEGATE_ThreeParams(FPakSetIndexSettings,bool &,bool &,bool &)
```

Явное объявление · строки 140–140

```
Объявляет одноадресный делегат. Аргументы объявления — (FPakSetIndexSettings,bool &,bool &,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1510213"></a>

## FPakInfo::FPakInfo

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 203 · function

```
FPakInfo::FPakInfo()
```

AST · строки 203–212

```
204 Инициализирует — : Magic(PakFile_Magic) , Version(PakFile_Version_Latest) , IndexOffset(-1) , IndexSize(0) , bEncryptedIndex(0)
211 Вызывает CompressionMethods.Add(NAME_None)
```

<a id="sym-1510214"></a>

## FPakInfo::GetSerializedSize

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 219 · function

```
int64 FPakInfo::GetSerializedSize(int32 InVersion=PakFile_Version_Latest) const
```

AST · строки 219–227

```
221 Объявляет — int64 Size = sizeof(Magic) + sizeof(Version) + sizeof(IndexOffset) + sizeof(IndexSize) + sizeof(IndexHash) + sizeof(bEncryptedIndex);
222 Если (InVersion >= PakFile_Version_EncryptionKeyGuid)
222   Обновляет Size операцией += с sizeof(EncryptionKeyGuid)
223 Если (InVersion >= PakFile_Version_FNameBasedCompressionMethod)
223   Обновляет Size операцией += с CompressionMethodNameLen * MaxNumCompressionMethods
224 Если (InVersion >= PakFile_Version_FrozenIndex && InVersion < PakFile_Version_PathHashIndex)
224   Обновляет Size операцией += с sizeof(bool)
226 Возвращает Size
```

<a id="sym-1510215"></a>

## FPakInfo::HasRelativeCompressedChunkOffsets

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 231 · function

```
int64 FPakInfo::HasRelativeCompressedChunkOffsets() const
```

Результат определяет оператор >= для левого операнда Version и правого операнда PakFile_Version_RelativeChunkOffsets.

AST · строки 231–234

```
233 Возвращает Version >= PakFile_Version_RelativeChunkOffsets
```

<a id="sym-1510216"></a>

## FPakInfo::Serialize

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 241 · function

```
void FPakInfo::Serialize(FArchive & Ar,int32 InVersion)
```

AST · строки 241–329

```
243 Если (Ar.IsLoading() && Ar.TotalSize() < (Ar.Tell() + GetSerializedSize(InVersion)))
245   Записывает в Magic значение 0
246   Завершает вызов без значения
249 Если (Ar.IsSaving() || InVersion >= PakFile_Version_EncryptionKeyGuid)
251   Операция — Ar << EncryptionKeyGuid
253 Операция — Ar << bEncryptedIndex
254 Операция — Ar << Magic
255 Если (Magic != PakFile_Magic)
258   Записывает в Magic значение 0
259   Завершает вызов без значения
262 Операция — Ar << Version
263 Операция — Ar << IndexOffset
264 Операция — Ar << IndexSize
265 Операция — Ar << IndexHash
267 Если (Ar.IsLoading())
269   Если (Version < PakFile_Version_IndexEncryption)
271     Записывает в bEncryptedIndex значение false
274   Если (Version < PakFile_Version_EncryptionKeyGuid)
276     Вызывает EncryptionKeyGuid.Invalidate()
280 Если (Version >= PakFile_Version_FrozenIndex && Version < PakFile_Version_PathHashIndex)
282   Объявляет — bool bIndexIsFrozen = false;
283   Операция — Ar << bIndexIsFrozen
284   Если (bIndexIsFrozen)
286     Вызывает UE_LOGF(LogPakFile, Fatal, "PakFile was frozen with version FPakInfo::PakFile_Version_FrozenIndex, which is no longer supported. Regenerate Paks.")
290 Если (Version < PakFile_Version_FNameBasedCompressionMethod)
293   Вызывает CompressionMethods.Add(NAME_Zlib)
294   Вызывает CompressionMethods.Add(NAME_Gzip)
295   Вызывает CompressionMethods.Add(TEXT("Oodle"))
297 Иначе
300   Объявляет — const int32 BufferSize = CompressionMethodNameLen * MaxNumCompressionMethods;
301   Объявляет — ANSICHAR Methods[BufferSize];
302   Если (Ar.IsLoading())
304     Вызывает Ar.Serialize(Methods, BufferSize)
305     Цикл — for (int32 Index = 0; Index < MaxNumCompressionMethods; Index++)
307       Объявляет — ANSICHAR* MethodString = &Methods[Index * CompressionMethodNameLen];
308       Если (MethodString[0] != 0)
311         Записывает в MethodString[CompressionMethodNameLen-1] значение 0
312         Вызывает CompressionMethods.Add(FName(MethodString))
316   Иначе
319     Вызывает FMemory::Memzero(Methods, BufferSize)
321     Цикл — for (int32 Index = 1; Index < CompressionMethods.Num(); Index++)
323       Объявляет — ANSICHAR* MethodString = &Methods[(Index - 1) * CompressionMethodNameLen];
324       Вызывает FCStringAnsi::Strncpy(MethodString, TCHAR_TO_ANSI(*CompressionMethods[Index].ToString()), CompressionMethodNameLen)
326     Вызывает Ar.Serialize(Methods, BufferSize)
```

<a id="sym-1510217"></a>

## FPakInfo::GetCompressionMethodIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 331 · function

```
int32 FPakInfo::GetCompressionMethodIndex(FName CompressionMethod)
```

AST · строки 331–348

```
334 Цикл — for (uint8 Index = 0; Index < CompressionMethods.Num(); Index++)
336   Если (CompressionMethods[Index] == CompressionMethod)
338     Возвращает Index
342 Вызывает checkf(CompressionMethod.ToString().Len() < CompressionMethodNameLen, TEXT("Compression method name, %s, is too long for pak file serialization. You can increase CompressionMethodNameLen, but then will have to handle version management."), *CompressionMethod.ToString())
344 Вызывает checkf(CompressionMethods.Num() <= MaxNumCompressionMethods, TEXT("Too many unique compression methods in one pak file. You can increase MaxNumCompressionMethods, but then will have to handle version management."))
347 Возвращает CompressionMethods.Add(CompressionMethod)
```

<a id="sym-1510218"></a>

## FPakInfo::GetCompressionMethod

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 350 · function

```
FName FPakInfo::GetCompressionMethod(uint32 Index) const
```

Возвращает результат индексирования CompressionMethods значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа CompressionMethods.

AST · строки 350–353

```
352 Возвращает CompressionMethods[Index]
```

<a id="sym-1510219"></a>

## FPakInfo::TryGetCompressionMethod

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 355 · function

```
TOptional<FName> FPakInfo::TryGetCompressionMethod(uint32 Index) const
```

AST · строки 355–362

```
357 Если (IntFitsIn<int32>(Index) == false)
359   Возвращает TOptional<FName>()
361 Возвращает (int32)Index >= CompressionMethods.Num() ? TOptional<FName>() : TOptional<FName>(CompressionMethods[(int32)Index])
```

<a id="sym-1510220"></a>

## FPakCompressedBlock::operator ==

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 375 · function

```
bool FPakCompressedBlock::operator ==(const FPakCompressedBlock & B) const
```

AST · строки 375–378

```
377 Возвращает CompressedStart == B.CompressedStart && CompressedEnd == B.CompressedEnd
```

<a id="sym-1510221"></a>

## FPakCompressedBlock::operator !=

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 380 · function

```
bool FPakCompressedBlock::operator !=(const FPakCompressedBlock & B) const
```

AST · строки 380–383

```
382 Возвращает !(*this == B)
```

<a id="sym-1510222"></a>

## operator <<

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 386 · function

```
FArchive & operator <<(FArchive & Ar,FPakCompressedBlock & Block)
```

Границы Ctags · строки 386–391

```
388 Операция — Ar << Block.CompressedStart
389 Операция — Ar << Block.CompressedEnd
390 Возвращает Ar
```

<a id="sym-1510223"></a>

## FPakEntry::FPakEntry

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 433 · function

```
FPakEntry::FPakEntry()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 433–436

```
435 Вызывает Reset()
```

<a id="sym-1510224"></a>

## FPakEntry::GetSerializedSize

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 443 · function

```
int64 FPakEntry::GetSerializedSize(int32 Version) const
```

AST · строки 443–470

```
445 Объявляет — int64 SerializedSize = sizeof(Offset) + sizeof(Size) + sizeof(UncompressedSize) + sizeof(Hash);
447 Если (Version >= FPakInfo::PakFile_Version_FNameBasedCompressionMethod)
449   Обновляет SerializedSize операцией += с sizeof(CompressionMethodIndex)
451 Иначе
453   Обновляет SerializedSize операцией += с sizeof(int32)
456 Если (Version >= FPakInfo::PakFile_Version_CompressionEncryption)
458   Обновляет SerializedSize операцией += с sizeof(Flags) + sizeof(CompressionBlockSize)
459   Если (CompressionMethodIndex != 0)
461     Обновляет SerializedSize операцией += с sizeof(FPakCompressedBlock) * CompressionBlocks.Num() + sizeof(int32)
464 Если (Version < FPakInfo::PakFile_Version_NoTimestamps)
467   Обновляет SerializedSize операцией += с sizeof(int64)
469 Возвращает SerializedSize
```

<a id="sym-1510225"></a>

## FPakEntry::operator ==

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 475 · function

```
bool FPakEntry::operator ==(const FPakEntry & B) const
```

AST · строки 475–479

```
477 Возвращает IndexDataEquals(B) && FMemory::Memcmp(Hash, B.Hash, sizeof(Hash)) == 0
```

<a id="sym-1510226"></a>

## FPakEntry::operator !=

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 484 · function

```
bool FPakEntry::operator !=(const FPakEntry & B) const
```

AST · строки 484–487

```
486 Возвращает !(*this == B)
```

<a id="sym-1510227"></a>

## FPakEntry::IndexDataEquals

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 489 · function

```
bool FPakEntry::IndexDataEquals(const FPakEntry & B) const
```

AST · строки 489–500

```
494 Возвращает Size == B.Size && UncompressedSize == B.UncompressedSize && CompressionMethodIndex == B.CompressionMethodIndex && Flags == B.Flags && CompressionBlockSize == B.CompressionBlockSize && CompressionBlocks == B.CompressionBlocks
```

<a id="sym-1510228"></a>

## FPakEntry::Reset

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 502 · function

```
void FPakEntry::Reset()
```

AST · строки 502–513

```
504 Записывает в Offset значение -1
505 Записывает в Size значение 0
506 Записывает в UncompressedSize значение 0
507 Вызывает FMemory::Memset(Hash, 0, sizeof(Hash))
508 Вызывает CompressionBlocks.Reset()
509 Записывает в CompressionBlockSize значение 0
510 Записывает в CompressionMethodIndex значение 0
511 Записывает в Flags значение Flag_None
512 Записывает в Verified значение false
```

<a id="sym-1510229"></a>

## FPakEntry::Serialize

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 521 · function

```
void FPakEntry::Serialize(FArchive & Ar,int32 Version)
```

AST · строки 521–570

```
523 Операция — Ar << Offset
524 Операция — Ar << Size
525 Операция — Ar << UncompressedSize
526 Если (Version < FPakInfo::PakFile_Version_FNameBasedCompressionMethod)
528   Объявляет — int32 LegacyCompressionMethod;
529   Операция — Ar << LegacyCompressionMethod
530   Если (LegacyCompressionMethod == COMPRESS_None)
532     Записывает в CompressionMethodIndex значение 0
534   Иначе
534     Если (LegacyCompressionMethod & COMPRESS_ZLIB_DEPRECATED)
536       Записывает в CompressionMethodIndex значение 1
538     Иначе
538       Если (LegacyCompressionMethod & COMPRESS_GZIP_DEPRECATED)
540         Записывает в CompressionMethodIndex значение 2
542       Иначе
542         Если (LegacyCompressionMethod & COMPRESS_Custom_DEPRECATED)
544           Записывает в CompressionMethodIndex значение 3
546         Иначе
548           Вызывает UE_LOGF(LogPakFile, Fatal, "Found an unknown compression type in pak file, will need to be supported for legacy files")
551 Иначе
553   Операция — Ar << CompressionMethodIndex
555 Если (Version <= FPakInfo::PakFile_Version_Initial)
557   Объявляет — FDateTime Timestamp;
558   Операция — Ar << Timestamp
560 Вызывает Ar.Serialize(Hash, sizeof(Hash))
561 Если (Version >= FPakInfo::PakFile_Version_CompressionEncryption)
563   Если (CompressionMethodIndex != 0)
565     Операция — Ar << CompressionBlocks
567   Операция — Ar << Flags
568   Операция — Ar << CompressionBlockSize
```

<a id="sym-1510230"></a>

## FPakEntry::SetFlag

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 572 · function

```
void FPakEntry::SetFlag(uint8 InFlag,bool bValue)
```

AST · строки 572–582

```
574 Если ( bValue )
576   Обновляет Flags операцией |= с InFlag
578 Иначе
580   Обновляет Flags операцией &= с ~InFlag
```

<a id="sym-1510231"></a>

## FPakEntry::GetFlag

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 584 · function

```
bool FPakEntry::GetFlag(uint8 InFlag) const
```

AST · строки 584–587

```
586 Возвращает (Flags & InFlag) == InFlag
```

<a id="sym-1510232"></a>

## FPakEntry::IsEncrypted

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 589 · function

```
bool FPakEntry::IsEncrypted() const
```

Возвращает результат GetFlag с аргументами Flag_Encrypted. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–589

```
589 Возвращает GetFlag(Flag_Encrypted)
```

<a id="sym-1510233"></a>

## FPakEntry::SetEncrypted

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 590 · function

```
void FPakEntry::SetEncrypted(bool bEncrypted)
```

Передаёт управление SetFlag с аргументами  Flag_Encrypted, bEncrypted . Сам вызов записан как отдельная инструкция.

AST · строки 590–590

```
590 Вызывает SetFlag( Flag_Encrypted, bEncrypted )
```

<a id="sym-1510234"></a>

## FPakEntry::IsDeleteRecord

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 592 · function

```
bool FPakEntry::IsDeleteRecord() const
```

Возвращает результат GetFlag с аргументами Flag_Deleted. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–592

```
592 Возвращает GetFlag(Flag_Deleted)
```

<a id="sym-1510235"></a>

## FPakEntry::SetDeleteRecord

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 593 · function

```
void FPakEntry::SetDeleteRecord(bool bDeleteRecord)
```

Передаёт управление SetFlag с аргументами Flag_Deleted, bDeleteRecord . Сам вызов записан как отдельная инструкция.

AST · строки 593–593

```
593 Вызывает SetFlag(Flag_Deleted, bDeleteRecord )
```

<a id="sym-1510236"></a>

## FPakEntry::VerifyPakEntriesMatch

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 602 · prototype

```
bool FPakEntry::VerifyPakEntriesMatch(const FPakEntry & FileEntryA,const FPakEntry & FileEntryB)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509727)

Комментарий исходника

```
Verifies two entries match to check for corruption.

@param FileEntryA Entry 1.
@param FileEntryB Entry 2.
```

<a id="sym-1510237"></a>

## FPakEntryLocation::FPakEntryLocation

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 621 · function

```
FPakEntryLocation::FPakEntryLocation()
```

AST · строки 621–623

```
621 Инициализирует — : Index(Invalid)
622 Пустое тело функции.
```

<a id="sym-1510238"></a>

## FPakEntryLocation::FPakEntryLocation

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 624 · prototype

```
FPakEntryLocation::FPakEntryLocation(const FPakEntryLocation & Other)
```

Явное объявление · строки 624–624

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1510239"></a>

## FPakEntryLocation::operator =

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 625 · prototype

```
FPakEntryLocation & FPakEntryLocation::operator =(const FPakEntryLocation & other)
```

Явное объявление · строки 625–625

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1510240"></a>

## FPakEntryLocation::CreateInvalid

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 627 · function

```
FPakEntryLocation FPakEntryLocation::CreateInvalid()
```

Возвращает результат FPakEntryLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 627–630

```
629 Возвращает FPakEntryLocation()
```

<a id="sym-1510241"></a>

## FPakEntryLocation::CreateFromOffsetIntoEncoded

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 632 · function

```
FPakEntryLocation FPakEntryLocation::CreateFromOffsetIntoEncoded(int32 Offset)
```

AST · строки 632–636

```
634 Вызывает check(0 <= Offset && Offset <= MaxIndex)
635 Возвращает FPakEntryLocation(Offset)
```

<a id="sym-1510242"></a>

## FPakEntryLocation::CreateFromListIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 638 · function

```
FPakEntryLocation FPakEntryLocation::CreateFromListIndex(int32 ListIndex)
```

AST · строки 638–642

```
640 Вызывает check(0 <= ListIndex && ListIndex <= MaxIndex)
641 Возвращает FPakEntryLocation(-ListIndex - 1)
```

<a id="sym-1510243"></a>

## FPakEntryLocation::IsInvalid

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 644 · function

```
bool FPakEntryLocation::IsInvalid() const
```

AST · строки 644–647

```
646 Возвращает Index <= Invalid || MaxIndex < Index
```

<a id="sym-1510244"></a>

## FPakEntryLocation::IsOffsetIntoEncoded

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 649 · function

```
bool FPakEntryLocation::IsOffsetIntoEncoded() const
```

AST · строки 649–652

```
651 Возвращает 0 <= Index && Index <= MaxIndex
```

<a id="sym-1510245"></a>

## FPakEntryLocation::IsListIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 654 · function

```
bool FPakEntryLocation::IsListIndex() const
```

AST · строки 654–657

```
656 Возвращает (-MaxIndex - 1) <= Index && Index <= -1
```

<a id="sym-1510246"></a>

## FPakEntryLocation::GetAsOffsetIntoEncoded

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 659 · function

```
int32 FPakEntryLocation::GetAsOffsetIntoEncoded() const
```

AST · строки 659–669

```
661 Если (IsOffsetIntoEncoded())
663   Возвращает Index
665 Иначе
667   Возвращает -1
```

<a id="sym-1510247"></a>

## FPakEntryLocation::GetAsListIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 670 · function

```
int32 FPakEntryLocation::GetAsListIndex() const
```

AST · строки 670–680

```
672 Если (IsListIndex())
674   Возвращает -(Index + 1)
676 Иначе
678   Возвращает -1
```

<a id="sym-1510248"></a>

## FPakEntryLocation::Serialize

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 682 · function

```
void FPakEntryLocation::Serialize(FArchive & Ar)
```

AST · строки 682–685

```
684 Операция — Ar << Index
```

<a id="sym-1510249"></a>

## FPakEntryLocation::operator ==

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 687 · function

```
bool FPakEntryLocation::operator ==(const FPakEntryLocation & Other) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Other.Index.

AST · строки 687–690

```
689 Возвращает Index == Other.Index
```

<a id="sym-1510250"></a>

## FPakEntryLocation::FPakEntryLocation

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 692 · function

```
FPakEntryLocation::FPakEntryLocation(int32 InIndex)
```

AST · строки 692–694

```
692 Инициализирует — : Index(InIndex)
693 Пустое тело функции.
```

<a id="sym-1510251"></a>

## operator <<

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 698 · function

```
FArchive & operator <<(FArchive & Ar,FPakEntryLocation & PakEntryLocation)
```

Границы Ctags · строки 698–702

```
700 Вызывает PakEntryLocation.Serialize(Ar)
701 Возвращает Ar
```

<a id="sym-1510252"></a>

## FSharedPakReader::FSharedPakReader

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 715 · prototype

```
FSharedPakReader::FSharedPakReader(FArchive * InArchive,FPakFile * InPakFile)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509728)

<a id="sym-1510253"></a>

## FSharedPakReader::~FSharedPakReader

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 718 · prototype

```
FSharedPakReader::~FSharedPakReader()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509729)

<a id="sym-1510254"></a>

## FSharedPakReader::FSharedPakReader

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 720 · prototype

```
FSharedPakReader::FSharedPakReader(const FSharedPakReader & Other)
```

Явное объявление · строки 720–720

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1510255"></a>

## FSharedPakReader::operator =

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 721 · prototype

```
FSharedPakReader & FSharedPakReader::operator =(const FSharedPakReader & Other)
```

Явное объявление · строки 721–721

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1510256"></a>

## FSharedPakReader::FSharedPakReader

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 722 · prototype

```
FSharedPakReader::FSharedPakReader(FSharedPakReader && Other)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509730)

<a id="sym-1510257"></a>

## FSharedPakReader::operator =

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 723 · prototype

```
FSharedPakReader & FSharedPakReader::operator =(FSharedPakReader && Other)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509731)

<a id="sym-1510258"></a>

## FSharedPakReader::operator bool

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 725 · function

```
FSharedPakReader::operator bool() const
```

Результат определяет оператор != для левого операнда Archive и правого операнда nullptr.

Границы Ctags · строки 725–725

```
725 Возвращает Archive != nullptr
```

<a id="sym-1510259"></a>

## FSharedPakReader::operator ==

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 726 · function

```
bool FSharedPakReader::operator ==(TYPE_OF_NULLPTR)
```

Результат определяет оператор == для левого операнда Archive и правого операнда nullptr.

AST · строки 726–726

```
726 Возвращает Archive == nullptr
```

<a id="sym-1510260"></a>

## FSharedPakReader::operator !=

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 727 · function

```
bool FSharedPakReader::operator !=(TYPE_OF_NULLPTR)
```

Результат определяет оператор != для левого операнда Archive и правого операнда nullptr.

AST · строки 727–727

```
727 Возвращает Archive != nullptr
```

<a id="sym-1510261"></a>

## FSharedPakReader::operator ->

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 728 · function

```
FArchive * FSharedPakReader::operator ->()
```

AST · строки 728–728

```
728 Возвращает Archive
```

<a id="sym-1510262"></a>

## FSharedPakReader::GetArchive

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 732 · function

```
FArchive & FSharedPakReader::GetArchive()
```

Границы Ctags · строки 732–732

```
732 Возвращает *Archive
```

<a id="sym-1510263"></a>

## FPakFile::FScopedPakDirectoryIndexAccess::FScopedPakDirectoryIndexAccess

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 779 · function

```
FPakFile::FScopedPakDirectoryIndexAccess::FScopedPakDirectoryIndexAccess(const FPakFile & InPakFile)
```

Границы Ctags · строки 779–791

```
785 Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING
786   Если (bRequiresDirectoryIndexLock)
788     Вызывает PakFile.DirectoryIndexLock.ReadLock()
```

<a id="sym-1510264"></a>

## FPakFile::FScopedPakDirectoryIndexAccess::~FScopedPakDirectoryIndexAccess

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 793 · function

```
FPakFile::FScopedPakDirectoryIndexAccess::~FScopedPakDirectoryIndexAccess()
```

AST · строки 793–799

```
795 Если (bRequiresDirectoryIndexLock)
797   Вызывает PakFile.DirectoryIndexLock.ReadUnlock()
```

<a id="sym-1510265"></a>

## FPakFile::RecreatePakReaders

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 806 · prototype

```
bool FPakFile::RecreatePakReaders(IPlatformFile * LowerLevel)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510081)

Комментарий исходника

```
Recreates the pak reader for each thread
```

<a id="sym-1510266"></a>

## FPakFile::CompareFilenameHashes

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 902 · function

```
int32 CDECL FPakFile::CompareFilenameHashes(const void * Left,const void * Right)
```

AST · строки 902–915

```
904 Объявляет — const uint64* LeftHash = (const uint64*)Left;
905 Объявляет — const uint64* RightHash = (const uint64*)Right;
906 Если (*LeftHash < *RightHash)
908   Возвращает -1
910 Если (*LeftHash > *RightHash)
912   Возвращает 1
914 Возвращает 0
```

<a id="sym-1510267"></a>

## FPakFile::CreatePakReader

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 917 · prototype

```
FArchive * FPakFile::CreatePakReader(IPlatformFile * LowerLevel,const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510036)

<a id="sym-1510268"></a>

## FPakFile::SetupSignedPakReader

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 918 · prototype

```
FArchive * FPakFile::SetupSignedPakReader(FArchive * Reader,const TCHAR * Filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1510269"></a>

## FPakFile::PakGetPakFilename

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 923 · function

```
const FString & FPakFile::PakGetPakFilename() const
```

Границы Ctags · строки 923–926

```
925 Возвращает PakFilename
```

<a id="sym-1510270"></a>

## FPakFile::PakContains

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 928 · function

```
bool FPakFile::PakContains(const FString & FullPath) const
```

AST · строки 928–931

```
930 Возвращает Find(FullPath, nullptr) == EFindResult::Found
```

<a id="sym-1510271"></a>

## FPakFile::PakGetPakchunkIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 933 · function

```
int32 FPakFile::PakGetPakchunkIndex() const
```

AST · строки 933–936

```
935 Возвращает PakchunkIndex
```

<a id="sym-1510272"></a>

## FPakFile::PakVisitPrunedFilenames

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 938 · function

```
void FPakFile::PakVisitPrunedFilenames(IPlatformFile::FDirectoryVisitor & Visitor) const
```

AST · строки 938–944

```
940 Цикл — for (FFilenameIterator It(*this); It; ++It)
942   Вызывает Visitor.CallShouldVisitAndVisit(*It.Filename(), false)
```

<a id="sym-1510273"></a>

## FPakFile::PakGetMountPoint

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 946 · function

```
const FString & FPakFile::PakGetMountPoint() const
```

Границы Ctags · строки 946–949

```
948 Возвращает MountPoint
```

<a id="sym-1510274"></a>

## FPakFile::SetUnderlyingCacheTrimDisabled

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 952 · function

```
void FPakFile::SetUnderlyingCacheTrimDisabled(bool InUnderlyingCacheTrimDisabled)
```

Выполняет присваивание UnderlyingCacheTrimDisabled из InUnderlyingCacheTrimDisabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 952–952

```
952 Записывает в UnderlyingCacheTrimDisabled значение InUnderlyingCacheTrimDisabled
```

<a id="sym-1510275"></a>

## FPakFile::GetUnderlyingCacheTrimDisabled

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 953 · function

```
bool FPakFile::GetUnderlyingCacheTrimDisabled(void)
```

AST · строки 953–953

```
953 Возвращает UnderlyingCacheTrimDisabled
```

<a id="sym-1510276"></a>

## FPakFile::SetCacheType

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 955 · function

```
void FPakFile::SetCacheType(ECacheType InCacheType)
```

Выполняет присваивание CacheType из InCacheType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 955–955

```
955 Записывает в CacheType значение InCacheType
```

<a id="sym-1510277"></a>

## FPakFile::GetCacheType

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 956 · function

```
ECacheType FPakFile::GetCacheType(void)
```

AST · строки 956–956

```
956 Возвращает CacheType
```

<a id="sym-1510278"></a>

## FPakFile::SetCacheIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 957 · function

```
void FPakFile::SetCacheIndex(int32 InCacheIndex)
```

Выполняет присваивание CacheIndex из InCacheIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 957–957

```
957 Записывает в CacheIndex значение InCacheIndex
```

<a id="sym-1510279"></a>

## FPakFile::GetCacheIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 958 · function

```
int32 FPakFile::GetCacheIndex(void)
```

AST · строки 958–958

```
958 Возвращает CacheIndex
```

<a id="sym-1510280"></a>

## FPakFile::SetIsMounted

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 959 · function

```
void FPakFile::SetIsMounted(bool bInIsMounted)
```

Выполняет присваивание bIsMounted из bInIsMounted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 959–959

```
959 Записывает в bIsMounted значение bInIsMounted
```

<a id="sym-1510281"></a>

## FPakFile::GetIsMounted

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 960 · function

```
bool FPakFile::GetIsMounted() const
```

AST · строки 960–960

```
960 Возвращает bIsMounted
```

<a id="sym-1510282"></a>

## FPakFile::FPakFile

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 968 · prototype

```
FPakFile::FPakFile(const TCHAR * Filename,bool bIsSigned)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510031)

Комментарий исходника

```
Opens a pak file given its filename.

@param Filename Pak filename.
@param bIsSigned true if the pak is signed
```

<a id="sym-1510283"></a>

## FPakFile::FPakFile

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 978 · prototype

```
FPakFile::FPakFile(IPlatformFile * LowerLevel,const TCHAR * Filename,bool bIsSigned,bool bLoadIndex=true)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510032)

Комментарий исходника

```
Creates a pak file using the supplied file handle.

@param LowerLevel Lower level platform file.
@param Filename Filename.
@param bIsSigned = true if the pak is signed.
```

<a id="sym-1510284"></a>

## FPakFile::FPakFile

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 986 · prototype

```
FPakFile::FPakFile(FArchive * Archive)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510033)

<a id="sym-1510285"></a>

## FPakFile::~FPakFile

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 991 · prototype

```
FPakFile::~FPakFile()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510034)

Комментарий исходника

```
Private destructor, use AddRef/Release instead
```

<a id="sym-1510286"></a>

## FPakFile::IsValid

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1001 · function

```
bool FPakFile::IsValid() const
```

AST · строки 1001–1004

```
1003 Возвращает bIsValid
```

<a id="sym-1510287"></a>

## FPakFile::PassedSignatureChecks

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1011 · prototype

```
bool FPakFile::PassedSignatureChecks() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510035)

Комментарий исходника

```
Checks if the pak has valid chunk signature checking data, and that the data passed the initial signing check

@return true if this pak file has passed the initial signature checking phase
```

<a id="sym-1510288"></a>

## FPakFile::GetFilename

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1018 · function

```
const FString & FPakFile::GetFilename() const
```

Границы Ctags · строки 1018–1021

```
1020 Возвращает PakFilename
```

<a id="sym-1510289"></a>

## FPakFile::GetFilenameName

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1022 · function

```
FName FPakFile::GetFilenameName() const
```

AST · строки 1022–1025

```
1024 Возвращает PakFilenameName
```

<a id="sym-1510290"></a>

## FPakFile::TotalSize

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1027 · function

```
int64 FPakFile::TotalSize() const
```

AST · строки 1027–1030

```
1029 Возвращает CachedTotalSize
```

<a id="sym-1510291"></a>

## FPakFile::GetNumFiles

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1035 · function

```
int32 FPakFile::GetNumFiles() const
```

AST · строки 1035–1038

```
1037 Возвращает NumEntries
```

<a id="sym-1510292"></a>

## FPakFile::GetPrunedFilenames

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1041 · prototype

```
void FPakFile::GetPrunedFilenames(TArray<FString> & OutFileList) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510074)

Комментарий исходника

```
Returns the FullPath (includes Mount) Filename found in Pruned DirectoryIndex
```

<a id="sym-1510293"></a>

## FPakFile::GetPrunedFilenamesInChunk

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1044 · prototype

```
void FPakFile::GetPrunedFilenamesInChunk(const TArray<int32> & InChunkIDs,TArray<FString> & OutFileList) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510075)

Комментарий исходника

```
Returns the RelativePathFromMount Filename for every Filename found in the Pruned DirectoryIndex that points to a PakEntry in the given Chunk
```

<a id="sym-1510294"></a>

## FPakFile::GetSharedReader

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1051 · prototype

```
FSharedPakReader FPakFile::GetSharedReader(IPlatformFile * LowerLevel)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510082)

Комментарий исходника

```
Gets shared pak file archive for given thread.

@return Pointer to pak file archive used to read data from pak.
```

<a id="sym-1510295"></a>

## FPakFile::ReturnSharedReader

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1054 · prototype

```
void FPakFile::ReturnSharedReader(FArchive * SharedReader)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510083)

Комментарий исходника

```
Return a shared pak reader. Should only be called from the FSharedPakReader's destructor.
```

<a id="sym-1510296"></a>

## FPakFile::ReleaseOldReaders

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1057 · prototype

```
void FPakFile::ReleaseOldReaders(double MaxAgeSeconds)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510084)

Комментарий исходника

```
Delete all readers that haven't been used in MaxAgeSeconds.
```

<a id="sym-1510297"></a>

## FPakFile::Find

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1072 · prototype

```
EFindResult FPakFile::Find(const FString & FullPath,FPakEntry * OutEntry) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510088)

<a id="sym-1510298"></a>

## FPakFile::SetMountPoint

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1079 · function

```
void FPakFile::SetMountPoint(const TCHAR * Path)
```

AST · строки 1079–1083

```
1081 Записывает в MountPoint значение Path
1082 Вызывает MakeDirectoryFromPath(MountPoint)
```

<a id="sym-1510299"></a>

## FPakFile::GetMountPoint

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1090 · function

```
const FString & FPakFile::GetMountPoint() const
```

Границы Ctags · строки 1090–1093

```
1092 Возвращает MountPoint
```

<a id="sym-1510300"></a>

## FPakFile::FindPrunedFilesAtPath

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1097 · function

```
void FPakFile::FindPrunedFilesAtPath(ContainerType & OutFiles,const TCHAR * InPath,bool bIncludeFiles=true,bool bIncludeDirectories=false,bool bRecursive=false) const
```

AST · строки 1097–1106

```
1100 Объявляет — TArray<FString> LocalFiles;
1101 Вызывает FindPrunedFilesAtPath(InPath, LocalFiles, bIncludeFiles, bIncludeDirectories, bRecursive)
1102 Перебор — for (FString& File : LocalFiles)
1104   Вызывает OutFiles.Add(File)
```

<a id="sym-1510301"></a>

## FPakFile::FindPrunedFilesAtPath

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1120 · prototype

```
void FPakFile::FindPrunedFilesAtPath(const TCHAR * InPath,TArray<FString> & OutFiles,bool bIncludeFiles=true,bool bIncludeDirectories=false,bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510076)

Комментарий исходника

```
Looks for files or directories within the Pruned DirectoryIndex of the pak file.
The Pruned DirectoryIndex does not have entries for most Files in the pak; they were removed to save memory.
A project can specify which FileNames and DirectoryNames can be marked to keep in the DirectoryIndex; see FPakFile::FIndexSettings and FPakFile::PruneDirectoryIndex
Returned paths are full paths (include the mount point)

@param InPath Path to look for files or folder at.
@param OutFiles List of files or folder matching search criteria.
@param bIncludeFiles If true OutFiles will include matching files.
@param bIncludeDirectories If true OutFiles will include matching folders.
@param bRecursive If true, sub-folders will also be checked.
```

<a id="sym-1510302"></a>

## FPakFile::FindPrunedDirectory

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1129 · function

```
const FPakDirectory * FPakFile::FindPrunedDirectory(const TCHAR * InPath) const
```

AST · строки 1129–1139

```
1132 Объявляет — FString RelativePathFromMount;
1133 Если (!NormalizeDirectoryQuery(InPath, RelativePathFromMount))
1135   Возвращает nullptr
1138 Возвращает FindPrunedDirectoryInternal(RelativePathFromMount)
```

<a id="sym-1510303"></a>

## FPakFile::DirectoryExistsInPruned

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1147 · function

```
bool FPakFile::DirectoryExistsInPruned(const TCHAR * InPath) const
```

AST · строки 1147–1157

```
1149 Объявляет — FString RelativePathFromMount;
1150 Если (!NormalizeDirectoryQuery(InPath, RelativePathFromMount))
1152   Возвращает false
1155 Объявляет — FScopedPakDirectoryIndexAccess ScopeAccess(*this);
1156 Возвращает FindPrunedDirectoryInternal(RelativePathFromMount) != nullptr
```

<a id="sym-1510304"></a>

## FPakFile::Check

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1164 · prototype

```
bool FPakFile::Check()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510071)

Комментарий исходника

```
Checks the validity of the pak data by reading out the data for every file in the pak

@return true if the pak file is valid
```

<a id="sym-1510305"></a>

## FPakFile::FBaseIterator::FBaseIterator

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1207 · prototype

```
FPakFile::FBaseIterator::FBaseIterator(FBaseIterator &&)
```

Явное объявление · строки 1207–1207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1510306"></a>

## FPakFile::FBaseIterator::operator =

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1208 · prototype

```
FBaseIterator & FPakFile::FBaseIterator::operator =(FBaseIterator &&)
```

Явное объявление · строки 1208–1208

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1510307"></a>

## FPakFile::FBaseIterator::FBaseIterator

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1210 · prototype

```
FPakFile::FBaseIterator::FBaseIterator(const FBaseIterator &)
```

Явное объявление · строки 1210–1210

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1510308"></a>

## FPakFile::FBaseIterator::operator =

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1211 · prototype

```
FBaseIterator & FPakFile::FBaseIterator::operator =(const FBaseIterator &)
```

Явное объявление · строки 1211–1211

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1510309"></a>

## FPakFile::FBaseIterator::operator ++

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1213 · prototype

```
FBaseIterator & FPakFile::FBaseIterator::operator ++()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510090)

<a id="sym-1510310"></a>

## FPakFile::FBaseIterator::operator bool

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1216 · prototype

```
FPakFile::FBaseIterator::operator bool() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510091)

Комментарий исходника

```
conversion to "bool" returning true if the iterator is valid.
```

<a id="sym-1510311"></a>

## FPakFile::FBaseIterator::operator !

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1219 · prototype

```
bool FPakFile::FBaseIterator::operator !() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510092)

Комментарий исходника

```
inverse of the "bool" operator
```

<a id="sym-1510312"></a>

## FPakFile::FBaseIterator::Info

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1222 · prototype

```
const FPakEntry & FPakFile::FBaseIterator::Info() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510093)

Комментарий исходника

```
Return the FPakEntry. Invalid to call unless the iterator is currently valid.
```

<a id="sym-1510313"></a>

## FPakFile::FBaseIterator::HasFilename

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1224 · prototype

```
bool FPakFile::FBaseIterator::HasFilename() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510094)

<a id="sym-1510314"></a>

## FPakFile::FBaseIterator::FBaseIterator

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1227 · prototype

```
FPakFile::FBaseIterator::FBaseIterator(const FPakFile & InPakFile,bool bInIncludeDeleted,bool bUsePathHash)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510095)

<a id="sym-1510315"></a>

## FPakFile::FBaseIterator::~FBaseIterator

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1230 · prototype

```
FPakFile::FBaseIterator::~FBaseIterator()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510096)

<a id="sym-1510316"></a>

## FPakFile::FBaseIterator::Filename

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1234 · prototype

```
const FString & FPakFile::FBaseIterator::Filename() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510097)

Комментарий исходника

```
Return the current filename, as the RelativePath from the MountPoint.  Only available when using the FDirectoryIndex, otherwise always returns empty string. Invalid to call unless the iterator is currently valid.
```

<a id="sym-1510317"></a>

## FPakFile::FBaseIterator::GetPakEntryIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1237 · prototype

```
FPakEntryLocation FPakFile::FBaseIterator::GetPakEntryIndex() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510098)

Комментарий исходника

```
Return the arbitrary index of the iteration. Invalid to call unless the iterator is currently valid.
```

<a id="sym-1510318"></a>

## FPakFile::FBaseIterator::AdvanceToValid

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1242 · prototype

```
void FPakFile::FBaseIterator::AdvanceToValid()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510099)

Комментарий исходника

```
Skips over deleted records and moves to the next Directory in the DirectoryIndex when necessary.
```

<a id="sym-1510319"></a>

## FPakFile::FBaseIterator::GetPathHashIt

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1245 · prototype

```
FPathHashIndex::TConstIterator & FPakFile::FBaseIterator::GetPathHashIt()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510100)

Комментарий исходника

```
With EIteratorType::PathHash, we have only a single iterator.
```

<a id="sym-1510320"></a>

## FPakFile::FBaseIterator::GetPathHashIt

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1246 · prototype

```
const FPathHashIndex::TConstIterator & FPakFile::FBaseIterator::GetPathHashIt() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2600](symbols-1511.md#sym-1510098)

<a id="sym-1510321"></a>

## FPakFile::FBaseIterator::IsDirectoryItValid

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1252 · prototype

```
bool FPakFile::FBaseIterator::IsDirectoryItValid() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510102)

Комментарий исходника

```
With EIteratorType::DirectoryIndex or EIteratorType::DirectoryTree, we have an outer iterator that
traverses directories in the tree, and an inner iterator that traverses files in the directory.
```

<a id="sym-1510322"></a>

## FPakFile::FBaseIterator::IncrementDirectoryIt

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1253 · prototype

```
void FPakFile::FBaseIterator::IncrementDirectoryIt()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510103)

<a id="sym-1510323"></a>

## FPakFile::FBaseIterator::GetDirectoryItKey

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1254 · prototype

```
FStringView FPakFile::FBaseIterator::GetDirectoryItKey() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510104)

<a id="sym-1510324"></a>

## FPakFile::FBaseIterator::GetDirectoryItValue

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1255 · prototype

```
const FPakDirectory & FPakFile::FBaseIterator::GetDirectoryItValue() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510105)

<a id="sym-1510325"></a>

## FPakFile::FBaseIterator::GetFileIt

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1256 · prototype

```
FPakDirectory::TConstIterator & FPakFile::FBaseIterator::GetFileIt()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510106)

<a id="sym-1510326"></a>

## FPakFile::FBaseIterator::GetFileIt

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1257 · prototype

```
const FPakDirectory::TConstIterator & FPakFile::FBaseIterator::GetFileIt() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510107)

<a id="sym-1510327"></a>

## FPakFile::FBaseIterator::GetDirectoryIndexIt

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1260 · prototype

```
FDirectoryIndex::TConstIterator & FPakFile::FBaseIterator::GetDirectoryIndexIt()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510108)

Комментарий исходника

```
With EIteratorType::DirectoryIndex, GetDirectoryIndexIt is the outer iterator of directories.
```

<a id="sym-1510328"></a>

## FPakFile::FBaseIterator::GetDirectoryIndexIt

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1261 · prototype

```
const FDirectoryIndex::TConstIterator & FPakFile::FBaseIterator::GetDirectoryIndexIt() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2694](symbols-1511.md#sym-1510104) · [строка 2709](symbols-1511.md#sym-1510105)

<a id="sym-1510329"></a>

## FPakFile::FBaseIterator::GetTreeIt

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1265 · prototype

```
FDirectoryTreeIndex::FConstIterator & FPakFile::FBaseIterator::GetTreeIt()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510110)

Комментарий исходника

```
With EIteratorType::DirectoryTree, GetTreeIt is the outer iterator of directories.
```

<a id="sym-1510330"></a>

## FPakFile::FBaseIterator::GetTreeIt

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1266 · prototype

```
const FDirectoryTreeIndex::FConstIterator & FPakFile::FBaseIterator::GetTreeIt() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2689](symbols-1511.md#sym-1510104) · [строка 2704](symbols-1511.md#sym-1510105)

<a id="sym-1510331"></a>

## FPakFile::FPakEntryIterator::FPakEntryIterator

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1274 · function

```
FPakFile::FPakEntryIterator::FPakEntryIterator(const FPakFile & InPakFile,bool bInIncludeDeleted=false)
```

AST · строки 1274–1277

```
1275 Инициализирует — : FBaseIterator(InPakFile, bInIncludeDeleted, !InPakFile.bHasFullDirectoryIndex /* bUsePathHash */)
1276 Пустое тело функции.
```

<a id="sym-1510332"></a>

## FPakFile::FPakEntryIterator::TryGetFilename

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1279 · function

```
const FString * FPakFile::FPakEntryIterator::TryGetFilename() const
```

AST · строки 1279–1289

```
1281 Если (HasFilename())
1283   Возвращает &Filename()
1285 Иначе
1287   Возвращает nullptr
```

<a id="sym-1510333"></a>

## FPakFile::FFilenameIterator::FFilenameIterator

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1301 · function

```
FPakFile::FFilenameIterator::FFilenameIterator(const FPakFile & InPakFile,bool bInIncludeDeleted=false)
```

AST · строки 1301–1304

```
1302 Инициализирует — : FBaseIterator(InPakFile, bInIncludeDeleted, false /* bUsePathHash */)
1303 Пустое тело функции.
```

<a id="sym-1510334"></a>

## FPakFile::GetInfo

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1314 · function

```
const FPakInfo & FPakFile::GetInfo() const
```

Границы Ctags · строки 1314–1317

```
1316 Возвращает Info
```

<a id="sym-1510335"></a>

## FPakFile::GetTimestamp

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1324 · function

```
const FDateTime & FPakFile::GetTimestamp() const
```

Границы Ctags · строки 1324–1327

```
1326 Возвращает Timestamp
```

<a id="sym-1510336"></a>

## FPakFile::HasFilenames

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1334 · function

```
bool FPakFile::HasFilenames() const
```

AST · строки 1334–1337

```
1336 Возвращает bHasFullDirectoryIndex
```

<a id="sym-1510337"></a>

## FPakFile::ReadHashFromPayload

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1347 · function

```
void FPakFile::ReadHashFromPayload(const FPakEntry & PakEntry,uint8 * OutBuffer)
```

AST · строки 1347–1361

```
1349 Если (PakEntry.IsDeleteRecord())
1351   Вызывает FMemory::Memset(OutBuffer, 0, sizeof(FPakEntry::Hash))
1353 Иначе
1355   Объявляет — TUniquePtr<FArchive> Reader {CreatePakReader(nullptr, *GetFilename())};
1356   Вызывает Reader->Seek(PakEntry.Offset)
1357   Объявляет — FPakEntry SerializedEntry;
1358   Вызывает SerializedEntry.Serialize(*Reader, GetInfo().Version)
1359   Вызывает FMemory::Memcpy(OutBuffer, &SerializedEntry.Hash, sizeof(SerializedEntry.Hash))
```

<a id="sym-1510338"></a>

## FPakFile::HashPath

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1364 · prototype

```
uint64 FPakFile::HashPath(const TCHAR * RelativePathFromMount,uint64 Seed,int32 PakFileVersion)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510046)

Комментарий исходника

```
Hash the given full-path filename using the hash function used by FPakFiles, with the given FPakFile-specific seed, with version provided for legacy pak files that used different hash function
```

<a id="sym-1510339"></a>

## FPakFile::EncodePakEntriesIntoIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1386 · prototype

```
void FPakFile::EncodePakEntriesIntoIndex(int32 InNumEntries,const ReadNextEntryFunction & InReadNextEntry,const TCHAR * InPakFilename,const FPakInfo & InPakInfo,const FString & MountPoint,int32 & OutNumEncodedEntries,int32 & OutNumDeletedEntries,uint64 * OutPathHashSeed,FDirectoryIndex * OutDirectoryIndex,FPathHashIndex * OutPathHashIndex,TArray<uint8> & OutEncodedPakEntries,TArray<FPakEntry> & OutNonEncodableEntries,TMap<uint64,FString> * InOutCollisionDetection,int32 PakFileVersion)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510047)

<a id="sym-1510340"></a>

## FPakFile::FindLocationFromIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1392 · prototype

```
const FPakEntryLocation * FPakFile::FindLocationFromIndex(const FString & FullPath,const FString & MountPoint,const FPathHashIndex & PathHashIndex,uint64 PathHashSeed,int32 PakFileVersion)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510085)

Комментарий исходника

```
Lookup the FPakEntryLocation stored in the given PathHashIndex, return nullptr if not found
```

<a id="sym-1510341"></a>

## FPakFile::FindLocationFromIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1395 · prototype

```
const FPakEntryLocation * FPakFile::FindLocationFromIndex(const FString & FullPath,const FString & MountPoint,const FDirectoryIndex & DirectoryIndex)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510086)

Комментарий исходника

```
Lookup the FPakEntryLocation stored in the given DirectoryIndex, return nullptr if not found
```

<a id="sym-1510342"></a>

## FPakFile::GetPakEntry

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1403 · prototype

```
EFindResult FPakFile::GetPakEntry(const FPakEntryLocation & FPakEntryLocation,FPakEntry * OutEntry,const TArray<uint8> & EncodedPakEntries,const TArray<FPakEntry> & Files,const FPakInfo & Info)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510055)

Комментарий исходника

```
Returns the FPakEntry pointed to by the given FPakEntryLocation inside the given EncodedPakEntries or Files
Can return Found or Deleted; if the FPakEntryLocation is invalid this function assumes the FPakEntry exists in this pack but as a deleted file
If OutEntry is non-null, populates it with a copy of the FPakEntry found, or sets it to
an FPakEntry with SetDeleteRecord(true) if not found
```

<a id="sym-1510343"></a>

## FPakFile::PruneDirectoryIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1412 · prototype

```
void FPakFile::PruneDirectoryIndex(FDirectoryIndex & InOutDirectoryIndex,FDirectoryIndex * PrunedDirectoryIndex,const FString & MountPoint)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510048)

Комментарий исходника

```
Given a directory index, remove entries from it that are directed by ini to not have filenames kept at runtime.

InOutDirectoryIndex - The full index from which to potentially remove entries
OutDirectoryIndex - If null, InOutDirectoryIndex will have pruned entries removed.  If non-null, InOutDirectoryIndex will not be modified, and PrunedDirectoryIndex will have kept values added.
MountPoint The mount point for the pak containing the index, used to provide the fullpath for filenames in the DirectoryIndex for comparison against paths in ini
```

<a id="sym-1510344"></a>

## FPakFile::MakeDirectoryFromPath

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1415 · function

```
void FPakFile::MakeDirectoryFromPath(FString & Path)
```

AST · строки 1415–1421

```
1417 Если (Path.Len() > 0 && Path[Path.Len() - 1] != '/')
1419   Обновляет Path операцией += с TEXT("/")
```

<a id="sym-1510345"></a>

## FPakFile::IsPathInDirectoryFormat

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1423 · function

```
bool FPakFile::IsPathInDirectoryFormat(const FString & Path)
```

AST · строки 1423–1426

```
1425 Возвращает Path.Len() > 0 && Path[Path.Len() - 1] == TEXT('/')
```

<a id="sym-1510346"></a>

## FPakFile::PakPathCombine

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1429 · prototype

```
FString FPakFile::PakPathCombine(FStringView Parent,FStringView Child)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510051)

Комментарий исходника

```
Helper function to join two path strings that are in the PakPath format
```

<a id="sym-1510347"></a>

## FPakFile::PakPathCombine

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1430 · prototype

```
FString FPakFile::PakPathCombine(FStringView Parent,FUtf8StringView Child)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510052)

<a id="sym-1510348"></a>

## FPakFile::SplitPathInline

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1433 · prototype

```
bool FPakFile::SplitPathInline(FStringView & InOutPath,FStringView & OutFilename)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510053)

Комментарий исходника

```
Helper function to split a PakDirectoryIndex-Formatted PathName into its PakDirectoryIndex-Formatted parent directory and the CleanFileName
```

<a id="sym-1510349"></a>

## FPakFile::SplitPathInline

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1435 · function

```
bool FPakFile::SplitPathInline(FString & InOutPath,FString & OutFilename)
```

AST · строки 1435–1442

```
1437 Объявляет — FStringView Path(InOutPath), Filename;
1438 Объявляет — const bool bResult = SplitPathInline(Path, Filename);
1439 Записывает в OutFilename значение Filename
1440 Записывает в InOutPath значение Path
1441 Возвращает bResult
```

<a id="sym-1510350"></a>

## FPakFile::GetRelativePathFromMountInline

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1449 · function

```
bool FPakFile::GetRelativePathFromMountInline(FString & Child,const FString & MountPoint)
```

AST · строки 1449–1462

```
1451 Если (!Child.StartsWith(MountPoint))
1453   Возвращает false
1455 Записывает в Child значение Child.Mid(MountPoint.Len())
1456 Если (Child.IsEmpty())
1459   Записывает в Child значение TEXT("/")
1461 Возвращает true
```

<a id="sym-1510351"></a>

## FPakFile::GetRelativeFilePathFromMountPointer

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1469 · function

```
const TCHAR * FPakFile::GetRelativeFilePathFromMountPointer(const FString & Child,const FString & MountPoint)
```

AST · строки 1469–1482

```
1471 Если (!Child.StartsWith(MountPoint))
1473   Возвращает nullptr
1475 Объявляет — const TCHAR* RelativePathFromMount = (*Child) + MountPoint.Len();
1476 Если (RelativePathFromMount[0] == TEXT('\0'))
1479   Возвращает nullptr
1481 Возвращает RelativePathFromMount
```

<a id="sym-1510352"></a>

## FPakFile::IsPakKeepFullDirectory

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1485 · prototype

```
bool FPakFile::IsPakKeepFullDirectory()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510057)

Комментарий исходника

```
Returns the global,const flag for whether the current process is allowing PakFiles to keep their entire DirectoryIndex (if it exists in the PakFile on disk) rather than pruning it
```

<a id="sym-1510353"></a>

## FPakFile::IsPakWritePathHashIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1488 · prototype

```
bool FPakFile::IsPakWritePathHashIndex()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510060)

Комментарий исходника

```
Returns the global,const flag for whether UnrealPak should write a copy of the full PathHashIndex and Pruned DirectoryIndex to the PakFile
```

<a id="sym-1510354"></a>

## FPakFile::IsPakWriteFullDirectoryIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1491 · prototype

```
bool FPakFile::IsPakWriteFullDirectoryIndex()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510061)

Комментарий исходника

```
Returns the global,const flag for whether UnrealPak should write a copy of the full DirectoryIndex to the PakFile
```

<a id="sym-1510355"></a>

## FPakFile::Initialize

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1498 · prototype

```
void FPakFile::Initialize(FArchive & Reader,bool bLoadIndex=true)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510038)

Комментарий исходника

```
Initializes the pak file.
```

<a id="sym-1510356"></a>

## FPakFile::LoadIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1503 · prototype

```
void FPakFile::LoadIndex(FArchive & Reader)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510039)

Комментарий исходника

```
Loads and initializes pak file index.
```

<a id="sym-1510357"></a>

## FPakFile::GetPakEntry

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1508 · prototype

```
EFindResult FPakFile::GetPakEntry(const FPakEntryLocation & FPakEntryLocation,FPakEntry * OutEntry) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510054)

Комментарий исходника

```
Returns the FPakEntry pointed to by the given FPakEntryLocation, forwards to the static GetPakEntry with data from *this
```

<a id="sym-1510358"></a>

## FPakFile::GetIndexSettings

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1513 · prototype

```
FIndexSettings & FPakFile::GetIndexSettings()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510056)

<a id="sym-1510359"></a>

## FPakFile::IsPakValidatePruning

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1520 · prototype

```
bool FPakFile::IsPakValidatePruning()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510058)

Комментарий исходника

```
Returns the global,const flag for whether the current process should run directory queries on both the DirectoryIndex and the Pruned DirectoryIndex and log an error if they don't match.
Validation only occurs until the first call to OptimizeMemoryUsageForMountedPaks, after which the Full DirectoryIndex is dropped and there is nothing left to Validate
Has the same effect as IsPakDelayPruning, plus the addition of the error for any mismatches.
```

<a id="sym-1510360"></a>

## FPakFile::IsPakDelayPruning

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1526 · prototype

```
bool FPakFile::IsPakDelayPruning()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510059)

Комментарий исходника

```
Returns the global,const flag for whether the current process should keep a copy of the Full DirectoryIndex around until OptimizeMemoryUsageForMountedPaks is called, so that systems can run
directory queries against the full index until then.
Note that validation will still occur if IsPakValidatePruning is true.
```

<a id="sym-1510361"></a>

## FPakFile::RequiresDirectoryIndexLock

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1537 · prototype

```
bool FPakFile::RequiresDirectoryIndexLock() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510062)

Комментарий исходника

```
Returns whether read accesses against the DirectoryIndex need to be guarded using this->DirectoryIndexLock.
Locking is not required if the pak is not going to be pruned or already has been; the DirectoryIndex is immutable after that point, and we can get a performance benefit by skipping the lock.
```

<a id="sym-1510362"></a>

## FPakFile::ShouldValidatePrunedDirectory

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1542 · prototype

```
bool FPakFile::ShouldValidatePrunedDirectory() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510063)

Комментарий исходника

```
Returns whether the current Process IsPakValidatePruning and this PakFile has a Full DirectoryIndex and Pruned DirectoryIndex to validate.
```

<a id="sym-1510363"></a>

## FPakFile::ShouldUseDirectoryTree

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1548 · prototype

```
bool FPakFile::ShouldUseDirectoryTree() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510064)

Комментарий исходника

```
Returns whether the current PakFile is using a TDirectoryTree for storage of its DirectoryTreeIndex rather than a TMap.
Returns false if !ENABLE_PAKFILE_USE_DIRECTORY_TREE or if PakFile TDirectoryTrees are disabled.
```

<a id="sym-1510364"></a>

## FPakFile::AddEntryToIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1563 · prototype

```
void FPakFile::AddEntryToIndex(const FString & Filename,const FPakEntryLocation & EntryLocation,const FString & MountPoint,uint64 PathHashSeed,FDirectoryIndex * DirectoryIndex,FDirectoryTreeIndex * DirectoryTreeIndex,FPathHashIndex * PathHashIndex,TMap<uint64,FString> * CollisionDetection,int32 PakFileVersion)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510065)

Комментарий исходника

```
Add the given (Filename,FPakEntryLocation) value into the provided indexes

@param Filename The filename to add 
@param EntryLocation The FPakEntryLocation to add
@param MountPoint The mount point of the pakfile containing the FPakEntryLocation, used to create the filename in the DirectoryIndex
@param PathHashSeed the pakfile-specific seed for the hash of the path in the PathHasIndex
@param DirectoryIndex Optional FDirectoryIndex into which to insert the (Filename, FPakEntryLocation)
@param DirectoryTreeIndex Optional FDirectoryTreeIndex into which to insert the (Filename, FPakEntryLocation)
@param PathHashIndex Optional FPathHashIndex into which to insert the (Filename, FPakEntryLocation)
@param InOutCollisionDetection Optional parameter to detect hash collisions.  If present, the hashed filename will be check()'d for a collision against a different filename in InOutCollisionDetection, and will be added into InOutCollisionDetection
@param PakFileVersion Version of the pakfile containing the index, to support legacy formats
```

<a id="sym-1510365"></a>

## FPakFile::EncodePakEntry

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1569 · prototype

```
bool FPakFile::EncodePakEntry(FArchive & Ar,const FPakEntry & InPakEntry,const FPakInfo & InInfo)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510066)

Комментарий исходника

```
Encodes a pak entry as an array of bytes into the given archive.  Returns true if encoding succeeded.  If encoding did not succeed, caller will need to store the InPakEntry in an unencoded list
```

<a id="sym-1510366"></a>

## FPakFile::DecodePakEntry

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1572 · prototype

```
void FPakFile::DecodePakEntry(const uint8 * SourcePtr,FPakEntry & OutEntry,const FPakInfo & InInfo)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510067)

Комментарий исходника

```
Decodes a bit-encoded pak entry from a pointer to the start of its encoded bytes into the given OutEntry
```

<a id="sym-1510367"></a>

## FPakFile::LoadIndexInternal

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1575 · prototype

```
bool FPakFile::LoadIndexInternal(FArchive & Reader,FDirectoryIndex & OutDirectoryTMap,FDirectoryTreeIndex & OutDirectoryTree,FDirectoryIndex & OutPrunedDirectoryTMap,FDirectoryTreeIndex & OutPrunedDirectoryTree,bool bStoreDirectoryTMap,bool bStoreDirectoryTree)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510040)

Комментарий исходника

```
Internal index loading function that returns false if index loading fails due to an intermittent IO error. Allows LoadIndex to retry or throw a fatal as required
```

<a id="sym-1510368"></a>

## FPakFile::LoadIndexInternal_DirectoryIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1578 · prototype

```
void FPakFile::LoadIndexInternal_DirectoryIndex(FArchive & Ar,FDirectoryIndex & OutDirectoryTMap,FDirectoryTreeIndex & OutDirectoryTree,bool bLoadIntoDirectoryTMap,bool bLoadIntoDirectoryTree)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510041)

<a id="sym-1510369"></a>

## FPakFile::SaveIndexInternal_DirectoryIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1582 · prototype

```
void FPakFile::SaveIndexInternal_DirectoryIndex(FArchive & Ar,const FDirectoryIndex & DirectoryTMap)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510042)

<a id="sym-1510370"></a>

## FPakFile::LoadLegacyIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1586 · prototype

```
bool FPakFile::LoadLegacyIndex(FArchive & Reader,FDirectoryIndex & OutDirectoryTMap)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510043)

Комментарий исходника

```
Legacy index loading function for PakFiles saved before FPakInfo::PakFile_Version_PathHashIndex
```

<a id="sym-1510371"></a>

## FPakFile::DecryptAndValidateIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1589 · prototype

```
bool FPakFile::DecryptAndValidateIndex(FArchive & Reader,TArray<uint8> & IndexData,FSHAHash & InExpectedHash,FSHAHash & OutActualHash)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510045)

Комментарий исходника

```
Helper function for LoadIndexInternal; each array of Index bytes read from the file needs to be independently decrypted and checked for corruption
```

<a id="sym-1510372"></a>

## FPakFile::AddSpecialFile

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1592 · prototype

```
void FPakFile::AddSpecialFile(const FPakEntry & Entry,const FString & Filename)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510089)

Комментарий исходника

```
Manually add a file to a pak file
```

<a id="sym-1510373"></a>

## FPakFile::PruneDirectoryIndexInternal

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1594 · prototype

```
void FPakFile::PruneDirectoryIndexInternal(FDirectoryIndex * InOutDirectoryIndex,FDirectoryTreeIndex * InOutDirectoryTreeIndex,FDirectoryIndex * PrunedDirectoryIndex,FDirectoryTreeIndex * PrunedDirectoryTreeIndex,const FString & MountPoint)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510049)

<a id="sym-1510374"></a>

## FPakFile::FVisitFilter::FVisitFilter

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1601 · prototype

```
FPakFile::FVisitFilter::FVisitFilter(const ShouldVisitFunc & InShouldVisit,bool bInIncludeFiles,bool bInIncludeDirectories,bool bInRecursive)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510117)

<a id="sym-1510375"></a>

## FPakFile::FindPrunedFilesAtPathInternal

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1609 · prototype

```
void FPakFile::FindPrunedFilesAtPathInternal(const TCHAR * InPath,ContainerType & OutFiles,const FVisitFilter<ShouldVisitFunc> & VisitFilter) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510118)

<a id="sym-1510376"></a>

## FPakFile::FindLocationFromIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1615 · prototype

```
const FPakEntryLocation * FPakFile::FindLocationFromIndex(const FString & FullPath,const FDirectoryIndex & InDirectoryIndex,const FDirectoryTreeIndex & InDirectoryTreeIndex) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510087)

Комментарий исходника

```
Lookup the FPakEntryLocation stored in the given DirectoryIndex or DirectoryTreeIndex,
return nullptr if not found
```

<a id="sym-1510377"></a>

## FPakFile::FindFilesAtPathInIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1624 · prototype

```
void FPakFile::FindFilesAtPathInIndex(const FDirectoryIndex & TargetIndex,const FDirectoryTreeIndex & TargetTreeIndex,ContainerType & OutFiles,const FString & FullSearchPath,const FVisitFilter<ShouldVisitFunc> & VisitFilter) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510112)

Комментарий исходника

```
Search the given FDirectoryIndex for all files under the given Directory.  Helper for FindFilesAtPath, called separately on the DirectoryIndex or Pruned DirectoryIndex. Does not use
FScopedPakDirectoryIndexAccess internally; caller is responsible for calling from within a lock.
Returned paths are full paths (include the mount point)
```

<a id="sym-1510378"></a>

## FPakFile::FindFilesAtPathInTreeIndexInternal

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1630 · prototype

```
void FPakFile::FindFilesAtPathInTreeIndexInternal(FStringView RelSearchPath,const FDirectoryTreeIndex & TargetTreeIndex,ContainerType & OutFiles,TArray<FString> & OutDirectories,const FString & FullSearchPath,const FVisitFilter<ShouldVisitFunc> & VisitFilter) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510113)

<a id="sym-1510379"></a>

## FPakFile::ValidateDirectoryTreeSearchConsistency

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1636 · prototype

```
bool FPakFile::ValidateDirectoryTreeSearchConsistency(const ContainerType & FilesTree,const TArray<FString> & DirectoriesInPakTree,const ContainerType & FilesIndexed,const TArray<FString> & DirectoriesInPakIndexed) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510114)

<a id="sym-1510380"></a>

## FPakFile::FindFilesAtPathInIndexInternal

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1641 · prototype

```
void FPakFile::FindFilesAtPathInIndexInternal(const FStringView & RelSearchPath,const FDirectoryIndex & TargetIndex,ContainerType & OutFiles,TArray<FString> & OutDirectories,const FString & FullSearchPath,const FVisitFilter<ShouldVisitFunc> & VisitFilter) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510115)

<a id="sym-1510381"></a>

## FPakFile::FindFilesAtPathInPakDirectoryInternal

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1646 · prototype

```
void FPakFile::FindFilesAtPathInPakDirectoryInternal(const FString & MountPoint,FStringView RelPathInIndex,const FPakDirectory & PakDirectory,ContainerType & OutFiles,TArray<FString> & OutDirectoriesInPak,const FString & FullSearchPath,const FVisitFilter<ShouldVisitFunc> & VisitFilter)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510116)

<a id="sym-1510382"></a>

## FPakFile::NormalizeDirectoryQuery

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1651 · prototype

```
bool FPakFile::NormalizeDirectoryQuery(const TCHAR * InPath,FString & OutRelativePathFromMount) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510068)

Комментарий исходника

```
Converts the path to a RelativePathFromMount and normalizes it to the expected format for Pak Directories.  Returns false if Path is not under the MountDir and hence can not be in this PakFile.
```

<a id="sym-1510383"></a>

## FPakFile::FindPrunedDirectoryInternal

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1657 · prototype

```
const FPakDirectory * FPakFile::FindPrunedDirectoryInternal(const FString & RelativePathFromMount) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510069)

Комментарий исходника

```
Looks up the given Normalized RelativePath in the Pruned DirectoryIndex and returns the directory if found.
Validates the result if IsPakValidatePruning. Does not use a critical section; caller is responsible for calling from within an FScopedPakDirectoryIndexAccess
```

<a id="sym-1510384"></a>

## FPakFile::FindPrunedDirectoryInIndexInternal

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1658 · prototype

```
const FPakDirectory * FPakFile::FindPrunedDirectoryInIndexInternal(const FString & RelativePathFromMount,const FDirectoryIndex & InDirectoryIndex,const FDirectoryTreeIndex & InTreeIndex) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510070)

<a id="sym-1510385"></a>

## FPakFile::ValidateDirectorySearch

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1663 · prototype

```
void FPakFile::ValidateDirectorySearch(const TSet<FString> & FoundFullFiles,const TSet<FString> & PrunedFoundFiles,const TCHAR * InPath) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510078)

Комментарий исходника

```
Logs an error if the two sets are not identical after removing all config-specified ignore paths
```

<a id="sym-1510386"></a>

## FPakNoEncryption::AlignReadRequest

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1678 · function

```
int64 FPakNoEncryption::AlignReadRequest(int64 Size)
```

AST · строки 1678–1681

```
1680 Возвращает Size
```

<a id="sym-1510387"></a>

## FPakNoEncryption::DecryptBlock

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1683 · function

```
void FPakNoEncryption::DecryptBlock(void * Data,int64 Size,const FGuid & EncryptionKeyGuid)
```

AST · строки 1683–1686

```
1684 Пустое тело функции.
```

<a id="sym-1510388"></a>

## FPakReaderPolicy::FPakReaderPolicy

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1707 · function

```
FPakReaderPolicy::FPakReaderPolicy(const FPakFile & InPakFile,const FPakEntry & InPakEntry,TAcquirePakReaderFunction & InAcquirePakReader)
```

AST · строки 1707–1713

```
1708 Инициализирует — : PakFile(InPakFile) , PakEntry(InPakEntry) , AcquirePakReader(InAcquirePakReader)
1712 Записывает в OffsetToFile значение PakEntry.Offset + PakEntry.GetSerializedSize(PakFile.GetInfo().Version)
```

<a id="sym-1510389"></a>

## FPakReaderPolicy::FileSize

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1715 · function

```
int64 FPakReaderPolicy::FileSize() const
```

AST · строки 1715–1718

```
1717 Возвращает PakEntry.Size
```

<a id="sym-1510390"></a>

## FPakReaderPolicy::Serialize

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1720 · function

```
void FPakReaderPolicy::Serialize(int64 DesiredPosition,void * V,int64 Length) const
```

AST · строки 1720–1758

```
1722 Объявляет — FGuid EncryptionKeyGuid = PakFile.GetInfo().EncryptionKeyGuid;
1723 Объявляет — const constexpr int64 Alignment = (int64)EncryptionPolicy::Alignment;
1724 Объявляет — const constexpr int64 AlignmentMask = ~(Alignment - 1);
1725 Объявляет — uint8 TempBuffer[Alignment];
1726 Объявляет — FSharedPakReader PakReader = AcquirePakReader();
1727 Если (EncryptionPolicy::AlignReadRequest(DesiredPosition) != DesiredPosition)
1729   Объявляет — int64 Start = DesiredPosition & AlignmentMask;
1730   Объявляет — int64 Offset = DesiredPosition - Start;
1731   Объявляет — int64 CopySize = FMath::Min(Alignment - Offset, Length);
1732   Вызывает PakReader->Seek(OffsetToFile + Start)
1733   Вызывает PakReader->Serialize(TempBuffer, Alignment)
1734   Вызывает EncryptionPolicy::DecryptBlock(TempBuffer, Alignment, EncryptionKeyGuid)
1735   Вызывает FMemory::Memcpy(V, TempBuffer + Offset, CopySize)
1736   Записывает в V значение (void*)((uint8*)V + CopySize)
1737   Обновляет DesiredPosition операцией += с CopySize
1738   Обновляет Length операцией -= с CopySize
1739   Вызывает check(Length == 0 || DesiredPosition % Alignment == 0)
1741 Иначе
1743   Вызывает PakReader->Seek(OffsetToFile + DesiredPosition)
1746 Объявляет — int64 CopySize = Length & AlignmentMask;
1747 Вызывает PakReader->Serialize(V, CopySize)
1748 Вызывает EncryptionPolicy::DecryptBlock(V, CopySize, EncryptionKeyGuid)
1749 Обновляет Length операцией -= с CopySize
1750 Записывает в V значение (void*)((uint8*)V + CopySize)
1752 Если (Length > 0)
1754   Вызывает PakReader->Serialize(TempBuffer, Alignment)
1755   Вызывает EncryptionPolicy::DecryptBlock(TempBuffer, Alignment, EncryptionKeyGuid)
1756   Вызывает FMemory::Memcpy(V, TempBuffer, Length)
```

<a id="sym-1510391"></a>

## FPakFileHandle::FPakFileHandle

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1783 · function

```
FPakFileHandle::FPakFileHandle(const TRefCountPtr<const FPakFile> & InPakFile,const FPakEntry & InPakEntry,TAcquirePakReaderFunction & InAcquirePakReaderFunction)
```

AST · строки 1783–1789

```
1784 Инициализирует — : ReadPos(0) , Reader(*InPakFile, InPakEntry, InAcquirePakReaderFunction) , PakFile(InPakFile)
1788 Вызывает INC_DWORD_STAT(STAT_PakFile_NumOpenHandles)
```

<a id="sym-1510392"></a>

## FPakFileHandle::FPakFileHandle

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1798 · function

```
FPakFileHandle::FPakFileHandle(const TRefCountPtr<const FPakFile> & InPakFile,const FPakEntry & InPakEntry,FArchive * InPakReader)
```

AST · строки 1798–1804

```
1799 Инициализирует — : ReadPos(0) , Reader(*InPakFile, InPakEntry, InPakReader) , PakFile(InPakFile)
1803 Вызывает INC_DWORD_STAT(STAT_PakFile_NumOpenHandles)
```

<a id="sym-1510393"></a>

## FPakFileHandle::~FPakFileHandle

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1809 · function

```
FPakFileHandle::~FPakFileHandle()
```

Передаёт управление DEC_DWORD_STAT с аргументами STAT_PakFile_NumOpenHandles. Сам вызов записан как отдельная инструкция.

AST · строки 1809–1812

```
1811 Вызывает DEC_DWORD_STAT(STAT_PakFile_NumOpenHandles)
```

<a id="sym-1510394"></a>

## FPakFileHandle::Tell

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1815 · function

```
int64 FPakFileHandle::Tell()
```

AST · строки 1815–1818

```
1817 Возвращает ReadPos
```

<a id="sym-1510395"></a>

## FPakFileHandle::Seek

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1819 · function

```
bool FPakFileHandle::Seek(int64 NewPosition)
```

AST · строки 1819–1827

```
1821 Если (NewPosition > Reader.FileSize() || NewPosition < 0)
1823   Возвращает false
1825 Записывает в ReadPos значение NewPosition
1826 Возвращает true
```

<a id="sym-1510396"></a>

## FPakFileHandle::SeekFromEnd

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1828 · function

```
bool FPakFileHandle::SeekFromEnd(int64 NewPositionRelativeToEnd)
```

AST · строки 1828–1831

```
1830 Возвращает Seek(Reader.FileSize() - NewPositionRelativeToEnd)
```

<a id="sym-1510397"></a>

## FPakFileHandle::Read

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1832 · function

```
bool FPakFileHandle::Read(uint8 * Destination,int64 BytesToRead)
```

AST · строки 1832–1843

```
1834 Если (ReadInternal(Destination, BytesToRead, ReadPos))
1836   Обновляет ReadPos операцией += с BytesToRead
1837   Возвращает true
1839 Иначе
1841   Возвращает false
```

<a id="sym-1510398"></a>

## FPakFileHandle::ReadAt

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1844 · function

```
bool FPakFileHandle::ReadAt(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

AST · строки 1844–1852

```
1846 Если (BytesToRead < 0 || Offset < 0 || (BytesToRead + Offset) > Reader.FileSize())
1848   Возвращает false
1851 Возвращает ReadInternal(Destination, BytesToRead, Offset)
```

<a id="sym-1510399"></a>

## FPakFileHandle::Write

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1853 · function

```
bool FPakFileHandle::Write(const uint8 * Source,int64 BytesToWrite)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1853–1857

```
1856 Возвращает false
```

<a id="sym-1510400"></a>

## FPakFileHandle::Size

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1858 · function

```
int64 FPakFileHandle::Size()
```

Возвращает результат Reader.FileSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1858–1861

```
1860 Возвращает Reader.FileSize()
```

<a id="sym-1510401"></a>

## FPakFileHandle::Flush

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1862 · function

```
bool FPakFileHandle::Flush(const bool bFullFlush=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1862–1866

```
1865 Возвращает false
```

<a id="sym-1510402"></a>

## FPakFileHandle::Truncate

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1867 · function

```
bool FPakFileHandle::Truncate(int64 NewSize)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1867–1871

```
1870 Возвращает false
```

<a id="sym-1510403"></a>

## FPakFileHandle::ReadInternal

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1874 · function

```
bool FPakFileHandle::ReadInternal(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

AST · строки 1874–1903

```
1876 Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_PakFile_Read)
1878 Если (!Reader.PakEntry.Verified)
1880   Объявляет — FPakEntry FileHeader;
1881   Объявляет — FSharedPakReader PakReader = Reader.AcquirePakReader();
1882   Вызывает PakReader->Seek(Reader.PakEntry.Offset)
1883   Вызывает FileHeader.Serialize(PakReader.GetArchive(), Reader.PakFile.GetInfo().Version)
1884   Если (FPakEntry::VerifyPakEntriesMatch(Reader.PakEntry, FileHeader))
1886     Записывает в Reader.PakEntry.Verified значение true
1888   Иначе
1890     Возвращает false
1894 Если (Reader.FileSize() >= (Offset + BytesToRead))
1896   Вызывает Reader.Serialize(Offset, Destination, BytesToRead)
1897   Возвращает true
1899 Иначе
1901   Возвращает false
```

<a id="sym-1510404"></a>

## FPakPlatformFile::FPakListEntry::FPakListEntry

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1930 · function

```
FPakPlatformFile::FPakListEntry::FPakListEntry()
```

AST · строки 1930–1933

```
1931 Инициализирует — : ReadOrder(0) , PakFile(nullptr)
1933 Пустое тело функции.
```

<a id="sym-1510405"></a>

## FPakPlatformFile::FPakListEntry::operator <

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1938 · function

```
bool FPakPlatformFile::FPakListEntry::operator <(const FPakListEntry & RHS) const
```

Результат определяет оператор > для левого операнда ReadOrder и правого операнда RHS.ReadOrder.

AST · строки 1938–1941

```
1940 Возвращает ReadOrder > RHS.ReadOrder
```

<a id="sym-1510406"></a>

## FPakPlatformFile::GetMountedPaks

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 1991 · function

```
void FPakPlatformFile::GetMountedPaks(TArray<FPakListEntry> & Paks)
```

AST · строки 1991–1995

```
1993 Объявляет — UE::TScopeLock ScopedLock(PakListCritical);
1994 Вызывает Paks.Append(PakFiles)
```

<a id="sym-1510407"></a>

## FPakPlatformFile::DirectoryExistsInPrunedPakFiles

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2003 · prototype

```
bool FPakPlatformFile::DirectoryExistsInPrunedPakFiles(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509783)

Комментарий исходника

```
Checks if a directory exists in one of the available pak files.

@param Directory Directory to look for.
@return true if the directory exists, false otherwise.
```

<a id="sym-1510408"></a>

## FPakPlatformFile::BufferedCopyFile

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2015 · prototype

```
bool FPakPlatformFile::BufferedCopyFile(IFileHandle & Dest,IFileHandle & Source,const int64 FileSize,uint8 * Buffer,const int64 BufferSize) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509833)

Комментарий исходника

```
Helper function to copy a file from one handle to another usuing the supplied buffer.

@param Dest Destination file handle.
@param Source file handle.
@param FileSize size of the source file.
@param Buffer Pointer to the buffer used to copy data.
@param BufferSize Sizeof of the buffer.
@return true if the operation was successfull, false otherwise.
```

<a id="sym-1510409"></a>

## FPakPlatformFile::CreatePakFileHandle

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2025 · prototype

```
IFileHandle * FPakPlatformFile::CreatePakFileHandle(const TCHAR * Filename,const TRefCountPtr<FPakFile> & PakFile,const FPakEntry * FileEntry)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509814)

Комментарий исходника

```
Creates file handle to read from Pak file.

@param Filename Filename to create the handle for.
@param PakFile Pak file to read from.
@param FileEntry File entry to create the handle for.
@return Pointer to the new handle.
```

<a id="sym-1510410"></a>

## FPakPlatformFile::GetPakOrderFromPakFilePath

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2031 · prototype

```
int32 FPakPlatformFile::GetPakOrderFromPakFilePath(const FStringView PakFilePath)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509818)

Комментарий исходника

```
Hardcode default load ordering of game main pak -> game content -> engine content -> saved dir
would be better to make this config but not even the config system is initialized here so we can't do that
```

<a id="sym-1510411"></a>

## FPakPlatformFile::HandleMountPakDelegate

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2036 · prototype

```
IPakFile * FPakPlatformFile::HandleMountPakDelegate(const FString & PakFilePath,int32 PakOrder)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509819)

Комментарий исходника

```
Handler for device delegate to prompt us to load a new pak.
```

<a id="sym-1510412"></a>

## FPakPlatformFile::HandleUnmountPakDelegate

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2046 · prototype

```
bool FPakPlatformFile::HandleUnmountPakDelegate(const FString & PakFilePath)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509824)

Комментарий исходника

```
Handler for device delegate to prompt us to unload a pak.
```

<a id="sym-1510413"></a>

## FPakPlatformFile::FindPakFilesInDirectory

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2054 · prototype

```
void FPakPlatformFile::FindPakFilesInDirectory(IPlatformFile * LowLevelFile,const TCHAR * Directory,const FString & WildCard,TArray<FString> & OutPakFiles)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509791)

Комментарий исходника

```
Finds all pak files in the given directory.

@param Directory Directory to (recursively) look for pak files in
@param OutPakFiles List of pak files
```

<a id="sym-1510414"></a>

## FPakPlatformFile::FindAllPakFiles

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2061 · prototype

```
void FPakPlatformFile::FindAllPakFiles(IPlatformFile * LowLevelFile,const TArray<FString> & PakFolders,const FString & WildCard,TArray<FString> & OutPakFiles)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509794)

Комментарий исходника

```
Finds all pak files in the known pak folders

@param OutPakFiles List of all found pak files
```

<a id="sym-1510415"></a>

## FPakPlatformFile::IsNonPakFilenameAllowed

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2069 · prototype

```
bool FPakPlatformFile::IsNonPakFilenameAllowed(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509742)

Комментарий исходника

```
When security is enabled, determine if this filename can be looked for in the lower level file system

@param InFilename			Filename to check
@param bAllowDirectories		Consider directories as valid filepaths?
```

<a id="sym-1510416"></a>

## FPakPlatformFile::RegisterEncryptionKey

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2077 · prototype

```
void FPakPlatformFile::RegisterEncryptionKey(const FGuid & InEncryptionKeyGuid,const FAES::FAESKey & InKey)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509825)

Комментарий исходника

```
Registers a new AES key with the given guid. Triggers the mounting of any pak files that we encountered that use that key

@param InEncryptionKeyGuid	Guid for this encryption key
@param InKey					Encryption key
```

<a id="sym-1510417"></a>

## FPakPlatformFile::IsPakFileInstalled

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2085 · prototype

```
bool FPakPlatformFile::IsPakFileInstalled(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509743)

Комментарий исходника

```
Checks with any current chunk installation system if the given pak file is installed

@param InFilename  the pak filename to check
@return whether the pak file is installed
```

<a id="sym-1510418"></a>

## FPakPlatformFile::GetTypeName

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2100 · function

```
const TCHAR * FPakPlatformFile::GetTypeName()
```

Возвращает результат TEXT с аргументами "PakFile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2100–2103

```
2102 Возвращает TEXT("PakFile")
```

<a id="sym-1510419"></a>

## FPakPlatformFile::GetMountStartupPaksWildCard

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2108 · prototype

```
const TCHAR * FPakPlatformFile::GetMountStartupPaksWildCard()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509829)

Комментарий исходника

```
Get the wild card pattern used to identify paks to load on startup
```

<a id="sym-1510420"></a>

## FPakPlatformFile::SetMountStartupPaksWildCard

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2113 · prototype

```
void FPakPlatformFile::SetMountStartupPaksWildCard(const FString & WildCard)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509830)

Комментарий исходника

```
Overrides the wildcard used for searching paks. Call before initialization
```

<a id="sym-1510421"></a>

## FPakPlatformFile::GetPakChunkLocation

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2118 · prototype

```
EChunkLocation::Type FPakPlatformFile::GetPakChunkLocation(int32 InPakchunkIndex) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509831)

Комментарий исходника

```
Determine location information for a given pakchunk index. Will be DoesNotExist if the pak file wasn't detected, NotAvailable if it exists but hasn't been mounted due to a missing encryption key, or LocalFast if it exists and has been mounted
```

<a id="sym-1510422"></a>

## FPakPlatformFile::AnyChunksAvailable

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2123 · prototype

```
bool FPakPlatformFile::AnyChunksAvailable() const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509832)

Комментарий исходника

```
Returns true if any of the mounted or pending pak files are chunks (filenames starting pakchunkN)
```

<a id="sym-1510423"></a>

## FPakPlatformFile::GetMountedPakFilenames

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2128 · function

```
void FPakPlatformFile::GetMountedPakFilenames(TArray<FString> & PakFilenames)
```

AST · строки 2128–2136

```
2130 Объявляет — UE::TScopeLock ScopedLock(PakListCritical);
2131 Вызывает PakFilenames.Empty(PakFiles.Num())
2132 Перебор — for (FPakListEntry& Entry : PakFiles)
2134   Вызывает PakFilenames.Add(Entry.PakFile->GetFilename())
```

<a id="sym-1510424"></a>

## FPakPlatformFile::GetMountedPakFilenames

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2141 · function

```
void FPakPlatformFile::GetMountedPakFilenames(TSet<FString> & PakFilenames)
```

AST · строки 2141–2149

```
2143 Объявляет — UE::TScopeLock ScopedLock(PakListCritical);
2144 Вызывает PakFilenames.Empty(PakFiles.Num())
2145 Перебор — for (FPakListEntry& Entry : PakFiles)
2147   Вызывает PakFilenames.Add(Entry.PakFile->GetFilename())
```

<a id="sym-1510425"></a>

## FPakPlatformFile::GetMountedChunkIds

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2154 · function

```
void FPakPlatformFile::GetMountedChunkIds(TSet<int32> & OutChunkIds)
```

AST · строки 2154–2162

```
2156 Объявляет — UE::TScopeLock ScopedLock(PakListCritical);
2157 Вызывает OutChunkIds.Empty(PakFiles.Num())
2158 Перебор — for (FPakListEntry& Entry : PakFiles)
2160   Вызывает OutChunkIds.Add(Entry.PakFile->PakGetPakchunkIndex())
```

<a id="sym-1510426"></a>

## FPakPlatformFile::CheckIfPakFilesExist

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2167 · prototype

```
bool FPakPlatformFile::CheckIfPakFilesExist(IPlatformFile * LowLevelFile,const TArray<FString> & PakFolders)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509796)

Комментарий исходника

```
Checks if pak files exist in any of the known pak file locations.
```

<a id="sym-1510427"></a>

## FPakPlatformFile::GetPakFolders

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2172 · prototype

```
void FPakPlatformFile::GetPakFolders(const TCHAR * CmdLine,TArray<FString> & OutPakFolders)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509795)

Комментарий исходника

```
Gets all pak file locations.
```

<a id="sym-1510428"></a>

## FPakPlatformFile::GetPakEncryptionKey

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2177 · prototype

```
void FPakPlatformFile::GetPakEncryptionKey(FAES::FAESKey & OutKey,const FGuid & InEncryptionKeyGuid)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509754)

Комментарий исходника

```
Helper function for accessing pak encryption key
```

<a id="sym-1510429"></a>

## FPakPlatformFile::GetPakSignatureFile

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2184 · prototype

```
TSharedPtr<const struct FPakSignatureFile,ESPMode::ThreadSafe> FPakPlatformFile::GetPakSignatureFile(const TCHAR * InFilename)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509751)

Комментарий исходника

```
Load a pak signature file. Validates the contents by comparing a SHA hash of the chunk table against and encrypted version that
is stored within the file. Returns nullptr if the data is missing or fails the signature check. This function also calls
the generic pak signature failure delegates if anything is wrong.
```

<a id="sym-1510430"></a>

## FPakPlatformFile::RemoveCachedPakSignaturesFile

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2189 · prototype

```
void FPakPlatformFile::RemoveCachedPakSignaturesFile(const TCHAR * InFilename)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509753)

Комментарий исходника

```
Remove the intenrally cached pointer to the signature file for the specified pak
```

<a id="sym-1510431"></a>

## FPakPlatformFile::FPakPlatformFile

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2196 · prototype

```
FPakPlatformFile::FPakPlatformFile()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509740)

Комментарий исходника

```
Constructor.

@param InLowerLevel Wrapper platform file.
```

<a id="sym-1510432"></a>

## FPakPlatformFile::~FPakPlatformFile

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2201 · prototype

```
FPakPlatformFile::~FPakPlatformFile()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509741)

Комментарий исходника

```
Destructor.
```

<a id="sym-1510433"></a>

## FPakPlatformFile::ShouldBeUsed

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2203 · prototype

```
bool FPakPlatformFile::ShouldBeUsed(IPlatformFile * Inner,const TCHAR * CmdLine) const
```

[Разбор связанной реализации](symbols-1510.md#sym-1509797)

<a id="sym-1510434"></a>

## FPakPlatformFile::Initialize

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2204 · prototype

```
bool FPakPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CommandLineParam)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509799)

<a id="sym-1510435"></a>

## FPakPlatformFile::InitializeNewAsyncIO

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2205 · prototype

```
void FPakPlatformFile::InitializeNewAsyncIO()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509804)

<a id="sym-1510436"></a>

## FPakPlatformFile::OptimizeMemoryUsageForMountedPaks

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2207 · prototype

```
void FPakPlatformFile::OptimizeMemoryUsageForMountedPaks()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509809)

<a id="sym-1510437"></a>

## FPakPlatformFile::GetLowerLevel

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2209 · function

```
IPlatformFile * FPakPlatformFile::GetLowerLevel()
```

AST · строки 2209–2212

```
2211 Возвращает LowerLevel
```

<a id="sym-1510438"></a>

## FPakPlatformFile::SetLowerLevel

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2213 · function

```
void FPakPlatformFile::SetLowerLevel(IPlatformFile * NewLowerLevel)
```

Выполняет присваивание LowerLevel из NewLowerLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2213–2216

```
2215 Записывает в LowerLevel значение NewLowerLevel
```

<a id="sym-1510439"></a>

## FPakPlatformFile::GetName

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2218 · function

```
const TCHAR * FPakPlatformFile::GetName() const
```

Возвращает результат FPakPlatformFile::GetTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2218–2221

```
2220 Возвращает FPakPlatformFile::GetTypeName()
```

<a id="sym-1510440"></a>

## FPakPlatformFile::Tick

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2223 · prototype

```
void FPakPlatformFile::Tick()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509749)

<a id="sym-1510441"></a>

## FPakPlatformFile::Mount

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2235 · prototype

```
bool FPakPlatformFile::Mount(const TCHAR * InPakFilename,uint32 PakOrder,const TCHAR * InPath=nullptr,bool bLoadIndex=true,FPakListEntry * OutPakListEntry=nullptr)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509810)

Комментарий исходника

```
Mounts a pak file at the specified path.

In most cases, this should not be called directly. Instead use the mounting delegates in FCoreDelegates

@param InPakFilename Pak filename.
@param InPath Path to mount the pak at.
@param OutPakListEntry for internal use
@param OutIoMountStatus Status of the pak or associated iostore mount
```

<a id="sym-1510442"></a>

## FPakPlatformFile::Mount

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2246 · prototype

```
bool FPakPlatformFile::Mount(const FPakMountArgs & MountArgs,FIoStatus * OutIoMountStatus=nullptr,FPakListEntry * OutPakListEntry=nullptr)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509811)

Комментарий исходника

```
Mounts a pak file at the specified path.

In most cases, this should not be called directly. Instead use the mounting delegates in FCoreDelegates

@param MountArgs mount arguments
@param OutIoMountStatus Status of the pak or associated iostore mount
@param OutPakListEntry for internal use
```

<a id="sym-1510443"></a>

## FPakPlatformFile::Unmount

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2248 · prototype

```
bool FPakPlatformFile::Unmount(const TCHAR * InPakFilename)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509812)

<a id="sym-1510444"></a>

## FPakPlatformFile::MountAllPakFiles

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2250 · prototype

```
int32 FPakPlatformFile::MountAllPakFiles(const TArray<FString> & PakFolders)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509816)

<a id="sym-1510445"></a>

## FPakPlatformFile::MountAllPakFiles

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2251 · prototype

```
int32 FPakPlatformFile::MountAllPakFiles(const TArray<FString> & PakFolders,const FString & WildCard)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509817)

<a id="sym-1510446"></a>

## FPakPlatformFile::ReloadPakReaders

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2256 · prototype

```
bool FPakPlatformFile::ReloadPakReaders()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509813)

Комментарий исходника

```
Re-creates all the pak readers
```

<a id="sym-1510447"></a>

## FPakPlatformFile::MakeUniquePakFilesForTheseFiles

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2261 · prototype

```
void FPakPlatformFile::MakeUniquePakFilesForTheseFiles(const TArray<TArray<FString>> & InFiles)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509835)

Комментарий исходника

```
Make unique in memory pak files from a list of named files
```

<a id="sym-1510448"></a>

## FPakPlatformFile::FindFileInPakFiles

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2271 · prototype

```
bool FPakPlatformFile::FindFileInPakFiles(TArray<FPakListEntry> & Paks,const TCHAR * Filename,TRefCountPtr<FPakFile> * OutPakFile,FPakEntry * OutEntry=nullptr)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509784)

Комментарий исходника

```
Finds a file in the specified pak files.

@param Paks Pak files to find the file in.
@param Filename File to find in pak files.
@param OutPakFile Optional pointer to a pak file where the filename was found.
@return true if the file was found, false otherwise.
```

<a id="sym-1510449"></a>

## FPakPlatformFile::FindFileInPakFiles

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2281 · prototype

```
bool FPakPlatformFile::FindFileInPakFiles(const TCHAR * Filename,TRefCountPtr<FPakFile> * OutPakFile=nullptr,FPakEntry * OutEntry=nullptr)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509786)

Комментарий исходника

```
Finds a file in all available pak files.

@param Filename File to find in pak files.
@param OutPakFile Optional pointer to a pak file where the filename was found.
@return true if the file was found, false otherwise.
```

<a id="sym-1510450"></a>

## FPakPlatformFile::FileExists

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2285 · function

```
bool FPakPlatformFile::FileExists(const TCHAR * Filename)
```

AST · строки 2285–2299

```
2288 Если (FindFileInPakFiles(Filename))
2290   Возвращает true
2293 Объявляет — bool Result = false;
2294 Если (IsNonPakFilenameAllowed(Filename))
2296   Записывает в Result значение LowerLevel->FileExists(Filename)
2298 Возвращает Result
```

<a id="sym-1510451"></a>

## FPakPlatformFile::FileSize

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2301 · function

```
int64 FPakPlatformFile::FileSize(const TCHAR * Filename)
```

AST · строки 2301–2316

```
2304 Объявляет — FPakEntry FileEntry;
2305 Если (FindFileInPakFiles(Filename, nullptr, &FileEntry))
2307   Возвращает FileEntry.CompressionMethodIndex != 0 ? FileEntry.UncompressedSize : FileEntry.Size
2310 Объявляет — int64 Result = INDEX_NONE;
2311 Если (IsNonPakFilenameAllowed(Filename))
2313   Записывает в Result значение LowerLevel->FileSize(Filename)
2315 Возвращает Result
```

<a id="sym-1510452"></a>

## FPakPlatformFile::DeleteFile

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2318 · function

```
bool FPakPlatformFile::DeleteFile(const TCHAR * Filename)
```

AST · строки 2318–2332

```
2321 Если (FindFileInPakFiles(Filename))
2323   Возвращает false
2326 Объявляет — bool Result = false;
2327 Если (IsNonPakFilenameAllowed(Filename))
2329   Записывает в Result значение LowerLevel->DeleteFile(Filename)
2331 Возвращает Result
```

<a id="sym-1510453"></a>

## FPakPlatformFile::IsReadOnly

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2334 · function

```
bool FPakPlatformFile::IsReadOnly(const TCHAR * Filename)
```

AST · строки 2334–2348

```
2337 Если (FindFileInPakFiles(Filename))
2339   Возвращает true
2342 Объявляет — bool Result = false;
2343 Если (IsNonPakFilenameAllowed(Filename))
2345   Записывает в Result значение LowerLevel->IsReadOnly(Filename)
2347 Возвращает Result
```

<a id="sym-1510454"></a>

## FPakPlatformFile::MoveFile

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2350 · function

```
bool FPakPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

AST · строки 2350–2364

```
2353 Если (FindFileInPakFiles(From))
2355   Возвращает false
2358 Объявляет — bool Result = false;
2359 Если (IsNonPakFilenameAllowed(From))
2361   Записывает в Result значение LowerLevel->MoveFile(To, From)
2363 Возвращает Result
```

<a id="sym-1510455"></a>

## FPakPlatformFile::SetReadOnly

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2366 · function

```
bool FPakPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

AST · строки 2366–2381

```
2369 Если (FindFileInPakFiles(Filename))
2372   Возвращает bNewReadOnlyValue
2375 Объявляет — bool Result = bNewReadOnlyValue;
2376 Если (IsNonPakFilenameAllowed(Filename))
2378   Записывает в Result значение LowerLevel->SetReadOnly(Filename, bNewReadOnlyValue)
2380 Возвращает Result
```

<a id="sym-1510456"></a>

## FPakPlatformFile::GetTimeStamp

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2383 · function

```
FDateTime FPakPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

AST · строки 2383–2400

```
2386 Объявляет — TRefCountPtr<FPakFile> PakFile = NULL;
2387 Если (FindFileInPakFiles(Filename, &PakFile))
2389   Возвращает PakFile->GetTimestamp()
2392 Объявляет — FDateTime Result = FDateTime::MinValue();
2393 Если (IsNonPakFilenameAllowed(Filename))
2395   Объявляет — double StartTime = (UE_LOG_ACTIVE(LogPakFile, Verbose)) ? FPlatformTime::Seconds() : 0.0;
2396   Записывает в Result значение LowerLevel->GetTimeStamp(Filename)
2397   Вызывает UE_LOGF(LogPakFile, Verbose, "GetTimeStamp on disk (!!) for %ls took %6.2fms.", Filename, float(FPlatformTime::Seconds() - StartTime) * 1000.0f)
2399 Возвращает Result
```

<a id="sym-1510457"></a>

## FPakPlatformFile::GetTimeStampPair

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2402 · function

```
void FPakPlatformFile::GetTimeStampPair(const TCHAR * FilenameA,const TCHAR * FilenameB,FDateTime & OutTimeStampA,FDateTime & OutTimeStampB)
```

AST · строки 2402–2429

```
2404 Объявляет — TRefCountPtr<FPakFile> PakFileA;
2405 Объявляет — TRefCountPtr<FPakFile> PakFileB;
2406 Вызывает FindFileInPakFiles(FilenameA, &PakFileA)
2407 Вызывает FindFileInPakFiles(FilenameB, &PakFileB)
2411 Если (PakFileA != nullptr || PakFileB != nullptr)
2413   Записывает в OutTimeStampA значение PakFileA != nullptr ? PakFileA->GetTimestamp() : FDateTime::MinValue()
2414   Записывает в OutTimeStampB значение PakFileB != nullptr ? PakFileB->GetTimestamp() : FDateTime::MinValue()
2416 Иначе
2419   Если (IsNonPakFilenameAllowed(FilenameA) && IsNonPakFilenameAllowed(FilenameB))
2421     Вызывает LowerLevel->GetTimeStampPair(FilenameA, FilenameB, OutTimeStampA, OutTimeStampB)
2423   Иначе
2425     Записывает в OutTimeStampA значение FDateTime::MinValue()
2426     Записывает в OutTimeStampB значение FDateTime::MinValue()
```

<a id="sym-1510458"></a>

## FPakPlatformFile::SetTimeStamp

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2431 · function

```
void FPakPlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

AST · строки 2431–2441

```
2434 Если (!FindFileInPakFiles(Filename))
2436   Если (IsNonPakFilenameAllowed(Filename))
2438     Вызывает LowerLevel->SetTimeStamp(Filename, DateTime)
```

<a id="sym-1510459"></a>

## FPakPlatformFile::GetAccessTimeStamp

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2443 · function

```
FDateTime FPakPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

AST · строки 2443–2458

```
2446 Объявляет — TRefCountPtr<FPakFile> PakFile;
2447 Если (FindFileInPakFiles(Filename, &PakFile))
2449   Возвращает PakFile->GetTimestamp()
2452 Объявляет — FDateTime Result = false;
2453 Если (IsNonPakFilenameAllowed(Filename))
2455   Записывает в Result значение LowerLevel->GetAccessTimeStamp(Filename)
2457 Возвращает Result
```

<a id="sym-1510460"></a>

## FPakPlatformFile::GetFilenameOnDisk

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2460 · function

```
FString FPakPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

AST · строки 2460–2506

```
2462 Объявляет — FPakEntry FileEntry;
2463 Объявляет — TRefCountPtr<FPakFile> PakFile;
2464 Если (FindFileInPakFiles(Filename, &PakFile, &FileEntry))
2466   Объявляет — const FString Path(FPaths::GetPath(Filename));
2467   Объявляет — FPakFile::FScopedPakDirectoryIndexAccess ScopeAccess(*PakFile);
2469   Объявляет — const FPakDirectory* PakDirectory = PakFile->FindPrunedDirectory(*Path);
2470   Если (PakDirectory != nullptr)
2472     Цикл — for (FPakDirectory::TConstIterator FileIt(*PakDirectory); FileIt; ++FileIt)
2474       Объявляет — FPakEntry PakEntry;
2475       Если (PakFile->GetPakEntry(FileIt.Value(), &PakEntry) != FPakFile::EFindResult::NotFound && PakEntry.Offset == FileEntry.Offset)
2477         Объявляет — const FUtf8String& RealFilename = FileIt.Key();
2478         Возвращает Path / FString(RealFilename)
2483   Ветка препроцессора — #if ENABLE_PAKFILE_RUNTIME_PRUNING_VALIDATE
2485     Если (PakFile->ShouldValidatePrunedDirectory())
2487       Объявляет — TSet<FString> FullFoundFiles;
2488       Объявляет — TSet<FString> PrunedFoundFiles;
2489       Вызывает FullFoundFiles.Add(Filename)
2490       Вызывает PakFile->ValidateDirectorySearch(FullFoundFiles, PrunedFoundFiles, Filename)
2494   Возвращает Filename
2498 Если (IsNonPakFilenameAllowed(Filename))
2500   Возвращает LowerLevel->GetFilenameOnDisk(Filename)
2502 Иначе
2504   Возвращает Filename
```

<a id="sym-1510461"></a>

## FPakPlatformFile::IsSymlink

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2508 · function

```
ESymlinkResult FPakPlatformFile::IsSymlink(const TCHAR * Filename)
```

Возвращает результат LowerLevel->IsSymlink с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2508–2511

```
2510 Возвращает LowerLevel->IsSymlink(Filename)
```

<a id="sym-1510462"></a>

## FPakPlatformFile::OpenRead

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2513 · prototype

```
IFileHandle * FPakPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509827)

<a id="sym-1510463"></a>

## FPakPlatformFile::OpenWrite

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2514 · prototype

```
IFileHandle * FPakPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend=false,bool bAllowRead=false)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509828)

<a id="sym-1510464"></a>

## FPakPlatformFile::DirectoryExists

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2517 · prototype

```
bool FPakPlatformFile::DirectoryExists(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509787)

<a id="sym-1510465"></a>

## FPakPlatformFile::CreateDirectory

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2518 · prototype

```
bool FPakPlatformFile::CreateDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509788)

<a id="sym-1510466"></a>

## FPakPlatformFile::DeleteDirectory

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2519 · prototype

```
bool FPakPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509789)

<a id="sym-1510467"></a>

## FPakPlatformFile::GetStatData

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2520 · prototype

```
FFileStatData FPakPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509790)

<a id="sym-1510468"></a>

## FPakPlatformFile::IterateDirectory

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2521 · prototype

```
bool FPakPlatformFile::IterateDirectory(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509768)

<a id="sym-1510469"></a>

## FPakPlatformFile::IterateDirectoryRecursively

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2523 · prototype

```
bool FPakPlatformFile::IterateDirectoryRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509772)

<a id="sym-1510470"></a>

## FPakPlatformFile::IterateDirectoryStat

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2525 · prototype

```
bool FPakPlatformFile::IterateDirectoryStat(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509755)

<a id="sym-1510471"></a>

## FPakPlatformFile::IterateDirectoryStatRecursively

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2527 · prototype

```
bool FPakPlatformFile::IterateDirectoryStatRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509757)

<a id="sym-1510472"></a>

## FPakPlatformFile::FindFiles

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2529 · prototype

```
void FPakPlatformFile::FindFiles(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509758)

<a id="sym-1510473"></a>

## FPakPlatformFile::FindFilesRecursively

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2531 · prototype

```
void FPakPlatformFile::FindFilesRecursively(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509759)

<a id="sym-1510474"></a>

## FPakPlatformFile::DeleteDirectoryRecursively

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2533 · prototype

```
bool FPakPlatformFile::DeleteDirectoryRecursively(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509762)

<a id="sym-1510475"></a>

## FPakPlatformFile::CreateDirectoryTree

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2534 · prototype

```
bool FPakPlatformFile::CreateDirectoryTree(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509763)

<a id="sym-1510476"></a>

## FPakPlatformFile::CopyFile

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2536 · prototype

```
bool FPakPlatformFile::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags=EPlatformFileRead::None,EPlatformFileWrite WriteFlags=EPlatformFileWrite::None)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509834)

<a id="sym-1510477"></a>

## FPakPlatformFile::OpenAsyncRead

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2538 · prototype

```
IAsyncReadFileHandle * FPakPlatformFile::OpenAsyncRead(const TCHAR * Filename,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509747)

<a id="sym-1510478"></a>

## FPakPlatformFile::SetAsyncMinimumPriority

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2539 · prototype

```
void FPakPlatformFile::SetAsyncMinimumPriority(EAsyncIOPriorityAndFlags Priority)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509748)

<a id="sym-1510479"></a>

## FPakPlatformFile::OpenMappedEx

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2541 · prototype

```
FOpenMappedResult FPakPlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions=EOpenReadFlags::None,int64 MaximumSize=0)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509745)

<a id="sym-1510480"></a>

## FPakPlatformFile::OpenMappedEx2

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2542 · prototype

```
FOpenMappedResult FPakPlatformFile::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions=EOpenMappedFlags::None,int64 MaximumSize=0)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509746)

<a id="sym-1510481"></a>

## FPakPlatformFile::ConvertToPakRelativePath

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2554 · function

```
FString FPakPlatformFile::ConvertToPakRelativePath(const TCHAR * Filename,const FPakFile * Pak)
```

AST · строки 2554–2558

```
2556 Объявляет — FString RelativeFilename(Filename);
2557 Возвращает RelativeFilename.Mid(Pak->GetMountPoint().Len())
```

<a id="sym-1510482"></a>

## FPakPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2560 · function

```
FString FPakPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

AST · строки 2560–2572

```
2563 Объявляет — TRefCountPtr<FPakFile> Pak;
2564 Если (FindFileInPakFiles(Filename, &Pak))
2566   Возвращает FString::Printf(TEXT("Pak: %s/%s"), *Pak->GetFilename(), *ConvertToPakRelativePath(Filename, Pak))
2568 Иначе
2570   Возвращает LowerLevel->ConvertToAbsolutePathForExternalAppForRead(Filename)
```

<a id="sym-1510483"></a>

## FPakPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2574 · function

```
FString FPakPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

AST · строки 2574–2586

```
2577 Объявляет — TRefCountPtr<FPakFile> Pak;
2578 Если (FindFileInPakFiles(Filename, &Pak))
2580   Возвращает FString::Printf(TEXT("Pak: %s/%s"), *Pak->GetFilename(), *ConvertToPakRelativePath(Filename, Pak))
2582 Иначе
2584   Возвращает LowerLevel->ConvertToAbsolutePathForExternalAppForWrite(Filename)
```

<a id="sym-1510484"></a>

## FPakPlatformFile::RefreshPakChunkIndicies

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2593 · prototype

```
void FPakPlatformFile::RefreshPakChunkIndicies()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509773)

Комментарий исходника

```
Requests that all the known paks re-evaluate and set their PakchunkIndex value.
Used to allow the AssetManager inform the pak file system about potential name pak chunk overrides.
```

<a id="sym-1510485"></a>

## FPakPlatformFile::GetFilenameSecurityDelegate

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2596 · prototype

```
FFilenameSecurityDelegate & FPakPlatformFile::GetFilenameSecurityDelegate()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509774)

Комментарий исходника

```
Access static delegate for loose file security
```

<a id="sym-1510486"></a>

## FPakPlatformFile::GetPakCustomEncryptionDelegate

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2599 · prototype

```
FPakCustomEncryptionDelegate & FPakPlatformFile::GetPakCustomEncryptionDelegate()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509775)

Комментарий исходника

```
Access static delegate for custom encryption
```

<a id="sym-1510487"></a>

## FPakPlatformFile::FPakSigningFailureHandlerData::GetLock

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2604 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FCriticalSection & FPakPlatformFile::FPakSigningFailureHandlerData::GetLock()
```

Границы Ctags · строки 2604–2604

```
2604 Возвращает Lock
```

<a id="sym-1510488"></a>

## FPakPlatformFile::FPakSigningFailureHandlerData::GetPakChunkSignatureCheckFailedDelegate

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2605 · function

```
FPakChunkSignatureCheckFailedHandler & FPakPlatformFile::FPakSigningFailureHandlerData::GetPakChunkSignatureCheckFailedDelegate()
```

Границы Ctags · строки 2605–2605

```
2605 Возвращает ChunkSignatureCheckFailedDelegate
```

<a id="sym-1510489"></a>

## FPakPlatformFile::FPakSigningFailureHandlerData::GetPrincipalSignatureTableCheckFailedDelegate

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2606 · function

```
FPakPrincipalSignatureTableCheckFailureHandler & FPakPlatformFile::FPakSigningFailureHandlerData::GetPrincipalSignatureTableCheckFailedDelegate()
```

Границы Ctags · строки 2606–2606

```
2606 Возвращает MasterSignatureTableCheckFailedDelegate
```

<a id="sym-1510490"></a>

## FPakPlatformFile::GetPakSigningFailureHandlerData

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2620 · prototype

```
FPakSigningFailureHandlerData & FPakPlatformFile::GetPakSigningFailureHandlerData()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509776)

Комментарий исходника

```
Access static delegate for handling a Pak signature check failure
```

<a id="sym-1510491"></a>

## FPakPlatformFile::BroadcastPakChunkSignatureCheckFailure

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2623 · prototype

```
void FPakPlatformFile::BroadcastPakChunkSignatureCheckFailure(const FPakChunkSignatureCheckFailedData & InData)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509777)

Комментарий исходника

```
Broadcast a signature check failure through any registered delegates in a thread safe way
```

<a id="sym-1510492"></a>

## FPakPlatformFile::BroadcastPakPrincipalSignatureTableCheckFailure

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2626 · prototype

```
void FPakPlatformFile::BroadcastPakPrincipalSignatureTableCheckFailure(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509778)

Комментарий исходника

```
Broadcast a principal signature table failure through any registered delegates in a thread safe way
```

<a id="sym-1510493"></a>

## FPakPlatformFile::BroadcastPakMasterSignatureTableCheckFailure

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2629 · prototype

```
void FPakPlatformFile::BroadcastPakMasterSignatureTableCheckFailure(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509779)

<a id="sym-1510494"></a>

## FPakPlatformFile::GetPakSetIndexSettingsDelegate

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2632 · prototype

```
FPakSetIndexSettings & FPakPlatformFile::GetPakSetIndexSettingsDelegate()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509780)

Комментарий исходника

```
Access static delegate for setting PakIndex settings.
```

<a id="sym-1510495"></a>

## FPakPlatformFile::GetPrunedFilenamesInChunk

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2635 · prototype

```
void FPakPlatformFile::GetPrunedFilenamesInChunk(const FString & InPakFilename,const TArray<int32> & InChunkIDs,TArray<FString> & OutFileList)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509781)

Комментарий исходника

```
Get a list of RelativePathFromMount for every file in the given Pak that lives in any of the given chunks.  Only searches the Pruned DirectoryIndex
```

<a id="sym-1510496"></a>

## FPakPlatformFile::GetPrunedFilenamesInPakFile

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2638 · prototype

```
void FPakPlatformFile::GetPrunedFilenamesInPakFile(const FString & InPakFilename,TArray<FString> & OutFileList)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509764)

Комментарий исходника

```
Gets a list of FullPaths (includes Mount directory) for every File in the given Pak's Pruned DirectoryIndex
```

<a id="sym-1510497"></a>

## FPakPlatformFile::GetFilenamesFromIostoreContainer

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2641 · prototype

```
void FPakPlatformFile::GetFilenamesFromIostoreContainer(const FString & InContainerName,TArray<FString> & OutFileList)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509765)

Комментарий исходника

```
Returns the RelativePathFromMount Filename for every file found in the given Iostore Container
```

<a id="sym-1510498"></a>

## FPakPlatformFile::GetFilenamesFromIostoreByBlockIndex

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2644 · prototype

```
void FPakPlatformFile::GetFilenamesFromIostoreByBlockIndex(const FString & InContainerName,const TArray<int32> & InBlockIndex,TArray<FString> & OutFileList)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509782)

Комментарий исходника

```
Returns the RelativePathFromMount Filename for every Filename found in the Iostore Container that relates to the provided block indexes
```

<a id="sym-1510499"></a>

## FPakPlatformFile::ForeachPackageInIostoreWhile

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2647 · prototype

```
void FPakPlatformFile::ForeachPackageInIostoreWhile(TFunctionRef<bool (FName)> Predicate)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509766)

Комментарий исходника

```
Iterates Iostore Container while Predicate returns true
```

<a id="sym-1510500"></a>

## FPakPlatformFile::ReleaseOldReaders

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2649 · prototype

```
void FPakPlatformFile::ReleaseOldReaders()
```

[Разбор связанной реализации](symbols-1510.md#sym-1509808)

<a id="sym-1510501"></a>

## FPakPlatformFile::HandlePakListCommand

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2653 · prototype

```
void FPakPlatformFile::HandlePakListCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509736)

<a id="sym-1510502"></a>

## FPakPlatformFile::HandleMountCommand

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2654 · prototype

```
void FPakPlatformFile::HandleMountCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509734)

<a id="sym-1510503"></a>

## FPakPlatformFile::HandleUnmountCommand

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2655 · prototype

```
void FPakPlatformFile::HandleUnmountCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509735)

<a id="sym-1510504"></a>

## FPakPlatformFile::HandlePakCorruptCommand

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2656 · prototype

```
void FPakPlatformFile::HandlePakCorruptCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509737)

<a id="sym-1510505"></a>

## FPakPlatformFile::HandleReloadPakReadersCommand

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2657 · prototype

```
void FPakPlatformFile::HandleReloadPakReadersCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509738)

<a id="sym-1510506"></a>

## FPakPlatformFile::TrackPak

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2663 · prototype

```
void FPakPlatformFile::TrackPak(const TCHAR * Filename,const FPakEntry * PakEntry)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509750)

<a id="sym-1510507"></a>

## FPakPlatformFile::GetPakMap

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2664 · function

```
TMap<FString,int32> & FPakPlatformFile::GetPakMap()
```

Границы Ctags · строки 2664–2664

```
2664 Возвращает GPakSizeMap
```

<a id="sym-1510508"></a>

## FPakPlatformFile::IterateDirectoryInternal

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2672 · prototype

```
bool FPakPlatformFile::IterateDirectoryInternal(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor,bool bRecursive)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509769)

<a id="sym-1510509"></a>

## FPakPlatformFile::IterateDirectoryInPakFiles

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2673 · prototype

```
bool FPakPlatformFile::IterateDirectoryInPakFiles(const TCHAR * Directory,UE::PakFile::Private::FPakFileDirectoryVisitorBase & Visitor,bool bRecursive,TSet<FString> & FilesVisitedInPak)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509770)

<a id="sym-1510510"></a>

## FPakPlatformFile::IterateDirectoryStatInternal

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2676 · prototype

```
bool FPakPlatformFile::IterateDirectoryStatInternal(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor,bool bRecursive)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509756)

<a id="sym-1510511"></a>

## FPakPlatformFile::FindFilesInternal

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2678 · prototype

```
void FPakPlatformFile::FindFilesInternal(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension,bool bRecursive)
```

[Разбор связанной реализации](symbols-1510.md#sym-1509760)

<a id="sym-1510512"></a>

## FPakSignatureFile::SetChunkHashesAndSign

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2717 · function

```
void FPakSignatureFile::SetChunkHashesAndSign(const TArray<TPakChunkHash> & InChunkHashes,const TArrayView<uint8> & InSignatureData,const FRSAKeyHandle InKey)
```

AST · строки 2717–2727

```
2719 Записывает в ChunkHashes значение InChunkHashes
2720 Записывает в SignatureData значение InSignatureData
2721 Записывает в DecryptedHash значение ComputeCurrentPrincipalHash()
2723 Объявляет — TArray<uint8> NewSignatureData;
2724 Вызывает NewSignatureData.Append(SignatureData)
2725 Вызывает NewSignatureData.Append(DecryptedHash.Hash, UE_ARRAY_COUNT(FSHAHash::Hash))
2726 Вызывает FRSA::EncryptPrivate(NewSignatureData, EncryptedHash, InKey)
```

<a id="sym-1510513"></a>

## FPakSignatureFile::Serialize

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2732 · function

```
void FPakSignatureFile::Serialize(FArchive & Ar)
```

AST · строки 2732–2748

```
2734 Объявляет — uint32 FileMagic = Magic;
2735 Операция — Ar << FileMagic
2737 Если (Ar.IsLoading() && FileMagic != Magic)
2739   Записывает в Version значение EVersion::Invalid
2740   Вызывает EncryptedHash.Empty()
2741   Вызывает ChunkHashes.Empty()
2742   Завершает вызов без значения
2745 Операция — Ar << Version
2746 Операция — Ar << EncryptedHash
2747 Операция — Ar << ChunkHashes
```

<a id="sym-1510514"></a>

## FPakSignatureFile::DecryptSignatureAndValidate

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2753 · function

```
bool FPakSignatureFile::DecryptSignatureAndValidate(const FRSAKeyHandle InKey,const FString & InFilename)
```

AST · строки 2753–2785

```
2755 Если (Version == EVersion::Invalid)
2757   Вызывает UE_LOGF(LogPakFile, Warning, "Pak signature file for '%ls' was invalid", *InFilename)
2759 Иначе
2761   Объявляет — int32 BytesDecrypted = FRSA::DecryptPublic(EncryptedHash, SignatureData, InKey);
2762   Если (BytesDecrypted > (int32)UE_ARRAY_COUNT(FSHAHash::Hash))
2764     Вызывает FMemory::Memcpy(DecryptedHash.Hash, SignatureData.GetData() + SignatureData.Num() - UE_ARRAY_COUNT(FSHAHash::Hash), UE_ARRAY_COUNT(FSHAHash::Hash))
2765     Вызывает SignatureData.SetNum(SignatureData.Num() - UE_ARRAY_COUNT(FSHAHash::Hash))
2766     Объявляет — FSHAHash CurrentHash = ComputeCurrentPrincipalHash();
2767     Если (DecryptedHash == CurrentHash)
2769       Возвращает true
2771     Иначе
2773       Вызывает UE_LOGF(LogPakFile, Warning, "Pak signature table validation failed for '%ls'! Expected %ls, Received %ls", *InFilename, *DecryptedHash.ToString(), *CurrentHash.ToString())
2776   Иначе
2778     Объявляет — FString EncryptedHashString = BytesToHex(EncryptedHash.GetData(), EncryptedHash.Num());
2779     Вызывает UE_LOGF(LogPakFile, Warning, "Pak signature table validation failed for '%ls'! Failed to decrypt signature. Signature EncryptedHash: (Bytes=%d, Data=%ls)", *InFilename, EncryptedHash.Num(), *EncryptedHashString)
2783 Вызывает FPakPlatformFile::BroadcastPakPrincipalSignatureTableCheckFailure(InFilename)
2784 Возвращает false
```

<a id="sym-1510515"></a>

## FPakSignatureFile::ComputeCurrentPrincipalHash

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2790 · function

```
FSHAHash FPakSignatureFile::ComputeCurrentPrincipalHash() const
```

AST · строки 2790–2795

```
2792 Объявляет — FSHAHash CurrentHash;
2793 Вызывает FSHA1::HashBuffer(ChunkHashes.GetData(), ChunkHashes.Num() * sizeof(TPakChunkHash), CurrentHash.Hash)
2794 Возвращает CurrentHash
```

<a id="sym-1510516"></a>

## FPakSignatureFile::ComputeCurrentMasterHash

Source/Runtime/PakFile/Public/IPlatformFilePak.h, строка 2798 · function

```
FSHAHash FPakSignatureFile::ComputeCurrentMasterHash() const
```

Возвращает результат ComputeCurrentPrincipalHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2798–2801

```
2800 Возвращает ComputeCurrentPrincipalHash()
```

<a id="sym-1510517"></a>

## FPerfCounters::FPerfCounters

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 32 · function

```
FPerfCounters::FPerfCounters(const FString & InUniqueInstanceId)
```

AST · строки 32–38

```
33 Инициализирует — : UniqueInstanceId(InUniqueInstanceId) , InternalCountersUpdateInterval(60) , ZeroLoadThread(nullptr) , ZeroLoadRunnable(nullptr)
37 Пустое тело функции.
```

<a id="sym-1510518"></a>

## FPerfCounters::~FPerfCounters

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 40 · function

```
FPerfCounters::~FPerfCounters()
```

AST · строки 40–47

```
42 Если (HttpRouter)
44   Вызывает HttpRouter->UnbindRoute(StatsRouteHandle)
45   Вызывает HttpRouter->UnbindRoute(ExecRouteHandle)
```

<a id="sym-1510519"></a>

## FPerfCounters::Initialize

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 49 · function

```
bool FPerfCounters::Initialize()
```

AST · строки 49–97

```
51 Объявляет — float ConfigInternalCountersUpdateInterval = 60.0;
52 Если (GConfig->GetFloat(TEXT("PerfCounters"), TEXT("InternalCountersUpdateInterval"), ConfigInternalCountersUpdateInterval, GEngineIni))
54   Записывает в InternalCountersUpdateInterval значение ConfigInternalCountersUpdateInterval
56 Записывает в LastTimeInternalCountersUpdated значение static_cast<float>(FPlatformTime::Seconds()) - InternalCountersUpdateInterval * FMath::FRand()
59 Объявляет — const int32 StatsPort = IPerfCountersModule::GetHTTPStatsPort();
60 Если (StatsPort < 0)
62   Вызывает UE_LOGF(LogPerfCounters, Log, "FPerfCounters JSON socket disabled.")
63   Возвращает true
67 Записывает в HttpRouter значение FHttpServerModule::Get().GetHttpRouter(StatsPort, /* bFailOnBindFailure = */ true)
68 Если (!HttpRouter)
70   Вызывает UE_LOGF(LogPerfCounters, Error, "FPerfCounters unable to bind to specified statsPort [%d]", StatsPort)
72   Возвращает false
76 Объявляет — TWeakPtr<FPerfCounters> WeakThisPtr(AsShared());
77 Записывает в StatsRouteHandle значение HttpRouter->BindRoute(FHttpPath("/stats"), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateSP(this, &FPerfCounters::ProcessStatsRequest))
79 Если (!StatsRouteHandle.IsValid())
81   Вызывает UE_LOGF(LogPerfCounters, Error, "FPerfCounters unable bind route: /stats")
83   Возвращает false
87 Записывает в ExecRouteHandle значение HttpRouter->BindRoute(FHttpPath("/exec"), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateSP(this, &FPerfCounters::ProcessExecRequest))
89 Если (!ExecRouteHandle.IsValid())
91   Вызывает UE_LOGF(LogPerfCounters, Error, "FPerfCounters unable bind route: /exec")
93   Возвращает false
96 Возвращает true
```

<a id="sym-1510520"></a>

## FPerfCounters::GetAllCountersAsJson

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 99 · function

```
FString FPerfCounters::GetAllCountersAsJson()
```

AST · строки 99–136

```
101 Объявляет — FString JsonStr;
102 Объявляет — TSharedRef< TJsonWriter<> > Json = TJsonWriterFactory<>::Create(&JsonStr);
103 Вызывает Json->WriteObjectStart()
104 Перебор — for (const auto& It : PerfCounterMap)
106   Объявляет — const FJsonVariant& JsonValue = It.Value;
107   Выбор ветви — switch (JsonValue.Format)
109     Ветка FJsonVariant::String
110       Вызывает Json->WriteValue(It.Key, JsonValue.StringValue)
111       Выходит из ближайшего цикла или switch — break;
112     Ветка FJsonVariant::Number
113       Вызывает Json->WriteValue(It.Key, JsonValue.NumberValue)
114       Выходит из ближайшего цикла или switch — break;
115     Ветка FJsonVariant::Callback
116       Если (JsonValue.CallbackValue.IsBound())
118         Вызывает Json->WriteIdentifierPrefix(It.Key)
119         Вызывает JsonValue.CallbackValue.Execute(Json)
121       Иначе
124         Вызывает Json->WriteNull(It.Key)
126       Выходит из ближайшего цикла или switch — break;
127     Ветка FJsonVariant::Null
128     Ветка default
130       Выходит из ближайшего цикла или switch — break;
133 Вызывает Json->WriteObjectEnd()
134 Вызывает Json->Close()
135 Возвращает JsonStr
```

<a id="sym-1510521"></a>

## FPerfCounters::ResetStatsForNextPeriod

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 138 · function

```
void FPerfCounters::ResetStatsForNextPeriod()
```

AST · строки 138–149

```
140 Вызывает UE_LOGF(LogPerfCounters, Verbose, "Clearing perf counters.")
141 Цикл — for (TMap<FString, FJsonVariant>::TIterator It(PerfCounterMap); It; ++It)
143   Если (It.Value().Flags & IPerfCounters::Flags::Transient)
145     Вызывает UE_LOGF(LogPerfCounters, Verbose, "  Removed '%ls'", *It.Key())
146     Вызывает It.RemoveCurrent()
```

<a id="sym-1510522"></a>

## FPerfCounters::Tick

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 151 · function

```
bool FPerfCounters::Tick(float DeltaTime)
```

AST · строки 151–164

```
153 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPerfCounters_Tick)
155 Если (LIKELY(ZeroLoadThread != nullptr))
157   Вызывает TickZeroLoad(DeltaTime)
160 Вызывает TickSystemCounters(DeltaTime)
163 Возвращает true
```

<a id="sym-1510523"></a>

## FPerfCounters::TickZeroLoad

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 166 · function

```
void FPerfCounters::TickZeroLoad(float DeltaTime)
```

AST · строки 166–178

```
168 Вызывает checkf(ZeroLoadThread != nullptr, TEXT("FPerfCounters::TickZeroThread() called without a valid socket!"))
170 Объявляет — TArray<FString> LogMessages;
171 Если (LIKELY(ZeroLoadThread->GetHitchMessages(LogMessages)))
173   Перебор — for (const FString& LogMessage : LogMessages)
175     Вызывает UE_LOGF(LogPerfCounters, Warning, "%ls", *LogMessage)
```

<a id="sym-1510524"></a>

## FPerfCounters::TickSystemCounters

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 181 · function

```
void FPerfCounters::TickSystemCounters(float DeltaTime)
```

AST · строки 181–208

```
184 Объявляет — float CurrentTime = static_cast<float>(FPlatformTime::Seconds());
185 Если (CurrentTime - LastTimeInternalCountersUpdated > InternalCountersUpdateInterval)
188   Объявляет — FCPUTime CPUStats = FPlatformTime::GetCPUTime();
189   Вызывает Set(TEXT("ProcessCPUUsageRelativeToCore"), CPUStats.CPUTimePctRelative)
192   Объявляет — FPlatformMemoryStats Stats = PlatformMemoryHelpers::GetFrameMemoryStats();
193   Вызывает Set(TEXT("AvailablePhysicalMemoryMB"), static_cast<uint64>(Stats.AvailablePhysical / (1024 * 1024)))
194   Вызывает Set(TEXT("AvailableVirtualMemoryMB"), static_cast<uint64>(Stats.AvailableVirtual / (1024 * 1024)))
195   Вызывает Set(TEXT("ProcessPhysicalMemoryMB"), static_cast<uint64>(Stats.UsedPhysical/ (1024 * 1024)))
196   Вызывает Set(TEXT("ProcessVirtualMemoryMB"), static_cast<uint64>(Stats.UsedVirtual / (1024 * 1024)))
199   Объявляет — const FString LogFilename = FPlatformOutputDevices::GetAbsoluteLogFilename();
200   Объявляет — uint64 TotalBytesOnLogDrive = 0, FreeBytesOnLogDrive = 0;
201   Если (FPlatformMisc::GetDiskTotalAndFreeSpace(LogFilename, TotalBytesOnLogDrive, FreeBytesOnLogDrive))
203     Вызывает Set(TEXT("FreeSpaceOnLogFileDiskInMB"), static_cast<uint64>(FreeBytesOnLogDrive / (1024 * 1024)))
206   Записывает в LastTimeInternalCountersUpdated значение CurrentTime
```

<a id="sym-1510525"></a>

## FPerfCounters::Exec_Runtime

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 210 · function

```
bool FPerfCounters::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 210–225

```
213 Если (!FParse::Command(&Cmd, TEXT("perfcounters")))
215   Возвращает false
218 Если (FParse::Command(&Cmd, TEXT("clear")))
220   Вызывает ResetStatsForNextPeriod()
221   Возвращает true
224 Возвращает false
```

<a id="sym-1510526"></a>

## FPerfCounters::ProcessStatsRequest

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 227 · function

```
bool FPerfCounters::ProcessStatsRequest(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 227–233

```
229 Объявляет — auto ResponseBody = GetAllCountersAsJson();
230 Объявляет — auto Response = FHttpServerResponse::Create(ResponseBody, TEXT("application/json"));
231 Вызывает OnComplete(MoveTemp(Response))
232 Возвращает true
```

<a id="sym-1510527"></a>

## FPerfCounters::ProcessExecRequest

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 235 · function

```
bool FPerfCounters::ProcessExecRequest(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 235–272

```
237 Объявляет — const FString* ExecCmd = Request.QueryParams.Find(TEXT("C"));
238 Если (ExecCmd)
240   Если (ExecCmdCallback.IsBound())
242     Объявляет — FStringOutputDevice StringOutDevice;
243     Вызывает StringOutDevice.SetAutoEmitLineTerminator(true)
245     Объявляет — const bool bExecCommandSuccess = ExecCmdCallback.Execute(*ExecCmd, StringOutDevice);
246     Если (bExecCommandSuccess)
248       Объявляет — auto Response = FHttpServerResponse::Create(StringOutDevice, TEXT("text/text"));
249       Вызывает OnComplete(MoveTemp(Response))
251     Иначе
253       Объявляет — auto Response = FHttpServerResponse::Error(EHttpServerResponseCodes::NotSupported, StringOutDevice);
254       Вызывает OnComplete(MoveTemp(Response))
257   Иначе
259     Объявляет — auto Response = FHttpServerResponse::Error(EHttpServerResponseCodes::NotSupported, TEXT("exec handler not found"));
261     Вызывает OnComplete(MoveTemp(Response))
264 Иначе
266   Объявляет — auto Response = FHttpServerResponse::Error(EHttpServerResponseCodes::NotSupported, TEXT("exec missing query command (c=MyCommand)"));
268   Вызывает OnComplete(MoveTemp(Response))
271 Возвращает true
```

<a id="sym-1510528"></a>

## FPerfCounters::GetNumber

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 274 · function

```
double FPerfCounters::GetNumber(const FString & Name,double DefaultValue)
```

AST · строки 274–291

```
276 Объявляет — FJsonVariant * JsonValue = PerfCounterMap.Find(Name);
277 Если (JsonValue == nullptr)
279   Возвращает DefaultValue
282 Если (JsonValue->Format != FJsonVariant::Number)
284   Вызывает UE_LOGF(LogPerfCounters, Warning, "Attempting to get PerfCounter '%ls' as number, but it is not (Json format=%d). Default value %f will be returned", *Name, static_cast<int32>(JsonValue->Format), DefaultValue)
287   Возвращает DefaultValue
290 Возвращает JsonValue->NumberValue
```

<a id="sym-1510529"></a>

## FPerfCounters::SetNumber

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 293 · function

```
void FPerfCounters::SetNumber(const FString & Name,double Value,uint32 Flags)
```

AST · строки 293–299

```
295 Объявляет — FJsonVariant& JsonValue = PerfCounterMap.FindOrAdd(Name);
296 Записывает в JsonValue.Format значение FJsonVariant::Number
297 Записывает в JsonValue.Flags значение Flags
298 Записывает в JsonValue.NumberValue значение Value
```

<a id="sym-1510530"></a>

## FPerfCounters::SetString

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 301 · function

```
void FPerfCounters::SetString(const FString & Name,const FString & Value,uint32 Flags)
```

AST · строки 301–307

```
303 Объявляет — FJsonVariant& JsonValue = PerfCounterMap.FindOrAdd(Name);
304 Записывает в JsonValue.Format значение FJsonVariant::String
305 Записывает в JsonValue.Flags значение Flags
306 Записывает в JsonValue.StringValue значение Value
```

<a id="sym-1510531"></a>

## FPerfCounters::SetJson

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 309 · function

```
void FPerfCounters::SetJson(const FString & Name,const FProduceJsonCounterValue & InCallback,uint32 Flags)
```

AST · строки 309–315

```
311 Объявляет — FJsonVariant& JsonValue = PerfCounterMap.FindOrAdd(Name);
312 Записывает в JsonValue.Format значение FJsonVariant::Callback
313 Записывает в JsonValue.Flags значение Flags
314 Записывает в JsonValue.CallbackValue значение InCallback
```

<a id="sym-1510532"></a>

## FPerfCounters::StartMachineLoadTracking

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 317 · function

```
bool FPerfCounters::StartMachineLoadTracking()
```

AST · строки 317–320

```
319 Возвращает StartMachineLoadTracking(30.0, TArray<double>())
```

<a id="sym-1510533"></a>

## FPerfCounters::StartMachineLoadTracking

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 322 · function

```
bool FPerfCounters::StartMachineLoadTracking(double TickRate,const TArray<double> & FrameTimeHistogramBucketsMs)
```

AST · строки 322–345

```
324 Если (UNLIKELY(ZeroLoadRunnable != nullptr || ZeroLoadThread != nullptr))
326   Вызывает UE_LOGF(LogPerfCounters, Warning, "Machine load tracking has already been started.")
327   Возвращает false
331 Записывает в ZeroLoadThread значение FrameTimeHistogramBucketsMs.Num() == 0 ? new FZeroLoad(TickRate) : new FZeroLoad(TickRate, FrameTimeHistogramBucketsMs)
332 Записывает в ZeroLoadRunnable значение FRunnableThread::Create(ZeroLoadThread, TEXT("ZeroLoadThread"), 0, TPri_Normal)
334 Если (UNLIKELY(ZeroLoadRunnable == nullptr))
336   Вызывает UE_LOGF(LogPerfCounters, Warning, "Failed to create zero load thread.")
338   Операция — delete ZeroLoadThread
339   Записывает в ZeroLoadThread значение nullptr
341   Возвращает false
344 Возвращает true
```

<a id="sym-1510534"></a>

## FPerfCounters::StopMachineLoadTracking

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 347 · function

```
bool FPerfCounters::StopMachineLoadTracking()
```

AST · строки 347–375

```
349 Если (UNLIKELY(ZeroLoadRunnable == nullptr || ZeroLoadThread == nullptr))
351   Вызывает UE_LOGF(LogPerfCounters, Warning, "Machine load tracking has already been stopped.")
352   Возвращает false
356 Если (!ZeroLoadRunnable->Kill(true))
358   Вызывает UE_LOGF(LogPerfCounters, Warning, "Could not kill zero-load thread, crash imminent.")
362 Объявляет — FHistogram ZeroLoadFrameTimes;
363 Если (ZeroLoadThread->GetFrameTimeHistogram(ZeroLoadFrameTimes))
365   Вызывает PerformanceHistograms().Add(IPerfCounters::Histograms::ZeroLoadFrameTime, ZeroLoadFrameTimes)
368 Операция — delete ZeroLoadRunnable
369 Записывает в ZeroLoadRunnable значение nullptr
371 Операция — delete ZeroLoadThread
372 Записывает в ZeroLoadThread значение nullptr
374 Возвращает true
```

<a id="sym-1510535"></a>

## FPerfCounters::ReportUnplayableCondition

Source/Runtime/PerfCounters/Private/PerfCounters.cpp, строка 377 · function

```
bool FPerfCounters::ReportUnplayableCondition(const FString & ConditionDescription)
```

AST · строки 377–395

```
379 Объявляет — FString UnplayableConditionFile(FPaths::Combine(*FPaths::ProjectSavedDir(), *FString::Printf(TEXT("UnplayableConditionForPid_%d.txt"), FPlatformProcess::GetCurrentProcessId())));
381 Объявляет — FArchive* ReportFile = IFileManager::Get().CreateFileWriter(*UnplayableConditionFile);
382 Если (UNLIKELY(ReportFile == nullptr))
384   Возвращает false
388 Объявляет — FTCHARToUTF8 Converter(*FString::Printf(TEXT("Unplayable condition encountered: %s\n"), *ConditionDescription));
389 Вызывает ReportFile->Serialize(reinterpret_cast<void *>(const_cast<char *>(reinterpret_cast<const char *>(Converter.Get()))), Converter.Length())
391 Вызывает ReportFile->Close()
392 Операция — delete ReportFile
394 Возвращает true
```

<a id="sym-1510536"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPerfCounters,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1510537"></a>

## FPerfCounters::FPerfCounters

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 30 · prototype

```
FPerfCounters::FPerfCounters(const FString & InUniqueInstanceId)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510517)

<a id="sym-1510538"></a>

## FPerfCounters::~FPerfCounters

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 31 · prototype

```
FPerfCounters::~FPerfCounters()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510518)

<a id="sym-1510539"></a>

## FPerfCounters::Initialize

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 34 · prototype

```
bool FPerfCounters::Initialize()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510519)

Комментарий исходника

```
Initializes this instance from JSON config.
```

<a id="sym-1510540"></a>

## FPerfCounters::Tick

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 37 · prototype

```
bool FPerfCounters::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510522)

Комментарий исходника

```
FTSTickerObjectBase
```

<a id="sym-1510541"></a>

## FPerfCounters::GetInstanceName

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 40 · function

```
const FString & FPerfCounters::GetInstanceName() const
```

Границы Ctags · строки 40–40

```
40 Возвращает UniqueInstanceId
```

<a id="sym-1510542"></a>

## FPerfCounters::GetNumber

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 41 · prototype

```
double FPerfCounters::GetNumber(const FString & Name,double DefaultValue=0.0)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510528)

<a id="sym-1510543"></a>

## FPerfCounters::SetNumber

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 42 · prototype

```
void FPerfCounters::SetNumber(const FString & Name,double Value,uint32 Flags)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510529)

<a id="sym-1510544"></a>

## FPerfCounters::SetString

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 43 · prototype

```
void FPerfCounters::SetString(const FString & Name,const FString & Value,uint32 Flags)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510530)

<a id="sym-1510545"></a>

## FPerfCounters::SetJson

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 44 · prototype

```
void FPerfCounters::SetJson(const FString & Name,const FProduceJsonCounterValue & InCallback,uint32 Flags)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510531)

<a id="sym-1510546"></a>

## FPerfCounters::OnPerfCounterExecCommand

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 45 · function

```
FPerfCounterExecCommandCallback & FPerfCounters::OnPerfCounterExecCommand()
```

Границы Ctags · строки 45–45

```
45 Возвращает ExecCmdCallback
```

<a id="sym-1510547"></a>

## FPerfCounters::GetAllCounters

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 46 · function

```
const TMap<FString,FJsonVariant> & FPerfCounters::GetAllCounters()
```

Границы Ctags · строки 46–46

```
46 Возвращает PerfCounterMap
```

<a id="sym-1510548"></a>

## FPerfCounters::GetAllCountersAsJson

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 47 · prototype

```
FString FPerfCounters::GetAllCountersAsJson()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510520)

<a id="sym-1510549"></a>

## FPerfCounters::ResetStatsForNextPeriod

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 48 · prototype

```
void FPerfCounters::ResetStatsForNextPeriod()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510521)

<a id="sym-1510550"></a>

## FPerfCounters::PerformanceHistograms

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 49 · function

```
TPerformanceHistogramMap & FPerfCounters::PerformanceHistograms()
```

Границы Ctags · строки 49–49

```
49 Возвращает PerformanceHistogramMap
```

<a id="sym-1510551"></a>

## FPerfCounters::StartMachineLoadTracking

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 51 · prototype

```
bool FPerfCounters::StartMachineLoadTracking()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510532)

Комментарий исходника

```
Legacy load tracking, which is raw frame time, not overshoot.
```

<a id="sym-1510552"></a>

## FPerfCounters::StartMachineLoadTracking

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 53 · prototype

```
bool FPerfCounters::StartMachineLoadTracking(double TickRate,const TArray<double> & FrameTimeHistogramBucketsMs)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510533)

Комментарий исходника

```
If OvershootBuckets is empty, will use legacy load tracking values, which is raw frame time, not overshoot.
```

<a id="sym-1510553"></a>

## FPerfCounters::StopMachineLoadTracking

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 54 · prototype

```
bool FPerfCounters::StopMachineLoadTracking()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510534)

<a id="sym-1510554"></a>

## FPerfCounters::ReportUnplayableCondition

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 55 · prototype

```
bool FPerfCounters::ReportUnplayableCondition(const FString & ConditionDescription)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510535)

<a id="sym-1510555"></a>

## FPerfCounters::Exec_Runtime

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 60 · prototype

```
bool FPerfCounters::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510525)

Комментарий исходника

```
~ Begin Exec Interface
```

<a id="sym-1510556"></a>

## FPerfCounters::TickZeroLoad

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 65 · prototype

```
void FPerfCounters::TickZeroLoad(float DeltaTime)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510523)

<a id="sym-1510557"></a>

## FPerfCounters::TickSystemCounters

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 66 · prototype

```
void FPerfCounters::TickSystemCounters(float DeltaTime)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510524)

<a id="sym-1510558"></a>

## FPerfCounters::ProcessStatsRequest

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 75 · prototype

```
bool FPerfCounters::ProcessStatsRequest(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510526)

Комментарий исходника

```
Processes a /stats request

@param Request The incoming request
@param OnComplete The invokable response result callback
@return true if this request was handled herein, false otherwise
```

<a id="sym-1510559"></a>

## FPerfCounters::ProcessExecRequest

Source/Runtime/PerfCounters/Private/PerfCounters.h, строка 84 · prototype

```
bool FPerfCounters::ProcessExecRequest(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510527)

Комментарий исходника

```
Process an /exec request

@param Request The incoming request
@param OnComplete The invokable response result callback
@return true if this request was handled herein, false otherwise
```

<a id="sym-1510560"></a>

## FPerfCountersModule::FPerfCountersModule

Source/Runtime/PerfCounters/Private/PerfCountersModule.cpp, строка 18 · function

```
FPerfCountersModule::FPerfCountersModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1510561"></a>

## FPerfCountersModule::ShutdownModule

Source/Runtime/PerfCounters/Private/PerfCountersModule.cpp, строка 22 · function

```
void FPerfCountersModule::ShutdownModule()
```

Передаёт управление PerfCountersSingleton.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает PerfCountersSingleton.Reset()
```

<a id="sym-1510562"></a>

## FPerfCountersModule::SupportsDynamicReloading

Source/Runtime/PerfCounters/Private/PerfCountersModule.cpp, строка 27 · function

```
bool FPerfCountersModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–30

```
29 Возвращает false
```

<a id="sym-1510563"></a>

## FPerfCountersModule::SupportsAutomaticShutdown

Source/Runtime/PerfCounters/Private/PerfCountersModule.cpp, строка 32 · function

```
bool FPerfCountersModule::SupportsAutomaticShutdown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–35

```
34 Возвращает false
```

<a id="sym-1510564"></a>

## FPerfCountersModule::GetPerformanceCounters

Source/Runtime/PerfCounters/Private/PerfCountersModule.cpp, строка 37 · function

```
IPerfCounters * FPerfCountersModule::GetPerformanceCounters() const
```

Возвращает результат PerfCountersSingleton.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает PerfCountersSingleton.Get()
```

<a id="sym-1510565"></a>

## FPerfCountersModule::CreatePerformanceCounters

Source/Runtime/PerfCounters/Private/PerfCountersModule.cpp, строка 42 · function

```
IPerfCounters * FPerfCountersModule::CreatePerformanceCounters(const FString & UniqueInstanceId)
```

AST · строки 42–64

```
44 Если (PerfCountersSingleton)
46   Вызывает UE_LOGF(LogPerfCounters, Display, "CreatePerformanceCounters: instance already exists, new instance not created.")
47   Возвращает PerfCountersSingleton.Get()
50 Объявляет — FString InstanceUID = UniqueInstanceId;
51 Если (InstanceUID.IsEmpty())
53   Записывает в InstanceUID значение FString::Printf(TEXT("perfcounters-of-pid-%d"), FPlatformProcess::GetCurrentProcessId())
56 Записывает в PerfCountersSingleton значение MakeShared<FPerfCounters>(InstanceUID)
57 Если (!PerfCountersSingleton->Initialize())
59   Вызывает UE_LOGF(LogPerfCounters, Warning, "CreatePerformanceCounters: could not create perfcounters")
60   Возвращает nullptr
63 Возвращает PerfCountersSingleton.Get()
```

<a id="sym-1510566"></a>

## IMPLEMENT_MODULE

Source/Runtime/PerfCounters/Private/PerfCountersModule.cpp, строка 67 · prototype

```
IMPLEMENT_MODULE(FPerfCountersModule,PerfCounters)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1510567"></a>

## IPerfCountersModule::GetHTTPStatsPort

Source/Runtime/PerfCounters/Private/PerfCountersModule.cpp, строка 77 · function

```
int32 IPerfCountersModule::GetHTTPStatsPort()
```

AST · строки 77–90

```
79 Объявляет — int32 StatsPort = -1;
80 Вызывает FParse::Value(FCommandLine::Get(), TEXT("statsPort="), StatsPort)
82 Если (StatsPort > 0 && FParse::Param(FCommandLine::Get(), TEXT("forkAutoStatsPort")))
84   Объявляет — const int32 ChildProcessIdx = FForkProcessHelper::GetForkedChildProcessIndex();
85   Обновляет StatsPort операцией += с ChildProcessIdx
86   Вызывает UE_LOGF(LogPerfCounters, Display, "ForkAutoStatsPort assigned port %d to child process %d", StatsPort, ChildProcessIdx)
89 Возвращает StatsPort
```

<a id="sym-1510568"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/PerfCounters/Private/ZeroLoad.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogZeroLoad,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1510569"></a>

## FZeroLoad::FZeroLoad

Source/Runtime/PerfCounters/Private/ZeroLoad.cpp, строка 10 · function

```
FZeroLoad::FZeroLoad(double InTickRate)
```

AST · строки 10–14

```
11 Инициализирует — : TickRate(InTickRate)
13 Вызывает TickTimeHistogram.InitHitchTracking()
```

<a id="sym-1510570"></a>

## FZeroLoad::FZeroLoad

Source/Runtime/PerfCounters/Private/ZeroLoad.cpp, строка 16 · function

```
FZeroLoad::FZeroLoad(double InTickRate,const TArray<double> & FrameTimeHistogramBucketsMs)
```

AST · строки 16–20

```
17 Инициализирует — : TickRate(InTickRate)
19 Вызывает TickTimeHistogram.InitFromArray(FrameTimeHistogramBucketsMs)
```

<a id="sym-1510571"></a>

## FZeroLoad::Init

Source/Runtime/PerfCounters/Private/ZeroLoad.cpp, строка 22 · function

```
bool FZeroLoad::Init()
```

AST · строки 22–27

```
24 Вызывает HitchMessagesToBeLogged.Empty()
26 Возвращает true
```

<a id="sym-1510572"></a>

## FZeroLoad::Exit

Source/Runtime/PerfCounters/Private/ZeroLoad.cpp, строка 29 · function

```
void FZeroLoad::Exit()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-1510573"></a>

## FZeroLoad::Run

Source/Runtime/PerfCounters/Private/ZeroLoad.cpp, строка 33 · function

```
uint32 FZeroLoad::Run()
```

AST · строки 33–59

```
35 Объявляет — const double SecondsToSleep = (TickRate > 0.0) ? (1.0 / TickRate) : 0.033;
36 Объявляет — const double PermissibleDelayInSeconds = 0.01;
38 Объявляет — double PreviousTick = FPlatformTime::Seconds();
39 Цикл с условием — while (!ExitRequest.GetValue())
41   Вызывает FPlatformProcess::SleepNoStats(static_cast<float>(SecondsToSleep))
43   Объявляет — const double CurrentTick = FPlatformTime::Seconds();
44   Объявляет — const double TickDuration = CurrentTick - PreviousTick;
45   Объявляет — const double TickDurationInMs = TickDuration * 1000.0;
46   Записывает в PreviousTick значение CurrentTick
48   Вызывает TickTimeHistogram.AddMeasurement(TickDurationInMs)
51   Если (TickDuration > SecondsToSleep + PermissibleDelayInSeconds)
54     Вызывает AddHitchMessage(TickDurationInMs)
58 Возвращает 0
```

<a id="sym-1510574"></a>

## FZeroLoad::Stop

Source/Runtime/PerfCounters/Private/ZeroLoad.cpp, строка 61 · function

```
void FZeroLoad::Stop()
```

Передаёт управление ExitRequest.Set с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает ExitRequest.Set(1)
```

<a id="sym-1510575"></a>

## FZeroLoad::AddHitchMessage

Source/Runtime/PerfCounters/Private/ZeroLoad.cpp, строка 66 · function

```
void FZeroLoad::AddHitchMessage(double HitchDurationInMs)
```

AST · строки 66–77

```
68 Объявляет — FString Message = FString::Printf(TEXT("Zero-load thread experienced hitch of %f ms at %s"), HitchDurationInMs, *FDateTime::UtcNow().ToString() );
74 Объявляет — FScopeLock HitchMessagesGuard(&HitchMessagesLock);
75 Вызывает HitchMessagesToBeLogged.Add(Message)
```

<a id="sym-1510576"></a>

## FZeroLoad::GetHitchMessages

Source/Runtime/PerfCounters/Private/ZeroLoad.cpp, строка 79 · function

```
bool FZeroLoad::GetHitchMessages(TArray<FString> & OutArray)
```

AST · строки 79–91

```
81 Объявляет — FScopeLock HitchMessagesGuard(&HitchMessagesLock);
83 Объявляет — bool bResult = HitchMessagesToBeLogged.Num() != 0;
84 Если (bResult)
86   Записывает в OutArray значение HitchMessagesToBeLogged
87   Вызывает HitchMessagesToBeLogged.Reset()
90 Возвращает bResult
```

<a id="sym-1510577"></a>

## FZeroLoad::GetFrameTimeHistogram

Source/Runtime/PerfCounters/Private/ZeroLoad.cpp, строка 93 · function

```
bool FZeroLoad::GetFrameTimeHistogram(FHistogram & OutHistogram)
```

AST · строки 93–99

```
95 Вызывает checkf(ExitRequest.GetValue() == 1, TEXT("FZeroLoad::GetFrameTimeHistogram() is called while zero load thread is still running!"))
97 Записывает в OutHistogram значение TickTimeHistogram
98 Возвращает true
```

<a id="sym-1510578"></a>

## FZeroLoad::AddHitchMessage

Source/Runtime/PerfCounters/Private/ZeroLoad.h, строка 28 · prototype

```
void FZeroLoad::AddHitchMessage(double HitchDurationInMs)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510575)

Комментарий исходника

```
Adds a message to log. We avoid calling UE_LOG directly since this can add locks at unpredictable times.
```

<a id="sym-1510579"></a>

## FZeroLoad::Init

Source/Runtime/PerfCounters/Private/ZeroLoad.h, строка 33 · prototype

```
bool FZeroLoad::Init()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510571)

Комментарий исходника

```
FRunnable interface
```

<a id="sym-1510580"></a>

## FZeroLoad::Run

Source/Runtime/PerfCounters/Private/ZeroLoad.h, строка 34 · prototype

```
uint32 FZeroLoad::Run()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510573)

<a id="sym-1510581"></a>

## FZeroLoad::Stop

Source/Runtime/PerfCounters/Private/ZeroLoad.h, строка 35 · prototype

```
void FZeroLoad::Stop()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510574)

<a id="sym-1510582"></a>

## FZeroLoad::Exit

Source/Runtime/PerfCounters/Private/ZeroLoad.h, строка 36 · prototype

```
void FZeroLoad::Exit()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510572)

<a id="sym-1510583"></a>

## FZeroLoad::GetHitchMessages

Source/Runtime/PerfCounters/Private/ZeroLoad.h, строка 40 · prototype

```
bool FZeroLoad::GetHitchMessages(TArray<FString> & OutArray)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510576)

Комментарий исходника

```
Gets messages to log - can block.
```

<a id="sym-1510584"></a>

## FZeroLoad::GetFrameTimeHistogram

Source/Runtime/PerfCounters/Private/ZeroLoad.h, строка 43 · prototype

```
bool FZeroLoad::GetFrameTimeHistogram(FHistogram & OutHistogram)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510577)

Комментарий исходника

```
Gets frame time histogram - not guarded, should only be accessed after thread has stopped!
```

<a id="sym-1510585"></a>

## FZeroLoad::FZeroLoad

Source/Runtime/PerfCounters/Private/ZeroLoad.h, строка 45 · prototype

```
FZeroLoad::FZeroLoad(double InTickRate)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510569)

<a id="sym-1510586"></a>

## FZeroLoad::FZeroLoad

Source/Runtime/PerfCounters/Private/ZeroLoad.h, строка 46 · prototype

```
FZeroLoad::FZeroLoad(double InTickRate,const TArray<double> & FrameTimeHistogramBucketsMs)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510570)

<a id="sym-1510587"></a>

## FZeroLoad::~FZeroLoad

Source/Runtime/PerfCounters/Private/ZeroLoad.h, строка 47 · prototype

```
FZeroLoad::~FZeroLoad()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1510588"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 32 · prototype

```
DECLARE_DELEGATE_OneParam(FProduceJsonCounterValue,const FPrettyJsonWriter &)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FProduceJsonCounterValue,const FPrettyJsonWriter &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1510589"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 42 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FPerfCounterExecCommandCallback,const FString &,FOutputDevice &)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FPerfCounterExecCommandCallback,const FString &,FOutputDevice &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1510590"></a>

## IPerfCounters::FJsonVariant::FJsonVariant

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 65 · function

```
IPerfCounters::FJsonVariant::FJsonVariant()
```

AST · строки 65–65

```
65 Инициализирует — : Format(Null), NumberValue(0)
65 Пустое тело функции.
```

<a id="sym-1510591"></a>

## IPerfCounters::~IPerfCounters

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 90 · prototype

```
IPerfCounters::~IPerfCounters()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1510592"></a>

## IPerfCounters::GetInstanceName

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 93 · prototype

```
const FString & IPerfCounters::GetInstanceName() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1510593"></a>

## IPerfCounters::GetNumber

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 96 · prototype

```
double IPerfCounters::GetNumber(const FString & Name,double DefaultValue=0.0)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1510594"></a>

## IPerfCounters::SetNumber

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 99 · prototype

```
void IPerfCounters::SetNumber(const FString & Name,double Value,uint32 Flags=0)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1510595"></a>

## IPerfCounters::SetString

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 102 · prototype

```
void IPerfCounters::SetString(const FString & Name,const FString & Value,uint32 Flags=0)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1510596"></a>

## IPerfCounters::SetJson

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 105 · prototype

```
void IPerfCounters::SetJson(const FString & Name,const FProduceJsonCounterValue & Callback,uint32 Flags=0)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1510597"></a>

## IPerfCounters::OnPerfCounterExecCommand

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 108 · prototype

```
FPerfCounterExecCommandCallback & IPerfCounters::OnPerfCounterExecCommand()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1510598"></a>

## IPerfCounters::GetAllCounters

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 111 · prototype

```
const TMap<FString,FJsonVariant> & IPerfCounters::GetAllCounters()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1510599"></a>

## IPerfCounters::GetAllCountersAsJson

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 114 · prototype

```
FString IPerfCounters::GetAllCountersAsJson()
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1510600"></a>

## IPerfCounters::ResetStatsForNextPeriod

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 117 · prototype

```
void IPerfCounters::ResetStatsForNextPeriod()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1510601"></a>

## IPerfCounters::PerformanceHistograms

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 120 · prototype

```
TPerformanceHistogramMap & IPerfCounters::PerformanceHistograms()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1510602"></a>

## IPerfCounters::StartMachineLoadTracking

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 123 · prototype

```
bool IPerfCounters::StartMachineLoadTracking()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1510603"></a>

## IPerfCounters::StartMachineLoadTracking

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 126 · prototype

```
bool IPerfCounters::StartMachineLoadTracking(double TickRate,const TArray<double> & FrameTimeHistogramBucketsMs)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1510604"></a>

## IPerfCounters::StopMachineLoadTracking

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 129 · prototype

```
bool IPerfCounters::StopMachineLoadTracking()
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1510605"></a>

## IPerfCounters::ReportUnplayableCondition

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 132 · prototype

```
bool IPerfCounters::ReportUnplayableCondition(const FString & ConditionDescription)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1510606"></a>

## IPerfCounters::Get

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 137 · function

```
int32 IPerfCounters::Get(const FString & Name,int32 Val=0)
```

AST · строки 137–140

```
139 Возвращает static_cast<int32>(GetNumber(Name, static_cast<double>(Val)))
```

<a id="sym-1510607"></a>

## IPerfCounters::Get

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 142 · function

```
uint32 IPerfCounters::Get(const FString & Name,uint32 Val=0)
```

AST · строки 142–145

```
144 Возвращает static_cast<uint32>(GetNumber(Name, static_cast<double>(Val)))
```

<a id="sym-1510608"></a>

## IPerfCounters::Get

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 147 · function

```
float IPerfCounters::Get(const FString & Name,float Val=0.0f)
```

AST · строки 147–150

```
149 Возвращает static_cast<float>(GetNumber(Name, static_cast<double>(Val)))
```

<a id="sym-1510609"></a>

## IPerfCounters::Get

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 152 · function

```
double IPerfCounters::Get(const FString & Name,double Val=0.0)
```

Возвращает результат GetNumber с аргументами Name, Val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает GetNumber(Name, Val)
```

<a id="sym-1510610"></a>

## IPerfCounters::Increment

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 166 · function

```
int32 IPerfCounters::Increment(const FString & Name,int32 Add=1,int32 DefaultValue=0,uint32 Flags=IPerfCounters::Flags::Transient)
```

AST · строки 166–171

```
168 Объявляет — int32 CurrentValue = Get(Name, DefaultValue) + Add;
169 Вызывает Set(Name, CurrentValue, Flags)
170 Возвращает CurrentValue
```

<a id="sym-1510611"></a>

## IPerfCounters::Set

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 175 · function

```
void IPerfCounters::Set(const FString & Name,int32 Val,uint32 Flags=0)
```

AST · строки 175–178

```
177 Вызывает SetNumber(Name, (double)Val, Flags)
```

<a id="sym-1510612"></a>

## IPerfCounters::Set

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 180 · function

```
void IPerfCounters::Set(const FString & Name,uint32 Val,uint32 Flags=0)
```

AST · строки 180–183

```
182 Вызывает SetNumber(Name, (double)Val, Flags)
```

<a id="sym-1510613"></a>

## IPerfCounters::Set

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 185 · function

```
void IPerfCounters::Set(const FString & Name,float Val,uint32 Flags=0)
```

AST · строки 185–188

```
187 Вызывает SetNumber(Name, (double)Val, Flags)
```

<a id="sym-1510614"></a>

## IPerfCounters::Set

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 190 · function

```
void IPerfCounters::Set(const FString & Name,double Val,uint32 Flags=0)
```

Передаёт управление SetNumber с аргументами Name, Val, Flags. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает SetNumber(Name, Val, Flags)
```

<a id="sym-1510615"></a>

## IPerfCounters::Set

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 195 · function

```
void IPerfCounters::Set(const FString & Name,int64 Val,uint32 Flags=0)
```

AST · строки 195–198

```
197 Вызывает SetString(Name, FString::Printf(TEXT("%lld"), Val), Flags)
```

<a id="sym-1510616"></a>

## IPerfCounters::Set

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 200 · function

```
void IPerfCounters::Set(const FString & Name,uint64 Val,uint32 Flags=0)
```

AST · строки 200–203

```
202 Вызывает SetString(Name, FString::Printf(TEXT("%llu"), Val), Flags)
```

<a id="sym-1510617"></a>

## IPerfCounters::Set

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 205 · function

```
void IPerfCounters::Set(const FString & Name,const FString & Val,uint32 Flags=0)
```

Передаёт управление SetString с аргументами Name, Val, Flags. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает SetString(Name, Val, Flags)
```

<a id="sym-1510618"></a>

## IPerfCounters::Set

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 210 · function

```
void IPerfCounters::Set(const FString & Name,const FProduceJsonCounterValue & Callback,uint32 Flags=0)
```

Передаёт управление SetJson с аргументами Name, Callback, Flags. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает SetJson(Name, Callback, Flags)
```

<a id="sym-1510619"></a>

## IPerfCountersModule::Get

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 230 · function

```
IPerfCountersModule & IPerfCountersModule::Get()
```

Границы Ctags · строки 230–233

```
232 Возвращает FModuleManager::LoadModuleChecked< IPerfCountersModule >("PerfCounters")
```

<a id="sym-1510620"></a>

## IPerfCountersModule::IsAvailable

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 240 · function

```
bool IPerfCountersModule::IsAvailable()
```

AST · строки 240–243

```
242 Возвращает FModuleManager::Get().IsModuleLoaded("PerfCounters")
```

<a id="sym-1510621"></a>

## IPerfCountersModule::GetHTTPStatsPort

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 246 · prototype

```
int32 IPerfCountersModule::GetHTTPStatsPort()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510567)

Комментарий исходника

```
Returns the HTTP port to bind for the stats request. Returns -1 if none were specified
```

<a id="sym-1510622"></a>

## IPerfCountersModule::GetPerformanceCounters

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 251 · prototype

```
IPerfCounters * IPerfCountersModule::GetPerformanceCounters() const
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1510623"></a>

## IPerfCountersModule::CreatePerformanceCounters

Source/Runtime/PerfCounters/Public/PerfCountersModule.h, строка 260 · prototype

```
IPerfCounters * IPerfCountersModule::CreatePerformanceCounters(const FString & UniqueInstanceId=TEXT (""))
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1510624"></a>

## FBodyInstanceCore::FBodyInstanceCore

Source/Runtime/PhysicsCore/Private/BodyInstanceCore.cpp, строка 13 · function

```
FBodyInstanceCore::FBodyInstanceCore()
```

AST · строки 13–25

```
14 Инициализирует — : bSimulatePhysics(false) , bOverrideMass(false) , bEnableGravity(true) , bUpdateKinematicFromSimulation(false) , bGyroscopicTorqueEnabled(false) , bAutoWeld(false) , bStartAwake(true) , bGenerateWakeEvents(false) , bUpdateMassWhenScaleChanges(!UseDeprecatedBehaviorUpdateMassScaleChanges) , bDirtyMassProps(false)
24 Пустое тело функции.
```

<a id="sym-1510625"></a>

## FBodyInstanceCore::ShouldInstanceSimulatingPhysics

Source/Runtime/PhysicsCore/Private/BodyInstanceCore.cpp, строка 27 · function

```
bool FBodyInstanceCore::ShouldInstanceSimulatingPhysics() const
```

AST · строки 27–30

```
29 Возвращает bSimulatePhysics && BodySetup.IsValid() && BodySetup->GetCollisionTraceFlag() != ECollisionTraceFlag::CTF_UseComplexAsSimple
```

<a id="sym-1510626"></a>

## LexToString

Source/Runtime/PhysicsCore/Private/BodySetupCore.cpp, строка 13 · function

```
const TCHAR * LexToString(ECollisionTraceFlag Enum)
```

AST с фрагментами · строки 13–20

```
15 Выбор ветви — switch(Enum)
17   Вызывает FOREACH_ENUM_ECOLLISIONTRACEFLAG(CASE_ENUM_TO_TEXT)
19 Возвращает TEXT("<Unknown ECollisionTraceFlag>")
```

<a id="sym-1510627"></a>

## LexToString

Source/Runtime/PhysicsCore/Private/BodySetupCore.cpp, строка 22 · function

```
const TCHAR * LexToString(EPhysicsType Enum)
```

AST с фрагментами · строки 22–29

```
24 Выбор ветви — switch(Enum)
26   Вызывает FOREACH_ENUM_EPHYSICSTYPE(CASE_ENUM_TO_TEXT)
28 Возвращает TEXT("<Unknown EPhysicsType>")
```

<a id="sym-1510628"></a>

## LexToString

Source/Runtime/PhysicsCore/Private/BodySetupCore.cpp, строка 31 · function

```
const TCHAR * LexToString(EBodyCollisionResponse::Type Enum)
```

AST с фрагментами · строки 31–38

```
33 Выбор ветви — switch(Enum)
35   Вызывает FOREACH_ENUM_EBODYCOLLISIONRESPONSE(CASE_ENUM_TO_TEXT)
37 Возвращает TEXT("<Unknown EBodyCollisionResponse>")
```

<a id="sym-1510629"></a>

## UBodySetupCore::UBodySetupCore

Source/Runtime/PhysicsCore/Private/BodySetupCore.cpp, строка 40 · function

```
UBodySetupCore::UBodySetupCore(const FObjectInitializer & ObjectInitializer)
```

AST · строки 40–44

```
41 Инициализирует — : Super(ObjectInitializer)
43 Записывает в CollisionTraceFlag значение CTF_UseDefault
```

<a id="sym-1510630"></a>

## UBodySetupCore::GetCollisionTraceFlag

Source/Runtime/PhysicsCore/Private/BodySetupCore.cpp, строка 46 · function

```
TEnumAsByte<enum ECollisionTraceFlag> UBodySetupCore::GetCollisionTraceFlag() const
```

AST · строки 46–50

```
48 Объявляет — TEnumAsByte<enum ECollisionTraceFlag> DefaultFlag = UPhysicsSettingsCore::Get()->DefaultShapeComplexity;
49 Возвращает CollisionTraceFlag == ECollisionTraceFlag::CTF_UseDefault ? DefaultFlag : CollisionTraceFlag
```

<a id="sym-1510631"></a>

## Chaos::ConstraintSettings::JointStiffness

Source/Runtime/PhysicsCore/Private/ChaosConstraintSettings.cpp, строка 44 · function

```
FReal Chaos::ConstraintSettings::JointStiffness()
```

AST · строки 44–44

```
44 Возвращает JointConstraintDefaults::JointStiffness
```

<a id="sym-1510632"></a>

## Chaos::ConstraintSettings::LinearDriveStiffnessScale

Source/Runtime/PhysicsCore/Private/ChaosConstraintSettings.cpp, строка 45 · function

```
FReal Chaos::ConstraintSettings::LinearDriveStiffnessScale()
```

AST · строки 45–45

```
45 Возвращает JointConstraintDefaults::LinearDriveStiffnessScale
```

<a id="sym-1510633"></a>

## Chaos::ConstraintSettings::LinearDriveDampingScale

Source/Runtime/PhysicsCore/Private/ChaosConstraintSettings.cpp, строка 46 · function

```
FReal Chaos::ConstraintSettings::LinearDriveDampingScale()
```

AST · строки 46–46

```
46 Возвращает JointConstraintDefaults::LinearDriveDampingScale
```

<a id="sym-1510634"></a>

## Chaos::ConstraintSettings::AngularDriveStiffnessScale

Source/Runtime/PhysicsCore/Private/ChaosConstraintSettings.cpp, строка 47 · function

```
FReal Chaos::ConstraintSettings::AngularDriveStiffnessScale()
```

AST · строки 47–47

```
47 Возвращает JointConstraintDefaults::AngularDriveStiffnessScale
```

<a id="sym-1510635"></a>

## Chaos::ConstraintSettings::AngularDriveDampingScale

Source/Runtime/PhysicsCore/Private/ChaosConstraintSettings.cpp, строка 48 · function

```
FReal Chaos::ConstraintSettings::AngularDriveDampingScale()
```

AST · строки 48–48

```
48 Возвращает JointConstraintDefaults::AngularDriveDampingScale
```

<a id="sym-1510636"></a>

## Chaos::ConstraintSettings::SoftLinearForceMode

Source/Runtime/PhysicsCore/Private/ChaosConstraintSettings.cpp, строка 49 · function

```
int Chaos::ConstraintSettings::SoftLinearForceMode()
```

AST · строки 49–49

```
49 Возвращает JointConstraintDefaults::SoftLinearForceMode
```

<a id="sym-1510637"></a>

## Chaos::ConstraintSettings::SoftLinearStiffnessScale

Source/Runtime/PhysicsCore/Private/ChaosConstraintSettings.cpp, строка 50 · function

```
FReal Chaos::ConstraintSettings::SoftLinearStiffnessScale()
```

AST · строки 50–50

```
50 Возвращает JointConstraintDefaults::SoftLinearStiffnessScale
```

<a id="sym-1510638"></a>

## Chaos::ConstraintSettings::SoftLinearDampingScale

Source/Runtime/PhysicsCore/Private/ChaosConstraintSettings.cpp, строка 51 · function

```
FReal Chaos::ConstraintSettings::SoftLinearDampingScale()
```

AST · строки 51–51

```
51 Возвращает JointConstraintDefaults::SoftLinearDampingScale
```

<a id="sym-1510639"></a>

## Chaos::ConstraintSettings::SoftAngularForceMode

Source/Runtime/PhysicsCore/Private/ChaosConstraintSettings.cpp, строка 52 · function

```
int Chaos::ConstraintSettings::SoftAngularForceMode()
```

AST · строки 52–52

```
52 Возвращает JointConstraintDefaults::SoftAngularForceMode
```

<a id="sym-1510640"></a>

## Chaos::ConstraintSettings::SoftAngularStiffnessScale

Source/Runtime/PhysicsCore/Private/ChaosConstraintSettings.cpp, строка 53 · function

```
FReal Chaos::ConstraintSettings::SoftAngularStiffnessScale()
```

AST · строки 53–53

```
53 Возвращает JointConstraintDefaults::SoftAngularStiffnessScale
```

<a id="sym-1510641"></a>

## Chaos::ConstraintSettings::SoftAngularDampingScale

Source/Runtime/PhysicsCore/Private/ChaosConstraintSettings.cpp, строка 54 · function

```
FReal Chaos::ConstraintSettings::SoftAngularDampingScale()
```

AST · строки 54–54

```
54 Возвращает JointConstraintDefaults::SoftAngularDampingScale
```

<a id="sym-1510642"></a>

## Chaos::ConstraintSettings::LinearBreakScale

Source/Runtime/PhysicsCore/Private/ChaosConstraintSettings.cpp, строка 55 · function

```
FReal Chaos::ConstraintSettings::LinearBreakScale()
```

AST · строки 55–55

```
55 Возвращает JointConstraintDefaults::LinearBreakScale
```

<a id="sym-1510643"></a>

## Chaos::ConstraintSettings::AngularBreakScale

Source/Runtime/PhysicsCore/Private/ChaosConstraintSettings.cpp, строка 56 · function

```
FReal Chaos::ConstraintSettings::AngularBreakScale()
```

AST · строки 56–56

```
56 Возвращает JointConstraintDefaults::AngularBreakScale
```

<a id="sym-1510644"></a>

## FPhysicsConstraintReference_Chaos::IsValid

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 54 · function

```
bool FPhysicsConstraintReference_Chaos::IsValid() const
```

AST · строки 54–57

```
56 Возвращает Constraint!=nullptr ? Constraint->IsValid() : false
```

<a id="sym-1510645"></a>

## FPhysicsShapeReference_Chaos::GetGeometry

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 58 · function

```
const Chaos::FImplicitObject & FPhysicsShapeReference_Chaos::GetGeometry() const
```

Границы Ctags · строки 58–61

```
60 Вызывает check(IsValid())
60 Возвращает *Shape->GetGeometry()
```

<a id="sym-1510646"></a>

## FPhysicsGeometryCollection_Chaos::~FPhysicsGeometryCollection_Chaos

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 63 · prototype

```
FPhysicsGeometryCollection_Chaos::~FPhysicsGeometryCollection_Chaos()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1510647"></a>

## FPhysicsGeometryCollection_Chaos::FPhysicsGeometryCollection_Chaos

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 64 · prototype

```
FPhysicsGeometryCollection_Chaos::FPhysicsGeometryCollection_Chaos(FPhysicsGeometryCollection_Chaos && Steal)
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1510648"></a>

## FPhysicsGeometryCollection_Chaos::GetType

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 66 · function

```
ECollisionShapeType FPhysicsGeometryCollection_Chaos::GetType() const
```

Возвращает результат ChaosInterface::GetImplicitType с аргументами Geom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает ChaosInterface::GetImplicitType(Geom)
```

<a id="sym-1510649"></a>

## FPhysicsGeometryCollection_Chaos::GetGeometry

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 71 · function

```
const Chaos::FImplicitObject & FPhysicsGeometryCollection_Chaos::GetGeometry() const
```

Границы Ctags · строки 71–74

```
73 Возвращает Geom
```

<a id="sym-1510650"></a>

## GetInnerGeometryChecked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 77 · function

```
const InnerType & GetInnerGeometryChecked(const Chaos::FImplicitObject & InGeometry)
```

Границы Ctags · строки 77–86

```
79 Объявляет — const Chaos::FImplicitObject& InnerObject = Chaos::Utilities::CastHelper(InGeometry, [](const Chaos::FImplicitObject& CastGeom) -> const Chaos::FImplicitObject& { return CastGeom; });
85 Возвращает InnerObject.GetObjectChecked<InnerType>()
```

<a id="sym-1510651"></a>

## GetInnerGeometryChecked::__anon723836630102

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 81 · function

```
const Chaos::FImplicitObject & GetInnerGeometryChecked::__anon723836630102(const Chaos::FImplicitObject& CastGeom)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — []
82 Возвращает CastGeom
```

<a id="sym-1510652"></a>

## FPhysicsGeometryCollection_Chaos::GetBoxGeometry

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 88 · function

```
const Chaos::TBox<Chaos::FReal,3> & FPhysicsGeometryCollection_Chaos::GetBoxGeometry() const
```

Границы Ctags · строки 88–91

```
90 Возвращает GetInnerGeometryChecked<Chaos::TBox<Chaos::FReal, 3>>(Geom)
```

<a id="sym-1510653"></a>

## FPhysicsGeometryCollection_Chaos::GetSphereGeometry

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 93 · function

```
const Chaos::TSphere<Chaos::FReal,3> & FPhysicsGeometryCollection_Chaos::GetSphereGeometry() const
```

Границы Ctags · строки 93–96

```
95 Возвращает GetInnerGeometryChecked<Chaos::FSphere>(Geom)
```

<a id="sym-1510654"></a>

## FPhysicsGeometryCollection_Chaos::GetCapsuleGeometry

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 97 · function

```
const Chaos::FCapsule & FPhysicsGeometryCollection_Chaos::GetCapsuleGeometry() const
```

Границы Ctags · строки 97–100

```
99 Возвращает GetInnerGeometryChecked<Chaos::FCapsule>(Geom)
```

<a id="sym-1510655"></a>

## FPhysicsGeometryCollection_Chaos::GetConvexGeometry

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 102 · function

```
const Chaos::FConvex & FPhysicsGeometryCollection_Chaos::GetConvexGeometry() const
```

Границы Ctags · строки 102–105

```
104 Возвращает GetInnerGeometryChecked<Chaos::FConvex>(Geom)
```

<a id="sym-1510656"></a>

## FPhysicsGeometryCollection_Chaos::GetTriMeshGeometry

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 107 · function

```
const Chaos::FTriangleMeshImplicitObject & FPhysicsGeometryCollection_Chaos::GetTriMeshGeometry() const
```

Границы Ctags · строки 107–110

```
109 Возвращает GetInnerGeometryChecked<Chaos::FTriangleMeshImplicitObject>(Geom)
```

<a id="sym-1510657"></a>

## FPhysicsGeometryCollection_Chaos::FPhysicsGeometryCollection_Chaos

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 112 · function

```
FPhysicsGeometryCollection_Chaos::FPhysicsGeometryCollection_Chaos(const FPhysicsShapeReference_Chaos & InShape)
```

AST · строки 112–115

```
113 Инициализирует — : Geom(InShape.GetGeometry())
114 Пустое тело функции.
```

<a id="sym-1510658"></a>

## FPhysicsGeometryCollection_Chaos::FPhysicsGeometryCollection_Chaos

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 117 · function

```
FPhysicsGeometryCollection_Chaos::FPhysicsGeometryCollection_Chaos(const FPhysicsGeometry & InGeom)
```

AST · строки 117–120

```
118 Инициализирует — : Geom(InGeom)
119 Пустое тело функции.
```

<a id="sym-1510659"></a>

## FPhysicsShapeAdapter_Chaos::FPhysicsShapeAdapter_Chaos

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 122 · function

```
FPhysicsShapeAdapter_Chaos::FPhysicsShapeAdapter_Chaos(const FQuat & Rot,const FCollisionShape & CollisionShape)
```

AST · строки 122–166

```
123 Инициализирует — : GeometryRotation(Rot)
125 Выбор ветви — switch(CollisionShape.ShapeType)
127   Ветка ECollisionShape::Capsule
129     Объявляет — const float CapsuleRadius = CollisionShape.GetCapsuleRadius();
130     Объявляет — const float CapsuleHalfHeight = CollisionShape.GetCapsuleHalfHeight();
131     Если (CapsuleRadius < CapsuleHalfHeight)
133       Объявляет — const float UseHalfHeight = FMath::Max(CollisionShape.GetCapsuleAxisHalfLength(),FCollisionShape::MinCapsuleAxisHalfHeight());
134       Объявляет — const FVector Bot = FVector(0.f,0.f,-UseHalfHeight);
135       Объявляет — const FVector Top = FVector(0.f,0.f,UseHalfHeight);
136       Объявляет — const float UseRadius = FMath::Max(CapsuleRadius,FCollisionShape::MinCapsuleRadius());
137       Записывает в Geometry значение TRefCountPtr<FPhysicsGeometry>(new Chaos::FCapsule(Bot,Top,UseRadius))
138     Иначе
141       Объявляет — const float UseRadius = FMath::Max(CapsuleRadius,FCollisionShape::MinSphereRadius());
142       Записывает в Geometry значение TRefCountPtr<FPhysicsGeometry>(new Chaos::TSphere<Chaos::FReal,3>(Chaos::FVec3(0),UseRadius))
144     Выходит из ближайшего цикла или switch — break;
146   Ветка ECollisionShape::Box
148     Объявляет — Chaos::FVec3 HalfExtents = CollisionShape.GetBox();
149     Записывает в HalfExtents.X значение FMath::Max(HalfExtents.X,FCollisionShape::MinBoxExtent())
150     Записывает в HalfExtents.Y значение FMath::Max(HalfExtents.Y,FCollisionShape::MinBoxExtent())
151     Записывает в HalfExtents.Z значение FMath::Max(HalfExtents.Z,FCollisionShape::MinBoxExtent())
153     Записывает в Geometry значение TRefCountPtr<FPhysicsGeometry>(new Chaos::TBox<Chaos::FReal,3>(-HalfExtents,HalfExtents))
154     Выходит из ближайшего цикла или switch — break;
156   Ветка ECollisionShape::Sphere
158     Объявляет — const float UseRadius = FMath::Max(CollisionShape.GetSphereRadius(),FCollisionShape::MinSphereRadius());
159     Записывает в Geometry значение TRefCountPtr<FPhysicsGeometry>(new Chaos::TSphere<Chaos::FReal,3>(Chaos::FVec3(0),UseRadius))
160     Выходит из ближайшего цикла или switch — break;
162   Ветка default
163     Вызывает ensure(false)
164     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1510660"></a>

## FPhysicsShapeAdapter_Chaos::~FPhysicsShapeAdapter_Chaos

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 168 · prototype

```
FPhysicsShapeAdapter_Chaos::~FPhysicsShapeAdapter_Chaos()
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1510661"></a>

## FPhysicsShapeAdapter_Chaos::GetGeometry

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 170 · function

```
const FPhysicsGeometry & FPhysicsShapeAdapter_Chaos::GetGeometry() const
```

Границы Ctags · строки 170–173

```
172 Возвращает *Geometry
```

<a id="sym-1510662"></a>

## FPhysicsShapeAdapter_Chaos::GetGeomPose

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 175 · function

```
FTransform FPhysicsShapeAdapter_Chaos::GetGeomPose(const FVector & Pos) const
```

Возвращает результат FTransform с аргументами GeometryRotation,Pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает FTransform(GeometryRotation,Pos)
```

<a id="sym-1510663"></a>

## FPhysicsShapeAdapter_Chaos::GetGeomOrientation

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 180 · function

```
const FQuat & FPhysicsShapeAdapter_Chaos::GetGeomOrientation() const
```

Границы Ctags · строки 180–183

```
182 Возвращает GeometryRotation
```

<a id="sym-1510664"></a>

## FChaosEngineInterface::AddActorToSolver

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 185 · function

```
void FChaosEngineInterface::AddActorToSolver(const FPhysicsActorHandle & Handle,Chaos::FPhysicsSolver * Solver)
```

Передаёт управление Solver->RegisterObject с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает Solver->RegisterObject(Handle)
```

<a id="sym-1510665"></a>

## FChaosEngineInterface::RemoveActorFromSolver

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 191 · function

```
void FChaosEngineInterface::RemoveActorFromSolver(const FPhysicsActorHandle & Handle,Chaos::FPhysicsSolver * Solver)
```

AST · строки 191–202

```
194 Если (Solver && Handle && Handle->GetSolverBase() == Solver)
196   Вызывает Solver->UnregisterObject(Handle)
198 Иначе
200   Операция — delete Handle
```

<a id="sym-1510666"></a>

## FChaosEngineInterface::CreateAggregate

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 205 · function

```
FPhysicsAggregateReference_Chaos FChaosEngineInterface::CreateAggregate(int32 MaxBodies)
```

AST · строки 205–210

```
208 Объявляет — FPhysicsAggregateReference_Chaos NewAggregate;
209 Возвращает NewAggregate
```

<a id="sym-1510667"></a>

## FChaosEngineInterface::ReleaseAggregate

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 212 · function

```
void FChaosEngineInterface::ReleaseAggregate(FPhysicsAggregateReference_Chaos & InAggregate)
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-1510668"></a>

## FChaosEngineInterface::GetNumActorsInAggregate

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 213 · function

```
int32 FChaosEngineInterface::GetNumActorsInAggregate(const FPhysicsAggregateReference_Chaos & InAggregate)
```

AST · строки 213–213

```
213 Возвращает 0
```

<a id="sym-1510669"></a>

## FChaosEngineInterface::AddActorToAggregate_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 214 · function

```
void FChaosEngineInterface::AddActorToAggregate_AssumesLocked(const FPhysicsAggregateReference_Chaos & InAggregate,const FPhysicsActorHandle & InActor)
```

AST · строки 214–214

```
214 Пустое тело функции.
```

<a id="sym-1510670"></a>

## UToCCombineMode

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 216 · function

```
Chaos::FChaosPhysicsMaterial::ECombineMode UToCCombineMode(EFrictionCombineMode::Type Mode)
```

AST · строки 216–229

```
218 Объявляет — using namespace Chaos;
219 Выбор ветви — switch(Mode)
221   Ветка EFrictionCombineMode::Average
221     Возвращает FChaosPhysicsMaterial::ECombineMode::Avg
222   Ветка EFrictionCombineMode::Min
222     Возвращает FChaosPhysicsMaterial::ECombineMode::Min
223   Ветка EFrictionCombineMode::Multiply
223     Возвращает FChaosPhysicsMaterial::ECombineMode::Multiply
224   Ветка EFrictionCombineMode::Max
224     Возвращает FChaosPhysicsMaterial::ECombineMode::Max
225   Ветка default
225     Вызывает ensure(false)
228 Возвращает FChaosPhysicsMaterial::ECombineMode::Avg
```

<a id="sym-1510671"></a>

## FChaosEngineInterface::CreateMaterial

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 231 · function

```
FPhysicsMaterialHandle FChaosEngineInterface::CreateMaterial(const UPhysicalMaterial * InMaterial)
```

AST · строки 231–236

```
233 Объявляет — Chaos::FMaterialHandle NewHandle = Chaos::FPhysicalMaterialManager::Get().Create();
235 Возвращает NewHandle
```

<a id="sym-1510672"></a>

## FChaosEngineInterface::UpdateMaterial

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 238 · function

```
void FChaosEngineInterface::UpdateMaterial(FPhysicsMaterialHandle & InHandle,UPhysicalMaterial * InMaterial)
```

AST · строки 238–261

```
240 Если (Chaos::FChaosPhysicsMaterial* Material = InHandle.Get())
242   Записывает в Material->Friction значение InMaterial->Friction
243   Записывает в Material->StaticFriction значение InMaterial->StaticFriction
244   Записывает в Material->FrictionCombineMode значение UToCCombineMode(InMaterial->FrictionCombineMode)
245   Записывает в Material->Restitution значение InMaterial->Restitution
246   Записывает в Material->RestitutionCombineMode значение UToCCombineMode(InMaterial->RestitutionCombineMode)
247   Записывает в Material->Density значение InMaterial->Density
248   Записывает в Material->SleepingLinearThreshold значение InMaterial->SleepLinearVelocityThreshold
249   Записывает в Material->SleepingAngularThreshold значение InMaterial->SleepAngularVelocityThreshold
250   Записывает в Material->SleepCounterThreshold значение InMaterial->SleepCounterThreshold
251   Записывает в Material->Strength.TensileStrength значение Chaos::MegaPascalToKgPerCmS2(InMaterial->Strength.TensileStrength)
252   Записывает в Material->Strength.CompressionStrength значение Chaos::MegaPascalToKgPerCmS2(InMaterial->Strength.CompressionStrength)
253   Записывает в Material->Strength.ShearStrength значение Chaos::MegaPascalToKgPerCmS2(InMaterial->Strength.ShearStrength)
254   Записывает в Material->DamageModifier.DamageThresholdMultiplier значение InMaterial->DamageModifier.DamageThresholdMultiplier
255   Записывает в Material->BaseFrictionImpulse значение InMaterial->BaseFrictionImpulse
256   Записывает в Material->SoftCollisionMode значение (Chaos::EChaosPhysicsMaterialSoftCollisionMode)InMaterial->SoftCollisionMode
257   Записывает в Material->SoftCollisionThickness значение InMaterial->SoftCollisionThickness
260 Вызывает Chaos::FPhysicalMaterialManager::Get().UpdateMaterial(InHandle)
```

<a id="sym-1510673"></a>

## FChaosEngineInterface::ReleaseMaterial

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 263 · function

```
void FChaosEngineInterface::ReleaseMaterial(FPhysicsMaterialHandle & InHandle)
```

AST · строки 263–266

```
265 Вызывает Chaos::FPhysicalMaterialManager::Get().Destroy(InHandle)
```

<a id="sym-1510674"></a>

## FChaosEngineInterface::SetUserData

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 268 · function

```
void FChaosEngineInterface::SetUserData(const FPhysicsShapeHandle & InShape,void * InUserData)
```

AST · строки 268–274

```
270 Если (CHAOS_ENSURE(InShape.Shape))
272   Вызывает InShape.Shape->SetUserData(InUserData)
```

<a id="sym-1510675"></a>

## FChaosEngineInterface::SetUserData

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 277 · function

```
void FChaosEngineInterface::SetUserData(FPhysicsMaterialHandle & InHandle,void * InUserData)
```

AST · строки 277–285

```
279 Если (Chaos::FChaosPhysicsMaterial* Material = InHandle.Get())
281   Записывает в Material->UserData значение InUserData
284 Вызывает Chaos::FPhysicalMaterialManager::Get().UpdateMaterial(InHandle)
```

<a id="sym-1510676"></a>

## FChaosEngineInterface::ReleaseMaterialMask

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 287 · function

```
void FChaosEngineInterface::ReleaseMaterialMask(FPhysicsMaterialMaskHandle & InHandle)
```

AST · строки 287–290

```
289 Вызывает Chaos::FPhysicalMaterialManager::Get().Destroy(InHandle)
```

<a id="sym-1510677"></a>

## FChaosEngineInterface::GetUserData

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 293 · function

```
void * FChaosEngineInterface::GetUserData(const FPhysicsShapeHandle & InShape)
```

AST · строки 293–300

```
295 Если (ensure(InShape.Shape))
297   Возвращает InShape.Shape->GetUserData()
299 Возвращает nullptr
```

<a id="sym-1510678"></a>

## FChaosEngineInterface::GetNumShapes

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 302 · function

```
int32 FChaosEngineInterface::GetNumShapes(const FPhysicsActorHandle & InHandle)
```

AST · строки 302–306

```
305 Возвращает InHandle->GetGameThreadAPI().ShapesArray().Num()
```

<a id="sym-1510679"></a>

## FChaosEngineInterface::ReleaseShape

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 308 · function

```
void FChaosEngineInterface::ReleaseShape(const FPhysicsShapeHandle & InShape)
```

AST · строки 308–313

```
310 Вызывает check(!IsValid(InShape.ActorRef))
```

<a id="sym-1510680"></a>

## FChaosEngineInterface::AttachShape

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 315 · function

```
void FChaosEngineInterface::AttachShape(const FPhysicsActorHandle & InActor,const FPhysicsShapeHandle & InNewShape)
```

Передаёт управление CHAOS_ENSURE с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 315–319

```
318 Вызывает CHAOS_ENSURE(false)
```

<a id="sym-1510681"></a>

## FChaosEngineInterface::DetachShape

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 321 · function

```
void FChaosEngineInterface::DetachShape(const FPhysicsActorHandle & InActor,FPhysicsShapeHandle & InShape,bool bWakeTouching)
```

AST · строки 321–327

```
323 Если (CHAOS_ENSURE(InShape.Shape))
325   Вызывает InActor->GetGameThreadAPI().RemoveShape(InShape.Shape, bWakeTouching)
```

<a id="sym-1510682"></a>

## FChaosEngineInterface::SetSmoothEdgeCollisionsEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 329 · function

```
void FChaosEngineInterface::SetSmoothEdgeCollisionsEnabled_AssumesLocked(const FPhysicsActorHandle & InActor,const bool bSmoothEdgeCollisionsEnabled)
```

AST · строки 329–332

```
331 Вызывает InActor->GetGameThreadAPI().SetSmoothEdgeCollisionsEnabled(bSmoothEdgeCollisionsEnabled)
```

<a id="sym-1510683"></a>

## FChaosEngineInterface::AddDisabledCollisionsFor_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 334 · function

```
void FChaosEngineInterface::AddDisabledCollisionsFor_AssumesLocked(const TMap<FPhysicsActorHandle,TArray<FPhysicsActorHandle>> & InMap)
```

AST · строки 334–370

```
336 Если (bEnableChaosCollisionManager)
338   Перебор — for (auto Elem : InMap)
340     Объявляет — FPhysicsActorHandle& ActorReference = Elem.Key;
341     Объявляет — Chaos::FUniqueIdx ActorIndex = ActorReference->GetGameThreadAPI().UniqueIdx();
343     Объявляет — Chaos::FPhysicsSolver* Solver = ActorReference->GetSolver<Chaos::FPhysicsSolver>();
344     Объявляет — Chaos::FIgnoreCollisionManager& CollisionManager = Solver->GetEvolution()->GetBroadPhase().GetIgnoreCollisionManager();
345     Объявляет — int32 ExternalTimestamp = Solver->GetMarshallingManager().GetExternalTimestamp_External();
346     Объявляет — Chaos::FIgnoreCollisionManager::FPendingMap& ActivationMap = CollisionManager.GetPendingActivationsForGameThread(ExternalTimestamp);
348     Если (ActivationMap.Contains(ActorIndex))
350       Вызывает ActivationMap.Remove(ActorIndex)
353     Объявляет — TArray< Chaos::FUniqueIdx > DisabledCollisions;
354     Вызывает DisabledCollisions.Reserve(Elem.Value.Num())
356     Если (Chaos::FPBDRigidParticle* Rigid0 = ActorReference->GetParticle_LowLevel()->CastToRigidParticle())
358       Перебор — for (auto Handle1 : Elem.Value)
360         Если (Chaos::FPBDRigidParticle* Rigid1 = Handle1->GetParticle_LowLevel()->CastToRigidParticle())
362           Вызывает DisabledCollisions.Add(Handle1->GetGameThreadAPI().UniqueIdx())
367     Вызывает ActivationMap.Add(ActorIndex, DisabledCollisions)
```

<a id="sym-1510684"></a>

## FChaosEngineInterface::RemoveDisabledCollisionsFor_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 372 · function

```
void FChaosEngineInterface::RemoveDisabledCollisionsFor_AssumesLocked(TArray<FPhysicsActorHandle> & InPhysicsActors)
```

AST · строки 372–388

```
374 Если (bEnableChaosCollisionManager)
376   Перебор — for (const FPhysicsActorHandle& ActorReference : InPhysicsActors)
378     Объявляет — Chaos::FUniqueIdx ActorIndex = ActorReference->GetGameThreadAPI().UniqueIdx();
380     Объявляет — Chaos::FPhysicsSolver* Solver = ActorReference->GetSolver<Chaos::FPhysicsSolver>();
381     Объявляет — Chaos::FIgnoreCollisionManager& CollisionManager = Solver->GetEvolution()->GetBroadPhase().GetIgnoreCollisionManager();
382     Объявляет — int32 ExternalTimestamp = Solver->GetMarshallingManager().GetExternalTimestamp_External();
384     Объявляет — Chaos::FIgnoreCollisionManager::FDeactivationSet& DeactivationMap = CollisionManager.GetPendingDeactivationsForGameThread(ExternalTimestamp);
385     Вызывает DeactivationMap.Add(ActorReference->GetGameThreadAPI().UniqueIdx())
```

<a id="sym-1510685"></a>

## FChaosEngineInterface::SetDisabled

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 390 · function

```
void FChaosEngineInterface::SetDisabled(const FPhysicsActorHandle & InPhysicsActor,bool bSetDisabled)
```

AST · строки 390–393

```
392 Вызывает InPhysicsActor->GetGameThreadAPI().SetDisabled(bSetDisabled)
```

<a id="sym-1510686"></a>

## FChaosEngineInterface::IsDisabled

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 395 · function

```
bool FChaosEngineInterface::IsDisabled(const FPhysicsActorHandle & InPhysicsActor)
```

AST · строки 395–398

```
397 Возвращает InPhysicsActor->GetGameThreadAPI().Disabled()
```

<a id="sym-1510687"></a>

## FChaosEngineInterface::SetActorUserData_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 400 · function

```
void FChaosEngineInterface::SetActorUserData_AssumesLocked(const FPhysicsActorHandle & InActorReference,FPhysicsUserData * InUserData)
```

AST · строки 400–403

```
402 Вызывает InActorReference->GetGameThreadAPI().SetUserData(InUserData)
```

<a id="sym-1510688"></a>

## FChaosEngineInterface::IsRigidBody

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 405 · function

```
bool FChaosEngineInterface::IsRigidBody(const FPhysicsActorHandle & InActorReference)
```

AST · строки 405–408

```
407 Возвращает !IsStatic(InActorReference)
```

<a id="sym-1510689"></a>

## FChaosEngineInterface::IsDynamic

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 410 · function

```
bool FChaosEngineInterface::IsDynamic(const FPhysicsActorHandle & InActorReference)
```

AST · строки 410–413

```
412 Возвращает !IsStatic(InActorReference)
```

<a id="sym-1510690"></a>

## FChaosEngineInterface::IsStatic

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 415 · function

```
bool FChaosEngineInterface::IsStatic(const FPhysicsActorHandle & InActorReference)
```

AST · строки 415–423

```
417 Если (FChaosEngineInterface::IsValid(InActorReference))
419   Возвращает InActorReference->GetGameThreadAPI().ObjectState() == Chaos::EObjectStateType::Static
422 Возвращает false
```

<a id="sym-1510691"></a>

## FChaosEngineInterface::IsKinematic

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 425 · function

```
bool FChaosEngineInterface::IsKinematic(const FPhysicsActorHandle & InActorReference)
```

AST · строки 425–428

```
427 Возвращает InActorReference->GetGameThreadAPI().ObjectState() == Chaos::EObjectStateType::Kinematic
```

<a id="sym-1510692"></a>

## FChaosEngineInterface::IsKinematic_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 430 · function

```
bool FChaosEngineInterface::IsKinematic_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

Возвращает результат IsKinematic с аргументами InActorReference. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает IsKinematic(InActorReference)
```

<a id="sym-1510693"></a>

## FChaosEngineInterface::IsSleeping

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 435 · function

```
bool FChaosEngineInterface::IsSleeping(const FPhysicsActorHandle & InActorReference)
```

AST · строки 435–438

```
437 Возвращает InActorReference->GetGameThreadAPI().ObjectState() != Chaos::EObjectStateType::Dynamic
```

<a id="sym-1510694"></a>

## FChaosEngineInterface::IsCcdEnabled

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 440 · function

```
bool FChaosEngineInterface::IsCcdEnabled(const FPhysicsActorHandle & InActorReference)
```

AST · строки 440–443

```
442 Возвращает InActorReference->GetGameThreadAPI().CCDEnabled()
```

<a id="sym-1510695"></a>

## FChaosEngineInterface::CanSimulate_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 446 · function

```
bool FChaosEngineInterface::CanSimulate_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 446–450

```
449 Возвращает true
```

<a id="sym-1510696"></a>

## FChaosEngineInterface::GetMass_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 452 · function

```
float FChaosEngineInterface::GetMass_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 452–455

```
454 Возвращает InActorReference->GetGameThreadAPI().M()
```

<a id="sym-1510697"></a>

## FChaosEngineInterface::SetSendsSleepNotifies_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 457 · function

```
void FChaosEngineInterface::SetSendsSleepNotifies_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bSendSleepNotifies)
```

AST · строки 457–461

```
458 Пустое тело функции.
```

<a id="sym-1510698"></a>

## FChaosEngineInterface::ClearWakeEvent_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 463 · function

```
void FChaosEngineInterface::ClearWakeEvent_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 463–466

```
465 Вызывает InActorReference->GetGameThreadAPI().ClearEvents()
```

<a id="sym-1510699"></a>

## FChaosEngineInterface::PutToSleep_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 468 · function

```
void FChaosEngineInterface::PutToSleep_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 468–479

```
473 Объявляет — Chaos::FRigidBodyHandle_External& BodyHandle_External = InActorReference->GetGameThreadAPI();
474 Если (BodyHandle_External.ObjectState() == Chaos::EObjectStateType::Dynamic || BodyHandle_External.ObjectState() == Chaos::EObjectStateType::Sleeping)
476   Вызывает InActorReference->GetGameThreadAPI().SetObjectState(Chaos::EObjectStateType::Sleeping)
```

<a id="sym-1510700"></a>

## FChaosEngineInterface::WakeUp_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 481 · function

```
void FChaosEngineInterface::WakeUp_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 481–492

```
486 Объявляет — Chaos::FRigidBodyHandle_External& BodyHandle_External = InActorReference->GetGameThreadAPI();
487 Если (BodyHandle_External.ObjectState() == Chaos::EObjectStateType::Dynamic || BodyHandle_External.ObjectState() == Chaos::EObjectStateType::Sleeping)
489   Вызывает BodyHandle_External.SetObjectState(Chaos::EObjectStateType::Dynamic)
490   Вызывает BodyHandle_External.ClearEvents()
```

<a id="sym-1510701"></a>

## FChaosEngineInterface::SetIsKinematic_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 494 · function

```
void FChaosEngineInterface::SetIsKinematic_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bIsKinematic)
```

AST · строки 494–545

```
496 Объявляет — using namespace Chaos;
498 Объявляет — const EObjectStateType NewState = bIsKinematic ? EObjectStateType::Kinematic : EObjectStateType::Dynamic;
503 Объявляет — bool AllowedToChangeToNewState = false;
505 Выбор ветви — switch(InActorReference->GetGameThreadAPI().ObjectState())
507   Ветка EObjectStateType::Kinematic
509     Если (NewState == EObjectStateType::Dynamic)
511       Записывает в AllowedToChangeToNewState значение true
513     Выходит из ближайшего цикла или switch — break;
515   Ветка EObjectStateType::Dynamic
517     Если (NewState == EObjectStateType::Kinematic)
519       Записывает в AllowedToChangeToNewState значение true
521     Выходит из ближайшего цикла или switch — break;
523   Ветка EObjectStateType::Sleeping
527     Если (NewState == EObjectStateType::Kinematic)
529       Записывает в AllowedToChangeToNewState значение true
531     Выходит из ближайшего цикла или switch — break;
534 Если (AllowedToChangeToNewState)
536   Вызывает InActorReference->GetGameThreadAPI().SetObjectState(NewState)
537   Если (NewState == Chaos::EObjectStateType::Kinematic)
540     Вызывает InActorReference->GetGameThreadAPI().SetV(Chaos::FVec3((Chaos::FReal) 0))
541     Вызывает InActorReference->GetGameThreadAPI().SetW(Chaos::FVec3((Chaos::FReal) 0))
```

<a id="sym-1510702"></a>

## FChaosEngineInterface::SetCcdEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 547 · function

```
void FChaosEngineInterface::SetCcdEnabled_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bIsCcdEnabled)
```

AST · строки 547–550

```
549 Вызывает InActorReference->GetGameThreadAPI().SetCCDEnabled(bIsCcdEnabled)
```

<a id="sym-1510703"></a>

## FChaosEngineInterface::SetMACDEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 552 · function

```
void FChaosEngineInterface::SetMACDEnabled_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bIsMACDEnabled)
```

AST · строки 552–555

```
554 Вызывает InActorReference->GetGameThreadAPI().SetMACDEnabled(bIsMACDEnabled)
```

<a id="sym-1510704"></a>

## FChaosEngineInterface::SetPartialIslandSleepAllowed_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 557 · function

```
void FChaosEngineInterface::SetPartialIslandSleepAllowed_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bIsPartialIslandSleepAllowed)
```

AST · строки 557–560

```
559 Вызывает InActorReference->GetGameThreadAPI().SetPartialIslandSleepAllowed(bIsPartialIslandSleepAllowed)
```

<a id="sym-1510705"></a>

## FChaosEngineInterface::SetPositionSolverIterationCount_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 562 · function

```
void FChaosEngineInterface::SetPositionSolverIterationCount_AssumesLocked(const FPhysicsActorHandle & InActorReference,int32 PositionSolverIterationCount)
```

AST · строки 562–565

```
564 Вызывает InActorReference->GetGameThreadAPI().SetPositionSolverIterationCount(PositionSolverIterationCount)
```

<a id="sym-1510706"></a>

## FChaosEngineInterface::SetVelocitySolverIterationCount_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 567 · function

```
void FChaosEngineInterface::SetVelocitySolverIterationCount_AssumesLocked(const FPhysicsActorHandle & InActorReference,int32 VelocitySolverIterationCount)
```

AST · строки 567–570

```
569 Вызывает InActorReference->GetGameThreadAPI().SetVelocitySolverIterationCount(VelocitySolverIterationCount)
```

<a id="sym-1510707"></a>

## FChaosEngineInterface::SetProjectionSolverIterationCount_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 572 · function

```
void FChaosEngineInterface::SetProjectionSolverIterationCount_AssumesLocked(const FPhysicsActorHandle & InActorReference,int32 ProjectionSolverIterationCount)
```

AST · строки 572–575

```
574 Вызывает InActorReference->GetGameThreadAPI().SetProjectionSolverIterationCount(ProjectionSolverIterationCount)
```

<a id="sym-1510708"></a>

## FChaosEngineInterface::SetIgnoreAnalyticCollisions_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 578 · function

```
void FChaosEngineInterface::SetIgnoreAnalyticCollisions_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bIgnoreAnalyticCollisions)
```

AST · строки 578–581

```
580 Вызывает InActorReference->GetGameThreadAPI().SetIgnoreAnalyticCollisions(bIgnoreAnalyticCollisions)
```

<a id="sym-1510709"></a>

## FChaosEngineInterface::GetGlobalPose_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 583 · function

```
FTransform FChaosEngineInterface::GetGlobalPose_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 583–586

```
585 Возвращает Chaos::FRigidTransform3(InActorReference->GetGameThreadAPI().X(),InActorReference->GetGameThreadAPI().R())
```

<a id="sym-1510710"></a>

## FChaosEngineInterface::GetTransform_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 588 · function

```
FTransform FChaosEngineInterface::GetTransform_AssumesLocked(const FPhysicsActorHandle & InRef,bool bForceGlobalPose)
```

AST · строки 588–602

```
590 Если (!bForceGlobalPose)
592   Если (IsDynamic(InRef))
594     Если (HasKinematicTarget_AssumesLocked(InRef))
596       Возвращает GetKinematicTarget_AssumesLocked(InRef)
601 Возвращает GetGlobalPose_AssumesLocked(InRef)
```

<a id="sym-1510711"></a>

## FChaosEngineInterface::HasKinematicTarget_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 604 · function

```
bool FChaosEngineInterface::HasKinematicTarget_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

Возвращает результат IsStatic с аргументами InActorReference. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–607

```
606 Возвращает IsStatic(InActorReference)
```

<a id="sym-1510712"></a>

## FChaosEngineInterface::GetKinematicTarget_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 609 · function

```
FTransform FChaosEngineInterface::GetKinematicTarget_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

Возвращает результат FChaosEngineInterface::GetGlobalPose_AssumesLocked с аргументами InActorReference. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 609–614

```
613 Возвращает FChaosEngineInterface::GetGlobalPose_AssumesLocked(InActorReference)
```

<a id="sym-1510713"></a>

## FChaosEngineInterface::GetLinearVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 616 · function

```
FVector FChaosEngineInterface::GetLinearVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 616–624

```
618 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
620   Возвращает InActorReference->GetGameThreadAPI().V()
623 Возвращает FVector(0)
```

<a id="sym-1510714"></a>

## FChaosEngineInterface::SetLinearVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 626 · function

```
void FChaosEngineInterface::SetLinearVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InNewVelocity,bool bAutoWake)
```

AST · строки 626–639

```
633 Вызывает ensure(bAutoWake)
635 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
637   Вызывает InActorReference->GetGameThreadAPI().SetV(InNewVelocity)
```

<a id="sym-1510715"></a>

## FChaosEngineInterface::GetAngularVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 641 · function

```
FVector FChaosEngineInterface::GetAngularVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 641–649

```
643 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
645   Возвращает InActorReference->GetGameThreadAPI().W()
648 Возвращает FVector(0)
```

<a id="sym-1510716"></a>

## FChaosEngineInterface::SetAngularVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 651 · function

```
void FChaosEngineInterface::SetAngularVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InNewAngularVelocity,bool bAutoWake)
```

AST · строки 651–660

```
654 Вызывает ensure(bAutoWake)
656 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
658   Вызывает InActorReference->GetGameThreadAPI().SetW(InNewAngularVelocity)
```

<a id="sym-1510717"></a>

## FChaosEngineInterface::GetMaxAngularVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 662 · function

```
float FChaosEngineInterface::GetMaxAngularVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 662–670

```
664 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
666   Возвращает FMath::Sqrt(InActorReference->GetGameThreadAPI().GetMaxAngularSpeedSq())
669 Возвращает TNumericLimits<float>::Max()
```

<a id="sym-1510718"></a>

## FChaosEngineInterface::GetMaxLinearVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 672 · function

```
float FChaosEngineInterface::GetMaxLinearVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 672–680

```
674 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
676   Возвращает FMath::Sqrt(InActorReference->GetGameThreadAPI().GetMaxLinearSpeedSq())
679 Возвращает TNumericLimits<float>::Max()
```

<a id="sym-1510719"></a>

## FChaosEngineInterface::SetMaxAngularVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 682 · function

```
void FChaosEngineInterface::SetMaxAngularVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference,float InMaxAngularVelocityRadians)
```

AST · строки 682–691

```
685 Объявляет — static const float MaxInput = FMath::Sqrt(TNumericLimits<float>::Max());
687 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
689   Вызывает InActorReference->GetGameThreadAPI().SetMaxAngularSpeedSq(InMaxAngularVelocityRadians > MaxInput ? TNumericLimits<float>::Max() : InMaxAngularVelocityRadians * InMaxAngularVelocityRadians)
```

<a id="sym-1510720"></a>

## FChaosEngineInterface::SetMaxLinearVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 693 · function

```
void FChaosEngineInterface::SetMaxLinearVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference,float InMaxLinearVelocity)
```

AST · строки 693–702

```
696 Объявляет — static const float MaxInput = FMath::Sqrt(TNumericLimits<float>::Max());
698 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
700   Вызывает InActorReference->GetGameThreadAPI().SetMaxLinearSpeedSq(InMaxLinearVelocity > MaxInput ? TNumericLimits<float>::Max() : InMaxLinearVelocity * InMaxLinearVelocity)
```

<a id="sym-1510721"></a>

## FChaosEngineInterface::GetMaxDepenetrationVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 704 · function

```
float FChaosEngineInterface::GetMaxDepenetrationVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 704–712

```
706 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
708   Возвращает FMath::Sqrt(InActorReference->GetGameThreadAPI().GetInitialOverlapDepenetrationVelocity())
711 Возвращает 0
```

<a id="sym-1510722"></a>

## FChaosEngineInterface::SetMaxDepenetrationVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 714 · function

```
void FChaosEngineInterface::SetMaxDepenetrationVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference,float InMaxDepenetrationVelocity)
```

AST · строки 714–720

```
716 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
718   Вызывает InActorReference->GetGameThreadAPI().SetInitialOverlapDepenetrationVelocity(InMaxDepenetrationVelocity)
```

<a id="sym-1510723"></a>

## FChaosEngineInterface::GetWorldVelocityAtPoint_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 722 · function

```
FVector FChaosEngineInterface::GetWorldVelocityAtPoint_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InPoint)
```

AST · строки 722–736

```
724 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
726   Объявляет — const Chaos::FRigidBodyHandle_External& Body_External = InActorReference->GetGameThreadAPI();
727   Если (Body_External.CanTreatAsKinematic())
729     Объявляет — const bool bIsRigid = Body_External.CanTreatAsRigid();
730     Объявляет — const Chaos::FVec3 COM = bIsRigid ? Chaos::FParticleUtilitiesGT::GetCoMWorldPosition(&Body_External) : (Chaos::FVec3)Chaos::FParticleUtilitiesGT::GetActorWorldTransform(&Body_External).GetTranslation();
731     Объявляет — const Chaos::FVec3 Diff = InPoint - COM;
732     Возвращает Body_External.V() - Chaos::FVec3::CrossProduct(Diff, Body_External.W())
735 Возвращает FVector(0)
```

<a id="sym-1510724"></a>

## FChaosEngineInterface::GetWorldVelocityAtPoint_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 738 · function

```
FVector FChaosEngineInterface::GetWorldVelocityAtPoint_AssumesLocked(const Chaos::FRigidBodyHandle_Internal * Body_Internal,const FVector & InPoint)
```

AST · строки 738–743

```
740 Объявляет — const Chaos::FVec3 COM = Body_Internal->CanTreatAsRigid() ? Chaos::FParticleUtilitiesGT::GetCoMWorldPosition(Body_Internal) : (Chaos::FVec3)Chaos::FParticleUtilitiesGT::GetActorWorldTransform(Body_Internal).GetTranslation();
741 Объявляет — const Chaos::FVec3 Diff = InPoint - COM;
742 Возвращает Body_Internal->V() - Chaos::FVec3::CrossProduct(Diff, Body_Internal->W())
```

<a id="sym-1510725"></a>

## FChaosEngineInterface::GetComTransform_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 745 · function

```
FTransform FChaosEngineInterface::GetComTransform_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 745–752

```
747 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
749   Возвращает Chaos::FParticleUtilitiesGT::GetCoMWorldTransform(&InActorReference->GetGameThreadAPI())
751 Возвращает FTransform()
```

<a id="sym-1510726"></a>

## FChaosEngineInterface::GetComTransformLocal_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 754 · function

```
FTransform FChaosEngineInterface::GetComTransformLocal_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 754–761

```
756 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
758   Возвращает FTransform(InActorReference->GetGameThreadAPI().RotationOfMass(),InActorReference->GetGameThreadAPI().CenterOfMass())
760 Возвращает FTransform()
```

<a id="sym-1510727"></a>

## FChaosEngineInterface::SetComTransformLocal_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 763 · function

```
void FChaosEngineInterface::SetComTransformLocal_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FTransform & InTransform)
```

AST · строки 763–770

```
765 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
767   Вызывает InActorReference->GetGameThreadAPI().SetRotationOfMass(InTransform.GetRotation())
768   Вызывает InActorReference->GetGameThreadAPI().SetCenterOfMass(InTransform.GetTranslation())
```

<a id="sym-1510728"></a>

## FChaosEngineInterface::GetLocalInertiaTensor_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 772 · function

```
FVector FChaosEngineInterface::GetLocalInertiaTensor_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 772–779

```
774 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
776   Возвращает FVector(InActorReference->GetGameThreadAPI().I())
778 Возвращает FVector::ZeroVector
```

<a id="sym-1510729"></a>

## FChaosEngineInterface::SetLocalInertiaTensor_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 781 · function

```
void FChaosEngineInterface::SetLocalInertiaTensor_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InInertiaTensor)
```

AST · строки 781–787

```
783 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
785   Вызывает InActorReference->GetGameThreadAPI().SetI(InInertiaTensor)
```

<a id="sym-1510730"></a>

## FChaosEngineInterface::GetBounds_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 789 · function

```
FBox FChaosEngineInterface::GetBounds_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 789–796

```
791 Объявляет — using namespace Chaos;
792 Объявляет — const Chaos::FRigidBodyHandle_External& Body_External = InActorReference->GetGameThreadAPI();
794 Объявляет — const FTransform WorldTM(Body_External.R(), Body_External.X());
795 Возвращает GetBounds_AssumesLocked(InActorReference, WorldTM)
```

<a id="sym-1510731"></a>

## FChaosEngineInterface::GetBounds_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 798 · function

```
FBox FChaosEngineInterface::GetBounds_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FTransform & InTransform)
```

AST · строки 798–814

```
800 Объявляет — using namespace Chaos;
801 Объявляет — const Chaos::FRigidBodyHandle_External& Body_External = InActorReference->GetGameThreadAPI();
802 Если (const FImplicitObjectRef Geometry = Body_External.GetGeometry())
804   Если (Geometry->HasBoundingBox())
806     Объявляет — const FAABB3 LocalBounds = Geometry->BoundingBox();
807     Объявляет — const FRigidTransform3 WorldTM(InTransform);
808     Объявляет — const FAABB3 WorldBounds = LocalBounds.TransformedAABB(WorldTM);
809     Возвращает FBox(WorldBounds.Min(), WorldBounds.Max())
813 Возвращает FBox(EForceInit::ForceInitToZero)
```

<a id="sym-1510732"></a>

## FChaosEngineInterface::GetBoundsLocal_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 816 · function

```
FBox FChaosEngineInterface::GetBoundsLocal_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 816–830

```
818 Объявляет — using namespace Chaos;
819 Объявляет — const Chaos::FRigidBodyHandle_External& Body_External = InActorReference->GetGameThreadAPI();
820 Если (const FImplicitObjectRef Geometry = Body_External.GetGeometry())
822   Если (Geometry->HasBoundingBox())
824     Объявляет — const FAABB3 LocalBounds = Geometry->BoundingBox();
825     Возвращает FBox(LocalBounds.Min(), LocalBounds.Max())
829 Возвращает FBox(EForceInit::ForceInitToZero)
```

<a id="sym-1510733"></a>

## FChaosEngineInterface::SetLinearDamping_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 832 · function

```
void FChaosEngineInterface::SetLinearDamping_AssumesLocked(const FPhysicsActorHandle & InActorReference,float InDrag)
```

AST · строки 832–838

```
834 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
836   Вызывает InActorReference->GetGameThreadAPI().SetLinearEtherDrag(InDrag)
```

<a id="sym-1510734"></a>

## FChaosEngineInterface::SetAngularDamping_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 840 · function

```
void FChaosEngineInterface::SetAngularDamping_AssumesLocked(const FPhysicsActorHandle & InActorReference,float InDamping)
```

AST · строки 840–846

```
842 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
844   Вызывает InActorReference->GetGameThreadAPI().SetAngularEtherDrag(InDamping)
```

<a id="sym-1510735"></a>

## FChaosStateOps::AddImpulse

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 851 · function

```
void FChaosStateOps::AddImpulse(BodyHandleType & BodyHandle,const FVector & InForce)
```

AST · строки 851–854

```
853 Вызывает BodyHandle.SetLinearImpulse(BodyHandle.LinearImpulse() + InForce, /*bIsVelocity=*/false)
```

<a id="sym-1510736"></a>

## FChaosStateOps::AddAngularImpulseInRadians

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 856 · function

```
void FChaosStateOps::AddAngularImpulseInRadians(BodyHandleType & BodyHandle,const FVector & InTorque)
```

AST · строки 856–859

```
858 Вызывает BodyHandle.SetAngularImpulse(BodyHandle.AngularImpulse() + InTorque, /*bIsVelocity=*/false)
```

<a id="sym-1510737"></a>

## FChaosStateOps::AddVelocity

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 861 · function

```
void FChaosStateOps::AddVelocity(BodyHandleType & BodyHandle,const FVector & InVelocityDelta)
```

AST · строки 861–864

```
863 Вызывает AddImpulse(BodyHandle, BodyHandle.M() * InVelocityDelta)
```

<a id="sym-1510738"></a>

## FChaosStateOps::AddAngularVelocityInRadians

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 866 · function

```
void FChaosStateOps::AddAngularVelocityInRadians(BodyHandleType & BodyHandle,const FVector & InAngularVelocityDeltaRad)
```

AST · строки 866–870

```
868 Объявляет — const Chaos::FMatrix33 WorldI = Chaos::FParticleUtilitiesXR::GetWorldInertia(&BodyHandle);
869 Вызывает AddAngularImpulseInRadians(BodyHandle, WorldI * InAngularVelocityDeltaRad)
```

<a id="sym-1510739"></a>

## FChaosStateOps::AddImpulseAtLocation

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 872 · function

```
void FChaosStateOps::AddImpulseAtLocation(BodyHandleType & BodyHandle,const FVector & InImpulse,const FVector & InLocation)
```

AST · строки 872–878

```
874 Объявляет — const Chaos::FVec3 WorldCOM = Chaos::FParticleUtilitiesGT::GetCoMWorldPosition(&BodyHandle);
875 Объявляет — const Chaos::FVec3 AngularImpulse = Chaos::FVec3::CrossProduct(InLocation - WorldCOM, InImpulse);
876 Вызывает AddImpulse(BodyHandle, InImpulse)
877 Вызывает AddAngularImpulseInRadians(BodyHandle, AngularImpulse)
```

<a id="sym-1510740"></a>

## FChaosStateOps::AddVelocityChangeImpulseAtLocation

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 880 · function

```
void FChaosStateOps::AddVelocityChangeImpulseAtLocation(BodyHandleType & BodyHandle,const FVector & InVelocityDelta,const FVector & InLocation)
```

AST · строки 880–883

```
882 Вызывает AddImpulseAtLocation(BodyHandle, BodyHandle.M() * InVelocityDelta, InLocation)
```

<a id="sym-1510741"></a>

## FChaosStateOps::AddRadialImpulse

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 885 · function

```
void FChaosStateOps::AddRadialImpulse(BodyHandleType & BodyHandle,const FVector & InOrigin,float InRadius,float InStrength,ERadialImpulseFalloff InFalloff,bool bInVelChange)
```

AST · строки 885–930

```
887 Объявляет — const Chaos::FVec3 WorldCOM = Chaos::FParticleUtilitiesGT::GetCoMWorldPosition(&BodyHandle);
888 Объявляет — const Chaos::FVec3 OriginToActor = WorldCOM - InOrigin;
889 Объявляет — const Chaos::FReal OriginToActorDistance = OriginToActor.Size();
890 Если (OriginToActorDistance < InRadius)
892   Объявляет — Chaos::FVec3 FinalImpulse = FVector::ZeroVector;
893   Если (OriginToActorDistance > 0)
895     Объявляет — const Chaos::FVec3 OriginToActorNorm = OriginToActor / OriginToActorDistance;
897     Если (InFalloff == ERadialImpulseFalloff::RIF_Constant)
899       Записывает в FinalImpulse значение OriginToActorNorm * InStrength
901     Иначе
901       Если (InFalloff == ERadialImpulseFalloff::RIF_Linear)
903         Объявляет — const Chaos::FReal DistanceOverlapping = InRadius - OriginToActorDistance;
904         Если (DistanceOverlapping > 0)
906           Записывает в FinalImpulse значение OriginToActorNorm * FMath::Lerp(0.0f, InStrength, DistanceOverlapping / InRadius)
909       Иначе
912         Вызывает ensure(false)
915   Иначе
918     Записывает в FinalImpulse значение FVector::ForwardVector * InStrength
921   Если (bInVelChange)
923     Вызывает AddVelocity(BodyHandle, FinalImpulse)
925   Иначе
927     Вызывает AddImpulse(BodyHandle, FinalImpulse)
```

<a id="sym-1510742"></a>

## FChaosStateOps::AddForce

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 932 · function

```
void FChaosStateOps::AddForce(BodyHandleType & BodyHandle,const FVector & Force,bool bAllowSubstepping,bool bAccelChange)
```

AST · строки 932–950

```
934 Если (!Force.IsZero())
936   Объявляет — constexpr bool bAllowEvents = true;
937   Вызывает BodyHandle.SetObjectState(Chaos::EObjectStateType::Dynamic, bAllowEvents)
940 Если (bAccelChange)
942   Объявляет — const Chaos::FReal Mass = BodyHandle.M();
943   Объявляет — const Chaos::FVec3 Acceleration = Force * Mass;
944   Вызывает BodyHandle.AddForce(Acceleration)
946 Иначе
948   Вызывает BodyHandle.AddForce(Force)
```

<a id="sym-1510743"></a>

## FChaosStateOps::AddForceAtPosition

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 952 · function

```
void FChaosStateOps::AddForceAtPosition(BodyHandleType & BodyHandle,const FVector & Force,const FVector & Position,bool bAllowSubstepping,bool bIsLocalForce)
```

AST · строки 952–974

```
954 Объявляет — const Chaos::FVec3 WorldCOM = Chaos::FParticleUtilitiesGT::GetCoMWorldPosition(&BodyHandle);
956 Объявляет — constexpr bool bAllowEvents = true;
957 Вызывает BodyHandle.SetObjectState(Chaos::EObjectStateType::Dynamic, bAllowEvents)
959 Если (bIsLocalForce)
961   Объявляет — const Chaos::FRigidTransform3 CurrentTransform = Chaos::FParticleUtilitiesGT::GetActorWorldTransform(&BodyHandle);
962   Объявляет — const Chaos::FVec3 WorldPosition = CurrentTransform.TransformPosition(Position);
963   Объявляет — const Chaos::FVec3 WorldForce = CurrentTransform.TransformVector(Force);
964   Объявляет — const Chaos::FVec3 WorldTorque = Chaos::FVec3::CrossProduct(WorldPosition - WorldCOM, WorldForce);
965   Вызывает BodyHandle.AddForce(WorldForce)
966   Вызывает BodyHandle.AddTorque(WorldTorque)
968 Иначе
970   Объявляет — const Chaos::FVec3 WorldTorque = Chaos::FVec3::CrossProduct(Position - WorldCOM, Force);
971   Вызывает BodyHandle.AddForce(Force)
972   Вызывает BodyHandle.AddTorque(WorldTorque)
```

<a id="sym-1510744"></a>

## FChaosStateOps::AddRadialForce

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 976 · function

```
void FChaosStateOps::AddRadialForce(BodyHandleType & BodyHandle,const FVector & Origin,const float Radius,const float Strength,const uint8 Falloff,bool bAccelChange,bool bAllowSubstepping)
```

AST · строки 976–1022

```
978 Объявляет — Chaos::EObjectStateType ObjectState = BodyHandle.ObjectState();
979 Если (CHAOS_ENSURE(ObjectState == Chaos::EObjectStateType::Dynamic || ObjectState == Chaos::EObjectStateType::Sleeping))
981   Объявляет — const Chaos::FVec3 WorldCOM = Chaos::FParticleUtilitiesGT::GetCoMWorldPosition(&BodyHandle);
983   Объявляет — Chaos::FVec3 Direction = WorldCOM - Origin;
984   Объявляет — const Chaos::FReal Distance = Direction.Size();
985   Если (Distance > Radius)
987     Завершает вызов без значения
990   Объявляет — constexpr bool bAllowEvents = true;
991   Вызывает BodyHandle.SetObjectState(Chaos::EObjectStateType::Dynamic, bAllowEvents)
993   Если (Distance < 1e-4)
995     Записывает в Direction значение Chaos::FVec3(1, 0, 0)
997   Иначе
999     Записывает в Direction значение Direction.GetUnsafeNormal()
1001   Объявляет — Chaos::FVec3 Force(0, 0, 0);
1002   Вызывает CHAOS_ENSURE(Falloff < RIF_MAX)
1003   Если (Falloff == ERadialImpulseFalloff::RIF_Constant)
1005     Записывает в Force значение Strength * Direction
1007   Если (Falloff == ERadialImpulseFalloff::RIF_Linear)
1009     Записывает в Force значение (Radius - Distance) / Radius * Strength * Direction
1011   Если (bAccelChange)
1013     Объявляет — const Chaos::FReal Mass = BodyHandle.M();
1014     Объявляет — const Chaos::FVec3 Acceleration = Force * Mass;
1015     Вызывает BodyHandle.AddForce(Acceleration)
1017   Иначе
1019     Вызывает BodyHandle.AddForce(Force)
```

<a id="sym-1510745"></a>

## FChaosStateOps::AddTorque

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1024 · function

```
void FChaosStateOps::AddTorque(BodyHandleType & BodyHandle,const FVector & Torque,bool bAllowSubstepping,bool bAccelChange)
```

AST · строки 1024–1038

```
1026 Объявляет — Chaos::EObjectStateType ObjectState = BodyHandle.ObjectState();
1027 Если (CHAOS_ENSURE(ObjectState == Chaos::EObjectStateType::Dynamic || ObjectState == Chaos::EObjectStateType::Sleeping))
1029   Если (bAccelChange)
1031     Вызывает BodyHandle.AddTorque(Chaos::FParticleUtilitiesXR::GetWorldInertia(&BodyHandle) * Torque)
1033   Иначе
1035     Вызывает BodyHandle.AddTorque(Torque)
```

<a id="sym-1510746"></a>

## FChaosEngineInterface::AddImpulse_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1041 · function

```
void FChaosEngineInterface::AddImpulse_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InForce,bool bIsInternal)
```

AST · строки 1041–1054

```
1043 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
1045   Если (bIsInternal)
1047     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_Internal>::AddImpulse(*InActorReference->GetPhysicsThreadAPI(), InForce)
1049   Иначе
1051     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_External>::AddImpulse(InActorReference->GetGameThreadAPI(), InForce)
```

<a id="sym-1510747"></a>

## FChaosEngineInterface::AddAngularImpulseInRadians_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1056 · function

```
void FChaosEngineInterface::AddAngularImpulseInRadians_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InTorque,bool bIsInternal)
```

AST · строки 1056–1069

```
1058 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
1060   Если (bIsInternal)
1062     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_Internal>::AddAngularImpulseInRadians(*InActorReference->GetPhysicsThreadAPI(), InTorque)
1064   Иначе
1066     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_External>::AddAngularImpulseInRadians(InActorReference->GetGameThreadAPI(), InTorque)
```

<a id="sym-1510748"></a>

## FChaosEngineInterface::AddVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1071 · function

```
void FChaosEngineInterface::AddVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InVelocityDelta,bool bIsInternal)
```

AST · строки 1071–1084

```
1073 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
1075   Если (bIsInternal)
1077     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_Internal>::AddVelocity(*InActorReference->GetPhysicsThreadAPI(), InVelocityDelta)
1079   Иначе
1081     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_External>::AddVelocity(InActorReference->GetGameThreadAPI(), InVelocityDelta)
```

<a id="sym-1510749"></a>

## FChaosEngineInterface::AddAngularVelocityInRadians_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1086 · function

```
void FChaosEngineInterface::AddAngularVelocityInRadians_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InAngularVelocityDeltaRad,bool bIsInternal)
```

AST · строки 1086–1099

```
1088 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
1090   Если (bIsInternal)
1092     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_Internal>::AddAngularVelocityInRadians(*InActorReference->GetPhysicsThreadAPI(), InAngularVelocityDeltaRad)
1094   Иначе
1096     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_External>::AddAngularVelocityInRadians(InActorReference->GetGameThreadAPI(), InAngularVelocityDeltaRad)
```

<a id="sym-1510750"></a>

## FChaosEngineInterface::AddImpulseAtLocation_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1101 · function

```
void FChaosEngineInterface::AddImpulseAtLocation_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InImpulse,const FVector & InLocation,bool bIsInternal)
```

AST · строки 1101–1116

```
1103 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
1105   Если (bIsInternal)
1108     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_Internal>::AddImpulseAtLocation(*InActorReference->GetPhysicsThreadAPI(), InImpulse, InLocation)
1111   Иначе
1113     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_External>::AddImpulseAtLocation(InActorReference->GetGameThreadAPI(), InImpulse, InLocation)
```

<a id="sym-1510751"></a>

## FChaosEngineInterface::AddVelocityChangeImpulseAtLocation_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1118 · function

```
void FChaosEngineInterface::AddVelocityChangeImpulseAtLocation_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InVelocityDelta,const FVector & InLocation,bool bIsInternal)
```

AST · строки 1118–1131

```
1120 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
1122   Если (bIsInternal)
1124     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_Internal>::AddVelocityChangeImpulseAtLocation(*InActorReference->GetPhysicsThreadAPI(), InVelocityDelta, InLocation)
1126   Иначе
1128     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_External>::AddVelocityChangeImpulseAtLocation(InActorReference->GetGameThreadAPI(), InVelocityDelta, InLocation)
```

<a id="sym-1510752"></a>

## FChaosEngineInterface::AddRadialImpulse_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1133 · function

```
void FChaosEngineInterface::AddRadialImpulse_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InOrigin,float InRadius,float InStrength,ERadialImpulseFalloff InFalloff,bool bInVelChange,bool bIsInternal)
```

AST · строки 1133–1146

```
1135 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)) && ensure(InActorReference->GetGameThreadAPI().CanTreatAsRigid()))
1137   Если (bIsInternal)
1139     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_Internal>::AddRadialImpulse(*InActorReference->GetPhysicsThreadAPI(), InOrigin, InRadius, InStrength, InFalloff, bInVelChange)
1141   Иначе
1143     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_External>::AddRadialImpulse(InActorReference->GetGameThreadAPI(), InOrigin, InRadius, InStrength, InFalloff, bInVelChange)
```

<a id="sym-1510753"></a>

## FChaosEngineInterface::AddForce_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1148 · function

```
void FChaosEngineInterface::AddForce_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & Force,bool bAllowSubstepping,bool bAccelChange,bool bIsInternal)
```

AST · строки 1148–1161

```
1150 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
1152   Если (bIsInternal)
1154     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_Internal>::AddForce(*InActorReference->GetPhysicsThreadAPI(), Force, bAllowSubstepping, bAccelChange)
1156   Иначе
1158     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_External>::AddForce(InActorReference->GetGameThreadAPI(), Force, bAllowSubstepping, bAccelChange)
```

<a id="sym-1510754"></a>

## FChaosEngineInterface::AddForceAtPosition_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1163 · function

```
void FChaosEngineInterface::AddForceAtPosition_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & Force,const FVector & Position,bool bAllowSubstepping,bool bIsLocalForce,bool bIsInternal)
```

AST · строки 1163–1177

```
1165 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
1167   Если (bIsInternal)
1169     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_Internal>::AddForceAtPosition(*InActorReference->GetPhysicsThreadAPI(), Force, Position, bAllowSubstepping, bIsLocalForce)
1172   Иначе
1174     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_External>::AddForceAtPosition(InActorReference->GetGameThreadAPI(), Force, Position, bAllowSubstepping, bIsLocalForce)
```

<a id="sym-1510755"></a>

## FChaosEngineInterface::AddRadialForce_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1179 · function

```
void FChaosEngineInterface::AddRadialForce_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & Origin,const float Radius,const float Strength,const uint8 Falloff,bool bAccelChange,bool bAllowSubstepping,bool bIsInternal)
```

AST · строки 1179–1192

```
1181 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
1183   Если (bIsInternal)
1185     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_Internal>::AddRadialForce(*InActorReference->GetPhysicsThreadAPI(), Origin, Radius, Strength, Falloff, bAccelChange, bAllowSubstepping)
1187   Иначе
1189     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_External>::AddRadialForce(InActorReference->GetGameThreadAPI(), Origin, Radius, Strength, Falloff, bAccelChange, bAllowSubstepping)
```

<a id="sym-1510756"></a>

## FChaosEngineInterface::AddTorque_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1194 · function

```
void FChaosEngineInterface::AddTorque_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & Torque,bool bAllowSubstepping,bool bAccelChange,bool bIsInternal)
```

AST · строки 1194–1207

```
1196 Если (ensure(FChaosEngineInterface::IsValid(InActorReference)))
1198   Если (bIsInternal)
1200     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_Internal>::AddTorque(*InActorReference->GetPhysicsThreadAPI(), Torque, bAllowSubstepping, bAccelChange)
1202   Иначе
1204     Вызывает FChaosStateOps<Chaos::FRigidBodyHandle_External>::AddTorque(InActorReference->GetGameThreadAPI(), Torque, bAllowSubstepping, bAccelChange)
```

<a id="sym-1510757"></a>

## FChaosEngineInterface::IsGravityEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1209 · function

```
bool FChaosEngineInterface::IsGravityEnabled_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 1209–1212

```
1211 Возвращает InActorReference->GetGameThreadAPI().GravityEnabled()
```

<a id="sym-1510758"></a>

## FChaosEngineInterface::SetGravityEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1213 · function

```
void FChaosEngineInterface::SetGravityEnabled_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bEnabled)
```

AST · строки 1213–1216

```
1215 Вызывает InActorReference->GetGameThreadAPI().SetGravityEnabled(bEnabled)
```

<a id="sym-1510759"></a>

## FChaosEngineInterface::GetGravityGroupIndex_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1218 · function

```
int32 FChaosEngineInterface::GetGravityGroupIndex_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 1218–1221

```
1220 Возвращает InActorReference->GetGameThreadAPI().GravityGroupIndex()
```

<a id="sym-1510760"></a>

## FChaosEngineInterface::SetGravityGroupIndex_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1223 · function

```
void FChaosEngineInterface::SetGravityGroupIndex_AssumesLocked(const FPhysicsActorHandle & InActorReference,uint32 Index)
```

AST · строки 1223–1226

```
1225 Вызывает InActorReference->GetGameThreadAPI().SetGravityGroupIndex(Index)
```

<a id="sym-1510761"></a>

## FChaosEngineInterface::GetUpdateKinematicFromSimulation_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1228 · function

```
bool FChaosEngineInterface::GetUpdateKinematicFromSimulation_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 1228–1231

```
1230 Возвращает InActorReference->GetGameThreadAPI().UpdateKinematicFromSimulation()
```

<a id="sym-1510762"></a>

## FChaosEngineInterface::SetUpdateKinematicFromSimulation_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1232 · function

```
void FChaosEngineInterface::SetUpdateKinematicFromSimulation_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bUpdateKinematicFromSimulation)
```

AST · строки 1232–1235

```
1234 Вызывает InActorReference->GetGameThreadAPI().SetUpdateKinematicFromSimulation(bUpdateKinematicFromSimulation)
```

<a id="sym-1510763"></a>

## FChaosEngineInterface::GetGyroscopicTorqueEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1237 · function

```
bool FChaosEngineInterface::GetGyroscopicTorqueEnabled_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 1237–1240

```
1239 Возвращает InActorReference->GetGameThreadAPI().GyroscopicTorqueEnabled()
```

<a id="sym-1510764"></a>

## FChaosEngineInterface::SetGyroscopicTorqueEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1241 · function

```
void FChaosEngineInterface::SetGyroscopicTorqueEnabled_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bGyroscopicTorqueEnabled)
```

AST · строки 1241–1244

```
1243 Вызывает InActorReference->GetGameThreadAPI().SetGyroscopicTorqueEnabled(bGyroscopicTorqueEnabled)
```

<a id="sym-1510765"></a>

## FChaosEngineInterface::SetOneWayInteraction_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1246 · function

```
void FChaosEngineInterface::SetOneWayInteraction_AssumesLocked(const FPhysicsActorHandle & InHandle,bool InOneWayInteraction)
```

AST · строки 1246–1249

```
1248 Вызывает InHandle->GetGameThreadAPI().SetOneWayInteraction(InOneWayInteraction)
```

<a id="sym-1510766"></a>

## FChaosEngineInterface::GetSleepEnergyThreshold_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1251 · function

```
float FChaosEngineInterface::GetSleepEnergyThreshold_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 1251–1254

```
1253 Возвращает 0
```

<a id="sym-1510767"></a>

## FChaosEngineInterface::SetSleepEnergyThreshold_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1255 · function

```
void FChaosEngineInterface::SetSleepEnergyThreshold_AssumesLocked(const FPhysicsActorHandle & InActorReference,float InEnergyThreshold)
```

AST · строки 1255–1257

```
1256 Пустое тело функции.
```

<a id="sym-1510768"></a>

## FChaosEngineInterface::SetSleepThresholdMultiplier_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1259 · function

```
void FChaosEngineInterface::SetSleepThresholdMultiplier_AssumesLocked(const FPhysicsActorHandle & InActorReference,float InThresholdMultiplier)
```

AST · строки 1259–1262

```
1261 Возвращает InActorReference->GetGameThreadAPI().SetSleepThresholdMultiplier(InThresholdMultiplier)
```

<a id="sym-1510769"></a>

## FChaosEngineInterface::SetMass_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1264 · function

```
void FChaosEngineInterface::SetMass_AssumesLocked(const FPhysicsActorHandle & InActorReference,float InMass)
```

AST · строки 1264–1275

```
1266 Объявляет — Chaos::FRigidBodyHandle_External& Body_External = InActorReference->GetGameThreadAPI();
1267 Вызывает Body_External.SetM(InMass)
1268 Если (CHAOS_ENSURE(!FMath::IsNearlyZero(InMass)))
1270   Вызывает Body_External.SetInvM(1./InMass)
1271 Иначе
1273   Вызывает Body_External.SetInvM(0)
```

<a id="sym-1510770"></a>

## FChaosEngineInterface::SetMassSpaceInertiaTensor_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1277 · function

```
void FChaosEngineInterface::SetMassSpaceInertiaTensor_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InTensor)
```

AST · строки 1277–1285

```
1279 Если (CHAOS_ENSURE(!FMath::IsNearlyZero(InTensor.X)) && CHAOS_ENSURE(!FMath::IsNearlyZero(InTensor.Y)) && CHAOS_ENSURE(!FMath::IsNearlyZero(InTensor.Z)))
1281   Объявляет — Chaos::FRigidBodyHandle_External& Body_External = InActorReference->GetGameThreadAPI();
1282   Вызывает Body_External.SetI(Chaos::TVec3<Chaos::FRealSingle>(InTensor.X,InTensor.Y,InTensor.Z))
1283   Вызывает Body_External.SetInvI(Chaos::TVec3<Chaos::FRealSingle>(1./InTensor.X,1./InTensor.Y,1./InTensor.Z))
```

<a id="sym-1510771"></a>

## FChaosEngineInterface::SetComLocalPose_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1287 · function

```
void FChaosEngineInterface::SetComLocalPose_AssumesLocked(const FPhysicsActorHandle & InHandle,const FTransform & InComLocalPose)
```

AST · строки 1287–1292

```
1289 Объявляет — Chaos::FRigidBodyHandle_External& Body_External = InHandle->GetGameThreadAPI();
1290 Вызывает Body_External.SetCenterOfMass(InComLocalPose.GetLocation())
1291 Вызывает Body_External.SetRotationOfMass(InComLocalPose.GetRotation())
```

<a id="sym-1510772"></a>

## FChaosEngineInterface::IsInertiaConditioningEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1294 · function

```
bool FChaosEngineInterface::IsInertiaConditioningEnabled_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

AST · строки 1294–1297

```
1296 Возвращает InActorReference->GetGameThreadAPI().InertiaConditioningEnabled()
```

<a id="sym-1510773"></a>

## FChaosEngineInterface::SetInertiaConditioningEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1298 · function

```
void FChaosEngineInterface::SetInertiaConditioningEnabled_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bEnabled)
```

AST · строки 1298–1301

```
1300 Вызывает InActorReference->GetGameThreadAPI().SetInertiaConditioningEnabled(bEnabled)
```

<a id="sym-1510774"></a>

## FChaosEngineInterface::SetIsSimulationShape

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1303 · function

```
void FChaosEngineInterface::SetIsSimulationShape(const FPhysicsShapeHandle & InShape,bool bIsSimShape)
```

Передаёт управление InShape.Shape->SetSimEnabled с аргументами bIsSimShape. Сам вызов записан как отдельная инструкция.

AST · строки 1303–1306

```
1305 Вызывает InShape.Shape->SetSimEnabled(bIsSimShape)
```

<a id="sym-1510775"></a>

## FChaosEngineInterface::SetIsProbeShape

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1308 · function

```
void FChaosEngineInterface::SetIsProbeShape(const FPhysicsShapeHandle & InShape,bool bIsProbeShape)
```

Передаёт управление InShape.Shape->SetIsProbe с аргументами bIsProbeShape. Сам вызов записан как отдельная инструкция.

AST · строки 1308–1311

```
1310 Вызывает InShape.Shape->SetIsProbe(bIsProbeShape)
```

<a id="sym-1510776"></a>

## FChaosEngineInterface::SetIsQueryShape

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1313 · function

```
void FChaosEngineInterface::SetIsQueryShape(const FPhysicsShapeHandle & InShape,bool bIsQueryShape)
```

Передаёт управление InShape.Shape->SetQueryEnabled с аргументами bIsQueryShape. Сам вызов записан как отдельная инструкция.

AST · строки 1313–1316

```
1315 Вызывает InShape.Shape->SetQueryEnabled(bIsQueryShape)
```

<a id="sym-1510777"></a>

## FChaosEngineInterface::GetStabilizationEnergyThreshold_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1318 · function

```
float FChaosEngineInterface::GetStabilizationEnergyThreshold_AssumesLocked(const FPhysicsActorHandle & InHandle)
```

AST · строки 1318–1322

```
1321 Возвращает 0.0f
```

<a id="sym-1510778"></a>

## FChaosEngineInterface::SetStabilizationEnergyThreshold_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1324 · function

```
void FChaosEngineInterface::SetStabilizationEnergyThreshold_AssumesLocked(const FPhysicsActorHandle & InHandle,float InThreshold)
```

AST · строки 1324–1327

```
1325 Пустое тело функции.
```

<a id="sym-1510779"></a>

## FChaosEngineInterface::SetSolverPositionIterationCount_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1329 · function

```
void FChaosEngineInterface::SetSolverPositionIterationCount_AssumesLocked(const FPhysicsActorHandle & InHandle,int32 InSolverIterationCount)
```

AST · строки 1329–1333

```
1331 Объявляет — Chaos::FRigidBodyHandle_External& Body_External = InHandle->GetGameThreadAPI();
1332 Вызывает Body_External.SetPositionSolverIterationCount(InSolverIterationCount)
```

<a id="sym-1510780"></a>

## FChaosEngineInterface::SetSolverVelocityIterationCount_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1335 · function

```
void FChaosEngineInterface::SetSolverVelocityIterationCount_AssumesLocked(const FPhysicsActorHandle & InHandle,int32 InSolverIterationCount)
```

AST · строки 1335–1339

```
1337 Объявляет — Chaos::FRigidBodyHandle_External& Body_External = InHandle->GetGameThreadAPI();
1338 Вызывает Body_External.SetVelocitySolverIterationCount(InSolverIterationCount)
```

<a id="sym-1510781"></a>

## FChaosEngineInterface::SetSolverProjectionIterationCount_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1341 · function

```
void FChaosEngineInterface::SetSolverProjectionIterationCount_AssumesLocked(const FPhysicsActorHandle & InHandle,int32 InSolverIterationCount)
```

AST · строки 1341–1345

```
1343 Объявляет — Chaos::FRigidBodyHandle_External& Body_External = InHandle->GetGameThreadAPI();
1344 Вызывает Body_External.SetProjectionSolverIterationCount(InSolverIterationCount)
```

<a id="sym-1510782"></a>

## FChaosEngineInterface::GetWakeCounter_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1348 · function

```
float FChaosEngineInterface::GetWakeCounter_AssumesLocked(const FPhysicsActorHandle & InHandle)
```

AST · строки 1348–1352

```
1351 Возвращает 0.0f
```

<a id="sym-1510783"></a>

## FChaosEngineInterface::SetWakeCounter_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1354 · function

```
void FChaosEngineInterface::SetWakeCounter_AssumesLocked(const FPhysicsActorHandle & InHandle,float InWakeCounter)
```

AST · строки 1354–1357

```
1355 Пустое тело функции.
```

<a id="sym-1510784"></a>

## FChaosEngineInterface::SetInitialized_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1359 · function

```
void FChaosEngineInterface::SetInitialized_AssumesLocked(const FPhysicsActorHandle & InHandle,bool InInitialized)
```

AST · строки 1359–1367

```
1362 Объявляет — Chaos::FPBDRigidParticle* Rigid = InHandle->GetParticle_LowLevel()->CastToRigidParticle();
1363 Если (Rigid)
1365   Вызывает Rigid->SetInitialized(InInitialized)
```

<a id="sym-1510785"></a>

## FChaosEngineInterface::GetResourceSizeEx

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1369 · function

```
SIZE_T FChaosEngineInterface::GetResourceSizeEx(const FPhysicsActorHandle & InActorRef)
```

Возвращает результат sizeof с аргументами FPhysicsActorHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1369–1372

```
1371 Возвращает sizeof(FPhysicsActorHandle)
```

<a id="sym-1510786"></a>

## FChaosEngineInterface::CreateConstraint

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1375 · function

```
FPhysicsConstraintHandle FChaosEngineInterface::CreateConstraint(Chaos::FPhysicsObject * Body1,Chaos::FPhysicsObject * Body2,const FTransform & InLocalFrame1,const FTransform & InLocalFrame2)
```

AST · строки 1375–1467

```
1377 Объявляет — FPhysicsConstraintHandle ConstraintRef;
1379 Если (bEnableChaosJointConstraints)
1381   Объявляет — Chaos::FPhysicsSolver* Solver1 = Chaos::FPhysicsObjectInterface::GetSolver({ &Body1, 1 });
1382   Объявляет — Chaos::FPhysicsSolver* Solver2 = Chaos::FPhysicsObjectInterface::GetSolver({ &Body2, 1 });
1384   Если (Body1 && Body2 && Solver1 && Solver2)
1386     Вызывает LLM_SCOPE(ELLMTag::ChaosConstraint)
1388     Объявляет — auto* JointConstraint = new Chaos::FJointConstraint();
1389     Записывает в ConstraintRef.Constraint значение JointConstraint
1391     Вызывает JointConstraint->SetPhysicsBodies({ Body1, Body2 })
1392     Вызывает JointConstraint->SetJointTransforms({ InLocalFrame1,InLocalFrame2 })
1394     Вызывает checkSlow(Solver1 == Solver2)
1395     Вызывает Solver1->RegisterObject(JointConstraint)
1397   Иначе
1397     Если (Body1 || Body2)
1399       Вызывает LLM_SCOPE(ELLMTag::ChaosConstraint)
1401       Объявляет — Chaos::FPhysicsObject* ValidObject = Body1;
1402       Объявляет — Chaos::FPhysicsSolver* ValidSolver = Solver1;
1403       Объявляет — bool bSwapped = false;
1404       Если (!ValidObject || !ValidSolver)
1406         Записывает в bSwapped значение true
1407         Записывает в ValidObject значение Body2
1408         Записывает в ValidSolver значение Solver2
1411       Если (ValidSolver)
1413         Объявляет — FChaosScene* Scene = PhysicsObjectPhysicsCoreInterface::GetScene({ &ValidObject, 1 });
1416         Объявляет — FPhysicsActorHandle KinematicEndPoint;
1417         Объявляет — FActorCreationParams Params;
1418         Записывает в Params.bSimulatePhysics значение false
1419         Записывает в Params.bQueryOnly значение false
1420         Записывает в Params.Scene значение Scene
1421         Записывает в Params.bStatic значение false
1422         Записывает в Params.InitialTM значение FTransform::Identity
1424         Ветка препроцессора — #if CHAOS_DEBUG_NAME
1425           Объявляет — TAnsiStringBuilder<256> EndPointDebugNameBuilder;
1426           Вызывает EndPointDebugNameBuilder.Appendf("Constraint Kinematic Endpoint - [%s]", TCHAR_TO_ANSI(*Chaos::FPhysicsObjectInterface::GetDebugName(ValidObject)))
1428           Записывает в Params.DebugName значение EndPointDebugNameBuilder.GetData()
1431         Вызывает FChaosEngineInterface::CreateActor(Params, KinematicEndPoint)
1434         Объявляет — auto Sphere = MakeImplicitObjectPtr<Chaos::FImplicitSphere3>(FVector(0, 0, 0), 0);
1435         Вызывает KinematicEndPoint->GetGameThreadAPI().SetGeometry(Sphere)
1436         Вызывает KinematicEndPoint->GetGameThreadAPI().SetUserData(nullptr)
1438         Объявляет — auto* JointConstraint = new Chaos::FJointConstraint();
1439         Вызывает JointConstraint->SetKinematicEndPoint(KinematicEndPoint, Scene->GetSolver())
1440         Записывает в ConstraintRef.Constraint значение JointConstraint
1443         Перебор — for (const TUniquePtr<Chaos::FPerShapeData>& Shape : KinematicEndPoint->GetGameThreadAPI().ShapesArray())
1445           Объявляет — Chaos::FCollisionData CollisionData = Shape->GetCollisionData();
1446           Записывает в CollisionData.bQueryCollision значение false
1447           Записывает в CollisionData.bSimCollision значение false
1448           Вызывает Shape->SetCollisionData(CollisionData)
1451         Вызывает JointConstraint->SetPhysicsBodies({ ValidObject, KinematicEndPoint->GetPhysicsObject() })
1453         Объявляет — Chaos::FTransformPair TransformPair = { InLocalFrame1, InLocalFrame2 };
1454         Если (bSwapped)
1456           Вызывает Swap(TransformPair[0], TransformPair[1])
1458         Вызывает JointConstraint->SetJointTransforms(TransformPair)
1460         Вызывает checkSlow(ValidSolver == KinematicEndPoint->GetSolver<Chaos::FPhysicsSolver>())
1461         Вызывает ValidSolver->RegisterObject(JointConstraint)
1466 Возвращает ConstraintRef
```

<a id="sym-1510787"></a>

## FChaosEngineInterface::CreateConstraint

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1469 · function

```
FPhysicsConstraintHandle FChaosEngineInterface::CreateConstraint(const FPhysicsActorHandle & InActorRef1,const FPhysicsActorHandle & InActorRef2,const FTransform & InLocalFrame1,const FTransform & InLocalFrame2)
```

AST · строки 1469–1474

```
1471 Объявляет — Chaos::FPhysicsObject* Body1 = InActorRef1 ? InActorRef1->GetPhysicsObject() : nullptr;
1472 Объявляет — Chaos::FPhysicsObject* Body2 = InActorRef2 ? InActorRef2->GetPhysicsObject() : nullptr;
1473 Возвращает FChaosEngineInterface::CreateConstraint(Body1, Body2, InLocalFrame1, InLocalFrame2)
```

<a id="sym-1510788"></a>

## FChaosEngineInterface::CreateSuspension

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1476 · function

```
FPhysicsConstraintHandle FChaosEngineInterface::CreateSuspension(const FPhysicsActorHandle & InActorRef,const FVector & InLocalFrame)
```

AST · строки 1476–1480

```
1478 Объявляет — Chaos::FPhysicsObject* Body = InActorRef ? InActorRef->GetPhysicsObject() : nullptr;
1479 Возвращает FChaosEngineInterface::CreateSuspension(Body, InLocalFrame)
```

<a id="sym-1510789"></a>

## FChaosEngineInterface::CreateSuspension

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1482 · function

```
FPhysicsConstraintHandle FChaosEngineInterface::CreateSuspension(Chaos::FPhysicsObject * Body,const FVector & InLocalFrame)
```

AST · строки 1482–1507

```
1484 Объявляет — FPhysicsConstraintHandle ConstraintRef;
1486 Если (bEnableChaosJointConstraints)
1488   Если (Body)
1490     Объявляет — Chaos::FPhysicsSolver* Solver = Chaos::FPhysicsObjectInterface::GetSolver({ &Body, 1 });
1492     Если (Solver)
1494       Вызывает LLM_SCOPE(ELLMTag::ChaosConstraint)
1496       Объявляет — auto* SuspensionConstraint = new Chaos::FSuspensionConstraint();
1497       Записывает в ConstraintRef.Constraint значение SuspensionConstraint
1499       Вызывает SuspensionConstraint->SetPhysicsBody(Body)
1500       Вызывает SuspensionConstraint->SetLocation(InLocalFrame)
1502       Вызывает Solver->RegisterObject(SuspensionConstraint)
1506 Возвращает ConstraintRef
```

<a id="sym-1510790"></a>

## FChaosEngineInterface::SetConstraintUserData

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1510 · function

```
void FChaosEngineInterface::SetConstraintUserData(const FPhysicsConstraintHandle & InConstraintRef,void * InUserData)
```

AST · строки 1510–1519

```
1512 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1514   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1516     Вызывает Constraint->SetUserData(InUserData)
```

<a id="sym-1510791"></a>

## FChaosEngineInterface::ReleaseConstraint

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1521 · function

```
void FChaosEngineInterface::ReleaseConstraint(FPhysicsConstraintHandle & InConstraintRef)
```

AST · строки 1521–1563

```
1523 Объявляет — using namespace Chaos;
1524 Если (bEnableChaosJointConstraints)
1526   Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1528     Если (FJointConstraint* Constraint = static_cast<FJointConstraint*>(InConstraintRef.Constraint))
1530       Если (FJointConstraintPhysicsProxy* Proxy = Constraint->GetProxy<FJointConstraintPhysicsProxy>())
1532         Вызывает check(Proxy->GetSolver<FPhysicsSolver>())
1533         Объявляет — FPhysicsSolver* Solver = Proxy->GetSolver<FPhysicsSolver>();
1536         Если (FChaosScene* Scene = FChaosEngineInterface::GetCurrentScene(Constraint->GetKinematicEndPoint()))
1538           Вызывает Scene->RemoveActorFromAccelerationStructure(Constraint->GetKinematicEndPoint())
1540         Вызывает Solver->UnregisterObject(Constraint)
1542         Записывает в InConstraintRef.Constraint значение nullptr
1546   Иначе
1546     Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(EConstraintType::SuspensionConstraintType))
1548       Если (Chaos::FSuspensionConstraint* Constraint = static_cast<FSuspensionConstraint*>(InConstraintRef.Constraint))
1550         Если (FSuspensionConstraintPhysicsProxy* Proxy = Constraint->GetProxy<FSuspensionConstraintPhysicsProxy>())
1552           Вызывает check(Proxy->GetSolver<FPhysicsSolver>())
1553           Объявляет — FPhysicsSolver* Solver = Proxy->GetSolver<FPhysicsSolver>();
1555           Вызывает Solver->UnregisterObject(Constraint)
1557           Записывает в InConstraintRef.Constraint значение nullptr
```

<a id="sym-1510792"></a>

## FChaosEngineInterface::GetLocalPose

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1565 · function

```
FTransform FChaosEngineInterface::GetLocalPose(const FPhysicsConstraintHandle & InConstraintRef,EConstraintFrame::Type InFrame)
```

AST · строки 1565–1583

```
1567 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1569   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1571     Объявляет — const Chaos::FTransformPair& M = Constraint->GetJointTransforms();
1572     Если (InFrame == EConstraintFrame::Frame1)
1574       Возвращает M[0]
1576     Иначе
1576       Если (InFrame == EConstraintFrame::Frame2)
1578         Возвращает M[1]
1582 Возвращает FTransform::Identity
```

<a id="sym-1510793"></a>

## GetParticleFromProxy

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1586 · function

```
Chaos::FGeometryParticle * GetParticleFromProxy(IPhysicsProxyBase * ProxyBase)
```

AST · строки 1586–1596

```
1588 Если (ProxyBase)
1590   Если (ProxyBase->GetType() == EPhysicsProxyType::SingleParticleProxy)
1592     Возвращает ((Chaos::FSingleParticlePhysicsProxy*)ProxyBase)->GetParticle_LowLevel()
1595 Возвращает nullptr
```

<a id="sym-1510794"></a>

## FChaosEngineInterface::GetGlobalPose

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1599 · function

```
FTransform FChaosEngineInterface::GetGlobalPose(const FPhysicsConstraintHandle & InConstraintRef,EConstraintFrame::Type InFrame)
```

AST · строки 1599–1625

```
1601 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1603   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1605     Объявляет — Chaos::FProxyBasePair BasePairs = Constraint->GetParticleProxies();
1606     Объявляет — const Chaos::FTransformPair& M = Constraint->GetJointTransforms();
1608     Если (InFrame == EConstraintFrame::Frame1)
1610       Если (Chaos::FGeometryParticle* Particle = GetParticleFromProxy(BasePairs[0]))
1612         Возвращает M[0] * FTransform(Particle->R(), Particle->X())
1615     Иначе
1615       Если (InFrame == EConstraintFrame::Frame2)
1617         Если (Chaos::FGeometryParticle* Particle = GetParticleFromProxy(BasePairs[1]))
1619           Возвращает M[1] * FTransform(Particle->R(), Particle->X())
1624 Возвращает FTransform::Identity
```

<a id="sym-1510795"></a>

## FChaosEngineInterface::GetLocation

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1627 · function

```
FVector FChaosEngineInterface::GetLocation(const FPhysicsConstraintHandle & InConstraintRef)
```

AST · строки 1627–1638

```
1629 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1631   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1633     Возвращает 0.5 * (GetGlobalPose(InConstraintRef, EConstraintFrame::Frame1).GetTranslation() + GetGlobalPose(InConstraintRef, EConstraintFrame::Frame2).GetTranslation())
1636 Возвращает FVector::ZeroVector
```

<a id="sym-1510796"></a>

## FChaosEngineInterface::GetForce

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1640 · function

```
void FChaosEngineInterface::GetForce(const FPhysicsConstraintHandle & InConstraintRef,FVector & OutLinForce,FVector & OutAngForce)
```

AST · строки 1640–1653

```
1642 Записывает в OutLinForce значение FVector::ZeroVector
1643 Записывает в OutAngForce значение FVector::ZeroVector
1645 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1647   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1649     Записывает в OutLinForce значение Constraint->GetOutputData().Force
1650     Записывает в OutAngForce значение Constraint->GetOutputData().Torque
```

<a id="sym-1510797"></a>

## FChaosEngineInterface::GetDriveLinearVelocity

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1655 · function

```
void FChaosEngineInterface::GetDriveLinearVelocity(const FPhysicsConstraintHandle & InConstraintRef,FVector & OutLinVelocity)
```

AST · строки 1655–1666

```
1657 Записывает в OutLinVelocity значение FVector::ZeroVector
1659 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1661   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1663     Записывает в OutLinVelocity значение Constraint->GetLinearDriveVelocityTarget()
```

<a id="sym-1510798"></a>

## FChaosEngineInterface::GetDriveAngularVelocity

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1668 · function

```
void FChaosEngineInterface::GetDriveAngularVelocity(const FPhysicsConstraintHandle & InConstraintRef,FVector & OutAngVelocity)
```

AST · строки 1668–1679

```
1670 Записывает в OutAngVelocity значение FVector::ZeroVector
1672 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1674   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1676     Записывает в OutAngVelocity значение Constraint->GetAngularDriveVelocityTarget()
```

<a id="sym-1510799"></a>

## GetConstraintBodiesRelativeTransform

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1681 · function

```
FTransform GetConstraintBodiesRelativeTransform(const FPhysicsConstraintHandle & InConstraintRef)
```

AST · строки 1681–1686

```
1683 Объявляет — const FTransform ChildTransform = FChaosEngineInterface::GetGlobalPose(InConstraintRef, EConstraintFrame::Frame1);
1684 Объявляет — const FTransform ParentTransform = FChaosEngineInterface::GetGlobalPose(InConstraintRef, EConstraintFrame::Frame2);
1685 Возвращает ChildTransform.GetRelativeTransform(ParentTransform)
```

<a id="sym-1510800"></a>

## FChaosEngineInterface::GetCurrentSwing1

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1688 · function

```
float FChaosEngineInterface::GetCurrentSwing1(const FPhysicsConstraintHandle & InConstraintRef)
```

AST · строки 1688–1691

```
1690 Возвращает GetConstraintBodiesRelativeTransform(InConstraintRef).GetRotation().GetTwistAngle(Chaos::FJointConstants::Swing1Axis())
```

<a id="sym-1510801"></a>

## FChaosEngineInterface::GetCurrentSwing2

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1693 · function

```
float FChaosEngineInterface::GetCurrentSwing2(const FPhysicsConstraintHandle & InConstraintRef)
```

AST · строки 1693–1696

```
1695 Возвращает GetConstraintBodiesRelativeTransform(InConstraintRef).GetRotation().GetTwistAngle(Chaos::FJointConstants::Swing2Axis())
```

<a id="sym-1510802"></a>

## FChaosEngineInterface::GetCurrentTwist

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1698 · function

```
float FChaosEngineInterface::GetCurrentTwist(const FPhysicsConstraintHandle & InConstraintRef)
```

AST · строки 1698–1701

```
1700 Возвращает GetConstraintBodiesRelativeTransform(InConstraintRef).GetRotation().GetTwistAngle(Chaos::FJointConstants::TwistAxis())
```

<a id="sym-1510803"></a>

## FChaosEngineInterface::SetCanVisualize

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1703 · function

```
void FChaosEngineInterface::SetCanVisualize(const FPhysicsConstraintHandle & InConstraintRef,bool bInCanVisualize)
```

AST · строки 1703–1706

```
1704 Пустое тело функции.
```

<a id="sym-1510804"></a>

## FChaosEngineInterface::SetCollisionEnabled

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1708 · function

```
void FChaosEngineInterface::SetCollisionEnabled(const FPhysicsConstraintHandle & InConstraintRef,bool bInCollisionEnabled)
```

AST · строки 1708–1717

```
1710 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1712   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1714     Вызывает Constraint->SetCollisionEnabled(bInCollisionEnabled)
```

<a id="sym-1510805"></a>

## FChaosEngineInterface::SetProjectionEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1719 · function

```
void FChaosEngineInterface::SetProjectionEnabled_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,bool bInProjectionEnabled,float InLinearAlpha,float InAngularAlpha,float InLinearTolerance,float InAngularToleranceDeg)
```

AST · строки 1719–1732

```
1721 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1723   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1725     Вызывает Constraint->SetProjectionEnabled(bInProjectionEnabled)
1726     Вызывает Constraint->SetProjectionLinearAlpha(InLinearAlpha)
1727     Вызывает Constraint->SetProjectionAngularAlpha(InAngularAlpha)
1728     Вызывает Constraint->SetProjectionLinearTolerance(InLinearTolerance)
1729     Вызывает Constraint->SetProjectionAngularTolerance(FMath::DegreesToRadians(InAngularToleranceDeg))
```

<a id="sym-1510806"></a>

## FChaosEngineInterface::SetShockPropagationEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1734 · function

```
void FChaosEngineInterface::SetShockPropagationEnabled_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,bool bInShockPropagationEnabled,float InShockPropagationAlpha)
```

AST · строки 1734–1744

```
1736 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1738   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1740     Вызывает Constraint->SetShockPropagationEnabled(bInShockPropagationEnabled)
1741     Вызывает Constraint->SetShockPropagationAlpha(InShockPropagationAlpha)
```

<a id="sym-1510807"></a>

## FChaosEngineInterface::SetParentDominates_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1746 · function

```
void FChaosEngineInterface::SetParentDominates_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,bool bInParentDominates)
```

AST · строки 1746–1761

```
1748 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1750   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1752     Если (bInParentDominates)
1754       Вызывает Constraint->SetParentInvMassScale(0.f)
1755     Иначе
1757       Вызывает Constraint->SetParentInvMassScale(1.f)
```

<a id="sym-1510808"></a>

## FChaosEngineInterface::SetMassConditioningEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1763 · function

```
void FChaosEngineInterface::SetMassConditioningEnabled_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,bool bInMassConditioningEnabled)
```

AST · строки 1763–1772

```
1765 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1767   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1769     Вызывает Constraint->SetMassConditioningEnabled(bInMassConditioningEnabled)
```

<a id="sym-1510809"></a>

## FChaosEngineInterface::SetUseLinearJointSolver_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1774 · function

```
void FChaosEngineInterface::SetUseLinearJointSolver_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,bool bInUseLinearJointSolver)
```

AST · строки 1774–1783

```
1776 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1778   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1780     Вызывает Constraint->SetUseLinearSolver(bInUseLinearJointSolver)
```

<a id="sym-1510810"></a>

## FChaosEngineInterface::SetBreakForces_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1785 · function

```
void FChaosEngineInterface::SetBreakForces_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float InLinearBreakForce,float InAngularBreakTorque)
```

AST · строки 1785–1795

```
1787 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1789   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1791     Вызывает Constraint->SetLinearBreakForce(InLinearBreakForce)
1792     Вызывает Constraint->SetAngularBreakTorque(InAngularBreakTorque)
```

<a id="sym-1510811"></a>

## FChaosEngineInterface::SetViolationCallbackThresholds_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1797 · function

```
void FChaosEngineInterface::SetViolationCallbackThresholds_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float InLinearViolationCallbackThreshold,float InAngularViolationCallbackThreshold)
```

AST · строки 1797–1807

```
1799 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1801   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1803     Вызывает Constraint->SetLinearViolationCallbackThreshold(InLinearViolationCallbackThreshold)
1804     Вызывает Constraint->SetAngularViolationCallbackThreshold(InAngularViolationCallbackThreshold)
```

<a id="sym-1510812"></a>

## FChaosEngineInterface::SetPlasticityLimits_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1809 · function

```
void FChaosEngineInterface::SetPlasticityLimits_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float InLinearPlasticityLimit,float InAngularPlasticityLimit,EConstraintPlasticityType InLinearPlasticityType)
```

AST · строки 1809–1820

```
1811 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1813   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1815     Вызывает Constraint->SetLinearPlasticityType((Chaos::EPlasticityType)InLinearPlasticityType)
1816     Вызывает Constraint->SetLinearPlasticityLimit(InLinearPlasticityLimit)
1817     Вызывает Constraint->SetAngularPlasticityLimit(InAngularPlasticityLimit)
```

<a id="sym-1510813"></a>

## FChaosEngineInterface::SetContactTransferScale_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1822 · function

```
void FChaosEngineInterface::SetContactTransferScale_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float InContactTransferScale)
```

AST · строки 1822–1831

```
1824 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1826   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1828     Вызывает Constraint->SetContactTransferScale(InContactTransferScale)
```

<a id="sym-1510814"></a>

## FChaosEngineInterface::SetLocalPose

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1833 · function

```
void FChaosEngineInterface::SetLocalPose(const FPhysicsConstraintHandle & InConstraintRef,const FTransform & InPose,EConstraintFrame::Type InFrame)
```

AST · строки 1833–1851

```
1835 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1837   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1839     Объявляет — Chaos::FTransformPair JointTransforms = Constraint->GetJointTransforms();
1840     Если (InFrame == EConstraintFrame::Frame1)
1842       Записывает в JointTransforms[0] значение InPose
1844     Иначе
1846       Записывает в JointTransforms[1] значение InPose
1848     Вызывает Constraint->SetJointTransforms(JointTransforms)
```

<a id="sym-1510815"></a>

## FChaosEngineInterface::SetDrivePosition

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1853 · function

```
void FChaosEngineInterface::SetDrivePosition(const FPhysicsConstraintHandle & InConstraintRef,const FVector & InPosition)
```

AST · строки 1853–1862

```
1855 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1857   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1859     Вызывает Constraint->SetLinearDrivePositionTarget(InPosition)
```

<a id="sym-1510816"></a>

## FChaosEngineInterface::SetDriveOrientation

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1864 · function

```
void FChaosEngineInterface::SetDriveOrientation(const FPhysicsConstraintHandle & InConstraintRef,const FQuat & InOrientation)
```

AST · строки 1864–1873

```
1866 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1868   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1870     Вызывает Constraint->SetAngularDrivePositionTarget(InOrientation)
```

<a id="sym-1510817"></a>

## FChaosEngineInterface::SetDriveLinearVelocity

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1875 · function

```
void FChaosEngineInterface::SetDriveLinearVelocity(const FPhysicsConstraintHandle & InConstraintRef,const FVector & InLinVelocity)
```

AST · строки 1875–1884

```
1877 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1879   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1881     Вызывает Constraint->SetLinearDriveVelocityTarget(InLinVelocity)
```

<a id="sym-1510818"></a>

## FChaosEngineInterface::SetDriveAngularVelocity

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1886 · function

```
void FChaosEngineInterface::SetDriveAngularVelocity(const FPhysicsConstraintHandle & InConstraintRef,const FVector & InAngVelocity)
```

AST · строки 1886–1895

```
1888 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1890   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1892     Вызывает Constraint->SetAngularDriveVelocityTarget(InAngVelocity)
```

<a id="sym-1510819"></a>

## FChaosEngineInterface::SetTwistLimit

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1897 · function

```
void FChaosEngineInterface::SetTwistLimit(const FPhysicsConstraintHandle & InConstraintRef,float InLowerLimit,float InUpperLimit,float InContactDistance)
```

AST · строки 1897–1909

```
1899 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1901   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1903     Объявляет — Chaos::FVec3 Limit = Constraint->GetAngularLimits();
1904     Записывает в Limit[(int32)Chaos::EJointAngularConstraintIndex::Twist] значение FMath::DegreesToRadians(InUpperLimit - InLowerLimit)
1905     Вызывает Constraint->SetAngularLimits(Limit)
1906     Вызывает Constraint->SetTwistContactDistance(InContactDistance)
```

<a id="sym-1510820"></a>

## FChaosEngineInterface::SetSwingLimit

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1911 · function

```
void FChaosEngineInterface::SetSwingLimit(const FPhysicsConstraintHandle & InConstraintRef,float InYLimit,float InZLimit,float InContactDistance)
```

AST · строки 1911–1924

```
1913 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1915   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1917     Объявляет — Chaos::FVec3 Limit = Constraint->GetAngularLimits();
1918     Записывает в Limit[(int32)Chaos::EJointAngularConstraintIndex::Swing1] значение FMath::DegreesToRadians(InYLimit)
1919     Записывает в Limit[(int32)Chaos::EJointAngularConstraintIndex::Swing2] значение FMath::DegreesToRadians(InZLimit)
1920     Вызывает Constraint->SetAngularLimits(Limit)
1921     Вызывает Constraint->SetSwingContactDistance(InContactDistance)
```

<a id="sym-1510821"></a>

## FChaosEngineInterface::SetLinearLimit

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1926 · function

```
void FChaosEngineInterface::SetLinearLimit(const FPhysicsConstraintHandle & InConstraintRef,float InLinearLimit)
```

AST · строки 1926–1935

```
1928 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1930   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1932     Вызывает Constraint->SetLinearLimit(InLinearLimit)
```

<a id="sym-1510822"></a>

## FChaosEngineInterface::IsBroken

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1937 · function

```
bool FChaosEngineInterface::IsBroken(const FPhysicsConstraintHandle & InConstraintRef)
```

AST · строки 1937–1947

```
1939 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
1941   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
1943     Возвращает Constraint->GetOutputData().bIsBroken
1946 Возвращает false
```

<a id="sym-1510823"></a>

## FChaosEngineInterface::SetGeometry

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1950 · function

```
void FChaosEngineInterface::SetGeometry(FPhysicsShapeHandle & InShape,Chaos::FImplicitObjectPtr && InGeometry)
```

AST · строки 1950–1987

```
1952 Объявляет — using namespace Chaos;
1956 Объявляет — const FShapesArray& ShapeArray = InShape.ActorRef->GetGameThreadAPI().ShapesArray();
1958 Объявляет — TArray<Chaos::FImplicitObjectPtr> NewGeometry;
1959 Вызывает NewGeometry.Reserve(ShapeArray.Num())
1961 Объявляет — int32 ShapeIdx = 0;
1962 Перебор — for (const TUniquePtr<Chaos::FPerShapeData>& Shape : ShapeArray)
1964   Если (Shape.Get() == InShape.Shape)
1966     Вызывает NewGeometry.Emplace(MoveTemp(InGeometry))
1968   Иначе
1970     Вызывает NewGeometry.Emplace(Shape->GetGeometry()->CopyGeometry())
1973   Операция — ShapeIdx++
1976 Если (ensure(NewGeometry.Num() == ShapeArray.Num()))
1978   Объявляет — Chaos::FImplicitObjectPtr ImplicitUnion = MakeImplicitObjectPtr<Chaos::FImplicitObjectUnion>(MoveTemp(NewGeometry));
1979   Вызывает InShape.ActorRef->GetGameThreadAPI().SetGeometry(ImplicitUnion)
1981   Объявляет — FChaosScene* Scene = FChaosEngineInterface::GetCurrentScene(InShape.ActorRef);
1982   Если (ensure(Scene))
1984     Вызывает Scene->UpdateActorInAccelerationStructure(InShape.ActorRef)
```

<a id="sym-1510824"></a>

## FChaosEngineInterface::CloneShape

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1990 · function

```
FPhysicsShapeHandle FChaosEngineInterface::CloneShape(const FPhysicsShapeHandle & InShape)
```

AST · строки 1990–1994

```
1992 Объявляет — FPhysicsActorHandle NewActor = nullptr;
1993 Возвращает {InShape.Shape,NewActor}
```

<a id="sym-1510825"></a>

## FChaosEngineInterface::GetGeometryCollection

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 1996 · function

```
FPhysicsGeometryCollection_Chaos FChaosEngineInterface::GetGeometryCollection(const FPhysicsShapeHandle & InShape)
```

AST · строки 1996–2000

```
1998 Объявляет — FPhysicsGeometryCollection_Chaos NewCollection(InShape);
1999 Возвращает NewCollection
```

<a id="sym-1510826"></a>

## FChaosEngineInterface::GetGeometryCollection

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2002 · function

```
FPhysicsGeometryCollection_Chaos FChaosEngineInterface::GetGeometryCollection(const FPhysicsGeometry & InShape)
```

AST · строки 2002–2005

```
2004 Возвращает FPhysicsGeometryCollection_Chaos{ InShape }
```

<a id="sym-1510827"></a>

## FChaosEngineInterface::SetMaskFilter

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2007 · function

```
void FChaosEngineInterface::SetMaskFilter(const FPhysicsShapeHandle & InShape,FMaskFilter InFilter)
```

AST · строки 2007–2012

```
2009 Объявляет — Chaos::Filter::FShapeFilterData FilterData = GetShapeFilterData(InShape);
2010 Вызывает FilterData.SetMaskFilter(InFilter)
2011 Вызывает SetShapeFilterData(InShape, FilterData)
```

<a id="sym-1510828"></a>

## FChaosEngineInterface::GetSimulationFilter

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2014 · function

```
FCollisionFilterData FChaosEngineInterface::GetSimulationFilter(const FPhysicsShapeReference_Chaos & InShape)
```

AST · строки 2014–2023

```
2016 Если (ensure(InShape.Shape))
2018   Возвращает Chaos::Filter::FShapeFilterBuilder::GetLegacyShapeSimFilter(InShape.Shape->GetCombinedShapeFilterData())
2019 Иначе
2021   Возвращает FCollisionFilterData()
```

<a id="sym-1510829"></a>

## FChaosEngineInterface::GetQueryFilter

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2025 · function

```
FCollisionFilterData FChaosEngineInterface::GetQueryFilter(const FPhysicsShapeReference_Chaos & InShape)
```

AST · строки 2025–2034

```
2027 Если (ensure(InShape.Shape))
2029   Возвращает Chaos::Filter::FShapeFilterBuilder::GetLegacyShapeQueryFilter(InShape.Shape->GetCombinedShapeFilterData())
2030 Иначе
2032   Возвращает FCollisionFilterData()
```

<a id="sym-1510830"></a>

## FChaosEngineInterface::GetShapeFilterData

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2036 · function

```
Chaos::Filter::FShapeFilterData FChaosEngineInterface::GetShapeFilterData(const FPhysicsShapeHandle & InShape)
```

AST · строки 2036–2046

```
2038 Если (ensure(InShape.Shape))
2040   Возвращает InShape.Shape->GetShapeFilterData()
2042 Иначе
2044   Возвращает Chaos::Filter::FShapeFilterData()
```

<a id="sym-1510831"></a>

## FChaosEngineInterface::GetFilterInstanceData

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2048 · function

```
Chaos::Filter::FInstanceData FChaosEngineInterface::GetFilterInstanceData(const FPhysicsShapeHandle & InShape)
```

AST · строки 2048–2058

```
2050 Если (ensure(InShape.Shape))
2052   Возвращает InShape.Shape->GetFilterInstanceData()
2054 Иначе
2056   Возвращает Chaos::Filter::FInstanceData()
```

<a id="sym-1510832"></a>

## FChaosEngineInterface::GetCombinedShapeFilterData

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2060 · function

```
Chaos::Filter::FCombinedShapeFilterData FChaosEngineInterface::GetCombinedShapeFilterData(const FPhysicsShapeHandle & InShape)
```

AST · строки 2060–2070

```
2062 Если (ensure(InShape.Shape))
2064   Возвращает InShape.Shape->GetCombinedShapeFilterData()
2066 Иначе
2068   Возвращает Chaos::Filter::FCombinedShapeFilterData()
```

<a id="sym-1510833"></a>

## FChaosEngineInterface::SetQueryFilter

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2072 · function

```
void FChaosEngineInterface::SetQueryFilter(const FPhysicsShapeReference_Chaos & InShapeRef,const FCollisionFilterData & InFilter)
```

AST · строки 2072–2077

```
2074 Объявляет — Chaos::Filter::FCombinedShapeFilterData CombinedShapeFilter = GetCombinedShapeFilterData(InShapeRef);
2075 Вызывает Chaos::Filter::FShapeFilterBuilder::SetLegacyShapeQueryFilter(CombinedShapeFilter, InFilter)
2076 Вызывает SetCombinedShapeFilterData(InShapeRef, CombinedShapeFilter)
```

<a id="sym-1510834"></a>

## FChaosEngineInterface::SetSimulationFilter

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2079 · function

```
void FChaosEngineInterface::SetSimulationFilter(const FPhysicsShapeReference_Chaos & InShapeRef,const FCollisionFilterData & InFilter)
```

AST · строки 2079–2084

```
2081 Объявляет — Chaos::Filter::FCombinedShapeFilterData CombinedShapeFilter = GetCombinedShapeFilterData(InShapeRef);
2082 Вызывает Chaos::Filter::FShapeFilterBuilder::SetLegacyShapeSimFilter(CombinedShapeFilter, InFilter)
2083 Вызывает SetCombinedShapeFilterData(InShapeRef, CombinedShapeFilter)
```

<a id="sym-1510835"></a>

## FChaosEngineInterface::SetShapeFilterData

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2086 · function

```
void FChaosEngineInterface::SetShapeFilterData(const FPhysicsShapeHandle & InShapeRef,const Chaos::Filter::FShapeFilterData & InFilter)
```

Передаёт управление InShapeRef.Shape->SetShapeFilterData с аргументами InFilter. Сам вызов записан как отдельная инструкция.

AST · строки 2086–2089

```
2088 Вызывает InShapeRef.Shape->SetShapeFilterData(InFilter)
```

<a id="sym-1510836"></a>

## FChaosEngineInterface::SetFilterInstanceData

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2091 · function

```
void FChaosEngineInterface::SetFilterInstanceData(const FPhysicsShapeHandle & InShapeRef,const Chaos::Filter::FInstanceData & InFilter)
```

Передаёт управление InShapeRef.Shape->SetFilterInstanceData с аргументами InFilter. Сам вызов записан как отдельная инструкция.

AST · строки 2091–2094

```
2093 Вызывает InShapeRef.Shape->SetFilterInstanceData(InFilter)
```

<a id="sym-1510837"></a>

## FChaosEngineInterface::SetCombinedShapeFilterData

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2096 · function

```
void FChaosEngineInterface::SetCombinedShapeFilterData(const FPhysicsShapeReference_Chaos & InShapeRef,const Chaos::Filter::FCombinedShapeFilterData & InFilter)
```

Передаёт управление InShapeRef.Shape->SetCombinedShapeFilterData с аргументами InFilter. Сам вызов записан как отдельная инструкция.

AST · строки 2096–2099

```
2098 Вызывает InShapeRef.Shape->SetCombinedShapeFilterData(InFilter)
```

<a id="sym-1510838"></a>

## FChaosEngineInterface::IsSimulationShape

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2101 · function

```
bool FChaosEngineInterface::IsSimulationShape(const FPhysicsShapeHandle & InShape)
```

Возвращает результат InShape.Shape->GetSimEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2101–2104

```
2103 Возвращает InShape.Shape->GetSimEnabled()
```

<a id="sym-1510839"></a>

## FChaosEngineInterface::IsQueryShape

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2106 · function

```
bool FChaosEngineInterface::IsQueryShape(const FPhysicsShapeHandle & InShape)
```

AST · строки 2106–2111

```
2109 Вызывает CHAOS_ENSURE(false)
2110 Возвращает InShape.Shape->GetQueryEnabled()
```

<a id="sym-1510840"></a>

## FChaosEngineInterface::GetShapeType

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2113 · function

```
ECollisionShapeType FChaosEngineInterface::GetShapeType(const FPhysicsShapeReference_Chaos & InShapeRef)
```

AST · строки 2113–2116

```
2115 Возвращает ChaosInterface::GetImplicitType(*InShapeRef.Shape->GetGeometry())
```

<a id="sym-1510841"></a>

## FChaosEngineInterface::GetLocalTransform

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2118 · function

```
FTransform FChaosEngineInterface::GetLocalTransform(const FPhysicsShapeReference_Chaos & InShapeRef)
```

AST · строки 2118–2128

```
2121 Если (InShapeRef.Shape->GetGeometry()->GetType() == Chaos::ImplicitObjectType::Transformed && FChaosEngineInterface::IsValid(InShapeRef.ActorRef))
2123   Возвращает InShapeRef.Shape->GetGeometry()->GetObject<Chaos::TImplicitObjectTransformed<Chaos::FReal,3>>()->GetTransform()
2124 Иначе
2126   Возвращает FTransform()
```

<a id="sym-1510842"></a>

## FChaosEngineInterface::SetLocalTransform

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2130 · function

```
void FChaosEngineInterface::SetLocalTransform(const FPhysicsShapeHandle & InShape,const FTransform & NewLocalTransform)
```

AST · строки 2130–2175

```
2132 Объявляет — using namespace Chaos;
2134 Объявляет — FSingleParticlePhysicsProxy* Particle = InShape.ActorRef;
2135 Если (Particle)
2137   Объявляет — Chaos::FRigidBodyHandle_External& BodyHandle = Particle->GetGameThreadAPI();
2139   Объявляет — const FImplicitObjectRef CurrentGeom = BodyHandle.GetGeometry();
2140   Если (ensure(CurrentGeom && CurrentGeom->GetType() == FImplicitObjectUnion::StaticType()))
2142     Объявляет — const FImplicitObjectUnion* AsUnion = static_cast<const FImplicitObjectUnion*>(CurrentGeom);
2143     Объявляет — const int32 ShapeIndex = InShape.Shape->GetShapeIndex();
2144     Объявляет — const TArray<Chaos::FImplicitObjectPtr>& ObjectArray = AsUnion->GetObjects();
2146     Если (ensure(ShapeIndex < ObjectArray.Num()))
2148       Объявляет — TArray<Chaos::FImplicitObjectPtr> NewGeoms;
2149       Вызывает NewGeoms.Reserve(ObjectArray.Num())
2152       Объявляет — int32 CurrentIndex = 0;
2153       Перебор — for(const Chaos::FImplicitObjectPtr& Obj : ObjectArray)
2155         Если (CurrentIndex == ShapeIndex)
2157           Вызывает NewGeoms.Emplace(Utilities::DuplicateGeometryWithTransform(Obj.GetReference(), NewLocalTransform))
2159         Иначе
2161           Вызывает NewGeoms.Emplace(Obj->CopyGeometry())
2164         Операция — CurrentIndex++
2167       Если (ensure(NewGeoms.Num() == ObjectArray.Num()))
2169         Объявляет — Chaos::FImplicitObjectPtr ImplicitUnion = MakeImplicitObjectPtr<FImplicitObjectUnion>(MoveTemp(NewGeoms));
2170         Вызывает BodyHandle.SetGeometry(ImplicitUnion)
```

<a id="sym-1510843"></a>

## FChaosEngineInterface::SerializeParticleStateToBuffer

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2177 · function

```
void FChaosEngineInterface::SerializeParticleStateToBuffer(const FPhysicsActorHandle & InActorHandle,Chaos::FSerializedDataBuffer & OutSerializedData,Chaos::ESerializedDataContext DataContext)
```

AST · строки 2177–2227

```
2179 Если (!IsValid(InActorHandle))
2181   Вызывает UE_LOGF(LogChaos, Warning, "[%s]: Failed to serialize particle | Invalid Actor Handle.", __func__)
2182   Завершает вызов без значения
2185 Объявляет — using namespace Chaos;
2187 Объявляет — auto SerializeInternalStateToBuffer = [InActorHandle](FPBDRigidsSolver& Solver, FSerializedDataBuffer& OutData) { if (InActorHandle->GetHandle_LowLevel()) { Solver.GetSerializer().SerializeParticleStateToBuffer(InActorHandle->GetHandle_LowLevel(), OutData); } else { if (FSerializedDataBufferPtr PendingDataHandle = Solver.GetSerializer().PopPendingInternalSerializedStateForProxy(InActorHandle)) { OutData.GetDataAsByteArrayRef().Append(PendingDataHandle->GetDataAsByteArrayRef()); } else { SerializeParticleStateToBuffer(InActorHandle, OutData, ESerializedDataContext::External); UE_LOGF(LogChaos, Warning, "[%s]: Failed to get a valid Internal physics state. Falling back to the external state | Owner [%ls].", __func__, *GetNameSafe(InActorHandle->GetOwner())); } } };
2207 Если (FPBDRigidsSolver* Solver = InActorHandle->GetSolver<FPBDRigidsSolver>())
2209   Выбор ветви — switch (DataContext)
2211     Ветка ESerializedDataContext::External
2212       Вызывает Solver->GetSerializer().SerializeParticleStateToBuffer(InActorHandle->GetParticle_LowLevel(), OutSerializedData)
2213       Выходит из ближайшего цикла или switch — break;
2214     Ветка ESerializedDataContext::Internal
2215       Вызывает SerializeInternalStateToBuffer(*Solver, OutSerializedData)
2216       Выходит из ближайшего цикла или switch — break;
2217     Ветка ESerializedDataContext::Invalid
2218     Ветка ESerializedDataContext::Both
2219     Ветка default
2222       Вызывает UE_LOGF(LogChaos, Warning, "[%s]: Failed to serialize particle | Unsupported Data Context [%ls].", __func__, Chaos::LexToString(DataContext))
2223       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1510844"></a>

## FChaosEngineInterface::SerializeParticleStateToBuffer::__anon723836630202

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2188 · function

```
FChaosEngineInterface::SerializeParticleStateToBuffer::__anon723836630202(FPBDRigidsSolver& Solver, FSerializedDataBuffer& OutData)
```

Лямбда AST · строки 2188–2205

```
2187 Захват лямбды — [InActorHandle]
2189 Если (InActorHandle->GetHandle_LowLevel())
2191   Вызывает Solver.GetSerializer().SerializeParticleStateToBuffer(InActorHandle->GetHandle_LowLevel(), OutData)
2193 Иначе
2195   Если (FSerializedDataBufferPtr PendingDataHandle = Solver.GetSerializer().PopPendingInternalSerializedStateForProxy(InActorHandle))
2197     Вызывает OutData.GetDataAsByteArrayRef().Append(PendingDataHandle->GetDataAsByteArrayRef())
2199   Иначе
2201     Вызывает SerializeParticleStateToBuffer(InActorHandle, OutData, ESerializedDataContext::External)
2202     Вызывает UE_LOGF(LogChaos, Warning, "[%s]: Failed to get a valid Internal physics state. Falling back to the external state | Owner [%ls].", __func__, *GetNameSafe(InActorHandle->GetOwner()))
```

<a id="sym-1510845"></a>

## FChaosEngineInterface::ApplySerializedStateToParticle

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2229 · function

```
void FChaosEngineInterface::ApplySerializedStateToParticle(const FPhysicsActorHandle & InActorHandle,Chaos::FSerializedDataBufferPtr && InSerializedData,Chaos::ESerializedDataContext DataContext)
```

AST · строки 2229–2274

```
2231 Если (!IsValid(InActorHandle) || !InSerializedData)
2233   Завершает вызов без значения
2236 Объявляет — using namespace Chaos;
2238 Объявляет — auto ApplySerializedPTSerializedState = [&InActorHandle](FPBDRigidsSolver& Solver, Chaos::FSerializedDataBufferPtr&& InSerializedData) { if (FGeometryParticleHandle* ParticleHandle = InActorHandle->GetHandle_LowLevel()) { Solver.GetSerializer().ApplySerializedStateToParticle(ParticleHandle, *InSerializedData); } else { Solver.GetSerializer().PushPendingInternalSerializedStateForProxy(InActorHandle, MoveTemp(InSerializedData)); } };
2250 Если (FPBDRigidsSolver* Solver = InActorHandle->GetSolver<FPBDRigidsSolver>())
2252   Выбор ветви — switch (DataContext)
2254     Ветка ESerializedDataContext::External
2255       Вызывает Solver->GetSerializer().ApplySerializedStateToParticle(InActorHandle->GetParticle_LowLevel(), *InSerializedData)
2256       Выходит из ближайшего цикла или switch — break;
2257     Ветка ESerializedDataContext::Internal
2259       Вызывает ApplySerializedPTSerializedState(*Solver, MoveTemp(InSerializedData))
2260       Выходит из ближайшего цикла или switch — break;
2262     Ветка ESerializedDataContext::Both
2264       Вызывает Solver->GetSerializer().ApplySerializedStateToParticle(InActorHandle->GetParticle_LowLevel(), *InSerializedData)
2265       Вызывает ApplySerializedPTSerializedState(*Solver, MoveTemp(InSerializedData))
2266       Выходит из ближайшего цикла или switch — break;
2268     Ветка ESerializedDataContext::Invalid
2269     Ветка default
2270       Вызывает UE_LOGF(LogChaos, Warning, "[%s]: Failed to apply serialized state to particle | Unsupported Data Context [%ls].", __func__, Chaos::LexToString(DataContext))
2271       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1510846"></a>

## FChaosEngineInterface::ApplySerializedStateToParticle::__anon723836630302

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2239 · function

```
FChaosEngineInterface::ApplySerializedStateToParticle::__anon723836630302(FPBDRigidsSolver& Solver, Chaos::FSerializedDataBufferPtr&& InSerializedData)
```

Лямбда AST · строки 2239–2248

```
2238 Захват лямбды — [&InActorHandle]
2240 Если (FGeometryParticleHandle* ParticleHandle = InActorHandle->GetHandle_LowLevel())
2242   Вызывает Solver.GetSerializer().ApplySerializedStateToParticle(ParticleHandle, *InSerializedData)
2244 Иначе
2246   Вызывает Solver.GetSerializer().PushPendingInternalSerializedStateForProxy(InActorHandle, MoveTemp(InSerializedData))
```

<a id="sym-1510847"></a>

## FChaosEngineInterface::SerializeConstraintStateToBuffer

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2276 · function

```
void FChaosEngineInterface::SerializeConstraintStateToBuffer(const FPhysicsConstraintHandle & ConstraintHandle,Chaos::FSerializedDataBuffer & OutSerializedData,Chaos::ESerializedDataContext DataContext)
```

AST · строки 2276–2336

```
2278 Если (!ConstraintHandle.IsValid())
2280   Вызывает UE_LOGF(LogChaos, Warning, "[%s]: Failed to constraint particle | Invalid Actor Handle.", __func__)
2281   Завершает вызов без значения
2284 Объявляет — using namespace Chaos;
2286 Объявляет — IPhysicsProxyBase* Proxy = ConstraintHandle.Constraint->GetProxy();
2288 Если (FPBDRigidsSolver* Solver = Proxy ? Proxy->GetSolver<FPBDRigidsSolver>() : nullptr)
2290   Объявляет — const bool bIsConstraintProxy = Proxy->GetType() == EPhysicsProxyType::CharacterGroundConstraintType || Proxy->GetType() == EPhysicsProxyType::JointConstraintType || Proxy->GetType() == EPhysicsProxyType::SuspensionConstraintType;
2293   Если (!ensure(bIsConstraintProxy))
2295     Завершает вызов без значения
2298   Объявляет — auto SerializeInternalStateToBuffer = [&ConstraintHandle](IPhysicsProxyBase* Proxy, FPBDRigidsSolver& Solver, FSerializedDataBuffer& OutData) { if (FConstraintHandle* PTConstraintHandle = static_cast<FConstraintHandle*>(Proxy->GetHandleUnsafe())) { Solver.GetSerializer().SerializeConstraintStateToBuffer(PTConstraintHandle, OutData); } else { if (FSerializedDataBufferPtr PendingDataHandle = Solver.GetSerializer().PopPendingInternalSerializedStateForProxy(Proxy)) { OutData.GetDataAsByteArrayRef().Append(PendingDataHandle->GetDataAsByteArrayRef()); } else { SerializeConstraintStateToBuffer(ConstraintHandle, OutData, ESerializedDataContext::External); UE_LOGF(LogChaos, Warning, "[%s]: Failed to get a valid Internal physics state. Falling back to the external state | Owner [%ls].", __func__, *GetNameSafe(Proxy->GetOwner())); } } };
2318   Выбор ветви — switch (DataContext)
2320     Ветка ESerializedDataContext::External
2321       Вызывает Solver->GetSerializer().SerializeConstraintStateToBuffer(ConstraintHandle.Constraint, OutSerializedData)
2322       Выходит из ближайшего цикла или switch — break;
2323     Ветка ESerializedDataContext::Internal
2324       Вызывает SerializeInternalStateToBuffer(Proxy, *Solver, OutSerializedData)
2325       Выходит из ближайшего цикла или switch — break;
2326     Ветка ESerializedDataContext::Invalid
2327     Ветка ESerializedDataContext::Both
2328     Ветка default
2331       Вызывает UE_LOGF(LogChaos, Warning, "[%s]: Failed to serialize constraint | Unsupported Data Context [%ls].", __func__, Chaos::LexToString(DataContext))
2332       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1510848"></a>

## FChaosEngineInterface::SerializeConstraintStateToBuffer::__anon723836630402

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2299 · function

```
FChaosEngineInterface::SerializeConstraintStateToBuffer::__anon723836630402(IPhysicsProxyBase* Proxy, FPBDRigidsSolver& Solver, FSerializedDataBuffer& OutData)
```

Лямбда AST · строки 2299–2316

```
2298 Захват лямбды — [&ConstraintHandle]
2300 Если (FConstraintHandle* PTConstraintHandle = static_cast<FConstraintHandle*>(Proxy->GetHandleUnsafe()))
2302   Вызывает Solver.GetSerializer().SerializeConstraintStateToBuffer(PTConstraintHandle, OutData)
2304 Иначе
2306   Если (FSerializedDataBufferPtr PendingDataHandle = Solver.GetSerializer().PopPendingInternalSerializedStateForProxy(Proxy))
2308     Вызывает OutData.GetDataAsByteArrayRef().Append(PendingDataHandle->GetDataAsByteArrayRef())
2310   Иначе
2312     Вызывает SerializeConstraintStateToBuffer(ConstraintHandle, OutData, ESerializedDataContext::External)
2313     Вызывает UE_LOGF(LogChaos, Warning, "[%s]: Failed to get a valid Internal physics state. Falling back to the external state | Owner [%ls].", __func__, *GetNameSafe(Proxy->GetOwner()))
```

<a id="sym-1510849"></a>

## FChaosEngineInterface::ApplySerializedStateToConstraint

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2338 · function

```
void FChaosEngineInterface::ApplySerializedStateToConstraint(const FPhysicsConstraintHandle & ConstraintHandle,Chaos::FSerializedDataBufferPtr && InSerializedData,Chaos::ESerializedDataContext DataContext)
```

AST · строки 2338–2385

```
2340 Если (!ConstraintHandle.IsValid() || !InSerializedData)
2342   Завершает вызов без значения
2345 Объявляет — using namespace Chaos;
2347 Объявляет — IPhysicsProxyBase* Proxy = ConstraintHandle.Constraint->GetProxy();
2349 Объявляет — auto ApplySerializedPTSerializedState = [](IPhysicsProxyBase* Proxy, FPBDRigidsSolver& Solver, Chaos::FSerializedDataBufferPtr&& InSerializedData) { if (FConstraintHandle* PTConstraintHandle = static_cast<FConstraintHandle*>(Proxy->GetHandleUnsafe())) { Solver.GetSerializer().ApplySerializedStateToConstraint(PTConstraintHandle, *InSerializedData); } else { Solver.GetSerializer().PushPendingInternalSerializedStateForProxy(Proxy, MoveTemp(InSerializedData)); } };
2361 Если (FPBDRigidsSolver* Solver = Proxy ? Proxy->GetSolver<FPBDRigidsSolver>() : nullptr)
2363   Выбор ветви — switch (DataContext)
2365     Ветка ESerializedDataContext::External
2366       Вызывает Solver->GetSerializer().ApplySerializedStateToConstraint(ConstraintHandle.Constraint, *InSerializedData)
2367       Выходит из ближайшего цикла или switch — break;
2368     Ветка ESerializedDataContext::Internal
2370       Вызывает ApplySerializedPTSerializedState(Proxy, *Solver, MoveTemp(InSerializedData))
2371       Выходит из ближайшего цикла или switch — break;
2373     Ветка ESerializedDataContext::Both
2375       Вызывает Solver->GetSerializer().ApplySerializedStateToConstraint(ConstraintHandle.Constraint, *InSerializedData)
2376       Вызывает ApplySerializedPTSerializedState(Proxy, *Solver, MoveTemp(InSerializedData))
2377       Выходит из ближайшего цикла или switch — break;
2379     Ветка ESerializedDataContext::Invalid
2380     Ветка default
2381       Вызывает UE_LOGF(LogChaos, Warning, "[%s]: Failed to apply serialized state to particle | Unsupported Data Context [%ls].", __func__, Chaos::LexToString(DataContext))
2382       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1510850"></a>

## FChaosEngineInterface::ApplySerializedStateToConstraint::__anon723836630502

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2350 · function

```
FChaosEngineInterface::ApplySerializedStateToConstraint::__anon723836630502(IPhysicsProxyBase* Proxy, FPBDRigidsSolver& Solver, Chaos::FSerializedDataBufferPtr&& InSerializedData)
```

Лямбда AST · строки 2350–2359

```
2349 Захват лямбды — []
2351 Если (FConstraintHandle* PTConstraintHandle = static_cast<FConstraintHandle*>(Proxy->GetHandleUnsafe()))
2353   Вызывает Solver.GetSerializer().ApplySerializedStateToConstraint(PTConstraintHandle, *InSerializedData)
2355 Иначе
2357   Вызывает Solver.GetSerializer().PushPendingInternalSerializedStateForProxy(Proxy, MoveTemp(InSerializedData))
```

<a id="sym-1510851"></a>

## GetAllShapesInternalImp_AssumedLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2388 · function

```
int32 GetAllShapesInternalImp_AssumedLocked(const FPhysicsActorHandle & InActorHandle,TArray<FPhysicsShapeReference_Chaos,AllocatorType> & OutShapes)
```

AST · строки 2388–2406

```
2390 Если (InActorHandle)
2392   Объявляет — const Chaos::FShapesArray& ShapesArray = InActorHandle->GetGameThreadAPI().ShapesArray();
2393   Объявляет — const int32 NumRelevantShapes = ShapesArray.Num();
2394   Вызывает OutShapes.Reset(NumRelevantShapes)
2397   Цикл — for(int32 ShapeIndex = 0; ShapeIndex < NumRelevantShapes; ++ShapeIndex)
2399     Вызывает OutShapes.Add(FPhysicsShapeReference_Chaos(ShapesArray[ShapeIndex].Get(),InActorHandle))
2402   Возвращает OutShapes.Num()
2405 Возвращает 0
```

<a id="sym-1510852"></a>

## FChaosEngineInterface::GetAllShapes_AssumedLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2408 · function

```
int32 FChaosEngineInterface::GetAllShapes_AssumedLocked(const FPhysicsActorHandle & InActorHandle,TArray<FPhysicsShapeReference_Chaos,FDefaultAllocator> & OutShapes)
```

Возвращает результат GetAllShapesInternalImp_AssumedLocked с аргументами InActorHandle,OutShapes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2408–2411

```
2410 Возвращает GetAllShapesInternalImp_AssumedLocked(InActorHandle,OutShapes)
```

<a id="sym-1510853"></a>

## FChaosEngineInterface::GetAllShapes_AssumedLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2413 · function

```
int32 FChaosEngineInterface::GetAllShapes_AssumedLocked(const FPhysicsActorHandle & InActorHandle,PhysicsInterfaceTypes::FInlineShapeArray & OutShapes)
```

Возвращает результат GetAllShapesInternalImp_AssumedLocked с аргументами InActorHandle,OutShapes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2413–2416

```
2415 Возвращает GetAllShapesInternalImp_AssumedLocked(InActorHandle,OutShapes)
```

<a id="sym-1510854"></a>

## FChaosEngineInterface::CreateActor

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2418 · function

```
void FChaosEngineInterface::CreateActor(const FActorCreationParams & InParams,FPhysicsActorHandle & Handle,UObject * InOwner)
```

AST · строки 2418–2504

```
2420 Вызывает LLM_SCOPE(ELLMTag::ChaosActor)
2421 Объявляет — using namespace Chaos;
2423 Объявляет — TUniquePtr<FGeometryParticle> Particle;
2425 Если (InParams.bStatic)
2427   Записывает в Particle значение FGeometryParticle::CreateParticle()
2429 Иначе
2432   Объявляет — TUniquePtr<FPBDRigidParticle> Rigid = FPBDRigidParticle::CreateParticle();
2433   Вызывает Rigid->SetGravityEnabled(InParams.bEnableGravity)
2434   Вызывает Rigid->SetUpdateKinematicFromSimulation(InParams.bUpdateKinematicFromSimulation)
2435   Если (InParams.bSimulatePhysics)
2437     Если (InParams.bStartAwake)
2439       Вызывает Rigid->SetObjectState(EObjectStateType::Dynamic)
2440     Иначе
2442       Вызывает Rigid->SetObjectState(EObjectStateType::Sleeping)
2444   Иначе
2446     Вызывает Rigid->SetObjectState(EObjectStateType::Kinematic)
2449   Записывает в Particle значение MoveTemp(Rigid)
2451 Вызывает Particle->SetResimType(EResimType::FrozenDuringResim)
2455 Объявляет — FSpatialAccelerationIdx SpatialIndex{0, static_cast<std::underlying_type_t<ESpatialAccelerationCollectionBucketInnerIndex>>(ESpatialAccelerationCollectionBucketInnerIndex::Default) };
2456 Если (AccelerationStructureSplitStaticAndDynamic == 1)
2458   Если (AccelerationStructureIsolateQueryOnlyObjects == 1)
2460     Если (InParams.bStatic && InParams.bQueryOnly)
2462       Записывает в SpatialIndex значение FSpatialAccelerationIdx{0, static_cast<std::underlying_type_t<ESpatialAccelerationCollectionBucketInnerIndex>>(ESpatialAccelerationCollectionBucketInnerIndex::DefaultQueryOnly)}
2464     Иначе
2464       Если (!InParams.bStatic && InParams.bQueryOnly)
2466         Записывает в SpatialIndex значение FSpatialAccelerationIdx{ 0, static_cast<std::underlying_type_t<ESpatialAccelerationCollectionBucketInnerIndex>>(ESpatialAccelerationCollectionBucketInnerIndex::DynamicQueryOnly)}
2468       Иначе
2468         Если (!InParams.bStatic && !InParams.bQueryOnly)
2470           Записывает в SpatialIndex значение FSpatialAccelerationIdx{ 0, static_cast<std::underlying_type_t<ESpatialAccelerationCollectionBucketInnerIndex>>(ESpatialAccelerationCollectionBucketInnerIndex::Dynamic) }
2473   Иначе
2475     Если (!InParams.bStatic)
2477       Записывает в SpatialIndex значение FSpatialAccelerationIdx{ 0, static_cast<std::underlying_type_t<ESpatialAccelerationCollectionBucketInnerIndex>>(ESpatialAccelerationCollectionBucketInnerIndex::Dynamic) }
2481 Иначе
2483   Если (AccelerationStructureIsolateQueryOnlyObjects == 1)
2485     Если (InParams.bQueryOnly)
2487       Записывает в SpatialIndex значение FSpatialAccelerationIdx{ 0, static_cast<std::underlying_type_t<ESpatialAccelerationCollectionBucketInnerIndex>>(ESpatialAccelerationCollectionBucketInnerIndex::DefaultQueryOnly) }
2491 Вызывает Particle->SetSpatialIdx(SpatialIndex)
2494 Записывает в Handle значение Chaos::FSingleParticlePhysicsProxy::Create(MoveTemp(Particle), InOwner)
2495 Объявляет — Chaos::FRigidBodyHandle_External& Body_External = Handle->GetGameThreadAPI();
2499 Вызывает Body_External.SetX(InParams.InitialTM.GetLocation(), /*bInvalidate=*/false)
2500 Вызывает Body_External.SetR(InParams.InitialTM.GetRotation(), /*bInvalidate=*/false)
2501 Ветка препроцессора — #if CHAOS_DEBUG_NAME
2502   Вызывает Body_External.SetDebugName(MakeShareable(new FString(InParams.DebugName)))
```

<a id="sym-1510855"></a>

## FChaosEngineInterface::ReleaseActor

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2506 · function

```
void FChaosEngineInterface::ReleaseActor(FPhysicsActorHandle & Handle,FChaosScene * InScene,bool bNeverDerferRelease)
```

AST · строки 2506–2527

```
2508 Если (!Handle)
2510   Вызывает UE_LOGF(LogChaos, Verbose, "Attempting to release an actor with a null handle")
2512   Завершает вызов без значения
2515 Если (InScene)
2517   Вызывает InScene->RemoveActorFromAccelerationStructure(Handle)
2518   Вызывает RemoveActorFromSolver(Handle,InScene->GetSolver())
2520 Иначе
2522   Операция — delete Handle
2526 Записывает в Handle значение nullptr
```

<a id="sym-1510856"></a>

## FChaosEngineInterface::GetCurrentScene

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2530 · function

```
FChaosScene * FChaosEngineInterface::GetCurrentScene(const FPhysicsActorHandle & InHandle)
```

AST · строки 2530–2539

```
2532 Если (!InHandle)
2534   Возвращает nullptr
2537 Объявляет — Chaos::FPBDRigidsSolver* Solver = InHandle->GetSolver<Chaos::FPBDRigidsSolver>();
2538 Возвращает static_cast<FChaosScene*>(Solver ? Solver->PhysSceneHack : nullptr)
```

<a id="sym-1510857"></a>

## FChaosEngineInterface::SetGlobalPose_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2541 · function

```
void FChaosEngineInterface::SetGlobalPose_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FTransform & InNewPose,bool bAutoWake)
```

AST · строки 2541–2568

```
2543 Объявляет — Chaos::FRigidBodyHandle_External& Body_External = InActorReference->GetGameThreadAPI();
2544 Если (!IsKinematic(InActorReference) && !IsSleeping(InActorReference) && Chaos::FVec3::IsNearlyEqual(InNewPose.GetLocation(), Body_External.X(), SMALL_NUMBER) && Chaos::FRotation3::IsNearlyEqual(InNewPose.GetRotation(), Body_External.R(), SMALL_NUMBER))
2547   Завершает вызов без значения
2550 Если (IsKinematic(InActorReference))
2554   Вызывает Body_External.SetKinematicTarget(InNewPose)
2555   Вызывает Body_External.SetV(FVector::Zero())
2556   Вызывает Body_External.SetW(FVector::Zero())
2559 Вызывает Body_External.SetX(InNewPose.GetLocation())
2560 Вызывает Body_External.SetR(InNewPose.GetRotation())
2562 Вызывает Body_External.UpdateShapeBounds()
2564 Если (FChaosScene* Scene = GetCurrentScene(InActorReference))
2566   Вызывает Scene->UpdateActorInAccelerationStructure(InActorReference)
```

<a id="sym-1510858"></a>

## ShouldSetKinematicTargetSetGameTransform

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2573 · function

```
bool ShouldSetKinematicTargetSetGameTransform(const FPhysicsActorHandle & InActorReference)
```

AST · строки 2573–2591

```
2575 Объявляет — Chaos::FPBDRigidParticle* Rigid = InActorReference->GetRigidParticleUnsafe();
2576 Если (Rigid && Rigid->ObjectState() == Chaos::EObjectStateType::Kinematic)
2578   Выбор ветви — switch (Chaos::SyncKinematicOnGameThread)
2580     Ветка 0
2581       Возвращает true
2582     Ветка 1
2583       Возвращает false
2584     Ветка default
2585       Возвращает !Rigid->UpdateKinematicFromSimulation()
2590 Возвращает true
```

<a id="sym-1510859"></a>

## FChaosEngineInterface::SetKinematicTarget_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosEngineInterface.cpp, строка 2593 · function

```
void FChaosEngineInterface::SetKinematicTarget_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FTransform & InNewTarget)
```

AST · строки 2593–2613

```
2596 Объявляет — const Chaos::FKinematicTarget NewKinematicTarget = Chaos::FKinematicTarget::MakePositionTarget(InNewTarget);
2597 Вызывает InActorReference->GetGameThreadAPI().SetKinematicTarget(NewKinematicTarget)
2603 Если (ShouldSetKinematicTargetSetGameTransform(InActorReference))
2606   Вызывает InActorReference->GetGameThreadAPI().SetX(InNewTarget.GetLocation(), false)
2607   Вызывает InActorReference->GetGameThreadAPI().SetR(InNewTarget.GetRotation(), false)
2608   Вызывает InActorReference->GetGameThreadAPI().UpdateShapeBounds()
2610   Объявляет — FChaosScene* Scene = GetCurrentScene(InActorReference);
2611   Вызывает Scene->UpdateActorInAccelerationStructure(InActorReference)
```

<a id="sym-1510860"></a>

## ChaosInterface::ImplicitTypeToCollisionType

Source/Runtime/PhysicsCore/Private/ChaosInterfaceWrapperCore.cpp, строка 13 · function

```
ECollisionShapeType ChaosInterface::ImplicitTypeToCollisionType(int32 ImplicitObjectType)
```

AST · строки 13–27

```
15 Выбор ветви — switch (ImplicitObjectType)
17   Ветка Chaos::ImplicitObjectType::Sphere
17     Возвращает ECollisionShapeType::Sphere
18   Ветка Chaos::ImplicitObjectType::Box
18     Возвращает ECollisionShapeType::Box
19   Ветка Chaos::ImplicitObjectType::Capsule
19     Возвращает ECollisionShapeType::Capsule
20   Ветка Chaos::ImplicitObjectType::Convex
20     Возвращает ECollisionShapeType::Convex
21   Ветка Chaos::ImplicitObjectType::TriangleMesh
21     Возвращает ECollisionShapeType::Trimesh
22   Ветка Chaos::ImplicitObjectType::HeightField
22     Возвращает ECollisionShapeType::Heightfield
23   Ветка default
23     Выходит из ближайшего цикла или switch — break;
26 Возвращает ECollisionShapeType::None
```

<a id="sym-1510861"></a>

## ChaosInterface::GetImplicitType

Source/Runtime/PhysicsCore/Private/ChaosInterfaceWrapperCore.cpp, строка 30 · function

```
ECollisionShapeType ChaosInterface::GetImplicitType(const Chaos::FImplicitObject & InGeometry)
```

AST · строки 30–43

```
32 Объявляет — using namespace Chaos;
33 Объявляет — int32 ResultObjectType = GetInnerType(InGeometry.GetType());
34 Объявляет — const Chaos::FImplicitObject* CurrentGeometry = &InGeometry;
36 Цикл с условием — while (CurrentGeometry && ResultObjectType == ImplicitObjectType::Transformed)
38   Записывает в CurrentGeometry значение static_cast<const TImplicitObjectTransformed<FReal, 3>*>(CurrentGeometry)->GetGeometry()
39   Записывает в ResultObjectType значение GetInnerType(CurrentGeometry->GetType())
42 Возвращает ImplicitTypeToCollisionType(ResultObjectType)
```

<a id="sym-1510862"></a>

## ChaosInterface::GetRadius

Source/Runtime/PhysicsCore/Private/ChaosInterfaceWrapperCore.cpp, строка 45 · function

```
Chaos::FReal ChaosInterface::GetRadius(const Chaos::FCapsule & InCapsule)
```

Возвращает результат InCapsule.GetRadiusf без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает InCapsule.GetRadiusf()
```

<a id="sym-1510863"></a>

## ChaosInterface::GetHalfHeight

Source/Runtime/PhysicsCore/Private/ChaosInterfaceWrapperCore.cpp, строка 50 · function

```
Chaos::FReal ChaosInterface::GetHalfHeight(const Chaos::FCapsule & InCapsule)
```

AST · строки 50–53

```
52 Возвращает InCapsule.GetHeightf() / 2.
```

<a id="sym-1510864"></a>

## ChaosInterface::GetQueryFilterData

Source/Runtime/PhysicsCore/Private/ChaosInterfaceWrapperCore.cpp, строка 55 · function

```
FCollisionFilterData ChaosInterface::GetQueryFilterData(const Chaos::FPerShapeData & Shape)
```

AST · строки 55–58

```
57 Возвращает Chaos::Filter::FShapeFilterBuilder::GetLegacyShapeQueryFilter(GetCombinedShapeFilterData(Shape))
```

<a id="sym-1510865"></a>

## ChaosInterface::GetSimulationFilterData

Source/Runtime/PhysicsCore/Private/ChaosInterfaceWrapperCore.cpp, строка 60 · function

```
FCollisionFilterData ChaosInterface::GetSimulationFilterData(const Chaos::FPerShapeData & Shape)
```

AST · строки 60–63

```
62 Возвращает Chaos::Filter::FShapeFilterBuilder::GetLegacyShapeSimFilter(GetCombinedShapeFilterData(Shape))
```

<a id="sym-1510866"></a>

## ChaosInterface::GetShapeFilterData

Source/Runtime/PhysicsCore/Private/ChaosInterfaceWrapperCore.cpp, строка 65 · function

```
Chaos::Filter::FShapeFilterData ChaosInterface::GetShapeFilterData(const Chaos::FPerShapeData & Shape)
```

Возвращает результат Shape.GetShapeFilterData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает Shape.GetShapeFilterData()
```

<a id="sym-1510867"></a>

## ChaosInterface::GetFilterInstanceData

Source/Runtime/PhysicsCore/Private/ChaosInterfaceWrapperCore.cpp, строка 70 · function

```
Chaos::Filter::FInstanceData ChaosInterface::GetFilterInstanceData(const Chaos::FPerShapeData & Shape)
```

Возвращает результат Shape.GetFilterInstanceData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает Shape.GetFilterInstanceData()
```

<a id="sym-1510868"></a>

## ChaosInterface::GetCombinedShapeFilterData

Source/Runtime/PhysicsCore/Private/ChaosInterfaceWrapperCore.cpp, строка 75 · function

```
Chaos::Filter::FCombinedShapeFilterData ChaosInterface::GetCombinedShapeFilterData(const Chaos::FPerShapeData & Shape)
```

Возвращает результат Shape.GetCombinedShapeFilterData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает Shape.GetCombinedShapeFilterData()
```

<a id="sym-1510869"></a>

## UChaosPhysicalMaterial::UChaosPhysicalMaterial

Source/Runtime/PhysicsCore/Private/ChaosPhysicalMaterial.cpp, строка 12 · function

```
UChaosPhysicalMaterial::UChaosPhysicalMaterial(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–25

```
13 Инициализирует — : Super(ObjectInitializer)
16 Объявляет — Chaos::FChaosPhysicsMaterial TmpMat;
18 Записывает в Friction значение TmpMat.Friction
19 Записывает в StaticFriction значение TmpMat.StaticFriction
20 Записывает в Restitution значение TmpMat.Restitution
21 Записывает в LinearEtherDrag значение TmpMat.LinearEtherDrag
22 Записывает в AngularEtherDrag значение TmpMat.AngularEtherDrag
23 Записывает в SleepingAngularVelocityThreshold значение TmpMat.SleepingAngularThreshold
24 Записывает в SleepingLinearVelocityThreshold значение TmpMat.SleepingLinearThreshold
```

<a id="sym-1510870"></a>

## UChaosPhysicalMaterial::CopyTo

Source/Runtime/PhysicsCore/Private/ChaosPhysicalMaterial.cpp, строка 27 · function

```
void UChaosPhysicalMaterial::CopyTo(Chaos::FChaosPhysicsMaterial & Mat) const
```

AST · строки 27–36

```
29 Записывает в Mat.Friction значение Friction
30 Записывает в Mat.StaticFriction значение StaticFriction
31 Записывает в Mat.Restitution значение Restitution
32 Записывает в Mat.LinearEtherDrag значение LinearEtherDrag
33 Записывает в Mat.AngularEtherDrag значение AngularEtherDrag
34 Записывает в Mat.SleepingLinearThreshold значение SleepingLinearVelocityThreshold
35 Записывает в Mat.SleepingAngularThreshold значение SleepingAngularVelocityThreshold
```

<a id="sym-1510871"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 46 · prototype

```
CSV_DEFINE_CATEGORY(ChaosPhysics,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1510872"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 47 · prototype

```
CSV_DEFINE_CATEGORY(AABBTreeExpensiveStats,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1510873"></a>

## FChaosScene::FChaosScene

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 58 · function

```
FChaosScene::FChaosScene(UObject * OwnerPtr,Chaos::FReal InAsyncDt,const FName & DebugName)
```

AST · строки 58–100

```
63 Инициализирует — : SolverAccelerationStructure(nullptr) , ChaosModule(nullptr) , SceneSolver(nullptr) , Owner(OwnerPtr)
68 Вызывает LLM_SCOPE(ELLMTag::ChaosScene)
70 Записывает в ChaosModule значение FChaosSolversModule::GetModule()
71 Вызывает check(ChaosModule)
73 Объявляет — const bool bForceSingleThread = !(FApp::ShouldUseThreadingForPerformance() || FForkProcessHelper::SupportsMultithreadingPostFork());
75 Объявляет — Chaos::EThreadingMode ThreadingMode = bForceSingleThread ? Chaos::EThreadingMode::SingleThread : Chaos::EThreadingMode::TaskGraph;
77 Записывает в SceneSolver значение ChaosModule->CreateSolver(OwnerPtr, InAsyncDt, ThreadingMode, DebugName)
78 Вызывает check(SceneSolver)
80 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
81   Записывает в SceneSolver->GetChaosVDContextData().OwnerID значение GetChaosVDContextData().Id
82   Записывает в SceneSolver->GetChaosVDContextData().Id значение FChaosVDRuntimeModule::Get().GenerateUniqueID()
83   Записывает в SceneSolver->GetChaosVDContextData().Type значение static_cast<int32>(EChaosVDContextType::Solver)
86 Записывает в SceneSolver->PhysSceneHack значение this
87 Записывает в SimCallback значение SceneSolver->CreateAndRegisterSimCallbackObject_External<FChaosSceneSimCallback>()
90 Если (CVar_ApplyProjectSettings.GetValueOnAnyThread() != 0)
92   Объявляет — UPhysicsSettingsCore* Settings = UPhysicsSettingsCore::Get();
93   Вызывает SceneSolver->ApplyConfig(Settings->SolverOptions)
94   Вызывает SceneSolver->SetIsDeterministic(Settings->bEnableEnhancedDeterminism)
98 Вызывает CopySolverAccelerationStructure()
```

<a id="sym-1510874"></a>

## FChaosScene::~FChaosScene

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 102 · function

```
FChaosScene::~FChaosScene()
```

AST · строки 102–120

```
104 Если (ensure(SceneSolver))
106   Объявляет — Chaos::FEventManager* EventManager = SceneSolver->GetEventManager();
107   Вызывает EventManager->UnregisterHandler(Chaos::EEventType::Collision,this)
108   Вызывает SceneSolver->UnregisterAndFreeSimCallbackObject_External(SimCallback)
111 Если (ensure(ChaosModule))
114   Вызывает ChaosModule->DestroySolver(GetSolver())
117 Записывает в SimCallback значение nullptr
118 Записывает в ChaosModule значение nullptr
119 Записывает в SceneSolver значение nullptr
```

<a id="sym-1510875"></a>

## FChaosScene::AddReferencedObjects

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 123 · function

```
void FChaosScene::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 123–131

```
125 Ветка препроцессора — #if WITH_EDITOR
126   Перебор — for(auto& Obj : PieModifiedObjects)
128     Вызывает Collector.AddReferencedObject(Obj)
```

<a id="sym-1510876"></a>

## FChaosScene::AddPieModifiedObject

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 135 · function

```
void FChaosScene::AddPieModifiedObject(UObject * InObj)
```

AST · строки 135–141

```
137 Если (GIsPlayInEditorWorld)
139   Вызывает PieModifiedObjects.AddUnique(ObjectPtrWrap(InObj))
```

<a id="sym-1510877"></a>

## FChaosScene::GetSpacialAcceleration

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 145 · function

```
const Chaos::ISpatialAcceleration<Chaos::FAccelerationStructureHandle,Chaos::FReal,3> * FChaosScene::GetSpacialAcceleration() const
```

AST · строки 145–148

```
147 Возвращает SolverAccelerationStructure
```

<a id="sym-1510878"></a>

## FChaosScene::GetSpacialAcceleration

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 150 · function

```
Chaos::ISpatialAcceleration<Chaos::FAccelerationStructureHandle,Chaos::FReal,3> * FChaosScene::GetSpacialAcceleration()
```

AST · строки 150–153

```
152 Возвращает SolverAccelerationStructure
```

<a id="sym-1510879"></a>

## FChaosScene::CopySolverAccelerationStructure

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 155 · function

```
void FChaosScene::CopySolverAccelerationStructure()
```

AST · строки 155–163

```
157 Объявляет — using namespace Chaos;
158 Если (SceneSolver)
160   Объявляет — FPhysicsSceneGuardScopedWrite ScopedWrite(SceneSolver->GetExternalDataLock_External());
161   Вызывает SceneSolver->UpdateExternalAccelerationStructure_External(SolverAccelerationStructure)
```

<a id="sym-1510880"></a>

## FChaosScene::Flush

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 165 · function

```
void FChaosScene::Flush()
```

AST · строки 165–187

```
167 Вызывает check(IsInGameThread())
169 Объявляет — Chaos::FPBDRigidsSolver* Solver = GetSolver();
171 Если (Solver)
174   Вызывает Solver->AdvanceAndDispatch_External(0)
175   Вызывает Solver->WaitOnPendingTasks_External()
178   Объявляет — Chaos::FPBDRigidsSolver::FPBDRigidsEvolution* Evolution = Solver->GetEvolution();
180   Если (Evolution)
182     Вызывает Evolution->FlushSpatialAcceleration()
186 Вызывает CopySolverAccelerationStructure()
```

<a id="sym-1510881"></a>

## FChaosScene::RemoveActorFromAccelerationStructure

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 189 · function

```
void FChaosScene::RemoveActorFromAccelerationStructure(FPhysicsActorHandle Actor)
```

AST · строки 189–193

```
191 Объявляет — using namespace Chaos;
192 Вызывает RemoveActorFromAccelerationStructureImp(Actor->GetParticle_LowLevel())
```

<a id="sym-1510882"></a>

## FChaosScene::RemoveActorFromAccelerationStructureImp

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 195 · function

```
void FChaosScene::RemoveActorFromAccelerationStructureImp(Chaos::FGeometryParticle * Particle)
```

AST · строки 195–204

```
197 Объявляет — using namespace Chaos;
198 Если (GetSpacialAcceleration() && Particle->UniqueIdx().IsValid())
200   Объявляет — FPhysicsSceneGuardScopedWrite ScopedWrite(SceneSolver->GetExternalDataLock_External());
201   Объявляет — Chaos::FAccelerationStructureHandle AccelerationHandle(Particle);
202   Вызывает GetSpacialAcceleration()->RemoveElementFrom(AccelerationHandle, Particle->SpatialIdx())
```

<a id="sym-1510883"></a>

## FChaosScene::UpdateActorInAccelerationStructure

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 206 · function

```
void FChaosScene::UpdateActorInAccelerationStructure(const FPhysicsActorHandle & Actor)
```

AST · строки 206–234

```
208 Объявляет — using namespace Chaos;
210 Если (GetSpacialAcceleration())
212   Объявляет — FPhysicsSceneGuardScopedWrite ScopedWrite(SceneSolver->GetExternalDataLock_External());
214   Объявляет — auto SpatialAcceleration = GetSpacialAcceleration();
215   Объявляет — const Chaos::FRigidBodyHandle_External& Body_External = Actor->GetGameThreadAPI();
217   Если (SpatialAcceleration)
220     Объявляет — FAABB3 WorldBounds;
221     Объявляет — const bool bHasBounds = Body_External.GetGeometry()->HasBoundingBox();
222     Если (bHasBounds)
224       Записывает в WorldBounds значение Body_External.GetGeometry()->BoundingBox().TransformedAABB(FRigidTransform3(Body_External.X(), Body_External.R()))
228     Объявляет — Chaos::FAccelerationStructureHandle AccelerationHandle(Actor->GetParticle_LowLevel());
229     Вызывает SpatialAcceleration->UpdateElementIn(AccelerationHandle,WorldBounds,bHasBounds, Body_External.SpatialIdx())
232   Вызывает GetSolver()->UpdateParticleInAccelerationStructure_External(Actor->GetParticle_LowLevel(), EPendingSpatialDataOperation::Update)
```

<a id="sym-1510884"></a>

## FChaosScene::UpdateActorsInAccelerationStructure

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 236 · function

```
void FChaosScene::UpdateActorsInAccelerationStructure(const TArrayView<FPhysicsActorHandle> & Actors)
```

AST · строки 236–278

```
238 Объявляет — using namespace Chaos;
240 Если (GetSpacialAcceleration())
242   Объявляет — FPhysicsSceneGuardScopedWrite ScopedWrite(SceneSolver->GetExternalDataLock_External());
244   Объявляет — auto SpatialAcceleration = GetSpacialAcceleration();
246   Если (SpatialAcceleration)
248     Объявляет — int32 NumActors = Actors.Num();
249     Цикл — for(int32 ActorIndex = 0; ActorIndex < NumActors; ++ActorIndex)
251       Объявляет — const FPhysicsActorHandle& Actor = Actors[ActorIndex];
252       Если (Actor)
254         Объявляет — const Chaos::FRigidBodyHandle_External& Body_External = Actor->GetGameThreadAPI();
256         Объявляет — FAABB3 WorldBounds;
257         Объявляет — const bool bHasBounds = Body_External.GetGeometry()->HasBoundingBox();
258         Если (bHasBounds)
260           Записывает в WorldBounds значение Body_External.GetGeometry()->BoundingBox().TransformedAABB(FRigidTransform3(Body_External.X(), Body_External.R()))
263         Объявляет — Chaos::FAccelerationStructureHandle AccelerationHandle(Actor->GetParticle_LowLevel());
264         Вызывает SpatialAcceleration->UpdateElementIn(AccelerationHandle,WorldBounds,bHasBounds, Body_External.SpatialIdx())
269   Цикл — for(int32 ActorIndex = 0; ActorIndex < Actors.Num(); ++ActorIndex)
271     Объявляет — const FPhysicsActorHandle& Actor = Actors[ActorIndex];
272     Если (Actor)
274       Вызывает GetSolver()->UpdateParticleInAccelerationStructure_External(Actor->GetParticle_LowLevel(), EPendingSpatialDataOperation::Update)
```

<a id="sym-1510885"></a>

## FChaosScene::AddActorsToScene_AssumesLocked

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 280 · function

```
void FChaosScene::AddActorsToScene_AssumesLocked(TArray<FPhysicsActorHandle> & InHandles,const bool bImmediate)
```

AST с фрагментами · строки 280–309

```
282 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FChaosScene::AddActorsToScene_AssumesLocked)
284 Объявляет — Chaos::FPhysicsSolver* Solver = GetSolver();
285 Вызывает UE_CHAOS_ASYNC_INITBODY_WRITESCOPELOCK(Solver->GetExternalDataLock_External())
286 Объявляет — Chaos::ISpatialAcceleration<Chaos::FAccelerationStructureHandle,Chaos::FReal,3>* SpatialAcceleration = GetSpacialAcceleration();
287 Перебор — for(FPhysicsActorHandle& Handle : InHandles)
289   Вызывает FChaosEngineInterface::AddActorToSolver(Handle,Solver)
292   Если (bImmediate && SpatialAcceleration)
294     Объявляет — const Chaos::FRigidBodyHandle_External& Body_External = Handle->GetGameThreadAPI();
296     Объявляет — bool bHasBounds = Body_External.GetGeometry()->HasBoundingBox();
297     Объявляет — Chaos::FAABB3 WorldBounds;
298     Если (bHasBounds)
300       Объявляет — const Chaos::FAABB3 LocalBounds = Body_External.GetGeometry()->BoundingBox();
301       Записывает в WorldBounds значение LocalBounds.TransformedAABB(Chaos::FRigidTransform3(Body_External.X(), Body_External.R()))
305     Объявляет — Chaos::FAccelerationStructureHandle AccelerationHandle(Handle->GetParticle_LowLevel());
306     Вызывает SpatialAcceleration->UpdateElementIn(AccelerationHandle,WorldBounds,bHasBounds, Body_External.SpatialIdx())
```

<a id="sym-1510886"></a>

## FChaosSceneSimCallback::OnPreSimulate_Internal

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 311 · function

```
void FChaosSceneSimCallback::OnPreSimulate_Internal()
```

AST · строки 311–318

```
313 Если (const FChaosSceneCallbackInput* Input = GetConsumerInput_Internal())
316   Вызывает static_cast<Chaos::FPBDRigidsSolver*>(GetSolver())->GetEvolution()->GetGravityForces().SetAcceleration(Input->Gravity, 0)
```

<a id="sym-1510887"></a>

## FChaosSceneSimCallback::GetFNameForStatId

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 320 · function

```
FName FChaosSceneSimCallback::GetFNameForStatId() const
```

AST · строки 320–324

```
322 Объявляет — const static FLazyName StaticName("FChaosSceneSimCallback");
323 Возвращает StaticName
```

<a id="sym-1510888"></a>

## FChaosScene::SetGravity

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 326 · function

```
void FChaosScene::SetGravity(const Chaos::FVec3 & Acceleration)
```

AST · строки 326–329

```
328 Записывает в SimCallback->GetProducerInputData_External()->Gravity значение Acceleration
```

<a id="sym-1510889"></a>

## FChaosScene::SetUpForFrame

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 331 · function

```
void FChaosScene::SetUpForFrame(const FVector * NewGrav,float InDeltaSeconds,float InMinPhysicsDeltaTime,float InMaxPhysicsDeltaTime,float InMaxSubstepDeltaTime,int32 InMaxSubsteps,bool bSubstepping)
```

AST · строки 331–361

```
333 Объявляет — using namespace Chaos;
334 Вызывает SetGravity(*NewGrav)
336 Обновляет InDeltaSeconds операцией *= с MNetworkDeltaTimeScale
338 Если (bSubstepping)
340   Записывает в MDeltaTime значение InMaxSubstepDeltaTime > 0.f ? FMath::Min(InDeltaSeconds, InMaxSubsteps * InMaxSubstepDeltaTime) : InDeltaSeconds
342 Иначе
344   Записывает в MDeltaTime значение InMaxPhysicsDeltaTime > 0.f ? FMath::Min(InDeltaSeconds, InMaxPhysicsDeltaTime) : InDeltaSeconds
347 Если (FPhysicsSolver* Solver = GetSolver())
349   Если (bSubstepping)
351     Вызывает Solver->SetMaxDeltaTime_External(InMaxSubstepDeltaTime)
352     Вызывает Solver->SetMaxSubSteps_External(InMaxSubsteps)
354   Иначе
356     Вызывает Solver->SetMaxDeltaTime_External(InMaxPhysicsDeltaTime)
357     Вызывает Solver->SetMaxSubSteps_External(1)
359   Вызывает Solver->SetMinDeltaTime_External(InMinPhysicsDeltaTime)
```

<a id="sym-1510890"></a>

## FChaosScene::StartFrame

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 363 · function

```
void FChaosScene::StartFrame()
```

AST · строки 363–387

```
365 Объявляет — using namespace Chaos;
367 Вызывает SCOPE_CYCLE_COUNTER(STAT_Scene_StartFrame)
369 Если (CVar_ChaosSimulationEnable.GetValueOnGameThread() == 0)
371   Завершает вызов без значения
374 Объявляет — const float UseDeltaTime = OnStartFrame(MDeltaTime);
376 Объявляет — TArray<FPhysicsSolverBase*> SolverList = GetPhysicsSolvers();
377 Перебор — for(FPhysicsSolverBase* Solver : SolverList)
379   Если (FGraphEventRef SolverEvent = Solver->AdvanceAndDispatch_External(UseDeltaTime))
381     Если (SolverEvent.IsValid())
383       Вызывает CompletionEvents.Add(SolverEvent)
```

<a id="sym-1510891"></a>

## FChaosScene::OnSyncBodies

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 389 · function

```
void FChaosScene::OnSyncBodies(Chaos::FPhysicsSolverBase * Solver)
```

AST · строки 389–393

```
391 Объявляет — struct FDispatcher {} Dispatcher;
392 Вызывает Solver->PullPhysicsStateForEachDirtyProxy_External(Dispatcher)
```

<a id="sym-1510892"></a>

## FChaosScene::KillSafeAsyncTasks

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 395 · function

```
void FChaosScene::KillSafeAsyncTasks()
```

AST · строки 395–402

```
397 Объявляет — Chaos::FPBDRigidsSolver* Solver = GetSolver();
398 Если (Solver )
400   Вызывает Solver->KillSafeAsyncTasks()
```

<a id="sym-1510893"></a>

## FChaosScene::WaitSolverTasks

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 404 · function

```
void FChaosScene::WaitSolverTasks()
```

AST · строки 404–411

```
406 Объявляет — Chaos::FPBDRigidsSolver* Solver = GetSolver();
407 Если (Solver)
409   Вызывает Solver->WaitOnPendingTasks_External()
```

<a id="sym-1510894"></a>

## FChaosScene::AreAnyTasksPending

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 413 · function

```
bool FChaosScene::AreAnyTasksPending() const
```

AST · строки 413–422

```
415 Объявляет — const Chaos::FPBDRigidsSolver* Solver = GetSolver();
416 Если (Solver && Solver->AreAnyTasksPending())
418   Возвращает true
421 Возвращает false
```

<a id="sym-1510895"></a>

## FChaosScene::BeginDestroy

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 424 · function

```
void FChaosScene::BeginDestroy()
```

AST · строки 424–431

```
426 Объявляет — Chaos::FPBDRigidsSolver* Solver = GetSolver();
427 Если (Solver)
429   Вызывает Solver->BeginDestroy()
```

<a id="sym-1510896"></a>

## FChaosScene::IsCompletionEventComplete

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 433 · function

```
bool FChaosScene::IsCompletionEventComplete() const
```

AST · строки 433–444

```
435 Перебор — for (FGraphEventRef Event : CompletionEvents)
437   Если (Event && !Event->IsComplete())
439     Возвращает false
443 Возвращает true
```

<a id="sym-1510897"></a>

## FChaosScene::SyncBodies

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 447 · function

```
void FChaosScene::SyncBodies(TSolver * Solver)
```

AST · строки 447–452

```
449 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("SyncBodies"),STAT_SyncBodies,STATGROUP_Physics)
450 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(SyncBodies)
451 Вызывает OnSyncBodies(Solver)
```

<a id="sym-1510898"></a>

## GetAABBTreeStats

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 455 · function

```
void GetAABBTreeStats(Chaos::ISpatialAccelerationCollection<Chaos::FAccelerationStructureHandle,Chaos::FReal,3> & Collection,Chaos::AABBTreeStatistics & OutAABBTreeStatistics,Chaos::AABBTreeExpensiveStatistics & OutAABBTreeExpensiveStatistics)
```

AST · строки 455–479

```
457 Вызывает CSV_SCOPED_TIMING_STAT(AABBTreeExpensiveStats, GetAABBTreeStats)
458 Объявляет — using namespace Chaos;
459 Вызывает OutAABBTreeStatistics.Reset()
460 Объявляет — TArray<FSpatialAccelerationIdx> SpatialIndices = Collection.GetAllSpatialIndices();
461 Перебор — for (const FSpatialAccelerationIdx SpatialIndex : SpatialIndices)
463   Объявляет — auto SubStructure = Collection.GetSubstructure(SpatialIndex);
464   Если (const auto AABBTree = SubStructure->template As<TAABBTree<FAccelerationStructureHandle, TAABBTreeLeafArray<FAccelerationStructureHandle>>>())
466     Вызывает OutAABBTreeStatistics.MergeStatistics(AABBTree->GetAABBTreeStatistics())
467     Ветка препроцессора — #if CSV_PROFILER_STATS
468       Если (FCsvProfiler::Get()->IsCapturing() && FCsvProfiler::Get()->IsCategoryEnabled(CSV_CATEGORY_INDEX(AABBTreeExpensiveStats)))
470         Вызывает OutAABBTreeExpensiveStatistics.MergeStatistics(AABBTree->GetAABBTreeExpensiveStatistics())
474   Иначе
474     Если (const auto AABBTreeBV = SubStructure->template As<TAABBTree<FAccelerationStructureHandle, TBoundingVolume<FAccelerationStructureHandle>>>())
476       Вызывает OutAABBTreeStatistics.MergeStatistics(AABBTreeBV->GetAABBTreeStatistics())
```

<a id="sym-1510899"></a>

## FChaosScene::GetPhysicsSolvers

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 481 · function

```
TArray<Chaos::FPhysicsSolverBase * > FChaosScene::GetPhysicsSolvers() const
```

AST · строки 481–498

```
485 Объявляет — TArray<Chaos::FPhysicsSolverBase*> SolverList;
486 Если (const Chaos::FPhysicsSolver* Solver = GetSolver())
488   Если (!Solver->IsStandaloneSolver())
491     Вызывает ChaosModule->GetSolversMutable(Owner,SolverList)
495   Вызывает SolverList.AddUnique(GetSolver())
497 Возвращает SolverList
```

<a id="sym-1510900"></a>

## FChaosScene::EndFrame

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 500 · function

```
void FChaosScene::EndFrame()
```

AST с фрагментами · строки 500–577

```
502 Объявляет — using namespace Chaos;
503 Операция — using SpatialAccelerationCollection = ISpatialAccelerationCollection<FAccelerationStructureHandle,FReal,3>;
505 Вызывает SCOPE_CYCLE_COUNTER(STAT_Scene_EndFrame)
507 Если (CVar_ChaosSimulationEnable.GetValueOnGameThread() == 0 || GetSolver() == nullptr)
509   Завершает вызов без значения
512 Вызывает CVD_TRACE_ACCELERATION_STRUCTURES(SolverAccelerationStructure, Chaos::FPhysicsSolver, *SceneSolver, CVDDC_AccelerationStructures)
514 Ветка препроцессора — #if !UE_BUILD_SHIPPING
516   Объявляет — Chaos::AABBTreeStatistics TreeStats;
517   Объявляет — Chaos::AABBTreeExpensiveStatistics TreeExpensiveStats;
518   Вызывает GetAABBTreeStats(GetSpacialAcceleration()->AsChecked<SpatialAccelerationCollection>(), TreeStats, TreeExpensiveStats)
520   Вызывает CSV_CUSTOM_STAT(ChaosPhysics, AABBTreeDirtyElementCount, TreeStats.StatNumDirtyElements, ECsvCustomStatOp::Set)
521   Вызывает SET_DWORD_STAT(STAT_ChaosCounter_NumDirtyAABBTreeElements, TreeStats.StatNumDirtyElements)
523   Вызывает CSV_CUSTOM_STAT(ChaosPhysics, AABBTreeDirtyGridOverflowCount, TreeStats.StatNumGridOverflowElements, ECsvCustomStatOp::Set)
524   Вызывает SET_DWORD_STAT(STAT_ChaosCounter_NumDirtyGridOverflowElements, TreeStats.StatNumGridOverflowElements)
526   Вызывает CSV_CUSTOM_STAT(ChaosPhysics, AABBTreeDirtyElementTooLargeCount, TreeStats.StatNumElementsTooLargeForGrid, ECsvCustomStatOp::Set)
527   Вызывает SET_DWORD_STAT(STAT_ChaosCounter_NumDirtyElementsTooLargeForGrid, TreeStats.StatNumElementsTooLargeForGrid)
529   Вызывает CSV_CUSTOM_STAT(ChaosPhysics, AABBTreeDirtyElementNonEmptyCellCount, TreeStats.StatNumNonEmptyCellsInGrid, ECsvCustomStatOp::Set)
530   Вызывает SET_DWORD_STAT(STAT_ChaosCounter_NumDirtyNonEmptyCellsInGrid, TreeStats.StatNumNonEmptyCellsInGrid)
532   Ветка препроцессора — #if CSV_PROFILER_STATS
533     Если (FCsvProfiler::Get()->IsCapturing() && FCsvProfiler::Get()->IsCategoryEnabled(CSV_CATEGORY_INDEX(AABBTreeExpensiveStats)))
535       Вызывает CSV_CUSTOM_STAT(AABBTreeExpensiveStats, AABBTreeMaxNumLeaves, TreeExpensiveStats.StatMaxNumLeaves, ECsvCustomStatOp::Set)
536       Вызывает CSV_CUSTOM_STAT(AABBTreeExpensiveStats, AABBTreeMaxDirtyElements, TreeExpensiveStats.StatMaxDirtyElements, ECsvCustomStatOp::Set)
537       Вызывает CSV_CUSTOM_STAT(AABBTreeExpensiveStats, AABBTreeMaxTreeDepth, TreeExpensiveStats.StatMaxTreeDepth, ECsvCustomStatOp::Set)
538       Вызывает CSV_CUSTOM_STAT(AABBTreeExpensiveStats, AABBTreeMaxLeafSize, TreeExpensiveStats.StatMaxLeafSize, ECsvCustomStatOp::Set)
539       Вызывает CSV_CUSTOM_STAT(AABBTreeExpensiveStats, AABBTreeGlobalPayloadsSize, TreeExpensiveStats.StatGlobalPayloadsSize, ECsvCustomStatOp::Set)
545 Объявляет — check(IsCompletionEventComplete()) //check(PhysicsTickTask->IsComplete());
547 Вызывает CompletionEvents.Reset()
551 Объявляет — TArray<FPhysicsSolverBase*> SolverList = GetPhysicsSolvers();
555 Вызывает SCOPE_CYCLE_COUNTER(STAT_FlipResults)
559 Вызывает CopySolverAccelerationStructure()
561 Перебор — for(FPhysicsSolverBase* Solver : SolverList)
563   Вызывает Solver->CastHelper([&SolverList, Solver, this](auto& Concrete) { SyncBodies(&Concrete); Solver->FlipEventManagerBuffer(); Concrete.SyncEvents_GameThread(); { SCOPE_CYCLE_COUNTER(STAT_SqUpdateMaterials); Concrete.SyncQueryMaterials_External(); } })
576 Вызывает OnPhysScenePostTick.Broadcast(this)
```

<a id="sym-1510901"></a>

## FChaosScene::EndFrame::__anon479ce10a0102

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 564 · function

```
FChaosScene::EndFrame::__anon479ce10a0102(auto& Concrete)
```

Лямбда AST · строки 564–572

```
563 Захват лямбды — [&SolverList, Solver, this]
565 Вызывает SyncBodies(&Concrete)
566 Вызывает Solver->FlipEventManagerBuffer()
567 Вызывает Concrete.SyncEvents_GameThread()
569 Вызывает SCOPE_CYCLE_COUNTER(STAT_SqUpdateMaterials)
570 Вызывает Concrete.SyncQueryMaterials_External()
```

<a id="sym-1510902"></a>

## FChaosScene::WaitPhysScenes

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 579 · function

```
void FChaosScene::WaitPhysScenes()
```

AST · строки 579–598

```
581 Если (!IsCompletionEventComplete())
583   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPhysScene_WaitPhysScenes)
584   Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(CompletionEvents,ENamedThreads::GameThread)
591 Перебор — for (Chaos::FPhysicsSolverBase* Solver : GetPhysicsSolvers())
593   Если (Solver && Solver->IsUsingAsyncResults())
595     Вызывает Solver->WaitOnPendingTasks_External()
```

<a id="sym-1510903"></a>

## FChaosScene::GetCompletionEvents

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 600 · function

```
FGraphEventArray FChaosScene::GetCompletionEvents()
```

AST · строки 600–603

```
602 Возвращает CompletionEvents
```

<a id="sym-1510904"></a>

## FChaosScene::SetDebugDrawScene

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 606 · function

```
void FChaosScene::SetDebugDrawScene(const ChaosDD::Private::FChaosDDScenePtr & InCDDScene)
```

AST · строки 606–615

```
608 Записывает в CDDScene значение InCDDScene
610 Вызывает SceneSolver->EnqueueCommandImmediate( [this]() { SceneSolver->SetDebugDrawScene(CDDScene); })
```

<a id="sym-1510905"></a>

## FChaosScene::SetDebugDrawScene::__anon479ce10a0202

Source/Runtime/PhysicsCore/Private/ChaosScene.cpp, строка 612 · function

```
FChaosScene::SetDebugDrawScene::__anon479ce10a0202()
```

Лямбда AST · строки 612–614

```
611 Захват лямбды — [this]
613 Вызывает SceneSolver->SetDebugDrawScene(CDDScene)
```

<a id="sym-1510906"></a>

## FPhysTestSerializer::FPhysTestSerializer

Source/Runtime/PhysicsCore/Private/PhysTestSerializer.cpp, строка 20 · function

```
FPhysTestSerializer::FPhysTestSerializer()
```

AST · строки 20–26

```
21 Инициализирует — : bDiskDataIsChaos(false) , bChaosDataReady(false) , Particles(UniqueIndices), ChaosContext(MakeShared<Chaos::FChaosArchiveContext>())
25 Пустое тело функции.
```

<a id="sym-1510907"></a>

## FPhysTestSerializer::Serialize

Source/Runtime/PhysicsCore/Private/PhysTestSerializer.cpp, строка 28 · function

```
void FPhysTestSerializer::Serialize(const TCHAR * FilePrefix)
```

AST · строки 28–50

```
30 Вызывает check(IsInGameThread())
31 Объявляет — int32 Tries = 0;
32 Объявляет — FString UseFileName;
33 Объявляет — const FString FullPathPrefix = FPaths::ProfilingDir() / FilePrefix;
34 Тело цикла — do
36   Записывает в UseFileName значение FString::Printf(TEXT("%s_%d.bin"), *FullPathPrefix, Tries++)
34 Условие продолжения — (IFileManager::Get().FileExists(*UseFileName))
40 Объявляет — TUniquePtr<FArchive> File(IFileManager::Get().CreateFileWriter(*UseFileName));
41 Если (File)
43   Вызывает UE_LOGF(LogPhysicsCore, Log, "PhysTestSerialize File: %ls", *UseFileName)
44   Вызывает Serialize(*File)
46 Иначе
48   Вызывает UE_LOGF(LogPhysicsCore, Warning, "Could not create PhysTestSerialize file(%ls)", *UseFileName)
```

<a id="sym-1510908"></a>

## FPhysTestSerializer::Serialize

Source/Runtime/PhysicsCore/Private/PhysTestSerializer.cpp, строка 52 · function

```
void FPhysTestSerializer::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 52–111

```
54 Объявляет — TUniquePtr<Chaos::FChaosArchive> ChaosAr = MakeUnique<Chaos::FChaosArchive>(Ar);
56 Если (!Ar.IsLoading())
59   Записывает в ChaosAr значение MakeUnique<FArchiveWithExternalContext>(Ar, ChaosContext)
62 Объявляет — static const FName TestSerializerName = "PhysTestSerializer";
65 Объявляет — Chaos::FChaosArchiveScopedMemory ScopedMemory(*ChaosAr, TestSerializerName, false);
66 Объявляет — int Version = 1;
67 Операция — Ar << Version
68 Операция — Ar << bDiskDataIsChaos
70 Если (Version >= 1)
73   Вызывает ArchiveVersion.Serialize(Ar)
75 Иначе
78   Вызывает ArchiveVersion.SetVersion(FPhysicsObjectVersion::GUID, FPhysicsObjectVersion::SerializeGTGeometryParticles, TEXT("SerializeGTGeometryParticles"))
79   Вызывает ArchiveVersion.SetVersion(FDestructionObjectVersion::GUID, FDestructionObjectVersion::GroupAndAttributeNameRemapping, TEXT("GroupAndAttributeNameRemapping"))
80   Вызывает ArchiveVersion.SetVersion(FExternalPhysicsCustomObjectVersion::GUID, FExternalPhysicsCustomObjectVersion::BeforeCustomVersionWasAdded, TEXT("BeforeCustomVersionWasAdded"))
83 Вызывает Ar.SetCustomVersions(ArchiveVersion)
84 Операция — Ar << Data
87 Если (Ar.IsLoading())
89   Ветка препроцессора — #if 0
90     Вызывает CreateChaosData()
93   Записывает в ChaosAr значение MakeUnique<FArchiveWithExternalContext>(Ar, ChaosContext)
96 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bool bHasSQCapture = !!SQCapture;
99 Объявляет — Chaos::FChaosArchiveScopedMemory ScopedMemory(*ChaosAr, TestSerializerName, false);
100 Операция — Ar << bHasSQCapture
102 Если (bHasSQCapture)
104   Если (Ar.IsLoading())
106     Записывает в SQCapture значение TUniquePtr<FSQCapture>(new FSQCapture(*this))
108   Вызывает SQCapture->Serialize(*ChaosAr)
110 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1510909"></a>

## FPhysTestSerializer::Serialize

Source/Runtime/PhysicsCore/Private/PhysTestSerializer.cpp, строка 113 · function

```
void FPhysTestSerializer::Serialize(Chaos::FChaosArchive & Ar)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 113–117

```
116 Вызывает ensure(false)
```

<a id="sym-1510910"></a>

## FPhysTestSerializer::SetPhysicsData

Source/Runtime/PhysicsCore/Private/PhysTestSerializer.cpp, строка 119 · function

```
void FPhysTestSerializer::SetPhysicsData(Chaos::FPBDRigidsEvolution & Evolution)
```

AST · строки 119–130

```
121 Записывает в bDiskDataIsChaos значение true
122 Вызывает Data.Empty()
123 Объявляет — FMemoryWriter Ar(Data);
125 Объявляет — TSharedRef<Chaos::FChaosArchiveContext> NewExternalContext = MakeShared<Chaos::FChaosArchiveContext>();
126 Объявляет — FArchiveWithExternalContext ChaosAr(Ar, NewExternalContext);
127 Вызывает Evolution.Serialize(ChaosAr)
128 Записывает в ChaosContext значение NewExternalContext
129 Записывает в ArchiveVersion значение Ar.GetCustomVersions()
```

<a id="sym-1510911"></a>

## PhysDLLHelper::TEXT

Source/Runtime/PhysicsCore/Private/PhysXLibs.cpp, строка 53 · prototype

```
FString PhysXSuffix (+ArchName+TEXT (".dll")) PhysDLLHelper::TEXT(UE_STRINGIZE (UE_PHYSX_SUFFIX))
```

[Одноимённые определения макроса](macros.md#macro-1860)

<a id="sym-1510912"></a>

## PhysDLLHelper::TEXT

Source/Runtime/PhysicsCore/Private/PhysXLibs.cpp, строка 59 · prototype

```
FString APEXSuffix (+ArchName+TEXT (".dll")) PhysDLLHelper::TEXT(UE_STRINGIZE (UE_APEX_SUFFIX))
```

[Одноимённые определения макроса](macros.md#macro-1860)

<a id="sym-1510913"></a>

## PhysDLLHelper::LoadPhysicsLibrary

Source/Runtime/PhysicsCore/Private/PhysXLibs.cpp, строка 78 · function

```
void * PhysDLLHelper::LoadPhysicsLibrary(const FString & PathEnd)
```

AST · строки 78–130

```
80 Объявляет — const FString Path = FPaths::EngineDir() / PathEnd;
81 Объявляет — void* Handle = FPlatformProcess::GetDllHandle(*Path);
82 Если (!Handle)
85   Цикл — for(int32 RetryCount = 0; RetryCount < NumModuleLoadRetries; ++RetryCount)
87     Вызывает FPlatformProcess::Sleep(ModuleReloadDelay)
89     Записывает в Handle значение FPlatformProcess::GetDllHandle(*Path)
91     Если (Handle)
93       Выходит из ближайшего цикла или switch — break;
97   Если (!Handle)
99     Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
101     Объявляет — bool bExists = PlatformFile.FileExists(*Path);
102     Объявляет — int64 ModuleFileSize = PlatformFile.FileSize(*Path);
104     Объявляет — bool bCouldRead = false;
106     Объявляет — TUniquePtr<IFileHandle> ModuleFileHandle(PlatformFile.OpenRead(*Path));
107     Если (ModuleFileHandle.IsValid())
109       Записывает в bCouldRead значение true
112     Вызывает UE_LOGF(LogPhysicsCore, Warning, "Failed to load module '%ls'", *Path)
113     Вызывает UE_LOGF(LogPhysicsCore, Warning, "\tExists: %ls", bExists ? TEXT("true") : TEXT("false"))
114     Вызывает UE_LOGF(LogPhysicsCore, Warning, "\tFileSize: %lld", ModuleFileSize)
115     Вызывает UE_LOGF(LogPhysicsCore, Warning, "\tAble to read: %ls", bCouldRead ? TEXT("true") : TEXT("false"))
117     Если (!bExists)
120       Вызывает UE_LOGF(LogPhysicsCore, Warning, "\tLibrary does not exist.")
122     Иначе
122       Если (!bCouldRead)
125         Вызывает UE_LOGF(LogPhysicsCore, Warning, "\tLibrary exists, but read access could not be gained. It is possible the user does not have read permission for this file.")
129 Возвращает Handle
```

<a id="sym-1510914"></a>

## PhysDLLHelper::LoadPhysXModules

Source/Runtime/PhysicsCore/Private/PhysXLibs.cpp, строка 135 · function

```
bool PhysDLLHelper::LoadPhysXModules(bool bLoadCookingModule)
```

AST · строки 135–191

```
137 Объявляет — bool bHasToolsExtensions = false;
138 Ветка препроцессора — #if PLATFORM_WINDOWS
139   Записывает в PxFoundationHandle значение LoadPhysicsLibrary(RootSharedPath + "PxFoundation" + PhysXSuffix)
140   Записывает в PhysX3CommonHandle значение LoadPhysicsLibrary(RootPhysXPath + "PhysX3Common" + PhysXSuffix)
141   Объявляет — const FString nvToolsExtPath = RootPhysXPath + "nvToolsExt" + ArchBits + "_1.dll";
142   Записывает в bHasToolsExtensions значение IFileManager::Get().FileExists(*nvToolsExtPath)
143   Если (bHasToolsExtensions)
145     Записывает в nvToolsExtHandle значение LoadPhysicsLibrary(nvToolsExtPath)
147   Записывает в PxPvdSDKHandle значение LoadPhysicsLibrary(RootSharedPath + "PxPvdSDK" + PhysXSuffix)
148   Записывает в PhysX3Handle значение LoadPhysicsLibrary(RootPhysXPath + "PhysX3" + PhysXSuffix)
150   Если (bLoadCookingModule)
152     Записывает в PhysX3CookingHandle значение LoadPhysicsLibrary(RootPhysXPath + "PhysX3Cooking" + PhysXSuffix)
155   Ветка препроцессора — #elif PLATFORM_MAC
156     Объявляет — const FString PxFoundationLibName = FString::Printf(TEXT("%slibPxFoundation%s"), *PhysXBinariesRoot, *PhysXSuffix);
157     Записывает в PxFoundationHandle значение LoadPhysicsLibrary(PxFoundationLibName)
159     Объявляет — const FString PhysX3CommonLibName = FString::Printf(TEXT("%slibPhysX3Common%s"), *PhysXBinariesRoot, *PhysXSuffix);
160     Записывает в PhysX3CommonHandle значение LoadPhysicsLibrary(PhysX3CommonLibName)
162     Объявляет — const FString PxPvdSDKLibName = FString::Printf(TEXT("%slibPxPvdSDK%s"), *PhysXBinariesRoot, *PhysXSuffix);
163     Записывает в PxPvdSDKHandle значение LoadPhysicsLibrary(PxPvdSDKLibName)
165     Объявляет — const FString PhysX3LibName = FString::Printf(TEXT("%slibPhysX3%s"), *PhysXBinariesRoot, *PhysXSuffix);
166     Записывает в PhysX3Handle значение LoadPhysicsLibrary(PhysX3LibName)
168     Если (bLoadCookingModule)
170       Объявляет — const FString PhysX3CookinLibName = FString::Printf(TEXT("%slibPhysX3Cooking%s"), *PhysXBinariesRoot, *PhysXSuffix);
171       Записывает в PhysX3CookingHandle значение LoadPhysicsLibrary(PhysX3CookinLibName)
175 Объявляет — bool bSucceeded = true;
177 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_MAC
179   Записывает в bSucceeded значение bSucceeded && PxFoundationHandle
180   Записывает в bSucceeded значение bSucceeded && PhysX3CommonHandle
181   Записывает в bSucceeded значение bSucceeded && PxPvdSDKHandle
182   Записывает в bSucceeded значение bSucceeded && PhysX3Handle
184   Записывает в bSucceeded значение bSucceeded && (!bHasToolsExtensions || nvToolsExtHandle)
186   Записывает в bSucceeded значение bSucceeded && (!bLoadCookingModule || PhysX3CookingHandle)
190 Возвращает bSucceeded
```

<a id="sym-1510915"></a>

## PhysDLLHelper::UnloadPhysXModules

Source/Runtime/PhysicsCore/Private/PhysXLibs.cpp, строка 196 · function

```
void PhysDLLHelper::UnloadPhysXModules()
```

AST · строки 196–208

```
198 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_MAC
199   Вызывает FPlatformProcess::FreeDllHandle(PxPvdSDKHandle)
200   Вызывает FPlatformProcess::FreeDllHandle(PhysX3Handle)
201   Если (PhysX3CookingHandle)
203     Вызывает FPlatformProcess::FreeDllHandle(PhysX3CookingHandle)
205   Вызывает FPlatformProcess::FreeDllHandle(PhysX3CommonHandle)
206   Вызывает FPlatformProcess::FreeDllHandle(PxFoundationHandle)
```

<a id="sym-1510916"></a>

## UDEPRECATED_PhysicalMaterialPropertyBase::UDEPRECATED_PhysicalMaterialPropertyBase

Source/Runtime/PhysicsCore/Private/PhysicalMaterial.cpp, строка 24 · function

```
UDEPRECATED_PhysicalMaterialPropertyBase::UDEPRECATED_PhysicalMaterialPropertyBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–27

```
25 Инициализирует — : Super(ObjectInitializer)
26 Пустое тело функции.
```

<a id="sym-1510917"></a>

## FPhysicalMaterialStrength::FPhysicalMaterialStrength

Source/Runtime/PhysicsCore/Private/PhysicalMaterial.cpp, строка 29 · function

```
FPhysicalMaterialStrength::FPhysicalMaterialStrength()
```

AST · строки 29–35

```
32 Записывает в TensileStrength значение 2
33 Записывает в CompressionStrength значение 20
34 Записывает в ShearStrength значение 6
```

<a id="sym-1510918"></a>

## FPhysicalMaterialDamageModifier::FPhysicalMaterialDamageModifier

Source/Runtime/PhysicsCore/Private/PhysicalMaterial.cpp, строка 37 · function

```
FPhysicalMaterialDamageModifier::FPhysicalMaterialDamageModifier()
```

Выполняет присваивание DamageThresholdMultiplier из 1.0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в DamageThresholdMultiplier значение 1.0
```

<a id="sym-1510919"></a>

## UPhysicalMaterial::UPhysicalMaterial

Source/Runtime/PhysicsCore/Private/PhysicalMaterial.cpp, строка 42 · function

```
UPhysicalMaterial::UPhysicalMaterial(const FObjectInitializer & ObjectInitializer)
```

AST · строки 42–60

```
43 Инициализирует — : Super(ObjectInitializer)
45 Записывает в Friction значение 0.7f
46 Записывает в StaticFriction значение 0.f
47 Записывает в Restitution значение 0.3f
48 Записывает в RaiseMassToPower значение 0.75f
49 Записывает в Density значение 1.0f
50 Записывает в SleepLinearVelocityThreshold значение 1.f
51 Записывает в SleepAngularVelocityThreshold значение 0.05f
52 Записывает в SleepCounterThreshold значение 4
53 Записывает в bOverrideFrictionCombineMode значение false
54 Записывает в UserData значение FChaosUserData(this)
56 Записывает в SoftCollisionMode значение EPhysicalMaterialSoftCollisionMode::None
57 Записывает в SoftCollisionThickness значение 0
59 Записывает в BaseFrictionImpulse значение 0
```

<a id="sym-1510920"></a>

## UPhysicalMaterial::UPhysicalMaterial

Source/Runtime/PhysicsCore/Private/PhysicalMaterial.cpp, строка 62 · function

```
UPhysicalMaterial::UPhysicalMaterial(FVTableHelper & Helper)
```

AST · строки 62–65

```
63 Инициализирует — : Super(Helper)
64 Пустое тело функции.
```

<a id="sym-1510921"></a>

## UPhysicalMaterial::~UPhysicalMaterial

Source/Runtime/PhysicsCore/Private/PhysicalMaterial.cpp, строка 67 · prototype

```
UPhysicalMaterial::~UPhysicalMaterial()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1510922"></a>

## UPhysicalMaterial::PostEditChangeProperty

Source/Runtime/PhysicsCore/Private/PhysicalMaterial.cpp, строка 70 · function

```
void UPhysicalMaterial::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 70–88

```
72 Объявляет — bool bSkipUpdate = false;
73 Если (!MaterialHandle)
77   Записывает в bSkipUpdate значение true
80 Объявляет — FPhysicsMaterialHandle& PhysMaterial = GetPhysicsMaterial();
82 Если (!bSkipUpdate)
84   Вызывает FChaosEngineInterface::UpdateMaterial(*MaterialHandle, this)
87 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1510923"></a>

## UPhysicalMaterial::RebuildPhysicalMaterials

Source/Runtime/PhysicsCore/Private/PhysicalMaterial.cpp, строка 91 · function

```
void UPhysicalMaterial::RebuildPhysicalMaterials()
```

AST · строки 91–104

```
93 Цикл — for (FThreadSafeObjectIterator Iter(UPhysicalMaterial::StaticClass()); Iter; ++Iter)
95   Если (UPhysicalMaterial * PhysicalMaterial = Cast<UPhysicalMaterial>(*Iter))
97     Если (!PhysicalMaterial->MaterialHandle)
99       Записывает в PhysicalMaterial->MaterialHandle значение MakeUnique<FPhysicsMaterialHandle>()
101     Вызывает FChaosEngineInterface::UpdateMaterial(*PhysicalMaterial->MaterialHandle, PhysicalMaterial)
```

<a id="sym-1510924"></a>

## UPhysicalMaterial::Serialize

Source/Runtime/PhysicsCore/Private/PhysicalMaterial.cpp, строка 108 · function

```
void UPhysicalMaterial::Serialize(FArchive & Ar)
```

AST · строки 108–112

```
110 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
111 Вызывает Super::Serialize(Ar)
```

<a id="sym-1510925"></a>

## UPhysicalMaterial::PostLoad

Source/Runtime/PhysicsCore/Private/PhysicalMaterial.cpp, строка 114 · function

```
void UPhysicalMaterial::PostLoad()
```

AST · строки 114–138

```
116 Вызывает Super::PostLoad()
119 Если (GetLinkerUEVersion() < VER_UE4_REMOVE_PHYSICALMATERIALPROPERTY)
121   Если (PhysicalMaterialProperty_DEPRECATED)
123     Записывает в SurfaceType значение PhysicalMaterialProperty_DEPRECATED->ConvertToSurfaceType()
127 Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::DebugColorForPhysicalMaterials)
130   Записывает в DebugColor значение FLinearColor::MakeRandomSeededColor(GetTypeHash(GetPathName()))
133 Если (Chaos::CVars::bEnableAsyncInitBody)
136   Вызывает EnsurePhysicsMaterialCreated()
```

<a id="sym-1510926"></a>

## UPhysicalMaterial::FinishDestroy

Source/Runtime/PhysicsCore/Private/PhysicalMaterial.cpp, строка 140 · function

```
void UPhysicalMaterial::FinishDestroy()
```

AST · строки 140–147

```
142 Если (MaterialHandle)
144   Вызывает FChaosEngineInterface::ReleaseMaterial(*MaterialHandle)
146 Вызывает Super::FinishDestroy()
```

<a id="sym-1510927"></a>

## UPhysicalMaterial::EnsurePhysicsMaterialCreated

Source/Runtime/PhysicsCore/Private/PhysicalMaterial.cpp, строка 149 · function

```
void UPhysicalMaterial::EnsurePhysicsMaterialCreated()
```

AST · строки 149–163

```
151 Если (!MaterialHandle)
153   Записывает в MaterialHandle значение MakeUnique<FPhysicsMaterialHandle>()
155 Если (!MaterialHandle->IsValid())
157   Записывает в *MaterialHandle значение FChaosEngineInterface::CreateMaterial(this)
158   Вызывает check(MaterialHandle->IsValid())
160   Вызывает FChaosEngineInterface::SetUserData(*MaterialHandle, &UserData)
161   Вызывает FChaosEngineInterface::UpdateMaterial(*MaterialHandle, this)
```

<a id="sym-1510928"></a>

## UPhysicalMaterial::GetPhysicsMaterial

Source/Runtime/PhysicsCore/Private/PhysicalMaterial.cpp, строка 165 · function

```
FPhysicsMaterialHandle & UPhysicalMaterial::GetPhysicsMaterial()
```

Границы Ctags · строки 165–169

```
167 Вызывает EnsurePhysicsMaterialCreated()
168 Возвращает *MaterialHandle
```

<a id="sym-1510929"></a>

## UPhysicalMaterial::SetEngineDefaultPhysMaterial

Source/Runtime/PhysicsCore/Private/PhysicalMaterial.cpp, строка 174 · function

```
void UPhysicalMaterial::SetEngineDefaultPhysMaterial(UPhysicalMaterial * Material)
```

Выполняет присваивание GEngineDefaultPhysMaterial из Material. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–177

```
176 Записывает в GEngineDefaultPhysMaterial значение Material
```

<a id="sym-1510930"></a>

## UPhysicalMaterial::SetEngineDefaultDestructiblePhysMaterial

Source/Runtime/PhysicsCore/Private/PhysicalMaterial.cpp, строка 181 · function

```
void UPhysicalMaterial::SetEngineDefaultDestructiblePhysMaterial(UPhysicalMaterial * Material)
```

Выполняет присваивание GEngineDefaultDestructiblePhysMaterial из Material. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 181–184

```
183 Записывает в GEngineDefaultDestructiblePhysMaterial значение Material
```

<a id="sym-1510931"></a>

## UPhysicalMaterial::DetermineSurfaceType

Source/Runtime/PhysicsCore/Private/PhysicalMaterial.cpp, строка 186 · function

```
EPhysicalSurface UPhysicalMaterial::DetermineSurfaceType(UPhysicalMaterial const * PhysicalMaterial)
```

AST · строки 186–193

```
188 Если (PhysicalMaterial == NULL)
190   Записывает в PhysicalMaterial значение GEngineDefaultPhysMaterial
192 Возвращает PhysicalMaterial->SurfaceType
```

<a id="sym-1510932"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/PhysicsCore/Private/PhysicsCore.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogPhysicsCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1510933"></a>

## operator <<

Source/Runtime/PhysicsCore/Private/PhysicsCore.cpp, строка 11 · function

```
void operator <<(class FArchive & Ar,FTriIndices & Indices)
```

AST · строки 11–14

```
13 Операция — Ar << Indices.v0 << Indices.v1 << Indices.v2
```

<a id="sym-1510934"></a>

## operator <<

Source/Runtime/PhysicsCore/Private/PhysicsCore.cpp, строка 16 · function

```
void operator <<(class FArchive & Ar,FTriMeshCollisionData & TriMeshCollisionData)
```

AST · строки 16–35

```
18 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
20 Операция — Ar << TriMeshCollisionData.Vertices
21 Операция — Ar << TriMeshCollisionData.Indices
22 Операция — Ar << TriMeshCollisionData.MaterialIndices
23 Операция — Ar << TriMeshCollisionData.UVs
24 Операция — Ar << TriMeshCollisionData.Vertices
26 Вызывает FArchive_Serialize_BitfieldBool(Ar, TriMeshCollisionData.bFlipNormals)
27 Вызывает FArchive_Serialize_BitfieldBool(Ar, TriMeshCollisionData.bDeformableMesh)
28 Вызывает FArchive_Serialize_BitfieldBool(Ar, TriMeshCollisionData.bFastCook)
29 Вызывает FArchive_Serialize_BitfieldBool(Ar, TriMeshCollisionData.bDisableActiveEdgePrecompute)
31 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::OptionalQuantizePerFaceBoundsInChaosTriMeshBVH)
33   Вызывает FArchive_Serialize_BitfieldBool(Ar, TriMeshCollisionData.bReducedMemoryRepresentation)
```

<a id="sym-1510935"></a>

## IMPLEMENT_MODULE

Source/Runtime/PhysicsCore/Private/PhysicsCoreModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(IPhysicsCoreModule,PhysicsCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1510936"></a>

## InitGamePhysCore

Source/Runtime/PhysicsCore/Private/PhysicsInitialization.cpp, строка 36 · function

```
bool InitGamePhysCore()
```

AST · строки 36–47

```
39 Вызывает FModuleManager::Get().LoadModule("Chaos")
41 Ветка препроцессора — #if WITH_ENGINE
43   Вызывает FModuleManager::Get().LoadModule("ChaosSolverEngine")
46 Возвращает true
```

<a id="sym-1510937"></a>

## TermGamePhysCore

Source/Runtime/PhysicsCore/Private/PhysicsInitialization.cpp, строка 49 · function

```
void TermGamePhysCore()
```

AST · строки 49–52

```
50 Пустое тело функции.
```

<a id="sym-1510938"></a>

## C2UFilterData

Source/Runtime/PhysicsCore/Private/PhysicsInterfaceUtilsCore.cpp, строка 10 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FCollisionFilterData C2UFilterData(const FChaosFilterData & PFilterData)
```

AST · строки 10–18

```
12 Объявляет — FCollisionFilterData FilterData;
13 Записывает в FilterData.Word0 значение PFilterData.word0
14 Записывает в FilterData.Word1 значение PFilterData.word1
15 Записывает в FilterData.Word2 значение PFilterData.word2
16 Записывает в FilterData.Word3 значение PFilterData.word3
17 Возвращает FilterData
```

<a id="sym-1510939"></a>

## U2CFilterData

Source/Runtime/PhysicsCore/Private/PhysicsInterfaceUtilsCore.cpp, строка 20 · function

```
FChaosFilterData U2CFilterData(const FCollisionFilterData & FilterData)
```

Возвращает результат FChaosFilterData с аргументами FilterData.Word0, FilterData.Word1, FilterData.Word2, FilterData.Word3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FChaosFilterData(FilterData.Word0, FilterData.Word1, FilterData.Word2, FilterData.Word3)
```

<a id="sym-1510940"></a>

## ToUnrealFilterData

Source/Runtime/PhysicsCore/Private/PhysicsInterfaceUtilsCore.cpp, строка 25 · function

```
FCollisionFilterData ToUnrealFilterData(const FChaosFilterData & FilterData)
```

Возвращает результат C2UFilterData с аргументами FilterData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает C2UFilterData(FilterData)
```

<a id="sym-1510941"></a>

## FindFaceIndexImp

Source/Runtime/PhysicsCore/Private/PhysicsInterfaceUtilsCore.cpp, строка 32 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS uint32 FindFaceIndexImp(const THitLocation & PHit,const FVector & UnitDir)
```

AST · строки 32–38

```
34 Объявляет — const FTransform WorldTM(PHit.Actor->GetR(), PHit.Actor->GetX());
35 Объявляет — const FVector LocalPosition = WorldTM.InverseTransformPositionNoScale(PHit.WorldPosition);
36 Объявляет — const FVector LocalUnitDir = WorldTM.InverseTransformVectorNoScale(UnitDir);
37 Возвращает PHit.Shape->GetGeometry()->FindMostOpposingFace(LocalPosition, LocalUnitDir, PHit.FaceIndex, 1)
```

<a id="sym-1510942"></a>

## FindFaceIndex

Source/Runtime/PhysicsCore/Private/PhysicsInterfaceUtilsCore.cpp, строка 40 · function

```
uint32 FindFaceIndex(const FHitLocation & Hit,const FVector & UnitDir)
```

Возвращает результат FindFaceIndexImp с аргументами Hit, UnitDir. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает FindFaceIndexImp(Hit, UnitDir)
```

<a id="sym-1510943"></a>

## FindFaceIndex

Source/Runtime/PhysicsCore/Private/PhysicsInterfaceUtilsCore.cpp, строка 45 · function

```
uint32 FindFaceIndex(const ChaosInterface::FPTLocationHit & Hit,const FVector & UnitDir)
```

Возвращает результат FindFaceIndexImp с аргументами Hit, UnitDir. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает FindFaceIndexImp(Hit, UnitDir)
```

<a id="sym-1510944"></a>

## PhysicsObjectPhysicsCoreInterface::GetScene

Source/Runtime/PhysicsCore/Private/PhysicsObjectPhysicsCoreInterface.cpp, строка 8 · function

```
FChaosScene * PhysicsObjectPhysicsCoreInterface::GetScene(TArrayView<const Chaos::FConstPhysicsObjectHandle> InObjects)
```

AST · строки 8–16

```
10 Объявляет — Chaos::FPBDRigidsSolver* Solver = Chaos::FPhysicsObjectInterface::GetSolver(InObjects);
11 Если (!Solver)
13   Возвращает nullptr
15 Возвращает reinterpret_cast<FChaosScene*>(Solver->PhysSceneHack)
```

<a id="sym-1510945"></a>

## PhysicsObjectPhysicsCoreInterface::GetScene

Source/Runtime/PhysicsCore/Private/PhysicsObjectPhysicsCoreInterface.cpp, строка 18 · function

```
FChaosScene * PhysicsObjectPhysicsCoreInterface::GetScene(const Chaos::FConstPhysicsObjectHandle InObject)
```

AST · строки 18–26

```
20 Объявляет — Chaos::FPBDRigidsSolver* Solver = Chaos::FPhysicsObjectInterface::GetSolver(InObject);
21 Если (!Solver)
23   Возвращает nullptr
25 Возвращает reinterpret_cast<FChaosScene*>(Solver->PhysSceneHack)
```

<a id="sym-1510946"></a>

## UPhysicsSettingsCore::SetDefaultSettings

Source/Runtime/PhysicsCore/Private/PhysicsSettingsCore.cpp, строка 10 · function

```
void UPhysicsSettingsCore::SetDefaultSettings(UPhysicsSettingsCore * InSettings)
```

Выполняет присваивание DefaultSettings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в DefaultSettings значение InSettings
```

<a id="sym-1510947"></a>

## UPhysicsSettingsCore::Get

Source/Runtime/PhysicsCore/Private/PhysicsSettingsCore.cpp, строка 15 · function

```
UPhysicsSettingsCore * UPhysicsSettingsCore::Get()
```

AST · строки 15–25

```
18 Если (DefaultSettings != nullptr)
20   Возвращает DefaultSettings
24 Возвращает CastChecked<UPhysicsSettingsCore>(UPhysicsSettingsCore::StaticClass()->GetDefaultObject())
```

<a id="sym-1510948"></a>

## UPhysicsSettingsCore::UPhysicsSettingsCore

Source/Runtime/PhysicsCore/Private/PhysicsSettingsCore.cpp, строка 27 · function

```
UPhysicsSettingsCore::UPhysicsSettingsCore(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–51

```
28 Инициализирует — : Super(ObjectInitializer) , DefaultGravityZ(-980.f) , DefaultTerminalVelocity(4000.f) , DefaultFluidFriction(0.3f) , SimulateScratchMemorySize(262144) , RagdollAggregateThreshold(4) , TriangleMeshTriangleMinAreaThreshold(5.0f) , bEnableEnhancedDeterminism(false) , bEnableShapeSharing(false) , bEnablePCM(true) , bEnableStabilization(false) , bWarnMissingLocks(true) , bEnable2DPhysics(false) , bDefaultHasComplexCollision_DEPRECATED(true) , BounceThresholdVelocity(200.f) , MaxAngularVelocity(3600) //10 revolutions per second , ContactOffsetMultiplier(0.02f) , MinContactOffset(2.f) , MaxContactOffset(8.f) , bSimulateSkeletalMeshOnDedicatedServer(true) , DefaultShapeComplexity((ECollisionTraceFlag)-1)
50 Записывает в SectionName значение TEXT("Physics")
```

<a id="sym-1510949"></a>

## UPhysicsSettingsCore::PostInitProperties

Source/Runtime/PhysicsCore/Private/PhysicsSettingsCore.cpp, строка 53 · function

```
void UPhysicsSettingsCore::PostInitProperties()
```

AST · строки 53–63

```
55 Вызывает Super::PostInitProperties()
57 Если (DefaultShapeComplexity == TEnumAsByte<ECollisionTraceFlag>(-1))
59   Записывает в DefaultShapeComplexity значение bDefaultHasComplexCollision_DEPRECATED ? CTF_UseSimpleAndComplex : CTF_UseSimpleAsComplex
62 Вызывает SolverOptions.MoveRenamedPropertyValues()
```

<a id="sym-1510950"></a>

## FSQAcceleratorUnion::Raycast

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 19 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FSQAcceleratorUnion::Raycast(const FVector & Start,const FVector & Dir,const float DeltaMagnitude,FPhysicsHitCallback<FHitRaycast> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback) const
```

AST · строки 19–25

```
21 Перебор — for(const ISQAccelerator* Accelerator : Accelerators)
23   Вызывает Accelerator->Raycast(Start, Dir, DeltaMagnitude, HitBuffer, OutputFlags, QueryFilterData, QueryCallback)
```

<a id="sym-1510951"></a>

## FSQAcceleratorUnion::Sweep

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 27 · function

```
void FSQAcceleratorUnion::Sweep(const FPhysicsGeometry & QueryGeom,const FTransform & StartTM,const FVector & Dir,const float DeltaMagnitude,FPhysicsHitCallback<FHitSweep> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback) const
```

AST · строки 27–33

```
29 Перебор — for(const ISQAccelerator* Accelerator : Accelerators)
31   Вызывает Accelerator->Sweep(QueryGeom, StartTM, Dir, DeltaMagnitude, HitBuffer, OutputFlags, QueryFilterData, QueryCallback)
```

<a id="sym-1510952"></a>

## FSQAcceleratorUnion::Overlap

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 35 · function

```
void FSQAcceleratorUnion::Overlap(const FPhysicsGeometry & QueryGeom,const FTransform & GeomPose,FPhysicsHitCallback<FHitOverlap> & HitBuffer,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback) const
```

AST · строки 35–41

```
37 Перебор — for(const ISQAccelerator* Accelerator : Accelerators)
39   Вызывает Accelerator->Overlap(QueryGeom, GeomPose, HitBuffer, QueryFilterData, QueryCallback)
```

<a id="sym-1510953"></a>

## FSQAcceleratorUnion::AddSQAccelerator

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 43 · function

```
void FSQAcceleratorUnion::AddSQAccelerator(ISQAccelerator * InAccelerator)
```

Передаёт управление Accelerators.AddUnique с аргументами InAccelerator. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Accelerators.AddUnique(InAccelerator)
```

<a id="sym-1510954"></a>

## FSQAcceleratorUnion::RemoveSQAccelerator

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 48 · function

```
void FSQAcceleratorUnion::RemoveSQAccelerator(ISQAccelerator * AcceleratorToRemove)
```

Передаёт управление Accelerators.RemoveSingleSwap с аргументами AcceleratorToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает Accelerators.RemoveSingleSwap(AcceleratorToRemove)
```

<a id="sym-1510955"></a>

## FChaosSQAccelerator::FChaosSQAccelerator

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 54 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FChaosSQAccelerator::FChaosSQAccelerator(const Chaos::ISpatialAcceleration<Chaos::FAccelerationStructureHandle,Chaos::FReal,3> & InSpatialAcceleration)
```

AST · строки 54–56

```
55 Инициализирует — : SpatialAcceleration(InSpatialAcceleration)
56 Пустое тело функции.
```

<a id="sym-1510956"></a>

## FChaosSQAccelerator::RaycastImp

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 65 · function

```
void FChaosSQAccelerator::RaycastImp(const FVector & Start,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<TRaycastHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & CommonParams) const
```

AST · строки 65–74

```
67 Объявляет — using namespace Chaos;
68 Объявляет — using namespace ChaosInterface;
70 Объявляет — TSQVisitor<TSphere<FReal, 3>, FAccelerationStructureHandle, TRaycastHit, std::is_same<TRaycastHit, FRaycastHit>::value> RaycastVisitor(Start, Dir, HitBuffer, OutputFlags, CommonParams);
71 Вызывает HitBuffer.IncFlushCount()
72 Вызывает SpatialAcceleration.Raycast(Start, Dir, DeltaMagnitude, RaycastVisitor)
73 Вызывает HitBuffer.DecFlushCount()
```

<a id="sym-1510957"></a>

## FChaosSQAccelerator::Raycast

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 76 · function

```
void FChaosSQAccelerator::Raycast(const FVector & Start,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<ChaosInterface::FRaycastHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & CommonParams) const
```

Передаёт управление RaycastImp с аргументами Start, Dir, DeltaMagnitude, HitBuffer, OutputFlags, CommonParams. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает RaycastImp(Start, Dir, DeltaMagnitude, HitBuffer, OutputFlags, CommonParams)
```

<a id="sym-1510958"></a>

## FChaosSQAccelerator::Raycast

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 81 · function

```
void FChaosSQAccelerator::Raycast(const FVector & Start,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<ChaosInterface::FPTRaycastHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & CommonParams) const
```

Передаёт управление RaycastImp с аргументами Start, Dir, DeltaMagnitude, HitBuffer, OutputFlags, CommonParams. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает RaycastImp(Start, Dir, DeltaMagnitude, HitBuffer, OutputFlags, CommonParams)
```

<a id="sym-1510959"></a>

## FChaosSQAccelerator::Sweep

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 86 · function

```
void FChaosSQAccelerator::Sweep(const Chaos::FImplicitObject & QueryGeom,const FTransform & StartTM,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<ChaosInterface::FSweepHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & CommonParams) const
```

AST · строки 86–92

```
88 Возвращает Chaos::Utilities::CastHelper(QueryGeom, StartTM, [this, &Dir, &DeltaMagnitude, &HitBuffer, &OutputFlags, &CommonParams](const auto& Downcast, const FTransform& StartFullTM) { return SweepHelper(Downcast, SpatialAcceleration, StartFullTM, Dir, DeltaMagnitude, HitBuffer, OutputFlags, CommonParams); })
```

<a id="sym-1510960"></a>

## FChaosSQAccelerator::Sweep::__anon472f0ad70102

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 89 · function

```
FChaosSQAccelerator::Sweep::__anon472f0ad70102(const auto& Downcast, const FTransform& StartFullTM)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [this, &Dir, &DeltaMagnitude, &HitBuffer, &OutputFlags, &CommonParams]
90 Возвращает SweepHelper(Downcast, SpatialAcceleration, StartFullTM, Dir, DeltaMagnitude, HitBuffer, OutputFlags, CommonParams)
```

<a id="sym-1510961"></a>

## FChaosSQAccelerator::Sweep

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 94 · function

```
void FChaosSQAccelerator::Sweep(const Chaos::FImplicitObject & QueryGeom,const FTransform & StartTM,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<ChaosInterface::FPTSweepHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & CommonParams) const
```

AST · строки 94–100

```
96 Возвращает Chaos::Utilities::CastHelper(QueryGeom, StartTM, [this, &Dir, &DeltaMagnitude, &HitBuffer, &OutputFlags, &CommonParams](const auto& Downcast, const FTransform& StartFullTM) { return SweepHelper(Downcast, SpatialAcceleration, StartFullTM, Dir, DeltaMagnitude, HitBuffer, OutputFlags, CommonParams); })
```

<a id="sym-1510962"></a>

## FChaosSQAccelerator::Sweep::__anon472f0ad70202

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 97 · function

```
FChaosSQAccelerator::Sweep::__anon472f0ad70202(const auto& Downcast, const FTransform& StartFullTM)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [this, &Dir, &DeltaMagnitude, &HitBuffer, &OutputFlags, &CommonParams]
98 Возвращает SweepHelper(Downcast, SpatialAcceleration, StartFullTM, Dir, DeltaMagnitude, HitBuffer, OutputFlags, CommonParams)
```

<a id="sym-1510963"></a>

## FChaosSQAccelerator::Overlap

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 102 · function

```
void FChaosSQAccelerator::Overlap(const Chaos::FImplicitObject & QueryGeom,const FTransform & GeomPose,ChaosInterface::FSQHitBuffer<ChaosInterface::FOverlapHit> & HitBuffer,const ChaosInterface::FSceneQueryCommonParams & CommonParams) const
```

AST · строки 102–108

```
104 Возвращает Chaos::Utilities::CastHelper(QueryGeom, GeomPose, [this, &HitBuffer, &CommonParams](const auto& Downcast, const FTransform& GeomFullPose) { return OverlapHelper(Downcast, SpatialAcceleration, GeomFullPose, HitBuffer, CommonParams); })
```

<a id="sym-1510964"></a>

## FChaosSQAccelerator::Overlap::__anon472f0ad70302

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 105 · function

```
FChaosSQAccelerator::Overlap::__anon472f0ad70302(const auto& Downcast, const FTransform& GeomFullPose)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [this, &HitBuffer, &CommonParams]
106 Возвращает OverlapHelper(Downcast, SpatialAcceleration, GeomFullPose, HitBuffer, CommonParams)
```

<a id="sym-1510965"></a>

## FChaosSQAccelerator::Overlap

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 110 · function

```
void FChaosSQAccelerator::Overlap(const Chaos::FImplicitObject & QueryGeom,const FTransform & GeomPose,ChaosInterface::FSQHitBuffer<ChaosInterface::FPTOverlapHit> & HitBuffer,const ChaosInterface::FSceneQueryCommonParams & CommonParams) const
```

AST · строки 110–116

```
112 Возвращает Chaos::Utilities::CastHelper(QueryGeom, GeomPose, [this, &HitBuffer, &CommonParams](const auto& Downcast, const FTransform& GeomFullPose) { return OverlapHelper(Downcast, SpatialAcceleration, GeomFullPose, HitBuffer, CommonParams); })
```

<a id="sym-1510966"></a>

## FChaosSQAccelerator::Overlap::__anon472f0ad70402

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 113 · function

```
FChaosSQAccelerator::Overlap::__anon472f0ad70402(const auto& Downcast, const FTransform& GeomFullPose)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [this, &HitBuffer, &CommonParams]
114 Возвращает OverlapHelper(Downcast, SpatialAcceleration, GeomFullPose, HitBuffer, CommonParams)
```

<a id="sym-1510967"></a>

## FChaosSQAccelerator::Raycast

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 119 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FChaosSQAccelerator::Raycast(const FVector & Start,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<ChaosInterface::FRaycastHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback,const ChaosInterface::FQueryDebugParams & DebugParams) const
```

AST · строки 119–123

```
121 Объявляет — const ChaosInterface::FSceneQueryCommonParams CommonData(QueryCallback, QueryFilterData, DebugParams);
122 Вызывает RaycastImp(Start, Dir, DeltaMagnitude, HitBuffer, OutputFlags, CommonData)
```

<a id="sym-1510968"></a>

## FChaosSQAccelerator::Raycast

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 125 · function

```
void FChaosSQAccelerator::Raycast(const FVector & Start,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<ChaosInterface::FPTRaycastHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback,const ChaosInterface::FQueryDebugParams & DebugParams) const
```

AST · строки 125–129

```
127 Объявляет — const ChaosInterface::FSceneQueryCommonParams CommonData(QueryCallback, QueryFilterData, DebugParams);
128 Вызывает RaycastImp(Start, Dir, DeltaMagnitude, HitBuffer, OutputFlags, CommonData)
```

<a id="sym-1510969"></a>

## FChaosSQAccelerator::Sweep

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 131 · function

```
void FChaosSQAccelerator::Sweep(const Chaos::FImplicitObject & QueryGeom,const FTransform & StartTM,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<ChaosInterface::FSweepHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback,const ChaosInterface::FQueryDebugParams & DebugParams) const
```

AST · строки 131–137

```
133 Возвращает Chaos::Utilities::CastHelper(QueryGeom, StartTM, [&](const auto& Downcast, const FTransform& StartFullTM) { return SweepHelper(Downcast, SpatialAcceleration, StartFullTM, Dir, DeltaMagnitude, HitBuffer, OutputFlags, QueryFilterData, QueryCallback, DebugParams); })
```

<a id="sym-1510970"></a>

## FChaosSQAccelerator::Sweep::__anon472f0ad70502

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 134 · function

```
FChaosSQAccelerator::Sweep::__anon472f0ad70502(const auto& Downcast, const FTransform& StartFullTM)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [&]
135 Возвращает SweepHelper(Downcast, SpatialAcceleration, StartFullTM, Dir, DeltaMagnitude, HitBuffer, OutputFlags, QueryFilterData, QueryCallback, DebugParams)
```

<a id="sym-1510971"></a>

## FChaosSQAccelerator::Sweep

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 139 · function

```
void FChaosSQAccelerator::Sweep(const Chaos::FImplicitObject & QueryGeom,const FTransform & StartTM,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<ChaosInterface::FPTSweepHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback,const ChaosInterface::FQueryDebugParams & DebugParams) const
```

AST · строки 139–145

```
141 Возвращает Chaos::Utilities::CastHelper(QueryGeom, StartTM, [&](const auto& Downcast, const FTransform& StartFullTM) { return SweepHelper(Downcast, SpatialAcceleration, StartFullTM, Dir, DeltaMagnitude, HitBuffer, OutputFlags, QueryFilterData, QueryCallback, DebugParams); })
```

<a id="sym-1510972"></a>

## FChaosSQAccelerator::Sweep::__anon472f0ad70602

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 142 · function

```
FChaosSQAccelerator::Sweep::__anon472f0ad70602(const auto& Downcast, const FTransform& StartFullTM)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [&]
143 Возвращает SweepHelper(Downcast, SpatialAcceleration, StartFullTM, Dir, DeltaMagnitude, HitBuffer, OutputFlags, QueryFilterData, QueryCallback, DebugParams)
```

<a id="sym-1510973"></a>

## FChaosSQAccelerator::Overlap

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 147 · function

```
void FChaosSQAccelerator::Overlap(const Chaos::FImplicitObject & QueryGeom,const FTransform & GeomPose,ChaosInterface::FSQHitBuffer<ChaosInterface::FOverlapHit> & HitBuffer,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback,const ChaosInterface::FQueryDebugParams & DebugParams) const
```

AST · строки 147–153

```
149 Возвращает Chaos::Utilities::CastHelper(QueryGeom, GeomPose, [&](const auto& Downcast, const FTransform& GeomFullPose) { return OverlapHelper(Downcast, SpatialAcceleration, GeomFullPose, HitBuffer, QueryFilterData, QueryCallback, DebugParams); })
```

<a id="sym-1510974"></a>

## FChaosSQAccelerator::Overlap::__anon472f0ad70702

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 150 · function

```
FChaosSQAccelerator::Overlap::__anon472f0ad70702(const auto& Downcast, const FTransform& GeomFullPose)
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [&]
151 Возвращает OverlapHelper(Downcast, SpatialAcceleration, GeomFullPose, HitBuffer, QueryFilterData, QueryCallback, DebugParams)
```

<a id="sym-1510975"></a>

## FChaosSQAccelerator::Overlap

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 155 · function

```
void FChaosSQAccelerator::Overlap(const Chaos::FImplicitObject & QueryGeom,const FTransform & GeomPose,ChaosInterface::FSQHitBuffer<ChaosInterface::FPTOverlapHit> & HitBuffer,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback,const ChaosInterface::FQueryDebugParams & DebugParams) const
```

AST · строки 155–158

```
157 Возвращает Chaos::Utilities::CastHelper(QueryGeom, GeomPose, [&](const auto& Downcast, const FTransform& GeomFullPose) { return OverlapHelper(Downcast, SpatialAcceleration, GeomFullPose, HitBuffer, QueryFilterData, QueryCallback, DebugParams); })
```

<a id="sym-1510976"></a>

## FChaosSQAccelerator::Overlap::__anon472f0ad70802

Source/Runtime/PhysicsCore/Private/SQAccelerator.cpp, строка 157 · function

```
FChaosSQAccelerator::Overlap::__anon472f0ad70802(const auto& Downcast, const FTransform& GeomFullPose)
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [&]
157 Возвращает OverlapHelper(Downcast, SpatialAcceleration, GeomFullPose, HitBuffer, QueryFilterData, QueryCallback, DebugParams)
```

<a id="sym-1510977"></a>

## FSQCaptureFilterCallback::FSQCaptureFilterCallback

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 17 · function

```
FSQCaptureFilterCallback::FSQCaptureFilterCallback(const FSQCapture & InCapture)
```

AST · строки 17–17

```
17 Инициализирует — : Capture(InCapture)
17 Пустое тело функции.
```

<a id="sym-1510978"></a>

## FSQCaptureFilterCallback::~FSQCaptureFilterCallback

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 18 · function

```
FSQCaptureFilterCallback::~FSQCaptureFilterCallback()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1510979"></a>

## FSQCaptureFilterCallback::PostFilter

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 19 · function

```
ECollisionQueryHitType FSQCaptureFilterCallback::PostFilter(const FCollisionFilterData & FilterData,const ChaosInterface::FQueryHit & Hit)
```

AST · строки 19–19

```
19 Возвращает ECollisionQueryHitType::Touch
```

<a id="sym-1510980"></a>

## FSQCaptureFilterCallback::PreFilter

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 20 · function

```
ECollisionQueryHitType FSQCaptureFilterCallback::PreFilter(const FCollisionFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticle & Actor)
```

Возвращает результат Capture.GetFilterResult с аргументами &Shape, &Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает Capture.GetFilterResult(&Shape, &Actor)
```

<a id="sym-1510981"></a>

## FSQCaptureFilterCallback::PostFilter

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 22 · function

```
ECollisionQueryHitType FSQCaptureFilterCallback::PostFilter(const FCollisionFilterData & FilterData,const ChaosInterface::FPTQueryHit & Hit)
```

AST · строки 22–22

```
22 Вызывает ensure(false)
22 Возвращает ECollisionQueryHitType::Touch
```

<a id="sym-1510982"></a>

## FSQCaptureFilterCallback::PreFilter

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 23 · function

```
ECollisionQueryHitType FSQCaptureFilterCallback::PreFilter(const FCollisionFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticleHandle & Actor)
```

AST · строки 23–23

```
23 Вызывает ensure(false)
23 Возвращает ECollisionQueryHitType::Touch
```

<a id="sym-1510983"></a>

## FSQCapture::FSQCapture

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 29 · function

```
FSQCapture::FSQCapture(FPhysTestSerializer & InPhysSerializer)
```

AST · строки 29–37

```
30 Инициализирует — : OutputFlags(EHitFlags::None) , ChaosImplicitGeometry(nullptr) , PhysSerializer(InPhysSerializer) , bDiskDataIsChaos(false) , bChaosDataReady(false) , bPhysXDataReady(false)
36 Пустое тело функции.
```

<a id="sym-1510984"></a>

## FSQCapture::~FSQCapture

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 39 · function

```
FSQCapture::~FSQCapture()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1510985"></a>

## SerializeQueryFilterData

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 43 · function

```
void SerializeQueryFilterData(FArchive & Ar,ChaosInterface::FQueryFilterData & QueryFilterData)
```

AST · строки 43–53

```
45 Операция — Ar << QueryFilterData.data.word0
46 Операция — Ar << QueryFilterData.data.word1
47 Операция — Ar << QueryFilterData.data.word2
48 Операция — Ar << QueryFilterData.data.word3
49 Объявляет — uint16 Flags = QueryFilterData.flags;
50 Операция — Ar << Flags
51 Записывает в QueryFilterData.flags значение (FChaosQueryFlags)Flags
52 Операция — Ar << QueryFilterData.clientId
```

<a id="sym-1510986"></a>

## FSQCapture::SerializeChaosActorToShapeHitsArray

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 55 · function

```
void FSQCapture::SerializeChaosActorToShapeHitsArray(Chaos::FChaosArchive & Ar)
```

AST · строки 55–96

```
57 Объявляет — int32 NumActors = ChaosActorToShapeHitsArray.Num();
58 Операция — Ar << NumActors
59 Если (Ar.IsLoading())
61   Цикл — for (int32 ActorIdx = 0; ActorIdx < NumActors; ++ActorIdx)
63     Объявляет — Chaos::TSerializablePtr<Chaos::FGeometryParticle>Actor;
64     Операция — Ar << Actor
65     Объявляет — int32 NumShapes;
66     Операция — Ar << NumShapes
68     Объявляет — TArray<TPair<Chaos::FPerShapeData*, ECollisionQueryHitType>> Pairs;
69     Цикл — for (int32 ShapeIdx = 0; ShapeIdx < NumShapes; ++ShapeIdx)
71       Объявляет — Chaos::TSerializablePtr<Chaos::FPerShapeData> Shape;
72       Операция — Ar << Shape
73       Объявляет — ECollisionQueryHitType HitType;
74       Операция — Ar << HitType
75       Вызывает Pairs.Emplace(const_cast<Chaos::FPerShapeData*>(Shape.Get()), HitType)
77     Вызывает ChaosActorToShapeHitsArray.Add(const_cast<Chaos::FGeometryParticle*>(Actor.Get()), Pairs)
80 Иначе
80   Если (Ar.IsSaving())
82     Перебор — for (auto& Itr : ChaosActorToShapeHitsArray)
84       Операция — Ar << AsAlwaysSerializable(Itr.Key)
85       Объявляет — int32 NumShapes = Itr.Value.Num();
86       Операция — Ar << NumShapes
88       Перебор — for (auto& Pair : Itr.Value)
90         Операция — Ar << AsAlwaysSerializable(Pair.Key)
91         Операция — Ar << Pair.Value
```

<a id="sym-1510987"></a>

## FSQCapture::SerializeChaosBuffers

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 99 · function

```
void FSQCapture::SerializeChaosBuffers(Chaos::FChaosArchive & Ar,int32 Version,ChaosInterface::FSQHitBuffer<THit> & ChaosBuffer)
```

AST · строки 99–139

```
101 Объявляет — bool bHasBlock = ChaosBuffer.HasBlockingHit();
102 Операция — Ar << bHasBlock
104 Если (bHasBlock)
106   Если (Ar.IsLoading())
108     Объявляет — THit Hit;
109     Операция — Ar << Hit
110     Вызывает ChaosBuffer.SetBlockingHit(Hit)
112   Иначе
114     Объявляет — THit Hit = *ChaosBuffer.GetBlock();
115     Операция — Ar << Hit
119 Объявляет — int32 NumHits;
121 Записывает в NumHits значение ChaosBuffer.GetNumHits()
122 Операция — Ar << NumHits
124 Цикл — for (int32 Idx = 0; Idx < NumHits; ++Idx)
126   Если (Ar.IsLoading())
128     Объявляет — THit Touch;
129     Операция — Ar << Touch
130     Вызывает ChaosBuffer.AddTouchingHit(Touch)
132   Иначе
134     Объявляет — THit* Hits = ChaosBuffer.GetHits();
135     Операция — Ar << Hits[Idx]
```

<a id="sym-1510988"></a>

## FSQCapture::Serialize

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 141 · function

```
void FSQCapture::Serialize(Chaos::FChaosArchive & Ar)
```

AST · строки 141–189

```
143 Объявляет — static const FName SQCaptureName = "SQCapture";
144 Объявляет — Chaos::FChaosArchiveScopedMemory ScopedMemory(Ar, SQCaptureName, false);
146 Объявляет — int32 Version = 2;
147 Операция — Ar << Version
148 Операция — Ar << SQType
149 Операция — Ar << bDiskDataIsChaos
150 Операция — Ar << Dir << StartTM << DeltaMag << OutputFlags
151 Операция — Ar << GeomData
152 Операция — Ar << HitData
154 Если (Version >= 1)
156   Операция — Ar << StartPoint
159 Если (bDiskDataIsChaos == false)
161   Если (Version >= 1)
163     Вызывает SerializeQueryFilterData(Ar, QueryFilterData)
167 Если (bDiskDataIsChaos)
169   Вызывает SerializeChaosBuffers(Ar, Version, ChaosSweepBuffer)
170   Вызывает SerializeChaosBuffers(Ar, Version, ChaosRaycastBuffer)
171   Вызывает SerializeChaosBuffers(Ar, Version, ChaosOverlapBuffer)
173   Вызывает SerializeChaosActorToShapeHitsArray(Ar)
174   Вызывает SerializeQueryFilterData(Ar, QueryFilterData)
176   Если (Version >= 2)
178     Операция — Ar << ChaosImplicitGeometry
182 Если (Ar.IsLoading())
184   Если (bDiskDataIsChaos)
186     Записывает в FilterCallback значение MakeUnique<FSQCaptureFilterCallback>(*this)
```

<a id="sym-1510989"></a>

## FSQCapture::StartCaptureChaosSweep

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 191 · function

```
void FSQCapture::StartCaptureChaosSweep(const Chaos::FPBDRigidsEvolution & Evolution,const Chaos::FImplicitObject & InQueryGeom,const FTransform & InStartTM,const FVector & InDir,float InDeltaMag,FHitFlags InOutputFlags,const ChaosInterface::FQueryFilterData & QueryFilter,const FCollisionFilterData & FilterData,ICollisionQueryFilterCallbackBase & Callback)
```

AST · строки 191–207

```
193 Если (IsInGameThread())
195   Записывает в bDiskDataIsChaos значение true
196   Вызывает CaptureChaosFilterResults(Evolution, FilterData, Callback)
198   Записывает в ChaosImplicitGeometry значение InQueryGeom.CopyGeometry()
199   Записывает в StartTM значение InStartTM
200   Записывает в Dir значение InDir
201   Записывает в DeltaMag значение InDeltaMag
202   Записывает в OutputFlags значение InOutputFlags
203   Записывает в QueryFilterData значение QueryFilter
205   Записывает в SQType значение ESQType::Sweep
```

<a id="sym-1510990"></a>

## FSQCapture::EndCaptureChaosSweep

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 209 · function

```
void FSQCapture::EndCaptureChaosSweep(const ChaosInterface::FSQHitBuffer<ChaosInterface::FSweepHit> & Results)
```

AST · строки 209–216

```
211 Если (IsInGameThread())
213   Вызывает check(SQType == ESQType::Sweep)
214   Записывает в ChaosSweepBuffer значение Results
```

<a id="sym-1510991"></a>

## FSQCapture::StartCaptureChaosRaycast

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 218 · function

```
void FSQCapture::StartCaptureChaosRaycast(const Chaos::FPBDRigidsEvolution & Evolution,const FVector & InStartPoint,const FVector & InDir,float InDeltaMag,FHitFlags InOutputFlags,const ChaosInterface::FQueryFilterData & QueryFilter,const FCollisionFilterData & FilterData,ICollisionQueryFilterCallbackBase & Callback)
```

AST · строки 218–233

```
220 Если (IsInGameThread())
222   Записывает в bDiskDataIsChaos значение true
223   Вызывает CaptureChaosFilterResults(Evolution, FilterData, Callback)
225   Записывает в StartPoint значение InStartPoint
226   Записывает в Dir значение InDir
227   Записывает в DeltaMag значение InDeltaMag
228   Записывает в OutputFlags значение InOutputFlags
229   Записывает в QueryFilterData значение QueryFilter
231   Записывает в SQType значение ESQType::Raycast
```

<a id="sym-1510992"></a>

## FSQCapture::EndCaptureChaosRaycast

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 235 · function

```
void FSQCapture::EndCaptureChaosRaycast(const ChaosInterface::FSQHitBuffer<ChaosInterface::FRaycastHit> & Results)
```

AST · строки 235–242

```
237 Если (IsInGameThread())
239   Вызывает check(SQType == ESQType::Raycast)
240   Записывает в ChaosRaycastBuffer значение Results
```

<a id="sym-1510993"></a>

## FSQCapture::StartCaptureChaosOverlap

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 244 · function

```
void FSQCapture::StartCaptureChaosOverlap(const Chaos::FPBDRigidsEvolution & Evolution,const Chaos::FImplicitObject & InQueryGeom,const FTransform & InStartTM,const ChaosInterface::FQueryFilterData & QueryFilter,const FCollisionFilterData & FilterData,ICollisionQueryFilterCallbackBase & Callback)
```

AST · строки 244–257

```
246 Если (IsInGameThread())
248   Записывает в bDiskDataIsChaos значение true
249   Вызывает CaptureChaosFilterResults(Evolution, FilterData, Callback)
251   Записывает в ChaosImplicitGeometry значение InQueryGeom.CopyGeometry()
252   Записывает в StartTM значение InStartTM
253   Записывает в QueryFilterData значение QueryFilter
255   Записывает в SQType значение ESQType::Overlap
```

<a id="sym-1510994"></a>

## FSQCapture::EndCaptureChaosOverlap

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 259 · function

```
void FSQCapture::EndCaptureChaosOverlap(const ChaosInterface::FSQHitBuffer<ChaosInterface::FOverlapHit> & Results)
```

AST · строки 259–266

```
261 Если (IsInGameThread())
263   Вызывает check(SQType == ESQType::Overlap)
264   Записывает в ChaosOverlapBuffer значение Results
```

<a id="sym-1510995"></a>

## FSQCapture::CaptureChaosFilterResults

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 268 · function

```
void FSQCapture::CaptureChaosFilterResults(const Chaos::FPBDRigidsEvolution & TransientEvolution,const FCollisionFilterData & FilterData,ICollisionQueryFilterCallbackBase & Callback)
```

AST · строки 268–288

```
270 Объявляет — using namespace Chaos;
271 Объявляет — const FPBDRigidsSOAs& Particles = TransientEvolution.GetParticles();
272 Объявляет — const int32 NumTransientActors = Particles.GetParticleHandles().Size();
274 Цикл — for (int32 Idx = 0; Idx < NumTransientActors; ++Idx)
276   Объявляет — FGeometryParticle* TransientActor = Particles.GetParticleHandles().Handle(Idx)->GTGeometryParticle();
277   Объявляет — const FShapesArray& TransientShapes = TransientActor->ShapesArray();
278   Объявляет — const int32 NumTransientShapes = TransientShapes.Num();
279   Объявляет — TArray<TPair<FPerShapeData*, ECollisionQueryHitType>> ShapeHitsArray;
279   Вызывает ShapeHitsArray.Reserve(NumTransientShapes)
280   Перебор — for (const auto& TransientShape : TransientShapes)
282     Объявляет — const ECollisionQueryHitType Result = Callback.PreFilter(FilterData, *TransientShape, *TransientActor);
283     Вызывает ShapeHitsArray.Emplace(TransientShape.Get(), Result)
286   Вызывает ChaosActorToShapeHitsArray.Add(TransientActor, ShapeHitsArray)
```

<a id="sym-1510996"></a>

## GetFilterResultHelper

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 291 · function

```
ECollisionQueryHitType GetFilterResultHelper(const TShape * Shape,const TActor * Actor,const TMap<TActor *,TArray<TPair<TShape *,ECollisionQueryHitType>>> & ActorToShapeHitsArray)
```

AST · строки 291–307

```
293 Если (const TArray<TPair<TShape*, ECollisionQueryHitType>>* ActorToPairs = ActorToShapeHitsArray.Find(Actor))
295   Перебор — for (const TPair<TShape*, ECollisionQueryHitType>& Pair : *ActorToPairs)
297     Если (Pair.Key == Shape)
299       Возвращает Pair.Value
305 Вызывает ensure(false)
306 Возвращает ECollisionQueryHitType::None
```

<a id="sym-1510997"></a>

## FSQCapture::GetFilterResult

Source/Runtime/PhysicsCore/Private/SQCapture.cpp, строка 309 · function

```
ECollisionQueryHitType FSQCapture::GetFilterResult(const Chaos::FPerShapeData * Shape,const Chaos::FGeometryParticle * Actor) const
```

Возвращает результат GetFilterResultHelper с аргументами Shape, Actor, ChaosActorToShapeHitsArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает GetFilterResultHelper(Shape, Actor, ChaosActorToShapeHitsArray)
```

<a id="sym-1510998"></a>

## LowLevelRaycastImp

Source/Runtime/PhysicsCore/Private/SceneQueryChaosImp.h, строка 10 · function

```
bool LowLevelRaycastImp(const FVector & Start,const FVector & Dir,float DeltaMag,const Chaos::FImplicitObject & Shape,const FTransform ActorTM,EHitFlags OutputFlags,FHitRaycast & Hit)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 10–14

```
13 Возвращает false
```

<a id="sym-1510999"></a>

## LowLevelSweepImp

Source/Runtime/PhysicsCore/Private/SceneQueryChaosImp.h, строка 16 · function

```
bool LowLevelSweepImp(const FTransform & StartTM,const FVector & Dir,float DeltaMag,const FPhysicsGeometry & SweepGeom,const Chaos::FImplicitObject & Shape,const FTransform ActorTM,EHitFlags OutputFlags,FHitSweep & Hit)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–20

```
19 Возвращает false
```

<a id="sym-1511000"></a>

## LowLevelOverlapImp

Source/Runtime/PhysicsCore/Private/SceneQueryChaosImp.h, строка 22 · function

```
bool LowLevelOverlapImp(const FTransform & GeomPose,const FPhysicsGeometry & OverlapGeom,const Chaos::FImplicitObject & Shape,const FTransform ActorTM,FHitOverlap & Overlap)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–26

```
25 Возвращает false
```

