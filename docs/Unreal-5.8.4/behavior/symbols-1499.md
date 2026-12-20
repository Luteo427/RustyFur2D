# Записи 1498001–1499000

[По модулям](README.md) · [Предыдущий том](symbols-1498.md) · [Следующий том](symbols-1500.md)

<a id="sym-1498001"></a>

## FBuildPatchUtils::GetDataTypeOldFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 112 · function

```
FString FBuildPatchUtils::GetDataTypeOldFilename(EBuildPatchDataType DataType,const FGuid & Guid)
```

AST · строки 112–127

```
114 Вызывает check(Guid.IsValid())
116 Выбор ветви — switch (DataType)
118   Ветка EBuildPatchDataType::ChunkData
119     Возвращает GetChunkOldFilename(Guid)
120   Ветка EBuildPatchDataType::FileData
121     Возвращает GetFileOldFilename(Guid)
125 Вызывает check(false)
126 Возвращает TEXT("")
```

<a id="sym-1498002"></a>

## FBuildPatchUtils::GetDataFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 129 · function

```
FString FBuildPatchUtils::GetDataFilename(const FBuildPatchAppManifestRef & Manifest,const FGuid & DataGUID)
```

AST · строки 129–132

```
131 Возвращает GetDataFilename(Manifest.Get(), DataGUID)
```

<a id="sym-1498003"></a>

## FBuildPatchUtils::GetDataFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 134 · function

```
FString FBuildPatchUtils::GetDataFilename(const FBuildPatchAppManifest & Manifest,const FGuid & DataGUID)
```

AST · строки 134–164

```
136 Объявляет — const EBuildPatchDataType DataType = Manifest.IsFileDataManifest() ? EBuildPatchDataType::FileData : EBuildPatchDataType::ChunkData;
137 Если (Manifest.GetFeatureLevel() < EFeatureLevel::DataFileRenames)
139   Возвращает FBuildPatchUtils::GetDataTypeOldFilename(DataType, DataGUID)
141 Иначе
141   Если (DataType == EBuildPatchDataType::ChunkData)
143     Объявляет — const FChunkInfo* ChunkInfo = Manifest.GetChunkInfo(DataGUID);
145     Вызывает check(ChunkInfo != nullptr)
146     Возвращает FBuildPatchUtils::GetChunkNewFilename(Manifest.GetFeatureLevel(), *ChunkInfo)
148   Иначе
148     Если (Manifest.GetFeatureLevel() <= EFeatureLevel::StoredAsCompressedUClass)
150       Объявляет — FSHAHash FileHash;
151       Объявляет — const bool bFound = Manifest.GetFileHash(DataGUID, FileHash);
153       Вызывает check(bFound)
154       Возвращает FBuildPatchUtils::GetFileNewFilename(Manifest.GetFeatureLevel(), DataGUID, FileHash)
156     Иначе
158       Объявляет — uint64 FileHash;
159       Объявляет — const bool bFound = Manifest.GetFilePartHash(DataGUID, FileHash);
161       Вызывает check(bFound)
162       Возвращает FBuildPatchUtils::GetFileNewFilename(Manifest.GetFeatureLevel(), DataGUID, FileHash)
```

<a id="sym-1498004"></a>

## FBuildPatchUtils::GetGUIDFromFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 166 · function

```
bool FBuildPatchUtils::GetGUIDFromFilename(const FString & DataFilename,FGuid & DataGUID)
```

AST · строки 166–181

```
168 Объявляет — const FString DataBaseFilename = FPaths::GetBaseFilename(DataFilename);
169 Объявляет — FString GuidString;
170 Если (DataBaseFilename.Len() == 49)
172   Записывает в GuidString значение DataBaseFilename.Right(32)
173   Возвращает FGuid::Parse(GuidString, DataGUID)
175 Иначе
175   Если (DataBaseFilename.Len() == 34)
177     Записывает в GuidString значение DataBaseFilename.Right(22)
178     Возвращает BuildPatchUtils::FromMiniUriString(GuidString, DataGUID)
180 Возвращает false
```

<a id="sym-1498005"></a>

## FBuildPatchUtils::GenerateNewBuildId

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 183 · function

```
FString FBuildPatchUtils::GenerateNewBuildId()
```

AST · строки 183–194

```
185 Объявляет — FGuid NewGuid = FGuid::NewGuid();
187 Объявляет — FString BuildId = FBase64::Encode((const uint8*)&NewGuid, sizeof(FGuid));
189 Вызывает BuildId.ReplaceInline(TEXT("+"), TEXT("-"), ESearchCase::CaseSensitive)
190 Вызывает BuildId.ReplaceInline(TEXT("/"), TEXT("_"), ESearchCase::CaseSensitive)
192 Вызывает BuildId.ReplaceInline(TEXT("="), TEXT(""), ESearchCase::CaseSensitive)
193 Возвращает BuildId
```

<a id="sym-1498006"></a>

## FBuildPatchUtils::GetBackwardsCompatibleBuildId

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 196 · function

```
FString FBuildPatchUtils::GetBackwardsCompatibleBuildId(const FManifestMeta & ManifestMeta)
```

AST · строки 196–222

```
199 Объявляет — FSHA1 Sha;
200 Объявляет — FSHAHash Hash;
201 Вызывает Sha.Update((const uint8*)&ManifestMeta.AppID, sizeof(ManifestMeta.AppID))
203 Объявляет — FTCHARToUTF8 UTF8AppName(*ManifestMeta.AppName);
204 Объявляет — FTCHARToUTF8 UTF8BuildVersion(*ManifestMeta.BuildVersion);
205 Объявляет — FTCHARToUTF8 UTF8LaunchExe(*ManifestMeta.LaunchExe);
206 Объявляет — FTCHARToUTF8 UTF8LaunchCommand(*ManifestMeta.LaunchCommand);
207 Вызывает Sha.Update((const uint8*)UTF8AppName.Get(), sizeof(ANSICHAR) * UTF8AppName.Length())
208 Вызывает Sha.Update((const uint8*)UTF8BuildVersion.Get(), sizeof(ANSICHAR) * UTF8BuildVersion.Length())
209 Вызывает Sha.Update((const uint8*)UTF8LaunchExe.Get(), sizeof(ANSICHAR) * UTF8LaunchExe.Length())
210 Вызывает Sha.Update((const uint8*)UTF8LaunchCommand.Get(), sizeof(ANSICHAR) * UTF8LaunchCommand.Length())
211 Вызывает Sha.Final()
212 Вызывает Sha.GetHash(Hash.Hash)
215 Объявляет — FString BuildId = FBase64::Encode(Hash.Hash, FSHA1::DigestSize);
217 Вызывает BuildId.ReplaceInline(TEXT("+"), TEXT("-"), ESearchCase::CaseSensitive)
218 Вызывает BuildId.ReplaceInline(TEXT("/"), TEXT("_"), ESearchCase::CaseSensitive)
220 Вызывает BuildId.ReplaceInline(TEXT("="), TEXT(""), ESearchCase::CaseSensitive)
221 Возвращает BuildId
```

<a id="sym-1498007"></a>

## FBuildPatchUtils::GetChunkDeltaDirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 224 · function

```
FString FBuildPatchUtils::GetChunkDeltaDirectory(const FBuildPatchAppManifest & DestinationManifest)
```

AST · строки 224–227

```
226 Возвращает TEXT("Deltas") / DestinationManifest.GetBuildId()
```

<a id="sym-1498008"></a>

## FBuildPatchUtils::GetChunkDeltaFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 229 · function

```
FString FBuildPatchUtils::GetChunkDeltaFilename(const FBuildPatchAppManifest & SourceManifest,const FBuildPatchAppManifest & DestinationManifest,const FString & FilenameTrailer)
```

AST · строки 229–236

```
231 Если (FilenameTrailer.Len())
233   Возвращает GetChunkDeltaDirectory(DestinationManifest) / SourceManifest.GetBuildId() + TEXT("-") + FilenameTrailer + TEXT(".delta")
235 Возвращает GetChunkDeltaDirectory(DestinationManifest) / SourceManifest.GetBuildId() + TEXT(".delta")
```

<a id="sym-1498009"></a>

## FBuildPatchUtils::VerifyFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 238 · function

```
uint8 FBuildPatchUtils::VerifyFile(IFileSystem * FileSystem,const FString & FileToVerify,const FSHAHash & Hash1,const FSHAHash & Hash2)
```

AST · строки 238–244

```
240 Объявляет — FBuildPatchFloatDelegate NoProgressDelegate;
241 Объявляет — FBuildPatchBoolRetDelegate NoPauseDelegate;
242 Объявляет — FBuildPatchBoolRetDelegate NoAbortDelegate;
243 Возвращает VerifyFile(FileSystem, FileToVerify, Hash1, Hash2, NoProgressDelegate, NoPauseDelegate, NoAbortDelegate)
```

<a id="sym-1498010"></a>

## FBuildPatchUtils::VerifyFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 246 · function

```
uint8 FBuildPatchUtils::VerifyFile(IFileSystem * FileSystem,const FString & FileToVerify,const FSHAHash & Hash1,const FSHAHash & Hash2,FBuildPatchFloatDelegate ProgressDelegate,FBuildPatchBoolRetDelegate ShouldPauseDelegate,FBuildPatchBoolRetDelegate ShouldAbortDelegate)
```

AST · строки 246–290

```
248 Объявляет — uint8 ReturnValue = 0;
249 Объявляет — TUniquePtr<FArchive> FileReader = FileSystem->CreateFileReader(*FileToVerify);
250 Вызывает ProgressDelegate.ExecuteIfBound(0.0f)
251 Если (FileReader.IsValid())
253   Объявляет — FSHA1 HashState;
254   Объявляет — FSHAHash HashValue;
255   Объявляет — const int64 FileSize = FileReader->TotalSize();
256   Объявляет — uint8* FileReadBuffer = new uint8[FileBufferSize];
257   Цикл с условием — while (!FileReader->AtEnd() && (!ShouldAbortDelegate.IsBound() || !ShouldAbortDelegate.Execute()))
260     Цикл с условием — while ((ShouldPauseDelegate.IsBound() && ShouldPauseDelegate.Execute()) && (!ShouldAbortDelegate.IsBound() || !ShouldAbortDelegate.Execute()))
263       Вызывает FPlatformProcess::Sleep(0.1f)
266     Объявляет — const int64 SizeLeft = FileSize - FileReader->Tell();
267     Объявляет — const uint32 ReadLen = FMath::Min< int64 >(FileBufferSize, SizeLeft);
268     Вызывает FileReader->Serialize(FileReadBuffer, ReadLen)
269     Вызывает HashState.Update(FileReadBuffer, ReadLen)
270     Объявляет — const double FileSizeTemp = FileSize;
271     Объявляет — const float Progress = 1.0f - ((SizeLeft - ReadLen) / FileSizeTemp);
272     Вызывает ProgressDelegate.ExecuteIfBound(Progress)
274   Операция — delete[] FileReadBuffer
275   Вызывает HashState.Final()
276   Вызывает HashState.GetHash(HashValue.Hash)
277   Записывает в ReturnValue значение (HashValue == Hash1) ? 1 : (HashValue == Hash2) ? 2 : 0
278   Если (ReturnValue == 0)
280     Вызывает GLog->Logf(TEXT("BuildDataGenerator: Verify failed on %s"), *FileToVerify)
282   Вызывает FileReader->Close()
284 Иначе
286   Вызывает GLog->Logf(TEXT("BuildDataGenerator: ERROR VerifyFile cannot open %s"), *FileToVerify)
288 Вызывает ProgressDelegate.ExecuteIfBound(1.0f)
289 Возвращает ReturnValue
```

<a id="sym-1498011"></a>

## FBuildPatchUtils::SHAToBase32

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 292 · function

```
void FBuildPatchUtils::SHAToBase32(const FSHAHash & SHA,FString & OutString)
```

AST · строки 292–315

```
295 Объявляет — static const TCHAR* Alphabet = TEXT("0123456789ABCDEFGHIJKLMNOPQRSTUV");
296 Вызывает OutString.Empty(32)
297 Объявляет — const uint8* Bytes = SHA.Hash;
298 Цикл — for (int32 Idx = 0; (Idx + 4) < 20; Idx += 5)
300   Объявляет — const uint64 Data = ((uint64)Bytes[Idx]) << 32 | ((uint64)Bytes[Idx + 1]) << 24 | ((uint64)Bytes[Idx + 2]) << 16 | ((uint64)Bytes[Idx + 3]) << 8 | ((uint64)Bytes[Idx + 4]);
309   Цикл — for (int32 Shift = 35; Shift >= 0; Shift -= 5)
311     Объявляет — uint64 ThisRange = Data >> Shift;
312     Обновляет OutString операцией += с Alphabet[ThisRange & 0x1F]
```

<a id="sym-1498012"></a>

## FBuildPatchUtils::ResolveInstallationFileName

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 317 · function

```
FString FBuildPatchUtils::ResolveInstallationFileName(const FString & BaseInstallationDirectory,const TMap<FString,FString> & PerFileSubdirectories,const FString & BuildFilename)
```

AST · строки 317–329

```
319 Объявляет — const FString* PerFileSubdir = PerFileSubdirectories.Find(BuildFilename);
320 Если (PerFileSubdir)
323   Объявляет — FString CombinedPath = FPaths::Combine(BaseInstallationDirectory, *PerFileSubdir, BuildFilename);
324   Вызывает FPaths::NormalizeFilename(CombinedPath)
325   Вызывает FPaths::CollapseRelativeDirectories(CombinedPath, true)
326   Возвращает CombinedPath
328 Возвращает BaseInstallationDirectory / BuildFilename
```

<a id="sym-1498013"></a>

## FBuildPatchUtils::CalculateDiskSpaceRequirementsWithDeleteDuringInstall

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 331 · function

```
uint64 FBuildPatchUtils::CalculateDiskSpaceRequirementsWithDeleteDuringInstall(const TArray<FString> & InFilesToConstruct,int32 InCompletedFileCount,int64 InProgressFileSize,IBuildManifestSet * InManifestSet,const TArray<uint64> & InChunkDbSizesAtPosition,const FString & InstallDirectory,EInstallMode InstallMode)
```

AST · строки 331–396

```
340 Объявляет — uint64 TotalDeletedSize = 0;
341 Объявляет — uint64 TotalWrittenSize = 0;
343 Объявляет — int64 MaxDiskSize = 0;
344 Объявляет — int32 MaxDiskSizeFileIndex = 0;
346 Объявляет — TSet<FString> MissedCurrentFiles;
347 Если (InstallMode == EInstallMode::DestructiveInstall)
350   Вызывает InManifestSet->GetMissedFiles(InstallDirectory, MissedCurrentFiles)
353 Цикл — for (int32 FileIndex = InCompletedFileCount; FileIndex < InFilesToConstruct.Num(); FileIndex++)
355   Объявляет — const FString& Filename = InFilesToConstruct[FileIndex];
357   Если (const FFileManifest* IncomingFileManifest = InManifestSet->GetNewFileManifest(Filename))
359     Обновляет TotalWrittenSize операцией += с IncomingFileManifest->FileSize
360     Если (FileIndex == InCompletedFileCount && InProgressFileSize > 0)
363       Обновляет TotalWrittenSize операцией -= с FMath::Min<uint64>(InProgressFileSize, IncomingFileManifest->FileSize)
369   Объявляет — const uint64 TotalChunkDbSizeAtLastFile = InChunkDbSizesAtPosition[FileIndex];
370   Объявляет — const int64 CurrentDiskSize = static_cast<int64>(TotalChunkDbSizeAtLastFile + TotalWrittenSize) - static_cast<int64>(TotalDeletedSize);
371   Если (CurrentDiskSize > MaxDiskSize)
373     Записывает в MaxDiskSize значение CurrentDiskSize
374     Записывает в MaxDiskSizeFileIndex значение FileIndex
380   Если (InstallMode == EInstallMode::DestructiveInstall)
384     Объявляет — const FFileManifest* OnDiskFileManifest = InManifestSet->GetCurrentFileManifest(Filename);
386     Если (OnDiskFileManifest && !MissedCurrentFiles.Contains(Filename))
388       Обновляет TotalDeletedSize операцией += с OnDiskFileManifest->FileSize
395 Возвращает static_cast<uint64>(MaxDiskSize)
```

<a id="sym-1498014"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 31 · prototype

```
DECLARE_DELEGATE_OneParam(FBuildPatchFloatDelegate,float)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FBuildPatchFloatDelegate,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1498015"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 34 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FBuildPatchBoolRetDelegate)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FBuildPatchBoolRetDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1498016"></a>

## FBuildPatchUtils::GetChunkNewFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 56 · prototype

```
FString FBuildPatchUtils::GetChunkNewFilename(BuildPatchServices::EFeatureLevel FeatureLevel,const BuildPatchServices::FChunkInfo & Chunk)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497995)

Комментарий исходника

```
Gets the relative cloud filename for a chunk in the newest format.
@param FeatureLevel   The manifest version that references this chunk.
@param Chunk          The chunk we need a path for
@return the chunk path.
```

<a id="sym-1498017"></a>

## FBuildPatchUtils::GetChunkNewFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 57 · prototype

```
FString FBuildPatchUtils::GetChunkNewFilename(BuildPatchServices::EFeatureLevel FeatureLevel,const BuildPatchServices::FChunkHeader & Chunk)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497996)

<a id="sym-1498018"></a>

## FBuildPatchUtils::GetFileNewFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 66 · prototype

```
FString FBuildPatchUtils::GetFileNewFilename(BuildPatchServices::EFeatureLevel FeatureLevel,const FGuid & FileGUID,const FSHAHash & FileHash)
```

Употребления имени в той же области · [строка 154](symbols-1499.md#sym-1498003)

Комментарий исходника

```
Gets the the relative cloud filename for a file chunk generated from it's GUID and Hash, which is the new format.
@param FeatureLevel   The manifest version that references this file.
@param FileGUID       The file chunk Guid.
@param FileHash       The file hash value.
@return the file chunk path.
```

<a id="sym-1498019"></a>

## FBuildPatchUtils::GetFileNewFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 67 · prototype

```
FString FBuildPatchUtils::GetFileNewFilename(BuildPatchServices::EFeatureLevel FeatureLevel,const FGuid & FileGUID,const uint64 & FilePartHash)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 154](symbols-1499.md#sym-1498003)

<a id="sym-1498020"></a>

## FBuildPatchUtils::GetChunkOldFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 74 · prototype

```
FString FBuildPatchUtils::GetChunkOldFilename(const FGuid & ChunkGUID)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497999)

Комментарий исходника

```
Gets the the relative cloud filename for a chunk generated from it's GUID
@param ChunkGuid			The chunk Guid
@return	the chunk path
```

<a id="sym-1498021"></a>

## FBuildPatchUtils::GetFileOldFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 81 · prototype

```
FString FBuildPatchUtils::GetFileOldFilename(const FGuid & FileGUID)
```

[Разбор связанной реализации](symbols-1498.md#sym-1498000)

Комментарий исходника

```
Gets the the relative cloud filename for a file data part generated from it's GUID
@param FileGUID			The file part Guid
@return	The file data path
```

<a id="sym-1498022"></a>

## FBuildPatchUtils::GetDataTypeOldFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 89 · prototype

```
FString FBuildPatchUtils::GetDataTypeOldFilename(EBuildPatchDataType DataType,const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498001)

Комментарий исходника

```
Gets the filename for a specific data part type from it's GUID
@param DataType			The type of data
@param DataGUID			The data Guid
@return	the data part path
```

<a id="sym-1498023"></a>

## FBuildPatchUtils::GetDataFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 97 · prototype

```
FString FBuildPatchUtils::GetDataFilename(const FBuildPatchAppManifestRef & Manifest,const FGuid & DataGUID)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498002)

Комментарий исходника

```
Gets the relative cloud filename for any data part. Wraps the choice between all of the above
@param Manifest			The manifest referencing this data
@param DataGUID			The data Guid
@return	the data part path
```

<a id="sym-1498024"></a>

## FBuildPatchUtils::GetDataFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 98 · prototype

```
FString FBuildPatchUtils::GetDataFilename(const FBuildPatchAppManifest & Manifest,const FGuid & DataGUID)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498003)

<a id="sym-1498025"></a>

## FBuildPatchUtils::GetGUIDFromFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 106 · prototype

```
bool FBuildPatchUtils::GetGUIDFromFilename(const FString & DataFilename,FGuid & DataGUID)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498004)

Комментарий исходника

```
Gets the GUID for a data file according to it's filename (new or old)
@param DataFilename		IN		The data filename, or URL
@param DataGUID			OUT		Receives the GUID of the data
@return  True if successful, false otherwise
```

<a id="sym-1498026"></a>

## FBuildPatchUtils::GenerateNewBuildId

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 112 · prototype

```
FString FBuildPatchUtils::GenerateNewBuildId()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498005)

Комментарий исходника

```
Generates a new BuildId for a manifest. This should be used only when creating new builds, and thus saving out brand new manifests rather than copies of manifests.
@return the generated id.
```

<a id="sym-1498027"></a>

## FBuildPatchUtils::GetBackwardsCompatibleBuildId

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 120 · prototype

```
FString FBuildPatchUtils::GetBackwardsCompatibleBuildId(const BuildPatchServices::FManifestMeta & ManifestMeta)
```

Комментарий исходника

```
Creates a deterministic BuildId for use with a manifest that is at EFeatureLevel::UsesRuntimeGeneratedBuildId or older.
The id is created based on the meta data, which itself should be unique per build created.
@param ManifestMeta     The meta for the old manifest.
@return the id for this manifest.
```

<a id="sym-1498028"></a>

## FBuildPatchUtils::GetChunkDeltaDirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 127 · prototype

```
FString FBuildPatchUtils::GetChunkDeltaDirectory(const FBuildPatchAppManifest & DestinationManifest)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498007)

Комментарий исходника

```
Based on the destination manifest, get the directory that will contains the deltas for getting to it from other builds.
@param DestinationManifest   The destination manifest.
@return the CloudDir relative delta directory.
```

<a id="sym-1498029"></a>

## FBuildPatchUtils::GetChunkDeltaFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 136 · prototype

```
FString FBuildPatchUtils::GetChunkDeltaFilename(const FBuildPatchAppManifest & SourceManifest,const FBuildPatchAppManifest & DestinationManifest,const FString & FilenameTrailer)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498008)

Комментарий исходника

```
Based on the source and destination manifests, get the filename for the delta that optimises patching from source to destination.
@param SourceManifest        The source manifest.
@param DestinationManifest   The destination manifest.
@param FilenameTrailer       This is an optional parameter to allow for multiple optimized deltas for the same build pairing. If unneeded, leave as "".
@return the CloudDir relative delta filename.
```

<a id="sym-1498030"></a>

## FBuildPatchUtils::VerifyFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 150 · prototype

```
uint8 FBuildPatchUtils::VerifyFile(BuildPatchServices::IFileSystem * FileSystem,const FString & FileToVerify,const FSHAHash & Hash1,const FSHAHash & Hash2,FBuildPatchFloatDelegate ProgressDelegate,FBuildPatchBoolRetDelegate ShouldPauseDelegate,FBuildPatchBoolRetDelegate ShouldAbortDelegate)
```

Комментарий исходника

```
Checks a file against SHA1 hashes. The function takes two so that it can return no match, match with Hash1, or match with Hash2, that way we can check the file for being the same as an old manifest or new manifest
NOTE: This function is blocking and will not return until finished. Don't run on main thread.
@param FileSystem			IN		Interface to disk access.
@param FileToVerify			IN		The file to analyze.
@param Hash1					IN		A Hash to match against the file
@param Hash2					IN		A second Hash to match against the file
@param ProgressDelegate		IN		Delegate to receive progress updates in the form of a float range 0.0f to 1.0f
@param ShouldPauseDelegate	IN		Delegate that returns a bool, which if true will pause the process
@param ShouldAbortDelegate	IN		Delegate that returns a bool, which if true will abort the process
@return		0 if no match, 1 for match with Hash1, and 2 for match with Hash2
```

<a id="sym-1498031"></a>

## FBuildPatchUtils::VerifyFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 161 · prototype

```
uint8 FBuildPatchUtils::VerifyFile(BuildPatchServices::IFileSystem * FileSystem,const FString & FileToVerify,const FSHAHash & Hash1,const FSHAHash & Hash2)
```

Комментарий исходника

```
Checks a file against SHA1 hashes. The function takes two so that it can return no match, match with Hash1, or match with Hash2, that way we can check the file for being the same as an old manifest or new manifest
NOTE: This function is blocking and will not return until finished. Don't run on main thread. This allows the above function to be easily called without delegates
@param FileSystem			IN		Interface to disk access.
@param FileToVerify			IN		The file to analyze.
@param Hash1					IN		A Hash to match against the file
@param Hash2					IN		A second Hash to match against the file
@return		0 if no match, 1 for match with Hash1, and 2 for match with Hash2
```

<a id="sym-1498032"></a>

## FBuildPatchUtils::SHAToBase32

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 168 · prototype

```
void FBuildPatchUtils::SHAToBase32(const FSHAHash & SHA,FString & OutString)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498011)

Комментарий исходника

```
Encodes SHA hash to base32 and convert its to out string
@param SHA					IN		SHA hash to encode
@param OutString				OUT		String with base32 encoded value
```

<a id="sym-1498033"></a>

## FBuildPatchUtils::CalculateDiskSpaceRequirementsWithDeleteDuringInstall

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 170 · prototype

```
uint64 FBuildPatchUtils::CalculateDiskSpaceRequirementsWithDeleteDuringInstall(const TArray<FString> & InFilesToConstruct,int32 InCompletedFileCount,int64 InProgressFileSize,BuildPatchServices::IBuildManifestSet * InManifestSet,const TArray<uint64> & InChunkDbSizesAtPosition,const FString & InstallDirectory,BuildPatchServices::EInstallMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1498034"></a>

## FBuildPatchUtils::ResolveInstallationFileName

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.h, строка 183 · prototype

```
FString FBuildPatchUtils::ResolveInstallationFileName(const FString & BaseInstallationDirectory,const TMap<FString,FString> & PerFileSubdirectories,const FString & BuildFilename)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498012)

Комментарий исходника

```
Generates the path to the file we're installing by adjusting the path for per file subdirectories. Currently this does not handle
installation subdirectories which are appended as part of the manifest set.
```

<a id="sym-1498035"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchVerifyChunkData.cpp, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVerifyChunkData,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1498036"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchVerifyChunkData.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogVerifyChunkData)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1498037"></a>

## VerifyHelpers::LoadManifestFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchVerifyChunkData.cpp, строка 22 · function

```
FBuildPatchAppManifestPtr VerifyHelpers::LoadManifestFile(const FString & ManifestFilePath)
```

AST · строки 22–33

```
24 Объявляет — static FCriticalSection UObjectAllocationCS;
25 Вызывает UObjectAllocationCS.Lock()
26 Объявляет — FBuildPatchAppManifestPtr Manifest = MakeShareable(new FBuildPatchAppManifest());
27 Вызывает UObjectAllocationCS.Unlock()
28 Если (Manifest->LoadFromFile(ManifestFilePath))
30   Возвращает Manifest
32 Возвращает FBuildPatchAppManifestPtr()
```

<a id="sym-1498038"></a>

## FBuildVerifyChunkData::VerifyChunkData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchVerifyChunkData.cpp, строка 36 · function

```
bool FBuildVerifyChunkData::VerifyChunkData(const FString & SearchPath,const FString & OutputFile)
```

AST · строки 36–269

```
38 Объявляет — using namespace BuildPatchServices;
39 Объявляет — bool bSuccess = true;
41 Объявляет — FString OutputText;
43 Вызывает UE_LOGF(LogVerifyChunkData, Display, "Searching for files..")
44 Объявляет — TArray<FString> AllFiles;
45 Вызывает IFileManager::Get().FindFilesRecursive(AllFiles, *(SearchPath / TEXT("")), TEXT("*"), true, false)
47 Объявляет — TSet<FGuid> BadChunkData;
48 Объявляет — TSet<FGuid> GoodChunkData;
49 Объявляет — TSet<FGuid> SkippedChunkData;
50 Объявляет — TArray<FString> ChunkFiles;
51 Объявляет — TArray<FString> ChunkDbFiles;
52 Объявляет — TArray<FString> ManifestFiles;
53 Перебор — for (const FString& File : AllFiles)
55   Если (File.EndsWith(TEXT(".chunk")))
57     Вызывает ChunkFiles.Add(File)
59   Иначе
59     Если (File.EndsWith(TEXT(".chunkdb")))
61       Вызывает ChunkDbFiles.Add(File)
63     Иначе
63       Если (File.EndsWith(TEXT(".manifest")))
65         Вызывает ManifestFiles.Add(File)
68       Иначе
68         Если (File.EndsWith(TEXT(".delta")))
70           Вызывает ManifestFiles.Add(File)
75 Объявляет — TUniquePtr<IFileSystem> FileSystem(FFileSystemFactory::Create());
76 Объявляет — TUniquePtr<ICrypto> Crypto(FCryptoFactory::Create());
77 Объявляет — TUniquePtr<FStatsCollector> StatsCollector(FStatsCollectorFactory::Create());
78 Объявляет — TUniquePtr<ICloudChunkSourceStat> CloudChunkSourceStat(FCloudChunkSourceStatFactory::Create(StatsCollector.Get()));
79 Объявляет — FChunkDataSerializationConfig ChunkDataSerializationConfig;
81 Объявляет — TUniquePtr<IChunkDataSerialization> ChunkDataSerialization(FChunkDataSerializationFactory::Create(FileSystem.Get(), Crypto.Get(), ChunkDataSerializationConfig));
84 Операция — typedef TTuple<FString, EChunkLoadResult, FGuid> FChunkFileResult;
85 Объявляет — TArray<TFuture<FChunkFileResult>> ChunkFileResults;
86 Перебор — for (const FString& ChunkFile : ChunkFiles)
88   Объявляет — TFunction<FChunkFileResult()> Task = [ChunkFile, &ChunkDataSerialization, &SearchPath]() { FChunkFileResult Result; EChunkLoadResult LoadResult; FGuid ChunkId; FBuildPatchUtils::GetGUIDFromFilename(ChunkFile, ChunkId); TUniquePtr<IChunkDataAccess> ChunkDataAccess(ChunkDataSerialization->LoadFromFile(ChunkFile, LoadResult)); Result.Get<0>() = ChunkFile; Result.Get<1>() = LoadResult; Result.Get<2>() = ChunkId; if (ChunkDataAccess) { // Ensure we can get GUID from readable chunks. FScopeLockedChunkData ScopeLockedChunkData(ChunkDataAccess.Get()); if (ChunkId != ScopeLockedChunkData.GetHeader()->Guid) { Result.Get<1>() = EChunkLoadResult::CorruptHeader; } } return Result; };
109   Вызывает ChunkFileResults.Add(Async(EAsyncExecution::ThreadPool, Task))
113 Операция — typedef TTuple<FBuildPatchAppManifestPtr, FString> FManifestFileResult;
114 Объявляет — TArray<TFuture<FManifestFileResult>> ManifestFileResults;
115 Перебор — for (const FString& ManifestFile : ManifestFiles)
117   Объявляет — TFunction<FManifestFileResult()> Task = [ManifestFile]() { FManifestFileResult ManifestFileResult; ManifestFileResult.Get<0>() = VerifyHelpers::LoadManifestFile(ManifestFile); ManifestFileResult.Get<1>() = ManifestFile; return ManifestFileResult; };
124   Вызывает ManifestFileResults.Add(Async(EAsyncExecution::ThreadPool, Task))
128 Объявляет — const int32 ChunkNum = ChunkFileResults.Num();
129 Объявляет — int32 ChunkCount = 1;
130 Перебор — for (const TFuture<FChunkFileResult>& ChunkFileResult : ChunkFileResults)
132   Объявляет — FChunkFileResult Result = ChunkFileResult.Get();
133   Если (Result.Get<1>() == EChunkLoadResult::Success)
135     Вызывает UE_LOGF(LogVerifyChunkData, Display, "[%d/%d]: Chunk file good: %ls", ChunkCount++, ChunkNum, *Result.Get<0>())
136     Вызывает GoodChunkData.Add(Result.Get<2>())
138   Иначе
138     Если (Result.Get<1>() == EChunkLoadResult::MissingSecretKey)
140       Вызывает UE_LOGF(LogVerifyChunkData, Display, "[%d/%d]: Chunk file cannot be verified without secret key: %ls", ChunkCount++, ChunkNum, *Result.Get<0>())
141       Вызывает SkippedChunkData.Add(Result.Get<2>())
143     Иначе
145       Вызывает UE_LOGF(LogVerifyChunkData, Error, "[%d/%d]: Corrupt chunk file: %ls", ChunkCount++, ChunkNum, *Result.Get<0>())
146       Вызывает BadChunkData.Add(Result.Get<2>())
147       Обновляет OutputText операцией += с Result.Get<0>() + TEXT("\r\n")
148       Записывает в bSuccess значение false
153 Объявляет — const int32 ChunkDbNum = ChunkDbFiles.Num();
154 Объявляет — int32 ChunkDbCount = 1;
155 Перебор — for (const FString& ChunkDbFile : ChunkDbFiles)
157   Объявляет — bool bDbGood = false;
158   Объявляет — TUniquePtr<FArchive> File = FileSystem->CreateFileReader(*ChunkDbFile);
159   Если (File.IsValid())
162     Объявляет — FChunkDatabaseHeader Header;
163     Операция — *File << Header
164     Если (!File->IsError())
166       Объявляет — const int64 TotalFileSize = File->TotalSize();
167       Записывает в bDbGood значение true
169       Объявляет — const int32 ChunkContentNum = Header.Contents.Num();
170       Объявляет — int32 ChunkContentCount = 1;
171       Перебор — for (const FChunkLocation& Location : Header.Contents)
173         Объявляет — bool bChunkGood = false;
174         Объявляет — int64 DataEndPoint = Location.ByteStart + Location.ByteSize;
175         Если (TotalFileSize >= DataEndPoint)
177           Вызывает File->Seek(Location.ByteStart)
178           Объявляет — EChunkLoadResult LoadResult;
179           Объявляет — TUniquePtr<IChunkDataAccess> ChunkDataAccess(ChunkDataSerialization->LoadFromArchive(*File, LoadResult));
180           Объявляет — int64 End = File->Tell();
181           Записывает в bChunkGood значение LoadResult == EChunkLoadResult::Success && ChunkDataAccess.IsValid() && (End == DataEndPoint)
183         Если (bChunkGood)
185           Вызывает UE_LOGF(LogVerifyChunkData, Display, "[%d/%d]: Chunk inside of db good: %ls", ChunkContentCount++, ChunkContentNum, *Location.ChunkId.ToString())
187         Иначе
189           Вызывает UE_LOGF(LogVerifyChunkData, Error, "[%d/%d]: Corrupt Chunk inside of db: %ls", ChunkContentCount++, ChunkContentNum, *Location.ChunkId.ToString())
190           Записывает в bSuccess значение false
191           Записывает в bDbGood значение false
196   Если (bDbGood)
198     Вызывает UE_LOGF(LogVerifyChunkData, Display, "[%d/%d]: Chunkdb file good: %ls", ChunkDbCount++, ChunkDbNum, *ChunkDbFile)
200   Иначе
202     Вызывает UE_LOGF(LogVerifyChunkData, Error, "[%d/%d]: Corrupt chunkdb file: %ls", ChunkDbCount++, ChunkDbNum, *ChunkDbFile)
203     Обновляет OutputText операцией += с ChunkDbFile + TEXT("\r\n")
204     Записывает в bSuccess значение false
209 Объявляет — const int32 ManifestNum = ManifestFileResults.Num();
210 Объявляет — int32 ManifestCount = 0;
211 Перебор — for (const TFuture<FManifestFileResult>& ManifestFileResult : ManifestFileResults)
213   Операция — ++ManifestCount
214   Объявляет — bool bManifestOk = true;
215   Объявляет — FManifestFileResult ManifestFile = ManifestFileResult.Get();
216   Если (ManifestFile.Get<0>().IsValid())
218     Если (!ManifestFile.Get<0>()->IsFileDataManifest())
220       Объявляет — TSet<FGuid> ReferencedData;
221       Вызывает ManifestFile.Get<0>()->GetDataList(ReferencedData)
222       Объявляет — TSet<FGuid> ReferencedSkippedChunkData = ReferencedData.Intersect(SkippedChunkData);
223       Объявляет — TSet<FGuid> ReferencedBadData = ReferencedData.Intersect(BadChunkData);
224       Объявляет — TSet<FGuid> ReferencedMissingData = ReferencedData.Difference(BadChunkData).Difference(GoodChunkData);
225       Если (ReferencedSkippedChunkData.Num() > 0)
227         Вызывает UE_LOGF(LogVerifyChunkData, Warning, "[%d/%d]: Skipped data referenced by %ls file: %ls", ManifestCount, ManifestNum, *FPaths::GetExtension(ManifestFile.Get<1>()), *ManifestFile.Get<1>())
229       Если (ReferencedBadData.Num() > 0)
231         Вызывает UE_LOGF(LogVerifyChunkData, Error, "[%d/%d]: Bad data referenced by %ls file: %ls", ManifestCount, ManifestNum, *FPaths::GetExtension(ManifestFile.Get<1>()), *ManifestFile.Get<1>())
232         Записывает в bManifestOk значение false
234       Если (ReferencedMissingData.Num() > 0)
236         Вызывает UE_LOGF(LogVerifyChunkData, Error, "[%d/%d]: Missing data referenced by %ls file: %ls", ManifestCount, ManifestNum, *FPaths::GetExtension(ManifestFile.Get<1>()), *ManifestFile.Get<1>())
237         Записывает в bManifestOk значение false
240     Иначе
242       Вызывает UE_LOGF(LogVerifyChunkData, Display, "[%d/%d]: Skipping legacy file based %ls file: %ls", ManifestCount, ManifestNum, *FPaths::GetExtension(ManifestFile.Get<1>()), *ManifestFile.Get<1>())
245   Иначе
247     Вызывает UE_LOGF(LogVerifyChunkData, Error, "[%d/%d]: Corrupt %ls file: %ls", ManifestCount, ManifestNum, *FPaths::GetExtension(ManifestFile.Get<1>()), *ManifestFile.Get<1>())
248     Записывает в bManifestOk значение false
251   Если (bManifestOk)
253     Вызывает UE_LOGF(LogVerifyChunkData, Display, "[%d/%d]: %ls file good: %ls", ManifestCount, ManifestNum, *FPaths::GetExtension(ManifestFile.Get<1>()), *ManifestFile.Get<1>())
255   Иначе
257     Обновляет OutputText операцией += с ManifestFile.Get<1>() + TEXT("\r\n")
258     Записывает в bSuccess значение false
263 Если (!OutputFile.IsEmpty())
265   Вызывает FFileHelper::SaveStringToFile(OutputText, *OutputFile)
268 Возвращает bSuccess
```

<a id="sym-1498039"></a>

## FBuildVerifyChunkData::VerifyChunkData::__anon201d13420102

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchVerifyChunkData.cpp, строка 89 · function

```
FBuildVerifyChunkData::VerifyChunkData::__anon201d13420102()
```

Лямбда AST · строки 89–108

```
88 Захват лямбды — [ChunkFile, &ChunkDataSerialization, &SearchPath]
90 Объявляет — FChunkFileResult Result;
91 Объявляет — EChunkLoadResult LoadResult;
92 Объявляет — FGuid ChunkId;
93 Вызывает FBuildPatchUtils::GetGUIDFromFilename(ChunkFile, ChunkId)
94 Объявляет — TUniquePtr<IChunkDataAccess> ChunkDataAccess(ChunkDataSerialization->LoadFromFile(ChunkFile, LoadResult));
95 Записывает в Result.Get<0>() значение ChunkFile
96 Записывает в Result.Get<1>() значение LoadResult
97 Записывает в Result.Get<2>() значение ChunkId
98 Если (ChunkDataAccess)
101   Объявляет — FScopeLockedChunkData ScopeLockedChunkData(ChunkDataAccess.Get());
102   Если (ChunkId != ScopeLockedChunkData.GetHeader()->Guid)
104     Записывает в Result.Get<1>() значение EChunkLoadResult::CorruptHeader
107 Возвращает Result
```

<a id="sym-1498040"></a>

## FBuildVerifyChunkData::VerifyChunkData::__anon201d13420202

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchVerifyChunkData.cpp, строка 118 · function

```
FBuildVerifyChunkData::VerifyChunkData::__anon201d13420202()
```

Лямбда AST · строки 118–123

```
117 Захват лямбды — [ManifestFile]
119 Объявляет — FManifestFileResult ManifestFileResult;
120 Записывает в ManifestFileResult.Get<0>() значение VerifyHelpers::LoadManifestFile(ManifestFile)
121 Записывает в ManifestFileResult.Get<1>() значение ManifestFile
122 Возвращает ManifestFileResult
```

<a id="sym-1498041"></a>

## FBuildVerifyChunkData::VerifyChunkData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchVerifyChunkData.h, строка 9 · prototype

```
bool FBuildVerifyChunkData::VerifyChunkData(const FString & SearchPath,const FString & OutputFile)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498038)

<a id="sym-1498042"></a>

## BuildPatchServices::FChunkDataSizeProvider::FChunkDataSizeProvider

Source/Runtime/Online/BuildPatchServices/Private/Common/ChunkDataSizeProvider.cpp, строка 14 · function

```
BuildPatchServices::FChunkDataSizeProvider::FChunkDataSizeProvider(const TArray<FBuildPatchAppManifestPtr> & InitialManifests)
```

AST · строки 14–20

```
16 Перебор — for (const FBuildPatchAppManifestPtr& InitialManifest : InitialManifests)
18   Вызывает AddManifestData(InitialManifest)
```

<a id="sym-1498043"></a>

## BuildPatchServices::FChunkDataSizeProvider::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/Common/ChunkDataSizeProvider.cpp, строка 23 · function

```
uint64 BuildPatchServices::FChunkDataSizeProvider::GetDownloadSize(const FString & Identifier) const
```

AST · строки 23–33

```
25 Объявляет — FGuid ChunkGUID;
26 Если (!FBuildPatchUtils::GetGUIDFromFilename(Identifier, ChunkGUID))
28   Возвращает INDEX_NONE
31 Объявляет — FScopeLock Lock(&ManifestsCS);
32 Возвращает GetDownloadSizeUnsafe(ChunkGUID)
```

<a id="sym-1498044"></a>

## BuildPatchServices::FChunkDataSizeProvider::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/Common/ChunkDataSizeProvider.cpp, строка 35 · function

```
void BuildPatchServices::FChunkDataSizeProvider::GetDownloadSize(TConstArrayView<FString> Identifiers,TArray<uint64> & OutSizes) const
```

AST · строки 35–61

```
37 Объявляет — TArray<FGuid> ChunkGUIDs;
38 Вызывает ChunkGUIDs.Reserve(Identifiers.Num())
39 Перебор — for (const FString& Identifier : Identifiers)
41   Объявляет — FGuid ChunkGUID;
42   Если (!FBuildPatchUtils::GetGUIDFromFilename(Identifier, ChunkGUID))
44     Вызывает ChunkGUID.Invalidate()
46   Вызывает ChunkGUIDs.Emplace(ChunkGUID)
48 Вызывает OutSizes.Reserve(OutSizes.Num() + Identifiers.Num())
50 Объявляет — FScopeLock Lock(&ManifestsCS);
51 Перебор — for (const FGuid& ChunkGUID : ChunkGUIDs)
53   Если (!ChunkGUID.IsValid())
55     Вызывает OutSizes.Emplace(INDEX_NONE)
56     Переходит к следующей итерации — continue;
59   Вызывает OutSizes.Emplace(GetDownloadSizeUnsafe(ChunkGUID))
```

<a id="sym-1498045"></a>

## BuildPatchServices::FChunkDataSizeProvider::AddManifestData

Source/Runtime/Online/BuildPatchServices/Private/Common/ChunkDataSizeProvider.cpp, строка 65 · function

```
void BuildPatchServices::FChunkDataSizeProvider::AddManifestData(FBuildPatchAppManifestPtr Manifest)
```

AST · строки 65–74

```
67 Если (!Manifest)
69   Завершает вызов без значения
72 Объявляет — FScopeLock Lock(&ManifestsCS);
73 Вызывает AddManifestDataUnsafe(MoveTemp(Manifest))
```

<a id="sym-1498046"></a>

## BuildPatchServices::FChunkDataSizeProvider::AddManifestData

Source/Runtime/Online/BuildPatchServices/Private/Common/ChunkDataSizeProvider.cpp, строка 76 · function

```
void BuildPatchServices::FChunkDataSizeProvider::AddManifestData(TConstArrayView<FBuildPatchAppManifestPtr> InManifests)
```

AST · строки 76–86

```
78 Объявляет — FScopeLock Lock(&ManifestsCS);
79 Перебор — for (FBuildPatchAppManifestPtr Manifest : InManifests)
81   Если (Manifest)
83     Вызывает AddManifestDataUnsafe(MoveTemp(Manifest))
```

<a id="sym-1498047"></a>

## BuildPatchServices::FChunkDataSizeProvider::GetDownloadSizeUnsafe

Source/Runtime/Online/BuildPatchServices/Private/Common/ChunkDataSizeProvider.cpp, строка 89 · function

```
uint64 BuildPatchServices::FChunkDataSizeProvider::GetDownloadSizeUnsafe(const FGuid & ChunkGUID) const
```

AST · строки 89–104

```
91 Вызывает checkSlow(ChunkGUID.IsValid())
92 Объявляет — uint64 DownloadSize = INDEX_NONE;
93 Цикл — for (int32 i = Manifests.Num() - 1; i >= 0; --i)
95   Объявляет — const FBuildPatchAppManifestPtr& Manifest = Manifests[i];
96   Объявляет — const BuildPatchServices::FChunkInfo* ChunkInfo = Manifest->GetChunkInfo(ChunkGUID);
97   Если (ChunkInfo)
99     Записывает в DownloadSize значение ChunkInfo->FileSize
100     Выходит из ближайшего цикла или switch — break;
103 Возвращает DownloadSize
```

<a id="sym-1498048"></a>

## BuildPatchServices::FChunkDataSizeProvider::AddManifestDataUnsafe

Source/Runtime/Online/BuildPatchServices/Private/Common/ChunkDataSizeProvider.cpp, строка 106 · function

```
void BuildPatchServices::FChunkDataSizeProvider::AddManifestDataUnsafe(FBuildPatchAppManifestPtr Manifest)
```

AST · строки 106–116

```
108 Вызывает checkSlow(Manifest)
109 Объявляет — int32 Index = Manifests.Find(Manifest);
110 Если (Index != INDEX_NONE)
112   Вызывает Manifests.RemoveAt(Index, EAllowShrinking::No)
115 Вызывает Manifests.Add(MoveTemp(Manifest))
```

<a id="sym-1498049"></a>

## BuildPatchServices::FChunkDataSizeProviderFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Common/ChunkDataSizeProvider.cpp, строка 123 · function

```
IChunkDataSizeProvider * BuildPatchServices::FChunkDataSizeProviderFactory::Create(const TArray<FBuildPatchAppManifestPtr> & InitialManifests)
```

AST · строки 123–126

```
125 Возвращает new FChunkDataSizeProvider(InitialManifests)
```

<a id="sym-1498050"></a>

## BuildPatchServices::IChunkDataSizeProvider::AddManifestData

Source/Runtime/Online/BuildPatchServices/Private/Common/ChunkDataSizeProvider.h, строка 14 · prototype

```
void BuildPatchServices::IChunkDataSizeProvider::AddManifestData(FBuildPatchAppManifestPtr Manifest)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498051"></a>

## BuildPatchServices::IChunkDataSizeProvider::AddManifestData

Source/Runtime/Online/BuildPatchServices/Private/Common/ChunkDataSizeProvider.h, строка 15 · prototype

```
void BuildPatchServices::IChunkDataSizeProvider::AddManifestData(TConstArrayView<FBuildPatchAppManifestPtr> Manifests)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498052"></a>

## BuildPatchServices::FChunkDataSizeProviderFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Common/ChunkDataSizeProvider.h, строка 21 · prototype

```
IChunkDataSizeProvider * BuildPatchServices::FChunkDataSizeProviderFactory::Create(const TArray<FBuildPatchAppManifestPtr> & InitialManifests)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498049)

<a id="sym-1498053"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 17 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY_STATIC(LogBPSCryptoOpenSSL,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1498054"></a>

## BuildPatchServices::FEncryptor_AES_256_GCM_OpenSSL::FEncryptor_AES_256_GCM_OpenSSL

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 27 · function

```
BuildPatchServices::FEncryptor_AES_256_GCM_OpenSSL::FEncryptor_AES_256_GCM_OpenSSL(const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector)
```

AST · строки 27–57

```
28 Инициализирует — : Context(EVP_CIPHER_CTX_new())
30 Объявляет — const EVP_CIPHER* Cipher = EVP_aes_256_gcm();
31 Объявляет — const int32 ExpectedKeyLength = EVP_CIPHER_key_length(Cipher);
32 Если (Key.Num() < ExpectedKeyLength)
34   Вызывает UE_LOGF(LogBPSCryptoOpenSSL, Warning, "Invalid Key Size, failed to construct Encryptor. KeySize=[%d] Expected=[%d]", Key.Num(), ExpectedKeyLength)
35   Вызывает ensure(Key.Num() >= ExpectedKeyLength)
36   Завершает вызов без значения
39 Объявляет — const int32 IVExpectedLength = EVP_CIPHER_iv_length(Cipher);
40 Если (InitializationVector.Num() < IVExpectedLength)
42   Вызывает UE_LOGF(LogBPSCryptoOpenSSL, Warning, "Invalid InitializationVector Size, failed to create Encryptor. InitializationVectorSize=[%d] Expected=[%d]", InitializationVector.Num(), IVExpectedLength)
43   Вызывает ensure(InitializationVector.Num() >= IVExpectedLength)
44   Завершает вызов без значения
47 Объявляет — const int InitResult = EVP_EncryptInit_ex(Context, Cipher, nullptr, Key.GetData(), InitializationVector.GetData());
48 Если (InitResult != OpenSSLCipherSuccess)
50   Вызывает UE_LOGF(LogBPSCryptoOpenSSL, Warning, "FEncryptor_AES_256_GCM_OpenSSL::constructor: EVP_EncryptInit_ex failed. Result=[%d]", InitResult)
51   Завершает вызов без значения
54 Объявляет — const int CTXBlockSize = EVP_CIPHER_CTX_block_size(Context);
55 Вызывает ensure(CTXBlockSize == 1)
56 Записывает в bIsInitialized значение true
```

<a id="sym-1498055"></a>

## BuildPatchServices::FEncryptor_AES_256_GCM_OpenSSL::~FEncryptor_AES_256_GCM_OpenSSL

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 59 · function

```
BuildPatchServices::FEncryptor_AES_256_GCM_OpenSSL::~FEncryptor_AES_256_GCM_OpenSSL()
```

Передаёт управление EVP_CIPHER_CTX_free с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает EVP_CIPHER_CTX_free(Context)
```

<a id="sym-1498056"></a>

## BuildPatchServices::FEncryptor_AES_256_GCM_OpenSSL::GetCipherText

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 64 · function

```
bool BuildPatchServices::FEncryptor_AES_256_GCM_OpenSSL::GetCipherText(const TArrayView<const uint8> Plaintext,TArray<uint8> & OutCiphertext) const
```

AST · строки 64–89

```
66 Если (!bIsInitialized)
68   Вызывает UE_LOGF(LogBPSCryptoOpenSSL, Warning, "FEncryptor_AES_256_GCM_OpenSSL::GetCipherText failed. Encryptor was not properly initialized")
69   Возвращает false
71 Объявляет — int CiphertextBytesWritten = 0;
72 Вызывает OutCiphertext.Empty(Plaintext.Num())
73 Вызывает OutCiphertext.AddUninitialized(Plaintext.Num())
74 Объявляет — const int UpdateResult = EVP_EncryptUpdate(Context, OutCiphertext.GetData(), &CiphertextBytesWritten, Plaintext.GetData(), Plaintext.Num());
75 Если (UpdateResult != OpenSSLCipherSuccess)
77   Вызывает UE_LOGF(LogBPSCryptoOpenSSL, Warning, "FEncryptor_AES_256_GCM_OpenSSL::GetCipherText: EVP_EncryptUpdate failed. Result=[%d]", UpdateResult)
78   Возвращает false
80 Вызывает ensure(CiphertextBytesWritten == Plaintext.Num())
81 Объявляет — const int FinalizeResult = EVP_EncryptFinal_ex(Context, OutCiphertext.GetData(), &CiphertextBytesWritten);
82 Если (FinalizeResult != OpenSSLCipherSuccess)
84   Вызывает UE_LOGF(LogBPSCryptoOpenSSL, Warning, "FEncryptor_AES_256_GCM_OpenSSL::GetCipherText: EVP_EncryptFinal_ex failed. Result=[%d]", FinalizeResult)
85   Возвращает false
87 Вызывает ensure(CiphertextBytesWritten == 0)
88 Возвращает true
```

<a id="sym-1498057"></a>

## BuildPatchServices::FEncryptor_AES_256_GCM_OpenSSL::GetAuthTag

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 91 · function

```
bool BuildPatchServices::FEncryptor_AES_256_GCM_OpenSSL::GetAuthTag(TArray<uint8> & OutAuthTag) const
```

AST · строки 91–107

```
93 Если (!bIsInitialized)
95   Вызывает UE_LOGF(LogBPSCryptoOpenSSL, Warning, "FEncryptor_AES_256_GCM_OpenSSL::GetAuthTag failed. Encryptor was not properly initialized")
96   Возвращает false
98 Вызывает OutAuthTag.Empty(AES256_GCM_AuthTagSizeInBytes)
99 Вызывает OutAuthTag.AddUninitialized(AES256_GCM_AuthTagSizeInBytes)
100 Объявляет — const int GenerateAuthTagResult = EVP_CIPHER_CTX_ctrl(Context, EVP_CTRL_GCM_GET_TAG, OutAuthTag.Num(), OutAuthTag.GetData());
101 Если (GenerateAuthTagResult != OpenSSLCipherSuccess)
103   Вызывает UE_LOGF(LogBPSCryptoOpenSSL, Warning, "FEncryptor_AES_256_GCM_OpenSSL::GetAuthTag: EVP_CIPHER_CTX_ctrl failed. Result=[%d]", GenerateAuthTagResult)
104   Возвращает false
106 Возвращает true
```

<a id="sym-1498058"></a>

## BuildPatchServices::FDecryptor_AES_256_GCM_OpenSSL::FDecryptor_AES_256_GCM_OpenSSL

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 117 · function

```
BuildPatchServices::FDecryptor_AES_256_GCM_OpenSSL::FDecryptor_AES_256_GCM_OpenSSL(const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector,const TArrayView<const uint8> AuthTag)
```

AST · строки 117–160

```
118 Инициализирует — : Context(EVP_CIPHER_CTX_new())
120 Объявляет — const EVP_CIPHER* Cipher = EVP_aes_256_gcm();
121 Объявляет — const int32 ExpectedKeyLength = EVP_CIPHER_key_length(Cipher);
122 Если (Key.Num() < ExpectedKeyLength)
124   Вызывает UE_LOGF(LogBPSCryptoOpenSSL, Warning, "Invalid Key Size, failed to construct Decriptor. KeySize=[%d] Expected=[%d]", Key.Num(), ExpectedKeyLength)
125   Вызывает ensure(Key.Num() >= ExpectedKeyLength)
126   Завершает вызов без значения
129 Объявляет — const int32 IVExpectedLength = EVP_CIPHER_iv_length(Cipher);
130 Если (InitializationVector.Num() < IVExpectedLength)
132   Вызывает UE_LOGF(LogBPSCryptoOpenSSL, Warning, "Invalid InitializationVector Size, failed to create Decriptor. InitializationVectorSize=[%d] Expected=[%d]", InitializationVector.Num(), IVExpectedLength)
133   Вызывает ensure(InitializationVector.Num() >= IVExpectedLength)
134   Завершает вызов без значения
137 Если (AuthTag.Num() < AES256_GCM_AuthTagSizeInBytes)
139   Вызывает UE_LOGF(LogBPSCryptoOpenSSL, Warning, "Invalid AuthTag Size, failed to create Decriptor. AuthTag Size=[%d] Expected=[%d]", AuthTag.Num(), AES256_GCM_AuthTagSizeInBytes)
140   Вызывает ensure(AuthTag.Num() >= AES256_GCM_AuthTagSizeInBytes)
141   Завершает вызов без значения
144 Объявляет — const int InitResult = EVP_DecryptInit_ex(Context, Cipher, nullptr, Key.GetData(), InitializationVector.GetData());
145 Если (InitResult != OpenSSLCipherSuccess)
147   Вызывает UE_LOGF(LogBPSCryptoOpenSSL, Warning, "FDecryptor_AES_256_GCM_OpenSSL::Constructor: EVP_DecryptInit_ex failed. Result=[%d]", InitResult)
148   Завершает вызов без значения
150 Объявляет — const int CTXBlockSize = EVP_CIPHER_CTX_block_size(Context);
151 Вызывает ensure(CTXBlockSize == 1)
153 Объявляет — const int SetTagResult = EVP_CIPHER_CTX_ctrl(Context, EVP_CTRL_GCM_SET_TAG, AuthTag.Num(), const_cast<uint8*>(AuthTag.GetData()));
154 Если (SetTagResult != OpenSSLCipherSuccess)
156   Вызывает UE_LOGF(LogBPSCryptoOpenSSL, Warning, "FDecryptor_AES_256_GCM_OpenSSL::Constructor: EVP_CIPHER_CTX_ctrl failed. Result=[%d]", SetTagResult)
157   Завершает вызов без значения
159 Записывает в bIsInitialized значение true
```

<a id="sym-1498059"></a>

## BuildPatchServices::FDecryptor_AES_256_GCM_OpenSSL::~FDecryptor_AES_256_GCM_OpenSSL

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 162 · function

```
BuildPatchServices::FDecryptor_AES_256_GCM_OpenSSL::~FDecryptor_AES_256_GCM_OpenSSL()
```

Передаёт управление EVP_CIPHER_CTX_free с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает EVP_CIPHER_CTX_free(Context)
```

<a id="sym-1498060"></a>

## BuildPatchServices::FDecryptor_AES_256_GCM_OpenSSL::GetPlainText

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 167 · function

```
bool BuildPatchServices::FDecryptor_AES_256_GCM_OpenSSL::GetPlainText(const TArrayView<const uint8> Ciphertext,TArray<uint8> & OutPlaintext) const
```

AST · строки 167–194

```
169 Если (!bIsInitialized)
171   Вызывает UE_LOGF(LogBPSCryptoOpenSSL, Warning, "FEncryptor_AES_256_GCM_OpenSSL::GetPlainText failed. Decryptor was not properly initialized")
172   Возвращает false
174 Объявляет — int PlaintextBytesWritten = 0;
175 Вызывает OutPlaintext.Empty(Ciphertext.Num())
176 Вызывает OutPlaintext.AddUninitialized(Ciphertext.Num())
177 Объявляет — const int UpdateResult = EVP_DecryptUpdate(Context, OutPlaintext.GetData(), &PlaintextBytesWritten, Ciphertext.GetData(), Ciphertext.Num());
178 Если (UpdateResult != OpenSSLCipherSuccess)
180   Вызывает UE_LOGF(LogBPSCryptoOpenSSL, Warning, "FDecryptor_AES_256_GCM_OpenSSL::GetPlainText: EVP_DecryptUpdate failed. Result=[%d]", UpdateResult)
181   Возвращает false
183 Вызывает ensure(PlaintextBytesWritten == Ciphertext.Num())
185 Объявляет — const int FinalizeResult = EVP_DecryptFinal_ex(Context, OutPlaintext.GetData(), &PlaintextBytesWritten);
186 Если (FinalizeResult != OpenSSLCipherSuccess)
188   Вызывает UE_LOGF(LogBPSCryptoOpenSSL, Warning, "FDecryptor_AES_256_GCM_OpenSSL::GetPlainText: EVP_DecryptFinal_ex failed. Result=[%d]", FinalizeResult)
189   Возвращает false
191 Вызывает ensure(PlaintextBytesWritten == 0)
193 Возвращает true
```

<a id="sym-1498061"></a>

## BuildPatchServices::FRand_OpenSSL::CreateRandomBytes

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 204 · function

```
bool BuildPatchServices::FRand_OpenSSL::CreateRandomBytes(const TArrayView<uint8> OutData) const
```

AST · строки 204–207

```
206 Возвращает RAND_bytes(OutData.GetData(), OutData.Num()) == 1
```

<a id="sym-1498062"></a>

## BuildPatchServices::FEncryptor_AES_256_GCM_OpenSSL::FEncryptor_AES_256_GCM_OpenSSL

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 214 · function

```
BuildPatchServices::FEncryptor_AES_256_GCM_OpenSSL::FEncryptor_AES_256_GCM_OpenSSL(const TArrayView<const uint8>,const TArrayView<const uint8>)
```

AST · строки 214–214

```
214 Пустое тело функции.
```

<a id="sym-1498063"></a>

## BuildPatchServices::FEncryptor_AES_256_GCM_OpenSSL::~FEncryptor_AES_256_GCM_OpenSSL

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 215 · function

```
BuildPatchServices::FEncryptor_AES_256_GCM_OpenSSL::~FEncryptor_AES_256_GCM_OpenSSL()
```

AST · строки 215–215

```
215 Пустое тело функции.
```

<a id="sym-1498064"></a>

## BuildPatchServices::FEncryptor_AES_256_GCM_OpenSSL::GetCipherText

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 216 · function

```
bool BuildPatchServices::FEncryptor_AES_256_GCM_OpenSSL::GetCipherText(const TArrayView<const uint8>,TArray<uint8> &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 216–216

```
216 Возвращает false
```

<a id="sym-1498065"></a>

## BuildPatchServices::FEncryptor_AES_256_GCM_OpenSSL::GetAuthTag

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 217 · function

```
bool BuildPatchServices::FEncryptor_AES_256_GCM_OpenSSL::GetAuthTag(TArray<uint8> &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 217–217

```
217 Возвращает false
```

<a id="sym-1498066"></a>

## BuildPatchServices::FDecryptor_AES_256_GCM_OpenSSL::FDecryptor_AES_256_GCM_OpenSSL

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 223 · function

```
BuildPatchServices::FDecryptor_AES_256_GCM_OpenSSL::FDecryptor_AES_256_GCM_OpenSSL(const TArrayView<const uint8>,const TArrayView<const uint8>,const TArrayView<const uint8>)
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-1498067"></a>

## BuildPatchServices::FDecryptor_AES_256_GCM_OpenSSL::~FDecryptor_AES_256_GCM_OpenSSL

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 224 · function

```
BuildPatchServices::FDecryptor_AES_256_GCM_OpenSSL::~FDecryptor_AES_256_GCM_OpenSSL()
```

AST · строки 224–224

```
224 Пустое тело функции.
```

<a id="sym-1498068"></a>

## BuildPatchServices::FDecryptor_AES_256_GCM_OpenSSL::GetPlainText

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 225 · function

```
bool BuildPatchServices::FDecryptor_AES_256_GCM_OpenSSL::GetPlainText(const TArrayView<const uint8>,TArray<uint8> &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 225–225

```
225 Возвращает false
```

<a id="sym-1498069"></a>

## BuildPatchServices::FRand_OpenSSL::CreateRandomBytes

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 231 · function

```
bool BuildPatchServices::FRand_OpenSSL::CreateRandomBytes(const TArrayView<uint8> OutData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 231–231

```
231 Возвращает false
```

<a id="sym-1498070"></a>

## BuildPatchServices::FCrypto::IsValidKey_AES_256_GCM

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 241 · prototype

```
bool BuildPatchServices::FCrypto::IsValidKey_AES_256_GCM(const TArrayView<const uint8> Key) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498074)

Комментарий исходника

```
ICrypto interface begin.
```

<a id="sym-1498071"></a>

## BuildPatchServices::FCrypto::Encrypt_AES_256_GCM

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 242 · prototype

```
TArray<uint8> BuildPatchServices::FCrypto::Encrypt_AES_256_GCM(const TArrayView<const uint8> Plaintext,const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector,TArray<uint8> & OutAuthTag,bool & OutResult) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498075)

<a id="sym-1498072"></a>

## BuildPatchServices::FCrypto::Decrypt_AES_256_GCM

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 243 · prototype

```
TArray<uint8> BuildPatchServices::FCrypto::Decrypt_AES_256_GCM(const TArrayView<const uint8> Ciphertext,const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector,const TArrayView<const uint8> AuthTag,bool & OutResult) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498076)

<a id="sym-1498073"></a>

## BuildPatchServices::FCrypto::CreateRandomBytes

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 244 · prototype

```
bool BuildPatchServices::FCrypto::CreateRandomBytes(const TArrayView<uint8> OutData) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498077)

<a id="sym-1498074"></a>

## BuildPatchServices::FCrypto::IsValidKey_AES_256_GCM

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 248 · function

```
bool BuildPatchServices::FCrypto::IsValidKey_AES_256_GCM(const TArrayView<const uint8> Key) const
```

AST · строки 248–255

```
250 Если (Key.Num() == AES256_GCM_KeySizeInBytes)
252   Возвращает true
254 Возвращает false
```

<a id="sym-1498075"></a>

## BuildPatchServices::FCrypto::Encrypt_AES_256_GCM

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 257 · function

```
TArray<uint8> BuildPatchServices::FCrypto::Encrypt_AES_256_GCM(const TArrayView<const uint8> Plaintext,const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector,TArray<uint8> & OutAuthTag,bool & OutResult) const
```

AST · строки 257–272

```
259 Записывает в OutResult значение false
260 Объявляет — FEncryptor_AES_256_GCM_OpenSSL Encryptor(Key, InitializationVector);
261 Объявляет — TArray<uint8> Ciphertext;
262 Если (!Encryptor.GetCipherText(Plaintext, Ciphertext))
264   Возвращает TArray<uint8>()
266 Если (!Encryptor.GetAuthTag(OutAuthTag))
268   Возвращает TArray<uint8>()
270 Записывает в OutResult значение true
271 Возвращает Ciphertext
```

<a id="sym-1498076"></a>

## BuildPatchServices::FCrypto::Decrypt_AES_256_GCM

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 274 · function

```
TArray<uint8> BuildPatchServices::FCrypto::Decrypt_AES_256_GCM(const TArrayView<const uint8> Ciphertext,const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector,const TArrayView<const uint8> AuthTag,bool & OutResult) const
```

AST · строки 274–285

```
276 Записывает в OutResult значение false
277 Объявляет — FDecryptor_AES_256_GCM_OpenSSL Decryptor(Key, InitializationVector, AuthTag);
278 Объявляет — TArray<uint8> Plaintext;
279 Если (!Decryptor.GetPlainText(Ciphertext, Plaintext))
281   Возвращает TArray<uint8>()
283 Записывает в OutResult значение true
284 Возвращает Plaintext
```

<a id="sym-1498077"></a>

## BuildPatchServices::FCrypto::CreateRandomBytes

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 287 · function

```
bool BuildPatchServices::FCrypto::CreateRandomBytes(const TArrayView<uint8> OutData) const
```

AST · строки 287–291

```
289 Объявляет — FRand_OpenSSL Rand;
290 Возвращает Rand.CreateRandomBytes(OutData)
```

<a id="sym-1498078"></a>

## BuildPatchServices::FCryptoFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.cpp, строка 293 · function

```
ICrypto * BuildPatchServices::FCryptoFactory::Create()
```

AST · строки 293–296

```
295 Возвращает new FCrypto()
```

<a id="sym-1498079"></a>

## BuildPatchServices::FAESAuthTag::Reset

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.h, строка 17 · function

```
void BuildPatchServices::FAESAuthTag::Reset()
```

Передаёт управление FMemory::Memzero с аргументами AuthTag, AES256_GCM_AuthTagSizeInBytes. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает FMemory::Memzero(AuthTag, AES256_GCM_AuthTagSizeInBytes)
```

<a id="sym-1498080"></a>

## BuildPatchServices::ICrypto::~ICrypto

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.h, строка 30 · function

```
BuildPatchServices::ICrypto::~ICrypto()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1498081"></a>

## BuildPatchServices::ICrypto::IsAvailable

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.h, строка 33 · function

```
bool BuildPatchServices::ICrypto::IsAvailable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-1498082"></a>

## BuildPatchServices::ICrypto::IsAvailable

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.h, строка 35 · function

```
bool BuildPatchServices::ICrypto::IsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-1498083"></a>

## BuildPatchServices::ICrypto::IsValidKey_AES_256_GCM

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.h, строка 37 · prototype

```
bool BuildPatchServices::ICrypto::IsValidKey_AES_256_GCM(const TArrayView<const uint8> Key) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498084"></a>

## BuildPatchServices::ICrypto::Encrypt_AES_256_GCM

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.h, строка 39 · prototype

```
TArray<uint8> BuildPatchServices::ICrypto::Encrypt_AES_256_GCM(const TArrayView<const uint8> Plaintext,const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector,TArray<uint8> & OutAuthTag,bool & OutResult) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498085"></a>

## BuildPatchServices::ICrypto::Decrypt_AES_256_GCM

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.h, строка 41 · prototype

```
TArray<uint8> BuildPatchServices::ICrypto::Decrypt_AES_256_GCM(const TArrayView<const uint8> Ciphertext,const TArrayView<const uint8> Key,const TArrayView<const uint8> InitializationVector,const TArrayView<const uint8> AuthTag,bool & OutResult) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498086"></a>

## BuildPatchServices::ICrypto::CreateRandomBytes

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.h, строка 43 · prototype

```
bool BuildPatchServices::ICrypto::CreateRandomBytes(const TArrayView<uint8> OutData) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498087"></a>

## BuildPatchServices::FCryptoFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Common/Crypto.h, строка 56 · prototype

```
ICrypto * BuildPatchServices::FCryptoFactory::Create()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498078)

Комментарий исходника

```
Creates an implementation which wraps use of OpenSLL crypto functionality, or is not available on platforms without OpenSSL.
@return the new ICrypto instance created.
```

<a id="sym-1498088"></a>

## BuildPatchServices::IDataSizeProvider::~IDataSizeProvider

Source/Runtime/Online/BuildPatchServices/Private/Common/DataSizeProvider.h, строка 12 · prototype

```
BuildPatchServices::IDataSizeProvider::~IDataSizeProvider()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1498089"></a>

## BuildPatchServices::IDataSizeProvider::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/Common/DataSizeProvider.h, строка 14 · prototype

```
uint64 BuildPatchServices::IDataSizeProvider::GetDownloadSize(const FString & Uri) const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498090"></a>

## BuildPatchServices::IDataSizeProvider::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/Common/DataSizeProvider.h, строка 15 · prototype

```
void BuildPatchServices::IDataSizeProvider::GetDownloadSize(TConstArrayView<FString> InUris,TArray<uint64> & OutSizes) const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498091"></a>

## FileSystemHelpers::PlatformGetAttributes

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 32 · function

```
bool FileSystemHelpers::PlatformGetAttributes(const TCHAR * Filename,BuildPatchServices::EAttributeFlags & OutFileAttributes)
```

AST · строки 32–55

```
34 Записывает в OutFileAttributes значение BuildPatchServices::EAttributeFlags::None
35 Объявляет — DWORD FileAttributes = ::GetFileAttributesW(Filename);
36 Объявляет — DWORD Error = ::GetLastError();
37 Если (FileAttributes != INVALID_FILE_ATTRIBUTES)
39   Обновляет OutFileAttributes операцией |= с BuildPatchServices::EAttributeFlags::Exists
40   Если ((FileAttributes & FILE_ATTRIBUTE_READONLY) != 0)
42     Обновляет OutFileAttributes операцией |= с BuildPatchServices::EAttributeFlags::ReadOnly
44   Если ((FileAttributes & FILE_ATTRIBUTE_COMPRESSED) != 0)
46     Обновляет OutFileAttributes операцией |= с BuildPatchServices::EAttributeFlags::Compressed
48   Возвращает true
50 Иначе
50   Если (Error == ERROR_PATH_NOT_FOUND || Error == ERROR_FILE_NOT_FOUND)
52     Возвращает true
54 Возвращает false
```

<a id="sym-1498092"></a>

## FileSystemHelpers::PlatformSetCompressed

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 57 · function

```
bool FileSystemHelpers::PlatformSetCompressed(const TCHAR * Filename,bool bIsCompressed)
```

AST · строки 57–98

```
60 Объявляет — HANDLE FileHandle = ::CreateFile( Filename, // Path to file. GENERIC_READ | GENERIC_WRITE, // Read and write access. FILE_SHARE_READ | FILE_SHARE_WRITE, // Share access for DeviceIoControl. NULL, // Default security. OPEN_EXISTING, // Open existing file. FILE_ATTRIBUTE_NORMAL, // No specific attributes. NULL // No template file handle. );
69 Объявляет — uint32 Error = ::GetLastError();
70 Если (FileHandle == NULL || FileHandle == INVALID_HANDLE_VALUE)
72   Возвращает false
76 Объявляет — uint16 Message = bIsCompressed ? COMPRESSION_FORMAT_DEFAULT : COMPRESSION_FORMAT_NONE;
77 Объявляет — uint16* MessagePtr = &Message;
78 Объявляет — DWORD Dummy = 0;
79 Объявляет — LPDWORD DummyPtr = &Dummy;
80 Объявляет — bool bSuccess = ::DeviceIoControl( FileHandle, // The file handle. FSCTL_SET_COMPRESSION, // Control code. MessagePtr, // Our message. sizeof(uint16), // Our message size. NULL, // Not used. 0, // Not used. DummyPtr, // The value returned will be meaningless, but is required. NULL // No overlap structure, we a running this synchronously. ) == TRUE;
90 Записывает в Error значение ::GetLastError()
93 Вызывает ::CloseHandle(FileHandle)
96 Объявляет — const bool bFileSystemUnsupported = Error == ERROR_INVALID_FUNCTION;
97 Возвращает bSuccess || bFileSystemUnsupported
```

<a id="sym-1498093"></a>

## FileSystemHelpers::PlatformSetExecutable

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 100 · function

```
bool FileSystemHelpers::PlatformSetExecutable(const TCHAR * Filename,bool bIsExecutable)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–104

```
103 Возвращает true
```

<a id="sym-1498094"></a>

## FileSystemHelpers::PlatformGetAttributes

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 111 · function

```
bool FileSystemHelpers::PlatformGetAttributes(const TCHAR * Filename,BuildPatchServices::EAttributeFlags & OutFileAttributes)
```

AST · строки 111–137

```
113 Объявляет — struct stat FileInfo;
114 Объявляет — const FTCHARToUTF8 FilenameUtf8(Filename);
115 Объявляет — int32 Result = stat(FilenameUtf8.Get(), &FileInfo);
116 Объявляет — int32 Error = errno;
117 Записывает в OutFileAttributes значение BuildPatchServices::EAttributeFlags::None
118 Если (Result == 0)
120   Обновляет OutFileAttributes операцией |= с BuildPatchServices::EAttributeFlags::Exists
121   Если ((FileInfo.st_mode & S_IWUSR) == 0)
123     Обновляет OutFileAttributes операцией |= с BuildPatchServices::EAttributeFlags::ReadOnly
125   Объявляет — const mode_t ExeFlags = S_IXUSR | S_IXGRP | S_IXOTH;
126   Если ((FileInfo.st_mode & ExeFlags) == ExeFlags)
128     Обновляет OutFileAttributes операцией |= с BuildPatchServices::EAttributeFlags::Executable
130   Возвращает true
132 Иначе
132   Если (Error == ENOTDIR || Error == ENOENT)
134     Возвращает true
136 Возвращает false
```

<a id="sym-1498095"></a>

## FileSystemHelpers::PlatformSetCompressed

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 139 · function

```
bool FileSystemHelpers::PlatformSetCompressed(const TCHAR * Filename,bool bIsCompressed)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 139–143

```
142 Возвращает true
```

<a id="sym-1498096"></a>

## FileSystemHelpers::PlatformSetExecutable

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 145 · function

```
bool FileSystemHelpers::PlatformSetExecutable(const TCHAR * Filename,bool bIsExecutable)
```

AST · строки 145–158

```
147 Объявляет — struct stat FileInfo;
148 Объявляет — FTCHARToUTF8 FilenameUtf8(Filename);
149 Объявляет — bool bSuccess = false;
151 Если (stat(FilenameUtf8.Get(), &FileInfo) == 0)
153   Объявляет — mode_t ExeFlags = S_IXUSR | S_IXGRP | S_IXOTH;
154   Записывает в FileInfo.st_mode значение bIsExecutable ? (FileInfo.st_mode | ExeFlags) : (FileInfo.st_mode & ~ExeFlags)
155   Записывает в bSuccess значение chmod(FilenameUtf8.Get(), FileInfo.st_mode) == 0
157 Возвращает bSuccess
```

<a id="sym-1498097"></a>

## FileSystemHelpers::PlatformGetAttributes

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 163 · function

```
bool FileSystemHelpers::PlatformGetAttributes(const TCHAR * Filename,BuildPatchServices::EAttributeFlags & OutFileAttributes)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 163–167

```
166 Возвращает true
```

<a id="sym-1498098"></a>

## FileSystemHelpers::PlatformSetCompressed

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 169 · function

```
bool FileSystemHelpers::PlatformSetCompressed(const TCHAR * Filename,bool bIsCompressed)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 169–173

```
172 Возвращает true
```

<a id="sym-1498099"></a>

## FileSystemHelpers::PlatformSetExecutable

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 175 · function

```
bool FileSystemHelpers::PlatformSetExecutable(const TCHAR * Filename,bool bIsExecutable)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 175–179

```
178 Возвращает true
```

<a id="sym-1498100"></a>

## BuildPatchServices::ParallelGetFileSizes

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 197 · function

```
TMap<FString,int64> BuildPatchServices::ParallelGetFileSizes(const TSet<FString> & FilesToCheck,const FString & RootDirectory)
```

AST · строки 197–220

```
199 Объявляет — TArray<TTuple<FString, int64>> TargetFiles;
200 Вызывает TargetFiles.Reserve(FilesToCheck.Num())
201 Перебор — for (const FString& File : FilesToCheck)
203   Вызывает TargetFiles.Add(TTuple<FString, int64>(File, INDEX_NONE))
205 Объявляет — auto GetFileSizesTasks = CreateTaskSchedulerLimitedByCoresNumber<int64>(EAsyncExecution::TaskGraph);
206 Перебор — for (TTuple<FString, int64>& FileInfo : TargetFiles)
208   Вызывает GetFileSizesTasks.ScheduleTask( [&RootDirectory, &FileInfo]() { return IFileManager::Get().FileSize(*(RootDirectory / FileInfo.Get<0>())); }, [&FileInfo](int64 FileSize) { FileInfo.Get<1>() = FileSize; } )
213 Вызывает GetFileSizesTasks.WaitAll()
214 Объявляет — TMap<FString, int64> Results;
215 Перебор — for (TTuple<FString, int64>& FileInfo : TargetFiles)
217   Вызывает Results.Add(FileInfo.Get<0>(), FileInfo.Get<1>())
219 Возвращает Results
```

<a id="sym-1498101"></a>

## BuildPatchServices::ParallelGetFileSizes::__anonb56548f70102

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 209 · function

```
BuildPatchServices::ParallelGetFileSizes::__anonb56548f70102()
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — [&RootDirectory, &FileInfo]
209 Возвращает IFileManager::Get().FileSize(*(RootDirectory / FileInfo.Get<0>()))
```

<a id="sym-1498102"></a>

## BuildPatchServices::ParallelGetFileSizes::__anonb56548f70202

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 210 · function

```
BuildPatchServices::ParallelGetFileSizes::__anonb56548f70202(int64 FileSize)
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [&FileInfo]
210 Записывает в FileInfo.Get<1>() значение FileSize
```

<a id="sym-1498103"></a>

## BuildPatchServices::FDirectoryEnumeratorBase::FDirectoryEnumeratorBase

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 226 · function

```
BuildPatchServices::FDirectoryEnumeratorBase::FDirectoryEnumeratorBase(const TCHAR * InFileExtension,bool bInFollowSymlinks)
```

AST · строки 226–234

```
227 Инициализирует — : bFollowSymlinks(bInFollowSymlinks) , FileExtension(InFileExtension)
230 Если (FileExtension.Len() > 0 && !FileExtension.StartsWith(TEXT(".")))
232   Вызывает FileExtension.InsertAt(0, TEXT("."))
```

<a id="sym-1498104"></a>

## BuildPatchServices::FDirectoryEnumeratorBase::IsSymlink

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 236 · function

```
bool BuildPatchServices::FDirectoryEnumeratorBase::IsSymlink(const TCHAR * Filename)
```

AST · строки 236–250

```
238 Объявляет — bool bIsSymlink = false;
239 Если (!bFollowSymlinks)
241   Ветка препроцессора — #if PLATFORM_MAC || PLATFORM_LINUX
242     Объявляет — struct stat StatBuf = {0};
243     Если (lstat(TCHAR_TO_UTF8(Filename), &StatBuf) != -1)
245       Записывает в bIsSymlink значение S_ISLNK(StatBuf.st_mode)
249 Возвращает bIsSymlink
```

<a id="sym-1498105"></a>

## BuildPatchServices::FDirectoryEnumeratorBase::MatchesExtension

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 252 · function

```
bool BuildPatchServices::FDirectoryEnumeratorBase::MatchesExtension(const TCHAR * Filename) const
```

AST · строки 252–263

```
254 Если (FileExtension.Len() > 0)
256   Объявляет — const int32 FileNameLen = FCString::Strlen(Filename);
257   Если (FileNameLen < FileExtension.Len() || FCString::Strcmp(&Filename[FileNameLen - FileExtension.Len()], *FileExtension) != 0)
259     Возвращает false
262 Возвращает true
```

<a id="sym-1498106"></a>

## BuildPatchServices::FDirectoryEnumerator::FDirectoryEnumerator

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 273 · function

```
BuildPatchServices::FDirectoryEnumerator::FDirectoryEnumerator(IPlatformFile & InPlatformFile,const TCHAR * InFileExtension,bool bInFollowSymlinks)
```

AST · строки 273–276

```
274 Инициализирует — : FDirectoryEnumeratorBase(InFileExtension, bInFollowSymlinks) , PlatformFile(InPlatformFile)
276 Пустое тело функции.
```

<a id="sym-1498107"></a>

## BuildPatchServices::FDirectoryEnumerator::Visit

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 278 · function

```
bool BuildPatchServices::FDirectoryEnumerator::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 278–291

```
280 Объявляет — const bool bIsSymlink = IsSymlink(FilenameOrDirectory);
281 Если (bIsDirectory && !bIsSymlink)
283   Объявляет — FString Directory = FilenameOrDirectory;
284   Вызывает PlatformFile.IterateDirectory(*Directory, *this)
286 Иначе
286   Если (MatchesExtension(FilenameOrDirectory))
288     Вызывает FoundFiles.Add(FilenameOrDirectory)
290 Возвращает true
```

<a id="sym-1498108"></a>

## BuildPatchServices::FDirectoryEnumerator::GetFiles

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 293 · function

```
void BuildPatchServices::FDirectoryEnumerator::GetFiles(TArray<FString> & Results)
```

Выполняет присваивание Results из FoundFiles. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 293–296

```
295 Записывает в Results значение FoundFiles
```

<a id="sym-1498109"></a>

## BuildPatchServices::FParallelDirectoryEnumerator::FParallelDirectoryEnumerator

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 306 · function

```
BuildPatchServices::FParallelDirectoryEnumerator::FParallelDirectoryEnumerator(IPlatformFile & InPlatformFile,const TCHAR * InFileExtension,EAsyncExecution InAsyncExecution,bool bInFollowSymlinks)
```

AST · строки 306–310

```
307 Инициализирует — : FDirectoryEnumeratorBase(InFileExtension, bInFollowSymlinks) , PlatformFile(InPlatformFile) , AsyncExecution(InAsyncExecution)
310 Пустое тело функции.
```

<a id="sym-1498110"></a>

## BuildPatchServices::FParallelDirectoryEnumerator::Visit

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 312 · function

```
bool BuildPatchServices::FParallelDirectoryEnumerator::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 312–325

```
314 Объявляет — const bool bIsSymlink = IsSymlink(FilenameOrDirectory);
315 Если (bIsDirectory && !bIsSymlink)
317   Объявляет — FString Directory = FilenameOrDirectory;
318   Вызывает DirectoryFutures.Enqueue(Async(AsyncExecution, [this, Directory = MoveTemp(Directory)]() { PlatformFile.IterateDirectory(*Directory, *this); }))
320 Иначе
320   Если (MatchesExtension(FilenameOrDirectory))
322     Вызывает FoundFilesQueue.Enqueue(FilenameOrDirectory)
324 Возвращает true
```

<a id="sym-1498111"></a>

## BuildPatchServices::FParallelDirectoryEnumerator::Visit::__anonb56548f70302

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 318 · function

```
BuildPatchServices::FParallelDirectoryEnumerator::Visit::__anonb56548f70302()
```

Лямбда AST · строки 318–318

```
318 Захват лямбды — [this, Directory = MoveTemp(Directory)]
318 Вызывает PlatformFile.IterateDirectory(*Directory, *this)
```

<a id="sym-1498112"></a>

## BuildPatchServices::FParallelDirectoryEnumerator::GetFiles

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 327 · function

```
void BuildPatchServices::FParallelDirectoryEnumerator::GetFiles(TArray<FString> & Results)
```

AST · строки 327–334

```
329 Объявляет — TFuture<void> Future;
330 Цикл с условием — while (DirectoryFutures.Dequeue(Future))
330   Вызывает Future.Wait()
331 Цикл с условием — while (FoundFilesQueue.Dequeue(Results.AddDefaulted_GetRef()))
332 Вызывает Results.Pop(EAllowShrinking::Yes)
333 Вызывает Results.Sort()
```

<a id="sym-1498113"></a>

## BuildPatchServices::FFileSystem::FFileSystem

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 347 · prototype

```
BuildPatchServices::FFileSystem::FFileSystem()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498141)

<a id="sym-1498114"></a>

## BuildPatchServices::FFileSystem::~FFileSystem

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 348 · prototype

```
BuildPatchServices::FFileSystem::~FFileSystem()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498142)

<a id="sym-1498115"></a>

## BuildPatchServices::FFileSystem::DirectoryExists

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 351 · prototype

```
bool BuildPatchServices::FFileSystem::DirectoryExists(const TCHAR * DirectoryPath) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498143)

Комментарий исходника

```
IFileSystem interface begin.
```

<a id="sym-1498116"></a>

## BuildPatchServices::FFileSystem::MakeDirectory

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 352 · prototype

```
bool BuildPatchServices::FFileSystem::MakeDirectory(const TCHAR * DirectoryPath) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498144)

<a id="sym-1498117"></a>

## BuildPatchServices::FFileSystem::DeleteDirectoryRecursively

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 353 · prototype

```
bool BuildPatchServices::FFileSystem::DeleteDirectoryRecursively(const TCHAR * DirectoryPath) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498145)

<a id="sym-1498118"></a>

## BuildPatchServices::FFileSystem::GetFileSize

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 354 · prototype

```
bool BuildPatchServices::FFileSystem::GetFileSize(const TCHAR * Filename,int64 & FileSize) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498146)

<a id="sym-1498119"></a>

## BuildPatchServices::FFileSystem::GetAttributes

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 355 · prototype

```
bool BuildPatchServices::FFileSystem::GetAttributes(const TCHAR * Filename,EAttributeFlags & Attributes) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498147)

<a id="sym-1498120"></a>

## BuildPatchServices::FFileSystem::GetTimeStamp

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 356 · prototype

```
bool BuildPatchServices::FFileSystem::GetTimeStamp(const TCHAR * Path,FDateTime & TimeStamp) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498148)

<a id="sym-1498121"></a>

## BuildPatchServices::FFileSystem::SetReadOnly

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 357 · prototype

```
bool BuildPatchServices::FFileSystem::SetReadOnly(const TCHAR * Filename,bool bIsReadOnly) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498149)

<a id="sym-1498122"></a>

## BuildPatchServices::FFileSystem::SetCompressed

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 358 · prototype

```
bool BuildPatchServices::FFileSystem::SetCompressed(const TCHAR * Filename,bool bIsCompressed) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498150)

<a id="sym-1498123"></a>

## BuildPatchServices::FFileSystem::SetExecutable

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 359 · prototype

```
bool BuildPatchServices::FFileSystem::SetExecutable(const TCHAR * Filename,bool bIsExecutable) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498151)

<a id="sym-1498124"></a>

## BuildPatchServices::FFileSystem::SetFileSize

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 360 · prototype

```
bool BuildPatchServices::FFileSystem::SetFileSize(const TCHAR * Filename,int64 FileSize) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498152)

<a id="sym-1498125"></a>

## BuildPatchServices::FFileSystem::CreateFileReader

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 361 · prototype

```
TUniquePtr<FArchive> BuildPatchServices::FFileSystem::CreateFileReader(const TCHAR * Filename,EReadFlags ReadFlags=EReadFlags::None) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498153)

<a id="sym-1498126"></a>

## BuildPatchServices::FFileSystem::CreateFileReaderEx

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 362 · prototype

```
TUniquePtr<FArchive> BuildPatchServices::FFileSystem::CreateFileReaderEx(const TCHAR * Filename,EReadFlags ReadFlags,IFileHandle ** OutHandle) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498154)

<a id="sym-1498127"></a>

## BuildPatchServices::FFileSystem::CreateFileWriter

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 363 · prototype

```
TUniquePtr<FArchive> BuildPatchServices::FFileSystem::CreateFileWriter(const TCHAR * Filename,EWriteFlags WriteFlags=EWriteFlags::None) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498155)

<a id="sym-1498128"></a>

## BuildPatchServices::FFileSystem::LoadFileToString

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 364 · prototype

```
bool BuildPatchServices::FFileSystem::LoadFileToString(const TCHAR * Filename,FString & Contents) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498156)

<a id="sym-1498129"></a>

## BuildPatchServices::FFileSystem::SaveStringToFile

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 365 · prototype

```
bool BuildPatchServices::FFileSystem::SaveStringToFile(const TCHAR * Filename,const FString & Contents) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498157)

<a id="sym-1498130"></a>

## BuildPatchServices::FFileSystem::LoadFileToArray

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 366 · prototype

```
bool BuildPatchServices::FFileSystem::LoadFileToArray(const TCHAR * Filename,TArray<uint8> & Contents) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498158)

<a id="sym-1498131"></a>

## BuildPatchServices::FFileSystem::SaveArrayToFile

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 367 · prototype

```
bool BuildPatchServices::FFileSystem::SaveArrayToFile(const TCHAR * Filename,const TArray<uint8> & Contents) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498159)

<a id="sym-1498132"></a>

## BuildPatchServices::FFileSystem::DeleteFile

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 368 · prototype

```
bool BuildPatchServices::FFileSystem::DeleteFile(const TCHAR * Filename) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498160)

<a id="sym-1498133"></a>

## BuildPatchServices::FFileSystem::MoveFile

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 369 · prototype

```
bool BuildPatchServices::FFileSystem::MoveFile(const TCHAR * FileDest,const TCHAR * FileSource,bool bDoNotRetryOrError) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498161)

<a id="sym-1498134"></a>

## BuildPatchServices::FFileSystem::CopyFile

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 370 · prototype

```
bool BuildPatchServices::FFileSystem::CopyFile(const TCHAR * FileDest,const TCHAR * FileSource) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498162)

<a id="sym-1498135"></a>

## BuildPatchServices::FFileSystem::FileExists

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 371 · prototype

```
bool BuildPatchServices::FFileSystem::FileExists(const TCHAR * Filename) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498163)

<a id="sym-1498136"></a>

## BuildPatchServices::FFileSystem::FindFiles

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 372 · prototype

```
void BuildPatchServices::FFileSystem::FindFiles(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension=nullptr) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498164)

<a id="sym-1498137"></a>

## BuildPatchServices::FFileSystem::FindFilesRecursively

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 373 · prototype

```
void BuildPatchServices::FFileSystem::FindFilesRecursively(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension=nullptr,bool bFollowSymlinks=true) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498165)

<a id="sym-1498138"></a>

## BuildPatchServices::FFileSystem::ParallelFindFilesRecursively

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 374 · prototype

```
void BuildPatchServices::FFileSystem::ParallelFindFilesRecursively(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension=nullptr,EAsyncExecution AsyncExecution=EAsyncExecution::ThreadPool,bool bFollowSymlinks=true) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498166)

<a id="sym-1498139"></a>

## BuildPatchServices::FFileSystem::GetStatData

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 375 · prototype

```
FFileStatData BuildPatchServices::FFileSystem::GetStatData(const TCHAR * Filename) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498167)

<a id="sym-1498140"></a>

## BuildPatchServices::FFileSystem::GetAllowedBytesToWriteThrottledStorage

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 376 · prototype

```
int64 BuildPatchServices::FFileSystem::GetAllowedBytesToWriteThrottledStorage(const TCHAR * DestinationPath=nullptr) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498168)

<a id="sym-1498141"></a>

## BuildPatchServices::FFileSystem::FFileSystem

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 384 · function

```
BuildPatchServices::FFileSystem::FFileSystem()
```

AST · строки 384–388

```
385 Инициализирует — : FileManager(IFileManager::Get()) , PlatformFile(IPlatformFile::GetPlatformPhysical())
387 Пустое тело функции.
```

<a id="sym-1498142"></a>

## BuildPatchServices::FFileSystem::~FFileSystem

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 390 · function

```
BuildPatchServices::FFileSystem::~FFileSystem()
```

AST · строки 390–392

```
391 Пустое тело функции.
```

<a id="sym-1498143"></a>

## BuildPatchServices::FFileSystem::DirectoryExists

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 394 · function

```
bool BuildPatchServices::FFileSystem::DirectoryExists(const TCHAR * DirectoryPath) const
```

Возвращает результат PlatformFile.DirectoryExists с аргументами DirectoryPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает PlatformFile.DirectoryExists(DirectoryPath)
```

<a id="sym-1498144"></a>

## BuildPatchServices::FFileSystem::MakeDirectory

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 399 · function

```
bool BuildPatchServices::FFileSystem::MakeDirectory(const TCHAR * DirectoryPath) const
```

Возвращает результат PlatformFile.CreateDirectoryTree с аргументами DirectoryPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает PlatformFile.CreateDirectoryTree(DirectoryPath)
```

<a id="sym-1498145"></a>

## BuildPatchServices::FFileSystem::DeleteDirectoryRecursively

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 404 · function

```
bool BuildPatchServices::FFileSystem::DeleteDirectoryRecursively(const TCHAR * DirectoryPath) const
```

Возвращает результат PlatformFile.DeleteDirectoryRecursively с аргументами DirectoryPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает PlatformFile.DeleteDirectoryRecursively(DirectoryPath)
```

<a id="sym-1498146"></a>

## BuildPatchServices::FFileSystem::GetFileSize

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 409 · function

```
bool BuildPatchServices::FFileSystem::GetFileSize(const TCHAR * Filename,int64 & FileSize) const
```

AST · строки 409–413

```
411 Записывает в FileSize значение PlatformFile.FileSize(Filename)
412 Возвращает FileSize >= 0
```

<a id="sym-1498147"></a>

## BuildPatchServices::FFileSystem::GetAttributes

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 415 · function

```
bool BuildPatchServices::FFileSystem::GetAttributes(const TCHAR * Filename,EAttributeFlags & Attributes) const
```

Возвращает результат FileSystemHelpers::PlatformGetAttributes с аргументами Filename, Attributes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–418

```
417 Возвращает FileSystemHelpers::PlatformGetAttributes(Filename, Attributes)
```

<a id="sym-1498148"></a>

## BuildPatchServices::FFileSystem::GetTimeStamp

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 420 · function

```
bool BuildPatchServices::FFileSystem::GetTimeStamp(const TCHAR * Path,FDateTime & TimeStamp) const
```

AST · строки 420–425

```
422 Объявляет — static const FDateTime FailedLookup = FDateTime::MinValue();
423 Записывает в TimeStamp значение PlatformFile.GetTimeStamp(Path)
424 Возвращает TimeStamp != FailedLookup
```

<a id="sym-1498149"></a>

## BuildPatchServices::FFileSystem::SetReadOnly

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 427 · function

```
bool BuildPatchServices::FFileSystem::SetReadOnly(const TCHAR * Filename,bool bIsReadOnly) const
```

Возвращает результат PlatformFile.SetReadOnly с аргументами Filename, bIsReadOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает PlatformFile.SetReadOnly(Filename, bIsReadOnly)
```

<a id="sym-1498150"></a>

## BuildPatchServices::FFileSystem::SetCompressed

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 432 · function

```
bool BuildPatchServices::FFileSystem::SetCompressed(const TCHAR * Filename,bool bIsCompressed) const
```

Возвращает результат FileSystemHelpers::PlatformSetExecutable с аргументами Filename, bIsCompressed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает FileSystemHelpers::PlatformSetExecutable(Filename, bIsCompressed)
```

<a id="sym-1498151"></a>

## BuildPatchServices::FFileSystem::SetExecutable

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 437 · function

```
bool BuildPatchServices::FFileSystem::SetExecutable(const TCHAR * Filename,bool bIsExecutable) const
```

Возвращает результат FileSystemHelpers::PlatformSetExecutable с аргументами Filename, bIsExecutable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–440

```
439 Возвращает FileSystemHelpers::PlatformSetExecutable(Filename, bIsExecutable)
```

<a id="sym-1498152"></a>

## BuildPatchServices::FFileSystem::SetFileSize

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 442 · function

```
bool BuildPatchServices::FFileSystem::SetFileSize(const TCHAR * Filename,int64 FileSize) const
```

AST · строки 442–450

```
444 Объявляет — TUniquePtr<IFileHandle> Handle{ PlatformFile.OpenWrite(Filename, true, true) };
445 Если (Handle.IsValid())
447   Возвращает Handle->Truncate(FileSize)
449 Возвращает false
```

<a id="sym-1498153"></a>

## BuildPatchServices::FFileSystem::CreateFileReader

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 452 · function

```
TUniquePtr<FArchive> BuildPatchServices::FFileSystem::CreateFileReader(const TCHAR * Filename,EReadFlags ReadFlags) const
```

AST · строки 452–455

```
454 Возвращает TUniquePtr<FArchive>(FileManager.CreateFileReader(Filename, static_cast<uint32>(ReadFlags)))
```

<a id="sym-1498154"></a>

## BuildPatchServices::FFileSystem::CreateFileReaderEx

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 457 · function

```
TUniquePtr<FArchive> BuildPatchServices::FFileSystem::CreateFileReaderEx(const TCHAR * Filename,EReadFlags ReadFlags,IFileHandle ** OutHandle) const
```

AST · строки 457–475

```
459 Объявляет — IFileHandle* Handle = FPlatformFileManager::Get().GetPlatformFile().OpenWrite(Filename, true, true);
460 Если (OutHandle)
462   Записывает в *OutHandle значение Handle
465 Если (!Handle)
467   Если (static_cast<uint32>(ReadFlags) & FILEREAD_NoFail)
469     Вызывает GLog->Logf(ELogVerbosity::Type::Fatal, TEXT("CreateFileReaderEx: Failed to read file : %s"), Filename)
471   Возвращает nullptr
473 Вызывает Handle->Seek(0)
474 Возвращает MakeUnique<FArchiveFileReaderGeneric>(Handle, Filename, Handle->Size(), PLATFORM_FILE_READER_BUFFER_SIZE, static_cast<uint32>(ReadFlags))
```

<a id="sym-1498155"></a>

## BuildPatchServices::FFileSystem::CreateFileWriter

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 477 · function

```
TUniquePtr<FArchive> BuildPatchServices::FFileSystem::CreateFileWriter(const TCHAR * Filename,EWriteFlags WriteFlags) const
```

AST · строки 477–480

```
479 Возвращает TUniquePtr<FArchive>(FileManager.CreateFileWriter(Filename, static_cast<uint32>(WriteFlags)))
```

<a id="sym-1498156"></a>

## BuildPatchServices::FFileSystem::LoadFileToString

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 482 · function

```
bool BuildPatchServices::FFileSystem::LoadFileToString(const TCHAR * Filename,FString & Contents) const
```

Возвращает результат FFileHelper::LoadFileToString с аргументами Contents, Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает FFileHelper::LoadFileToString(Contents, Filename)
```

<a id="sym-1498157"></a>

## BuildPatchServices::FFileSystem::SaveStringToFile

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 487 · function

```
bool BuildPatchServices::FFileSystem::SaveStringToFile(const TCHAR * Filename,const FString & Contents) const
```

Возвращает результат FFileHelper::SaveStringToFile с аргументами Contents, Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–490

```
489 Возвращает FFileHelper::SaveStringToFile(Contents, Filename)
```

<a id="sym-1498158"></a>

## BuildPatchServices::FFileSystem::LoadFileToArray

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 492 · function

```
bool BuildPatchServices::FFileSystem::LoadFileToArray(const TCHAR * Filename,TArray<uint8> & Contents) const
```

Возвращает результат FFileHelper::LoadFileToArray с аргументами Contents, Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает FFileHelper::LoadFileToArray(Contents, Filename)
```

<a id="sym-1498159"></a>

## BuildPatchServices::FFileSystem::SaveArrayToFile

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 497 · function

```
bool BuildPatchServices::FFileSystem::SaveArrayToFile(const TCHAR * Filename,const TArray<uint8> & Contents) const
```

Возвращает результат FFileHelper::SaveArrayToFile с аргументами Contents, Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает FFileHelper::SaveArrayToFile(Contents, Filename)
```

<a id="sym-1498160"></a>

## BuildPatchServices::FFileSystem::DeleteFile

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 502 · function

```
bool BuildPatchServices::FFileSystem::DeleteFile(const TCHAR * Filename) const
```

AST · строки 502–510

```
504 Если (FileExists(Filename))
506   Вызывает SetReadOnly(Filename, false)
507   Возвращает PlatformFile.DeleteFile(Filename)
509 Возвращает true
```

<a id="sym-1498161"></a>

## BuildPatchServices::FFileSystem::MoveFile

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 512 · function

```
bool BuildPatchServices::FFileSystem::MoveFile(const TCHAR * FileDest,const TCHAR * FileSource,bool bDoNotRetryOrError) const
```

Возвращает результат FileManager.Move с аргументами FileDest, FileSource, true, true, true, bDoNotRetryOrError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает FileManager.Move(FileDest, FileSource, true, true, true, bDoNotRetryOrError)
```

<a id="sym-1498162"></a>

## BuildPatchServices::FFileSystem::CopyFile

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 517 · function

```
bool BuildPatchServices::FFileSystem::CopyFile(const TCHAR * FileDest,const TCHAR * FileSource) const
```

AST · строки 517–520

```
519 Возвращает FileManager.Copy(FileDest, FileSource, true, true, true) == COPY_OK
```

<a id="sym-1498163"></a>

## BuildPatchServices::FFileSystem::FileExists

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 522 · function

```
bool BuildPatchServices::FFileSystem::FileExists(const TCHAR * Filename) const
```

AST · строки 522–534

```
524 Ветка препроцессора — #if PLATFORM_MAC || PLATFORM_LINUX
525   Объявляет — struct stat StatBuf = {0};
526   Если (lstat(TCHAR_TO_UTF8(Filename), &StatBuf) != -1)
528     Возвращает S_ISREG(StatBuf.st_mode) || S_ISLNK(StatBuf.st_mode)
530   Возвращает false
531   Ветка препроцессора — #else
532     Возвращает FileManager.FileExists(Filename)
```

<a id="sym-1498164"></a>

## BuildPatchServices::FFileSystem::FindFiles

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 536 · function

```
void BuildPatchServices::FFileSystem::FindFiles(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension) const
```

Передаёт управление PlatformFile.FindFiles с аргументами FoundFiles, Directory, FileExtension. Сам вызов записан как отдельная инструкция.

AST · строки 536–539

```
538 Вызывает PlatformFile.FindFiles(FoundFiles, Directory, FileExtension)
```

<a id="sym-1498165"></a>

## BuildPatchServices::FFileSystem::FindFilesRecursively

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 541 · function

```
void BuildPatchServices::FFileSystem::FindFilesRecursively(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension,bool bFollowSymlinks) const
```

AST · строки 541–546

```
543 Объявляет — FDirectoryEnumerator DirectoryEnumerator(PlatformFile, FileExtension, bFollowSymlinks);
544 Вызывает PlatformFile.IterateDirectory(Directory, DirectoryEnumerator)
545 Вызывает DirectoryEnumerator.GetFiles(FoundFiles)
```

<a id="sym-1498166"></a>

## BuildPatchServices::FFileSystem::ParallelFindFilesRecursively

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 548 · function

```
void BuildPatchServices::FFileSystem::ParallelFindFilesRecursively(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension,EAsyncExecution AsyncExecution,bool bFollowSymlinks) const
```

AST · строки 548–553

```
550 Объявляет — FParallelDirectoryEnumerator DirectoryEnumerator(PlatformFile, FileExtension, AsyncExecution, bFollowSymlinks);
551 Вызывает PlatformFile.IterateDirectory(Directory, DirectoryEnumerator)
552 Вызывает DirectoryEnumerator.GetFiles(FoundFiles)
```

<a id="sym-1498167"></a>

## BuildPatchServices::FFileSystem::GetStatData

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 555 · function

```
FFileStatData BuildPatchServices::FFileSystem::GetStatData(const TCHAR * FilenameOrDirectory) const
```

Возвращает результат PlatformFile.GetStatData с аргументами FilenameOrDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–558

```
557 Возвращает PlatformFile.GetStatData(FilenameOrDirectory)
```

<a id="sym-1498168"></a>

## BuildPatchServices::FFileSystem::GetAllowedBytesToWriteThrottledStorage

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 560 · function

```
int64 BuildPatchServices::FFileSystem::GetAllowedBytesToWriteThrottledStorage(const TCHAR * DestinationPath) const
```

Возвращает результат PlatformFile.GetAllowedBytesToWriteThrottledStorage с аргументами DestinationPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–563

```
562 Возвращает PlatformFile.GetAllowedBytesToWriteThrottledStorage(DestinationPath)
```

<a id="sym-1498169"></a>

## BuildPatchServices::FFileSystemFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.cpp, строка 565 · function

```
IFileSystem * BuildPatchServices::FFileSystemFactory::Create()
```

AST · строки 565–568

```
567 Возвращает new FFileSystem()
```

<a id="sym-1498170"></a>

## BuildPatchServices::ENUM_CLASS_FLAGS

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 24 · prototype

```
BuildPatchServices::ENUM_CLASS_FLAGS(EAttributeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1498171"></a>

## BuildPatchServices::ENUM_CLASS_FLAGS

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 35 · prototype

```
BuildPatchServices::ENUM_CLASS_FLAGS(EWriteFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1498172"></a>

## BuildPatchServices::ENUM_CLASS_FLAGS

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 44 · prototype

```
BuildPatchServices::ENUM_CLASS_FLAGS(EReadFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1498173"></a>

## BuildPatchServices::ParallelGetFileSizes

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 52 · prototype

```
TMap<FString,int64> BuildPatchServices::ParallelGetFileSizes(const TSet<FString> & FilesToCheck,const FString & RootDirectory)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498100)

Комментарий исходника

```
A static helper function to parallelise retrieving file sizes for performance on large sets of files.
@param FilesToCheck    The set of files to lookup the filesize for
@param RootDirectory   The root directory of the files. Empty string can be passed if FilesToCheck has full file paths.
@return a map of string from FilesToCheck to size on disk. INDEX_NONE if the file does not exist.
```

<a id="sym-1498174"></a>

## BuildPatchServices::IFileSystem::~IFileSystem

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 62 · prototype

```
BuildPatchServices::IFileSystem::~IFileSystem()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1498175"></a>

## BuildPatchServices::IFileSystem::DirectoryExists

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 69 · prototype

```
bool BuildPatchServices::IFileSystem::DirectoryExists(const TCHAR * DirectoryPath) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498176"></a>

## BuildPatchServices::IFileSystem::MakeDirectory

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 76 · prototype

```
bool BuildPatchServices::IFileSystem::MakeDirectory(const TCHAR * DirectoryPath) const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498177"></a>

## BuildPatchServices::IFileSystem::DeleteDirectoryRecursively

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 83 · prototype

```
bool BuildPatchServices::IFileSystem::DeleteDirectoryRecursively(const TCHAR * DirectoryPath) const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498178"></a>

## BuildPatchServices::IFileSystem::GetFileSize

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 91 · prototype

```
bool BuildPatchServices::IFileSystem::GetFileSize(const TCHAR * Filename,int64 & FileSize) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498179"></a>

## BuildPatchServices::IFileSystem::GetAttributes

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 99 · prototype

```
bool BuildPatchServices::IFileSystem::GetAttributes(const TCHAR * Filename,EAttributeFlags & Attributes) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498180"></a>

## BuildPatchServices::IFileSystem::GetTimeStamp

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 107 · prototype

```
bool BuildPatchServices::IFileSystem::GetTimeStamp(const TCHAR * Filename,FDateTime & TimeStamp) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498181"></a>

## BuildPatchServices::IFileSystem::SetReadOnly

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 115 · prototype

```
bool BuildPatchServices::IFileSystem::SetReadOnly(const TCHAR * Filename,bool bIsReadOnly) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498182"></a>

## BuildPatchServices::IFileSystem::SetCompressed

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 123 · prototype

```
bool BuildPatchServices::IFileSystem::SetCompressed(const TCHAR * Filename,bool bIsCompressed) const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498183"></a>

## BuildPatchServices::IFileSystem::SetExecutable

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 131 · prototype

```
bool BuildPatchServices::IFileSystem::SetExecutable(const TCHAR * Filename,bool bIsExecutable) const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498184"></a>

## BuildPatchServices::IFileSystem::SetFileSize

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 139 · prototype

```
bool BuildPatchServices::IFileSystem::SetFileSize(const TCHAR * Filename,int64 FileSize) const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498185"></a>

## BuildPatchServices::IFileSystem::CreateFileReader

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 147 · prototype

```
TUniquePtr<FArchive> BuildPatchServices::IFileSystem::CreateFileReader(const TCHAR * Filename,EReadFlags ReadFlags=EReadFlags::None) const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498186"></a>

## BuildPatchServices::IFileSystem::CreateFileReaderEx

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 156 · prototype

```
TUniquePtr<FArchive> BuildPatchServices::IFileSystem::CreateFileReaderEx(const TCHAR * Filename,EReadFlags ReadFlags,IFileHandle ** OutHandle) const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498187"></a>

## BuildPatchServices::IFileSystem::CreateFileWriter

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 164 · prototype

```
TUniquePtr<FArchive> BuildPatchServices::IFileSystem::CreateFileWriter(const TCHAR * Filename,EWriteFlags WriteFlags=EWriteFlags::None) const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498188"></a>

## BuildPatchServices::IFileSystem::LoadFileToString

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 172 · prototype

```
bool BuildPatchServices::IFileSystem::LoadFileToString(const TCHAR * Filename,FString & Contents) const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498189"></a>

## BuildPatchServices::IFileSystem::SaveStringToFile

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 180 · prototype

```
bool BuildPatchServices::IFileSystem::SaveStringToFile(const TCHAR * Filename,const FString & Contents) const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498190"></a>

## BuildPatchServices::IFileSystem::LoadFileToArray

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 188 · prototype

```
bool BuildPatchServices::IFileSystem::LoadFileToArray(const TCHAR * Filename,TArray<uint8> & Contents) const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498191"></a>

## BuildPatchServices::IFileSystem::SaveArrayToFile

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 196 · prototype

```
bool BuildPatchServices::IFileSystem::SaveArrayToFile(const TCHAR * Filename,const TArray<uint8> & Contents) const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498192"></a>

## BuildPatchServices::IFileSystem::DeleteFile

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 203 · prototype

```
bool BuildPatchServices::IFileSystem::DeleteFile(const TCHAR * Filename) const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498193"></a>

## BuildPatchServices::IFileSystem::MoveFile

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 212 · prototype

```
bool BuildPatchServices::IFileSystem::MoveFile(const TCHAR * FileDest,const TCHAR * FileSource,bool bDoNotRetryOrError=true) const
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498194"></a>

## BuildPatchServices::IFileSystem::CopyFile

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 220 · prototype

```
bool BuildPatchServices::IFileSystem::CopyFile(const TCHAR * FileDest,const TCHAR * FileSource) const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498195"></a>

## BuildPatchServices::IFileSystem::FileExists

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 227 · prototype

```
bool BuildPatchServices::IFileSystem::FileExists(const TCHAR * Filename) const
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498196"></a>

## BuildPatchServices::IFileSystem::FindFiles

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 235 · prototype

```
void BuildPatchServices::IFileSystem::FindFiles(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension=nullptr) const
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498197"></a>

## BuildPatchServices::IFileSystem::FindFilesRecursively

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 244 · prototype

```
void BuildPatchServices::IFileSystem::FindFilesRecursively(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension=nullptr,bool bFollowSymlinks=true) const
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498198"></a>

## BuildPatchServices::IFileSystem::ParallelFindFilesRecursively

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 255 · prototype

```
void BuildPatchServices::IFileSystem::ParallelFindFilesRecursively(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension=nullptr,EAsyncExecution AsyncExecution=EAsyncExecution::ThreadPool,bool bFollowSymlinks=true) const
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498199"></a>

## BuildPatchServices::IFileSystem::GetStatData

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 262 · prototype

```
FFileStatData BuildPatchServices::IFileSystem::GetStatData(const TCHAR * FilenameOrDirectory) const
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498200"></a>

## BuildPatchServices::IFileSystem::GetAllowedBytesToWriteThrottledStorage

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 272 · prototype

```
int64 BuildPatchServices::IFileSystem::GetAllowedBytesToWriteThrottledStorage(const TCHAR * DestinationPath=nullptr) const
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498201"></a>

## BuildPatchServices::FFileSystemFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Common/FileSystem.h, строка 285 · prototype

```
IFileSystem * BuildPatchServices::FFileSystemFactory::Create()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498169)

Комментарий исходника

```
Creates an implementation which wraps use of IFileManager, and implements additional functionality.
@return the new IFileSystem instance created.
```

<a id="sym-1498202"></a>

## BuildPatchServices::FBPSHttpManager::FBPSHttpManager

Source/Runtime/Online/BuildPatchServices/Private/Common/HttpManager.cpp, строка 12 · prototype

```
BuildPatchServices::FBPSHttpManager::FBPSHttpManager()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498205)

<a id="sym-1498203"></a>

## BuildPatchServices::FBPSHttpManager::~FBPSHttpManager

Source/Runtime/Online/BuildPatchServices/Private/Common/HttpManager.cpp, строка 13 · prototype

```
BuildPatchServices::FBPSHttpManager::~FBPSHttpManager()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498206)

<a id="sym-1498204"></a>

## BuildPatchServices::FBPSHttpManager::CreateRequest

Source/Runtime/Online/BuildPatchServices/Private/Common/HttpManager.cpp, строка 16 · prototype

```
TSharedRef<IHttpRequest,ESPMode::ThreadSafe> BuildPatchServices::FBPSHttpManager::CreateRequest()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498207)

Комментарий исходника

```
IHttpManager interface begin.
```

<a id="sym-1498205"></a>

## BuildPatchServices::FBPSHttpManager::FBPSHttpManager

Source/Runtime/Online/BuildPatchServices/Private/Common/HttpManager.cpp, строка 23 · function

```
BuildPatchServices::FBPSHttpManager::FBPSHttpManager()
```

AST · строки 23–26

```
24 Инициализирует — : HttpModule(FHttpModule::Get())
25 Пустое тело функции.
```

<a id="sym-1498206"></a>

## BuildPatchServices::FBPSHttpManager::~FBPSHttpManager

Source/Runtime/Online/BuildPatchServices/Private/Common/HttpManager.cpp, строка 28 · function

```
BuildPatchServices::FBPSHttpManager::~FBPSHttpManager()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1498207"></a>

## BuildPatchServices::FBPSHttpManager::CreateRequest

Source/Runtime/Online/BuildPatchServices/Private/Common/HttpManager.cpp, строка 32 · function

```
TSharedRef<IHttpRequest,ESPMode::ThreadSafe> BuildPatchServices::FBPSHttpManager::CreateRequest()
```

Возвращает результат HttpModule.CreateRequest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает HttpModule.CreateRequest()
```

<a id="sym-1498208"></a>

## BuildPatchServices::FHttpManagerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Common/HttpManager.cpp, строка 37 · function

```
IHttpManager * BuildPatchServices::FHttpManagerFactory::Create()
```

AST · строки 37–40

```
39 Возвращает new FBPSHttpManager()
```

<a id="sym-1498209"></a>

## BuildPatchServices::IHttpManager::~IHttpManager

Source/Runtime/Online/BuildPatchServices/Private/Common/HttpManager.h, строка 17 · prototype

```
BuildPatchServices::IHttpManager::~IHttpManager()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1498210"></a>

## BuildPatchServices::IHttpManager::CreateRequest

Source/Runtime/Online/BuildPatchServices/Private/Common/HttpManager.h, строка 24 · prototype

```
TSharedRef<IHttpRequest,ESPMode::ThreadSafe> BuildPatchServices::IHttpManager::CreateRequest()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498211"></a>

## BuildPatchServices::FHttpManagerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Common/HttpManager.h, строка 37 · prototype

```
IHttpManager * BuildPatchServices::FHttpManagerFactory::Create()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498208)

Комментарий исходника

```
Creates an implementation which wraps use of FHttpModule.
@return the new IHttpManager instance created.
```

<a id="sym-1498212"></a>

## BuildPatchServices::ISpeedRecorder::FRecord::FRecord

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 13 · function

```
BuildPatchServices::ISpeedRecorder::FRecord::FRecord()
```

Границы Ctags · строки 13–18

```
17 Пустое тело функции.
```

<a id="sym-1498213"></a>

## BuildPatchServices::FPeakSpeed::FPeakSpeed

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 23 · prototype

```
BuildPatchServices::FPeakSpeed::FPeakSpeed(const uint64 & CyclesConfidenceFactor,const uint64 & SizeConfidenceFactor,const TArray<ISpeedRecorder::FRecord> & Records)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498216)

<a id="sym-1498214"></a>

## BuildPatchServices::FPeakSpeed::Update

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 24 · prototype

```
void BuildPatchServices::FPeakSpeed::Update()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498217)

<a id="sym-1498215"></a>

## BuildPatchServices::FPeakSpeed::Get

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 25 · prototype

```
double BuildPatchServices::FPeakSpeed::Get() const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498218)

<a id="sym-1498216"></a>

## BuildPatchServices::FPeakSpeed::FPeakSpeed

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 35 · function

```
BuildPatchServices::FPeakSpeed::FPeakSpeed(const uint64 & InCyclesConfidenceFactor,const uint64 & InSizeConfidenceFactor,const TArray<ISpeedRecorder::FRecord> & InRecords)
```

AST · строки 35–42

```
36 Инициализирует — : CyclesConfidenceFactor(InCyclesConfidenceFactor) , SizeConfidenceFactor(InSizeConfidenceFactor) , Records(InRecords) , bIsConfident(false) , PeakSpeed(0)
41 Пустое тело функции.
```

<a id="sym-1498217"></a>

## BuildPatchServices::FPeakSpeed::Update

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 44 · function

```
void BuildPatchServices::FPeakSpeed::Update()
```

AST · строки 44–80

```
47 Объявляет — uint64 NewPeakStart = TNumericLimits<uint64>::Max();
48 Объявляет — uint64 NewPeakRangeCycles = 0;
49 Объявляет — uint64 NewPeakRangeSize = 0;
50 Объявляет — bool bNewConfident = false;
51 Цикл — for (int32 RecordIdx = Records.Num() - 1; RecordIdx >= 0 && !bNewConfident; --RecordIdx)
53   Объявляет — const ISpeedRecorder::FRecord& Record = Records[RecordIdx];
55   Если (NewPeakStart > Record.CyclesStart)
58     Обновляет NewPeakRangeCycles операцией += с FMath::Min(NewPeakStart, Record.CyclesEnd) - Record.CyclesStart
59     Записывает в NewPeakStart значение Record.CyclesStart
62   Обновляет NewPeakRangeSize операцией += с Record.Size
64   Если (NewPeakRangeCycles >= CyclesConfidenceFactor && NewPeakRangeSize >= SizeConfidenceFactor)
66     Записывает в bNewConfident значение true
71 Если (bNewConfident || !bIsConfident)
73   Объявляет — const double NewSpeed = NewPeakRangeSize / FStatsCollector::CyclesToSeconds(NewPeakRangeCycles);
74   Если (NewSpeed > PeakSpeed || !bIsConfident)
76     Записывает в PeakSpeed значение NewSpeed
77     Записывает в bIsConfident значение bNewConfident
```

<a id="sym-1498218"></a>

## BuildPatchServices::FPeakSpeed::Get

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 82 · function

```
double BuildPatchServices::FPeakSpeed::Get() const
```

AST · строки 82–85

```
84 Возвращает PeakSpeed
```

<a id="sym-1498219"></a>

## BuildPatchServices::FSpeedRecorder::FSpeedRecorder

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 92 · prototype

```
BuildPatchServices::FSpeedRecorder::FSpeedRecorder()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498226)

<a id="sym-1498220"></a>

## BuildPatchServices::FSpeedRecorder::~FSpeedRecorder

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 93 · prototype

```
BuildPatchServices::FSpeedRecorder::~FSpeedRecorder()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498227)

<a id="sym-1498221"></a>

## BuildPatchServices::FSpeedRecorder::AddRecord

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 96 · prototype

```
void BuildPatchServices::FSpeedRecorder::AddRecord(const FRecord & Record)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498228)

Комментарий исходника

```
ISpeedRecorder interface begin.
```

<a id="sym-1498222"></a>

## BuildPatchServices::FSpeedRecorder::GetAverageSpeed

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 97 · prototype

```
double BuildPatchServices::FSpeedRecorder::GetAverageSpeed(float Seconds,bool bIncludeInactiveTime) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498229)

<a id="sym-1498223"></a>

## BuildPatchServices::FSpeedRecorder::GetPeakSpeed

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 98 · prototype

```
double BuildPatchServices::FSpeedRecorder::GetPeakSpeed() const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498230)

<a id="sym-1498224"></a>

## BuildPatchServices::FSpeedRecorder::Tick

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 102 · prototype

```
bool BuildPatchServices::FSpeedRecorder::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498231)

Комментарий исходника

```
FTSTickerObjectBase interface begin.
```

<a id="sym-1498225"></a>

## BuildPatchServices::FSpeedRecorder::PutRecordsInTemp

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 106 · prototype

```
void BuildPatchServices::FSpeedRecorder::PutRecordsInTemp(float OverSeconds) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498232)

<a id="sym-1498226"></a>

## BuildPatchServices::FSpeedRecorder::FSpeedRecorder

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 119 · function

```
BuildPatchServices::FSpeedRecorder::FSpeedRecorder()
```

AST · строки 119–128

```
120 Инициализирует — : CyclesConfidenceFactor(FStatsCollector::SecondsToCycles(5.0)) , SizeConfidenceFactor(FUnitConversion::Convert(10, EUnit::Megabytes, EUnit::Bytes)) , RecordsQueue() , Records() , Temp() , PeakSpeed(CyclesConfidenceFactor, SizeConfidenceFactor, Records)
127 Вызывает checkSlow(IsInGameThread())
```

<a id="sym-1498227"></a>

## BuildPatchServices::FSpeedRecorder::~FSpeedRecorder

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 130 · function

```
BuildPatchServices::FSpeedRecorder::~FSpeedRecorder()
```

AST · строки 130–133

```
132 Вызывает checkSlow(IsInGameThread())
```

<a id="sym-1498228"></a>

## BuildPatchServices::FSpeedRecorder::AddRecord

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 135 · function

```
void BuildPatchServices::FSpeedRecorder::AddRecord(const FRecord & Record)
```

Передаёт управление RecordsQueue.Enqueue с аргументами Record. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает RecordsQueue.Enqueue(Record)
```

<a id="sym-1498229"></a>

## BuildPatchServices::FSpeedRecorder::GetAverageSpeed

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 140 · function

```
double BuildPatchServices::FSpeedRecorder::GetAverageSpeed(float Seconds,bool bIncludeInactiveTime) const
```

AST · строки 140–162

```
142 Вызывает checkSlow(IsInGameThread())
144 Вызывает PutRecordsInTemp(Seconds)
146 Объявляет — uint64 TotalCycles = 0;
147 Объявляет — uint64 TotalSize = 0;
148 Объявляет — uint64 RecordCyclesEnd = 0;
149 Перебор — for (const FRecord& Record : Temp)
152   Если (RecordCyclesEnd < Record.CyclesEnd)
155     Обновляет TotalCycles операцией += с Record.CyclesEnd - FMath::Max(Record.CyclesStart, RecordCyclesEnd)
156     Записывает в RecordCyclesEnd значение Record.CyclesEnd
158   Обновляет TotalSize операцией += с Record.Size
160 Объявляет — double SecondsDivisor = bIncludeInactiveTime ? Seconds : FStatsCollector::CyclesToSeconds(TotalCycles);
161 Возвращает TotalCycles > 0 ? TotalSize / SecondsDivisor : 0.0
```

<a id="sym-1498230"></a>

## BuildPatchServices::FSpeedRecorder::GetPeakSpeed

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 164 · function

```
double BuildPatchServices::FSpeedRecorder::GetPeakSpeed() const
```

Возвращает результат PeakSpeed.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает PeakSpeed.Get()
```

<a id="sym-1498231"></a>

## BuildPatchServices::FSpeedRecorder::Tick

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 169 · function

```
bool BuildPatchServices::FSpeedRecorder::Tick(float DeltaTime)
```

AST · строки 169–188

```
171 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FSpeedRecorder_Tick)
174 Объявляет — const int32 StartIdx = Records.Num();
175 Тело цикла — do
175   Вызывает Records.AddUninitialized()
175 Условие продолжения — (RecordsQueue.Dequeue(Records.Last()))
177 Вызывает Records.Pop(EAllowShrinking::No)
178 Объявляет — const int32 EndIdx = Records.Num() - 1;
180 Если (EndIdx >= StartIdx)
183   Вызывает Algo::SortBy(Records, &FRecord::CyclesStart)
185   Вызывает PeakSpeed.Update()
187 Возвращает true
```

<a id="sym-1498232"></a>

## BuildPatchServices::FSpeedRecorder::PutRecordsInTemp

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 190 · function

```
void BuildPatchServices::FSpeedRecorder::PutRecordsInTemp(float OverSeconds) const
```

AST · строки 190–225

```
192 Вызывает Temp.Reset()
193 Если (Records.Num())
195   Объявляет — const uint64 OverCycles = FStatsCollector::SecondsToCycles(OverSeconds);
196   Объявляет — const uint64 RangeEnd = FStatsCollector::GetCycles();
197   Объявляет — const uint64 RangeBegin = RangeEnd > OverCycles ? RangeEnd - OverCycles : 0;
198   Объявляет — const int32 LastIdxInRange = Records.FindLastByPredicate([&RangeBegin](const FRecord& Entry) { return Entry.CyclesEnd <= RangeBegin; }) + 1;
199   Цикл — for (int32 RecordIdx = LastIdxInRange; RecordIdx >= 0 && RecordIdx < Records.Num(); ++RecordIdx)
201     Объявляет — const FRecord& Record = Records[RecordIdx];
202     Вызывает checkSlow(Record.CyclesEnd >= Record.CyclesStart)
203     Вызывает checkSlow(Record.CyclesEnd >= RangeBegin)
204     Если (Record.CyclesStart >= RangeBegin)
206       Вызывает Temp.Add(Record)
208     Иначе
211       Вызывает Temp.Add(Record)
212       Объявляет — FRecord& Last = Temp.Last();
213       Записывает в Last.CyclesStart значение RangeBegin
214       Если (Record.CyclesEnd == Record.CyclesStart)
216         Записывает в Last.Size значение 0
218       Иначе
220         Обновляет Last.Size операцией *= с (Last.CyclesEnd - Last.CyclesStart) / (Record.CyclesEnd - Record.CyclesStart)
```

<a id="sym-1498233"></a>

## BuildPatchServices::FSpeedRecorder::PutRecordsInTemp::__anon1ee97ff90102

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 198 · function

```
BuildPatchServices::FSpeedRecorder::PutRecordsInTemp::__anon1ee97ff90102(const FRecord& Entry)
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — [&RangeBegin]
198 Возвращает Entry.CyclesEnd <= RangeBegin
```

<a id="sym-1498234"></a>

## BuildPatchServices::FSpeedRecorderFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.cpp, строка 227 · function

```
BuildPatchServices::ISpeedRecorder * BuildPatchServices::FSpeedRecorderFactory::Create()
```

AST · строки 227–230

```
229 Возвращает new FSpeedRecorder()
```

<a id="sym-1498235"></a>

## BuildPatchServices::ISpeedRecorder::FRecord::FRecord

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.h, строка 20 · prototype

```
BuildPatchServices::ISpeedRecorder::FRecord::FRecord()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498212)

<a id="sym-1498236"></a>

## BuildPatchServices::ISpeedRecorder::~ISpeedRecorder

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.h, строка 29 · prototype

```
BuildPatchServices::ISpeedRecorder::~ISpeedRecorder()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1498237"></a>

## BuildPatchServices::ISpeedRecorder::AddRecord

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.h, строка 35 · prototype

```
void BuildPatchServices::ISpeedRecorder::AddRecord(const FRecord & Record)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498238"></a>

## BuildPatchServices::ISpeedRecorder::GetAverageSpeed

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.h, строка 43 · prototype

```
double BuildPatchServices::ISpeedRecorder::GetAverageSpeed(float Seconds,bool bIncludeInactiveTime=false) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498239"></a>

## BuildPatchServices::ISpeedRecorder::GetPeakSpeed

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.h, строка 49 · prototype

```
double BuildPatchServices::ISpeedRecorder::GetPeakSpeed() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498240"></a>

## BuildPatchServices::FSpeedRecorderFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Common/SpeedRecorder.h, строка 58 · prototype

```
ISpeedRecorder * BuildPatchServices::FSpeedRecorderFactory::Create()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498234)

<a id="sym-1498241"></a>

## BuildPatchServices::FStatsCollector::GetCycles

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 13 · function

```
uint64 BuildPatchServices::FStatsCollector::GetCycles()
```

Возвращает результат FPlatformTime::Cycles64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает FPlatformTime::Cycles64()
```

<a id="sym-1498242"></a>

## BuildPatchServices::FStatsCollector::GetSeconds

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 18 · function

```
double BuildPatchServices::FStatsCollector::GetSeconds()
```

AST · строки 18–21

```
20 Возвращает CyclesToSeconds(GetCycles())
```

<a id="sym-1498243"></a>

## BuildPatchServices::FStatsCollector::CyclesToSeconds

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 23 · function

```
double BuildPatchServices::FStatsCollector::CyclesToSeconds(uint64 Cycles)
```

AST · строки 23–26

```
25 Возвращает FPlatformTime::GetSecondsPerCycle64() * double(Cycles)
```

<a id="sym-1498244"></a>

## BuildPatchServices::FStatsCollector::SecondsToCycles

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 28 · function

```
uint64 BuildPatchServices::FStatsCollector::SecondsToCycles(double Seconds)
```

AST · строки 28–40

```
30 Объявляет — const long double Result = Seconds / FPlatformTime::GetSecondsPerCycle64();
32 Если (Result >= double(TNumericLimits<uint64>::Max()))
34   Возвращает TNumericLimits<uint64>::Max()
36 Иначе
38   Возвращает Result
```

<a id="sym-1498245"></a>

## BuildPatchServices::FStatsCollector::AccumulateTimeBegin

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 42 · function

```
void BuildPatchServices::FStatsCollector::AccumulateTimeBegin(uint64 & TempValue)
```

AST · строки 42–45

```
44 Записывает в TempValue значение FStatsCollector::GetCycles()
```

<a id="sym-1498246"></a>

## BuildPatchServices::FStatsCollector::AccumulateTimeEnd

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 47 · function

```
void BuildPatchServices::FStatsCollector::AccumulateTimeEnd(volatile FAtomicValue * Stat,uint64 & TempValue)
```

AST · строки 47–50

```
49 Вызывает FPlatformAtomics::InterlockedAdd(Stat, FAtomicValue(FStatsCollector::GetCycles() - TempValue))
```

<a id="sym-1498247"></a>

## BuildPatchServices::FStatsCollector::Accumulate

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 52 · function

```
void BuildPatchServices::FStatsCollector::Accumulate(volatile FAtomicValue * Stat,int64 Amount)
```

AST · строки 52–55

```
54 Вызывает FPlatformAtomics::InterlockedAdd(Stat, FAtomicValue(Amount))
```

<a id="sym-1498248"></a>

## BuildPatchServices::FStatsCollector::Set

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 57 · function

```
void BuildPatchServices::FStatsCollector::Set(volatile FAtomicValue * Stat,int64 Value)
```

AST · строки 57–60

```
59 Вызывает FPlatformAtomics::InterlockedExchange(Stat, FAtomicValue(Value))
```

<a id="sym-1498249"></a>

## BuildPatchServices::FStatsCollector::SetAsPercentage

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 62 · function

```
void BuildPatchServices::FStatsCollector::SetAsPercentage(volatile FAtomicValue * Stat,double Value)
```

AST · строки 62–65

```
64 Вызывает FPlatformAtomics::InterlockedExchange(Stat, FAtomicValue(Value * ToPercentage))
```

<a id="sym-1498250"></a>

## BuildPatchServices::FStatsCollector::GetAsPercentage

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 67 · function

```
double BuildPatchServices::FStatsCollector::GetAsPercentage(volatile FAtomicValue * Stat)
```

AST · строки 67–70

```
69 Возвращает *Stat * FromPercentage
```

<a id="sym-1498251"></a>

## BuildPatchServices::FStatsCollectorImpl::FStatsCollectorImpl

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 76 · prototype

```
BuildPatchServices::FStatsCollectorImpl::FStatsCollectorImpl()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498255)

<a id="sym-1498252"></a>

## BuildPatchServices::FStatsCollectorImpl::~FStatsCollectorImpl

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 77 · prototype

```
BuildPatchServices::FStatsCollectorImpl::~FStatsCollectorImpl()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498256)

<a id="sym-1498253"></a>

## BuildPatchServices::FStatsCollectorImpl::CreateStat

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 79 · prototype

```
volatile FAtomicValue * BuildPatchServices::FStatsCollectorImpl::CreateStat(const FString & Name,EStatFormat Type,FAtomicValue InitialValue=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1498254"></a>

## BuildPatchServices::FStatsCollectorImpl::LogStats

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 80 · prototype

```
bool BuildPatchServices::FStatsCollectorImpl::LogStats(float TimeBetweenLogs=0.0f)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498258)

<a id="sym-1498255"></a>

## BuildPatchServices::FStatsCollectorImpl::FStatsCollectorImpl

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 92 · function

```
BuildPatchServices::FStatsCollectorImpl::FStatsCollectorImpl()
```

AST · строки 92–98

```
93 Инициализирует — : LastLogged(FStatsCollector::GetCycles()) , LongestName(0)
96 Записывает в PercentageFormattingOptions.MinimumFractionalDigits значение 2
97 Записывает в PercentageFormattingOptions.MaximumFractionalDigits значение 2
```

<a id="sym-1498256"></a>

## BuildPatchServices::FStatsCollectorImpl::~FStatsCollectorImpl

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 100 · function

```
BuildPatchServices::FStatsCollectorImpl::~FStatsCollectorImpl()
```

AST · строки 100–110

```
102 Объявляет — FScopeLock ScopeLock(&DataCS);
103 Перебор — for (auto& Stat : AddedStats)
105   Операция — delete Stat.Value
107 Вызывает AddedStats.Empty()
108 Вызывает AtomicNameMap.Empty()
109 Вызывает AtomicFormatMap.Empty()
```

<a id="sym-1498257"></a>

## BuildPatchServices::FStatsCollectorImpl::CreateStat

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 112 · function

```
volatile FStatsCollector::FAtomicValue * BuildPatchServices::FStatsCollectorImpl::CreateStat(const FString & Name,EStatFormat Type,FAtomicValue InitialValue)
```

AST с фрагментами · строки 112–131

```
114 Объявляет — FScopeLock ScopeLock(&DataCS);
115 Если (AddedStats.Contains(Name) == false)
117   Объявляет — volatile FAtomicValue* NewInteger = new volatile FAtomicValue(InitialValue);
118   Вызывает AddedStats.Add(Name, NewInteger)
119   Вызывает AtomicNameMap.Add((FAtomicValue*)NewInteger, Name + TEXT(": "))
120   Вызывает AtomicFormatMap.Add((FAtomicValue*)NewInteger, Type)
121   Записывает в LongestName значение FMath::Max<uint32>(LongestName, Name.Len() + 2)
122   Перебор — for (auto& Stat : AtomicNameMap)
124     Цикл с условием — while (Stat.Value.Len() < LongestName)
126       Обновляет Stat.Value операцией += с TEXT(" ")
130 Возвращает AddedStats[Name]
```

<a id="sym-1498258"></a>

## BuildPatchServices::FStatsCollectorImpl::LogStats

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 133 · function

```
bool BuildPatchServices::FStatsCollectorImpl::LogStats(float TimeBetweenLogs)
```

AST · строки 133–167

```
135 Объявляет — const uint64 Cycles = FStatsCollector::GetCycles();
136 Если (FStatsCollector::CyclesToSeconds(Cycles - LastLogged) >= TimeBetweenLogs)
138   Записывает в LastLogged значение Cycles
139   Объявляет — FScopeLock ScopeLock(&DataCS);
140   Вызывает GLog->Log(TEXT("/-------- FStatsCollector Log ---------------------"))
141   Перебор — for (const auto& Stat : AddedStats)
143     Объявляет — FAtomicValue* NameLookup = (FAtomicValue*)Stat.Value;
144     Выбор ветви — switch (AtomicFormatMap[NameLookup])
146       Ветка EStatFormat::Timer
147         Вызывает GLog->Logf(TEXT("| %s%s"), *AtomicNameMap[NameLookup], *FPlatformTime::PrettyTime(FStatsCollector::CyclesToSeconds(*Stat.Value)))
148         Выходит из ближайшего цикла или switch — break;
149       Ветка EStatFormat::DataSize
150         Вызывает GLog->Logf(TEXT("| %s%s, %s"), *AtomicNameMap[NameLookup], *FText::AsMemory(*Stat.Value, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(*Stat.Value, EMemoryUnitStandard::IEC).ToString())
151         Выходит из ближайшего цикла или switch — break;
152       Ветка EStatFormat::DataSpeed
153         Вызывает GLog->Logf(TEXT("| %s%s/s, %s/s"), *AtomicNameMap[NameLookup], *FText::AsMemory(*Stat.Value, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(*Stat.Value, EMemoryUnitStandard::IEC).ToString())
154         Выходит из ближайшего цикла или switch — break;
155       Ветка EStatFormat::Percentage
156         Вызывает GLog->Logf(TEXT("| %s%s"), *AtomicNameMap[NameLookup], *FText::AsPercent(GetAsPercentage(Stat.Value), &PercentageFormattingOptions).ToString())
157         Выходит из ближайшего цикла или switch — break;
158       Ветка default
159         Вызывает GLog->Logf(TEXT("| %s%lld"), *AtomicNameMap[NameLookup], *Stat.Value)
160         Выходит из ближайшего цикла или switch — break;
163   Вызывает GLog->Log(TEXT("\\--------------------------------------------------"))
164   Возвращает true
166 Возвращает false
```

<a id="sym-1498259"></a>

## BuildPatchServices::FStatsCollectorFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.cpp, строка 169 · function

```
FStatsCollector * BuildPatchServices::FStatsCollectorFactory::Create()
```

AST · строки 169–172

```
171 Возвращает new FStatsCollectorImpl()
```

<a id="sym-1498260"></a>

## BuildPatchServices::FStatsCollector::~FStatsCollector

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 28 · prototype

```
BuildPatchServices::FStatsCollector::~FStatsCollector()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1498261"></a>

## BuildPatchServices::FStatsCollector::CreateStat

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 29 · prototype

```
volatile FAtomicValue * BuildPatchServices::FStatsCollector::CreateStat(const FString & Name,EStatFormat Type,FAtomicValue InitialValue=0)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498262"></a>

## BuildPatchServices::FStatsCollector::LogStats

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 30 · prototype

```
bool BuildPatchServices::FStatsCollector::LogStats(float TimeBetweenLogs=0.0f)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498263"></a>

## BuildPatchServices::FStatsCollector::GetCycles

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 33 · prototype

```
uint64 BuildPatchServices::FStatsCollector::GetCycles()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498241)

<a id="sym-1498264"></a>

## BuildPatchServices::FStatsCollector::GetSeconds

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 34 · prototype

```
double BuildPatchServices::FStatsCollector::GetSeconds()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498242)

<a id="sym-1498265"></a>

## BuildPatchServices::FStatsCollector::CyclesToSeconds

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 35 · prototype

```
double BuildPatchServices::FStatsCollector::CyclesToSeconds(uint64 Cycles)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498243)

<a id="sym-1498266"></a>

## BuildPatchServices::FStatsCollector::SecondsToCycles

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 36 · prototype

```
uint64 BuildPatchServices::FStatsCollector::SecondsToCycles(double Seconds)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498244)

<a id="sym-1498267"></a>

## BuildPatchServices::FStatsCollector::AccumulateTimeBegin

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 37 · prototype

```
void BuildPatchServices::FStatsCollector::AccumulateTimeBegin(uint64 & TempValue)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498245)

<a id="sym-1498268"></a>

## BuildPatchServices::FStatsCollector::AccumulateTimeEnd

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 38 · prototype

```
void BuildPatchServices::FStatsCollector::AccumulateTimeEnd(volatile FAtomicValue * Stat,uint64 & TempValue)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498246)

<a id="sym-1498269"></a>

## BuildPatchServices::FStatsCollector::Accumulate

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 39 · prototype

```
void BuildPatchServices::FStatsCollector::Accumulate(volatile FAtomicValue * Stat,int64 Amount)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498247)

<a id="sym-1498270"></a>

## BuildPatchServices::FStatsCollector::Set

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 40 · prototype

```
void BuildPatchServices::FStatsCollector::Set(volatile FAtomicValue * Stat,int64 Value)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498248)

<a id="sym-1498271"></a>

## BuildPatchServices::FStatsCollector::SetAsPercentage

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 41 · prototype

```
void BuildPatchServices::FStatsCollector::SetAsPercentage(volatile FAtomicValue * Stat,double Value)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498249)

<a id="sym-1498272"></a>

## BuildPatchServices::FStatsCollector::GetAsPercentage

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 42 · prototype

```
double BuildPatchServices::FStatsCollector::GetAsPercentage(volatile FAtomicValue * Stat)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498250)

<a id="sym-1498273"></a>

## BuildPatchServices::FStatsCollectorFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 48 · prototype

```
FStatsCollector * BuildPatchServices::FStatsCollectorFactory::Create()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498259)

<a id="sym-1498274"></a>

## BuildPatchServices::FStatsScopedCounter::FStatsScopedCounter

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 54 · function

```
BuildPatchServices::FStatsScopedCounter::FStatsScopedCounter(volatile FStatsCollector::FAtomicValue * InStat)
```

AST · строки 54–58

```
55 Инициализирует — : Stat(InStat)
57 Вызывает FStatsCollector::Accumulate(Stat, 1)
```

<a id="sym-1498275"></a>

## BuildPatchServices::FStatsScopedCounter::~FStatsScopedCounter

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 59 · function

```
BuildPatchServices::FStatsScopedCounter::~FStatsScopedCounter()
```

Передаёт управление FStatsCollector::Accumulate с аргументами Stat, -1. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает FStatsCollector::Accumulate(Stat, -1)
```

<a id="sym-1498276"></a>

## BuildPatchServices::FStatsScopedTimer::FStatsScopedTimer

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 71 · function

```
BuildPatchServices::FStatsScopedTimer::FStatsScopedTimer(volatile FStatsCollector::FAtomicValue * InStat)
```

AST · строки 71–75

```
72 Инициализирует — : Stat(InStat)
74 Вызывает FStatsCollector::AccumulateTimeBegin(TempTime)
```

<a id="sym-1498277"></a>

## BuildPatchServices::FStatsScopedTimer::~FStatsScopedTimer

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 76 · function

```
BuildPatchServices::FStatsScopedTimer::~FStatsScopedTimer()
```

Передаёт управление FStatsCollector::AccumulateTimeEnd с аргументами Stat, TempTime. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает FStatsCollector::AccumulateTimeEnd(Stat, TempTime)
```

<a id="sym-1498278"></a>

## BuildPatchServices::FStatsParallelScopeTimer::FStatsParallelScopeTimer

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 89 · function

```
BuildPatchServices::FStatsParallelScopeTimer::FStatsParallelScopeTimer(volatile FStatsCollector::FAtomicValue * InStaticTempValue,volatile FStatsCollector::FAtomicValue * InTimerStat,volatile FStatsCollector::FAtomicValue * InCounterStat)
```

AST · строки 89–99

```
90 Инициализирует — : TempTime(InStaticTempValue) , TimerStat(InTimerStat) , CounterStat(InCounterStat)
94 Объявляет — FStatsCollector::FAtomicValue OldValue = FPlatformAtomics::InterlockedAdd(CounterStat, 1);
95 Если (OldValue == 0)
97   Вызывает FPlatformAtomics::InterlockedExchange(TempTime, FStatsCollector::FAtomicValue(FStatsCollector::GetCycles()))
```

<a id="sym-1498279"></a>

## BuildPatchServices::FStatsParallelScopeTimer::~FStatsParallelScopeTimer

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 100 · function

```
BuildPatchServices::FStatsParallelScopeTimer::~FStatsParallelScopeTimer()
```

AST · строки 100–108

```
102 Объявляет — FStatsCollector::FAtomicValue CurrTempTime = *TempTime;
103 Объявляет — FStatsCollector::FAtomicValue OldValue = FPlatformAtomics::InterlockedAdd(CounterStat, -1);
104 Если (OldValue == 1)
106   Вызывает FPlatformAtomics::InterlockedAdd(TimerStat, FStatsCollector::FAtomicValue(FStatsCollector::GetCycles() - CurrTempTime))
```

<a id="sym-1498280"></a>

## BuildPatchServices::FStatsParallelScopeTimer::GetCurrentTime

Source/Runtime/Online/BuildPatchServices/Private/Common/StatsCollector.h, строка 109 · function

```
FStatsCollector::FAtomicValue BuildPatchServices::FStatsParallelScopeTimer::GetCurrentTime() const
```

AST · строки 109–112

```
111 Возвращает (*TimerStat) + ((*CounterStat) > 0 ? FStatsCollector::FAtomicValue(FStatsCollector::GetCycles() - (*TempTime)) : 0)
```

<a id="sym-1498281"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataCompactifier,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1498282"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogDataCompactifier)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1498283"></a>

## BuildPatchServices::FReferencedFileData::operator ==

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 32 · function

```
bool BuildPatchServices::FReferencedFileData::operator ==(const FString & Rhs) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Rhs.

AST · строки 32–35

```
34 Возвращает Name == Rhs
```

<a id="sym-1498284"></a>

## BuildPatchServices::FReferencedFileData::operator ==

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 36 · function

```
bool BuildPatchServices::FReferencedFileData::operator ==(const FReferencedFileData & Rhs) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Rhs.Name.

AST · строки 36–39

```
38 Возвращает Name == Rhs.Name
```

<a id="sym-1498285"></a>

## BuildPatchServices::GetTypeHash

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 42 · function

```
uint32 BuildPatchServices::GetTypeHash(const FReferencedFileData & Data)
```

Возвращает результат GetTypeHash с аргументами Data.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает GetTypeHash(Data.Name)
```

<a id="sym-1498286"></a>

## BuildPatchServices::FManifestResult::FManifestResult

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 50 · prototype

```
BuildPatchServices::FManifestResult::FManifestResult()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1498287"></a>

## BuildPatchServices::FManifestResult::FManifestResult

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 52 · function

```
BuildPatchServices::FManifestResult::FManifestResult(bool bInSuccess,int64 InFileSize,TSet<FReferencedFileData> && InReferences)
```

AST · строки 52–56

```
53 Инициализирует — : bSuccess(bInSuccess) , FileSize(InFileSize) , References(MoveTemp(InReferences))
56 Пустое тело функции.
```

<a id="sym-1498288"></a>

## BuildPatchServices::FStatsTimeGuard::FStatsTimeGuard

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 67 · function

```
BuildPatchServices::FStatsTimeGuard::FStatsTimeGuard(FStatsCollector & StatsCollector,const TCHAR * Type)
```

AST · строки 67–70

```
69 Записывает в TotalTime значение StatsCollector.CreateStat(Type, EStatFormat::Timer)
```

<a id="sym-1498289"></a>

## BuildPatchServices::FStatsTimeGuard::~FStatsTimeGuard

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 72 · function

```
BuildPatchServices::FStatsTimeGuard::~FStatsTimeGuard()
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает Refresh()
```

<a id="sym-1498290"></a>

## BuildPatchServices::FStatsTimeGuard::Refresh

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 77 · function

```
FStatsTimeGuard & BuildPatchServices::FStatsTimeGuard::Refresh()
```

Границы Ctags · строки 77–81

```
79 Вызывает FStatsCollector::Set(TotalTime, FStatsCollector::GetCycles() - StartTime)
80 Возвращает *this
```

<a id="sym-1498291"></a>

## BuildPatchServices::FStatsTimeGuard::GetAsString

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 83 · function

```
FString BuildPatchServices::FStatsTimeGuard::GetAsString()
```

AST · строки 83–86

```
85 Возвращает FPlatformTime::PrettyTime(FStatsCollector::CyclesToSeconds(*TotalTime))
```

<a id="sym-1498292"></a>

## BuildPatchServices::FProcessingStats::FProcessingStats

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 96 · function

```
BuildPatchServices::FProcessingStats::FProcessingStats(FStatsCollector & StatsCollector,const TCHAR * Type)
```

AST · строки 96–100

```
98 Записывает в Num значение StatsCollector.CreateStat(FString::Printf(TEXT("Data Compactifier: %s Num"), Type), EStatFormat::Value)
99 Записывает в Bytes значение StatsCollector.CreateStat(FString::Printf(TEXT("Data Compactifier: %s Bytes"), Type), EStatFormat::DataSize)
```

<a id="sym-1498293"></a>

## BuildPatchServices::FProcessingStats::Accumulate

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 102 · function

```
void BuildPatchServices::FProcessingStats::Accumulate(uint64 ProcessedBytes)
```

Передаёт управление Accumulate с аргументами 1, ProcessedBytes. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает Accumulate(1, ProcessedBytes)
```

<a id="sym-1498294"></a>

## BuildPatchServices::FProcessingStats::Accumulate

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 107 · function

```
void BuildPatchServices::FProcessingStats::Accumulate(uint64 FilesNum,uint64 ProcessedBytes)
```

AST · строки 107–111

```
109 Вызывает FStatsCollector::Accumulate(Num, FilesNum)
110 Вызывает FStatsCollector::Accumulate(Bytes, ProcessedBytes)
```

<a id="sym-1498295"></a>

## BuildPatchServices::FProcessingStats::Accumulate

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 113 · function

```
void BuildPatchServices::FProcessingStats::Accumulate(const FProcessingStats & Stats)
```

Передаёт управление Accumulate с аргументами *Stats.Num, *Stats.Bytes. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает Accumulate(*Stats.Num, *Stats.Bytes)
```

<a id="sym-1498296"></a>

## BuildPatchServices::FDataFileResult::FDataFileResult

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 126 · prototype

```
BuildPatchServices::FDataFileResult::FDataFileResult()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1498297"></a>

## BuildPatchServices::FDataFileResult::FDataFileResult

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 128 · function

```
BuildPatchServices::FDataFileResult::FDataFileResult(bool bInIsOldEnough,bool bInIsRecognisedFileType,bool bInShouldDelete,int64 InFileSize)
```

AST · строки 128–133

```
129 Инициализирует — : bIsOldEnough(bInIsOldEnough) , bIsRecognisedFileType(bInIsRecognisedFileType) , bShouldDelete(bInShouldDelete) , FileSize(InFileSize)
133 Пустое тело функции.
```

<a id="sym-1498298"></a>

## BuildPatchServices::FPatchDataCompactifier::FPatchDataCompactifier

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 146 · prototype

```
BuildPatchServices::FPatchDataCompactifier::FPatchDataCompactifier(const FCompactifyConfiguration & InConfiguration)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498306)

<a id="sym-1498299"></a>

## BuildPatchServices::FPatchDataCompactifier::~FPatchDataCompactifier

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 147 · prototype

```
BuildPatchServices::FPatchDataCompactifier::~FPatchDataCompactifier()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498307)

<a id="sym-1498300"></a>

## BuildPatchServices::FPatchDataCompactifier::Run

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 150 · prototype

```
bool BuildPatchServices::FPatchDataCompactifier::Run()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498314)

Комментарий исходника

```
IPatchDataCompactifier interface begin.
```

<a id="sym-1498301"></a>

## BuildPatchServices::FPatchDataCompactifier::LogStats

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 154 · prototype

```
void BuildPatchServices::FPatchDataCompactifier::LogStats(float TimeBetweenLogs=0.f)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498308)

<a id="sym-1498302"></a>

## BuildPatchServices::FPatchDataCompactifier::FindAllFiles

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 155 · prototype

```
TArray<FString> BuildPatchServices::FPatchDataCompactifier::FindAllFiles()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498309)

<a id="sym-1498303"></a>

## BuildPatchServices::FPatchDataCompactifier::FindAllReferencedFiles

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 156 · prototype

```
bool BuildPatchServices::FPatchDataCompactifier::FindAllReferencedFiles(float StatsLoggerTimeSeconds,int32 FirstNonManifest,const TArray<FString> & AllFiles,FProcessingStats & ProcessedFilesStat,TSet<FReferencedFileData> & ReferencedFileSet)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498310)

<a id="sym-1498304"></a>

## BuildPatchServices::FPatchDataCompactifier::DeleteFile

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 157 · prototype

```
void BuildPatchServices::FPatchDataCompactifier::DeleteFile(const FString & FilePath) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498318)

<a id="sym-1498305"></a>

## BuildPatchServices::FPatchDataCompactifier::IsPatchData

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 158 · prototype

```
bool BuildPatchServices::FPatchDataCompactifier::IsPatchData(const FString & FilePath) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498319)

<a id="sym-1498306"></a>

## BuildPatchServices::FPatchDataCompactifier::FPatchDataCompactifier

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 169 · function

```
BuildPatchServices::FPatchDataCompactifier::FPatchDataCompactifier(const FCompactifyConfiguration & InConfiguration)
```

AST · строки 169–173

```
170 Инициализирует — : Configuration(InConfiguration) , FileSystem(FFileSystemFactory::Create())
172 Пустое тело функции.
```

<a id="sym-1498307"></a>

## BuildPatchServices::FPatchDataCompactifier::~FPatchDataCompactifier

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 175 · function

```
BuildPatchServices::FPatchDataCompactifier::~FPatchDataCompactifier()
```

AST · строки 175–177

```
176 Пустое тело функции.
```

<a id="sym-1498308"></a>

## BuildPatchServices::FPatchDataCompactifier::LogStats

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 179 · function

```
void BuildPatchServices::FPatchDataCompactifier::LogStats(float TimeBetweenLogs)
```

AST · строки 179–186

```
181 Вызывает FStatsCollector::Set(StatTotalTime, FStatsCollector::GetCycles() - StartCompactifierTime)
182 Если (StatsCollector->LogStats(TimeBetweenLogs))
184   Вызывает GLog->Flush()
```

<a id="sym-1498309"></a>

## BuildPatchServices::FPatchDataCompactifier::FindAllFiles

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 188 · function

```
TArray<FString> BuildPatchServices::FPatchDataCompactifier::FindAllFiles()
```

AST · строки 188–195

```
190 Объявляет — FStatsTimeGuard FindFilesTotalTimeStat(*StatsCollector, TEXT("Data Compactifier: Find All Files Time"));
191 Объявляет — TArray<FString> AllFiles;
192 Вызывает FileSystem->ParallelFindFilesRecursively(AllFiles, *Configuration.CloudDirectory, nullptr, EAsyncExecution::Thread)
193 Вызывает UE_LOGF(LogDataCompactifier, Log, "Found %d files in %ls", AllFiles.Num(), *FindFilesTotalTimeStat.Refresh().GetAsString())
194 Возвращает AllFiles
```

<a id="sym-1498310"></a>

## BuildPatchServices::FPatchDataCompactifier::FindAllReferencedFiles

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 197 · function

```
bool BuildPatchServices::FPatchDataCompactifier::FindAllReferencedFiles(float StatsLoggerTimeSeconds,int32 FirstNonManifest,const TArray<FString> & AllFiles,FProcessingStats & ProcessedFilesStat,TSet<FReferencedFileData> & ReferencedFileSet)
```

AST · строки 197–289

```
200 Объявляет — FProcessingStats ManifestFilesStat(*StatsCollector, TEXT("Manifest Files"));
201 Объявляет — FProcessingStats ReferencedFilesStat(*StatsCollector, TEXT("Referenced Files"));
203 Объявляет — FStatsTimeGuard FindAllReferencedFilesTimeStat(*StatsCollector, TEXT("Data Compactifier: Handle Manifests Time"));
205 Объявляет — bool bSuccess = true;
206 Объявляет — FTaskScheduler<FManifestResult, MaxManifestHandlingThreads> ManifestTasks;
207 Цикл — for (int32 FileIdx = 0; FileIdx < FirstNonManifest; ++FileIdx)
209   Объявляет — const FString& Filename = AllFiles[FileIdx];
210   Объявляет — auto TaskFunc = [&]() { bool bEnumerateSuccess = true; TSet<FReferencedFileData> ManifestReferences; FFileStatData FileStatData = FileSystem->GetStatData(*Filename); const bool bGotFileSize = FileStatData.FileSize >= 0; const bool bFileStillExists = FileStatData.bIsValid; if (bGotFileSize) { BuildPatchServices::FPatchDataEnumerationConfiguration EnumerationConfig; EnumerationConfig.InputFile = Filename; EnumerationConfig.bIncludeSizes = true; TUniquePtr<IPatchDataEnumeration> PatchDataEnumeration(FPatchDataEnumerationFactory::Create(EnumerationConfig)); TArray<FString> ManifestReferencesArray; bEnumerateSuccess = PatchDataEnumeration->Run(ManifestReferencesArray); if (bEnumerateSuccess) { ManifestReferences.Reserve(ManifestReferencesArray.Num()); for (FString& Elem : ManifestReferencesArray) { FReferencedFileData FileData; int32 BytesPos = Elem.Find("\t"); if (BytesPos > 0) { FileData.Size = FCString::Atoi(*Elem + BytesPos + 1); // skip \t Elem.LeftInline(BytesPos); } else { UE_LOGF(LogDataCompactifier, Warning, "Could not find a size position of %ls. Assuming 0 bytes.", *Elem); } FileData.Name = Configuration.CloudDirectory / Elem; ManifestReferences.Add(MoveTemp(FileData)); } } } else if (bFileStillExists) { UE_LOGF(LogDataCompactifier, Warning, "Could not determine size of %ls. Assuming 0 bytes.", *Filename); FileStatData.FileSize = 0; } else { UE_LOGF(LogDataCompactifier, Log, "File removed since enumeration %ls. Using 0 bytes.", *Filename); FileStatData.FileSize = 0; } return FManifestResult(bEnumerateSuccess, FileStatData.FileSize, MoveTemp(ManifestReferences)); };
258   Объявляет — auto CompleteFunc = [&](FManifestResult Result) { ManifestFilesStat.Accumulate(Result.FileSize); if (!Result.bSuccess) { bSuccess = false; UE_LOGF(LogDataCompactifier, Error, "Failed to extract references from %ls.", *Filename); } else { const int32 NumReferences = Result.References.Num(); ReferencedFileSet.Append(MoveTemp(Result.References)); UE_LOGF(LogDataCompactifier, Display, "Extracted %d references from %ls. Unioning with existing files, new count of %d.", NumReferences, *Filename, ReferencedFileSet.Num()); } };
274   Вызывает ManifestTasks.ScheduleTask(MoveTemp(TaskFunc), MoveTemp(CompleteFunc))
275   Вызывает FindAllReferencedFilesTimeStat.Refresh()
276   Вызывает LogStats(StatsLoggerTimeSeconds)
278 Вызывает ManifestTasks.WaitAll()
280 Объявляет — uint64 FilesSize = Algo::Accumulate(ReferencedFileSet, uint64(0), [](uint64 Result, const FReferencedFileData& FileData) { return Result + FileData.Size; });
281 Вызывает ReferencedFilesStat.Accumulate(ReferencedFileSet.Num(), FilesSize)
282 Вызывает ProcessedFilesStat.Accumulate(ReferencedFilesStat)
283 Вызывает FStatsCollector::SetAsPercentage(AllFilesProgress, (double)FirstNonManifest / (double)AllFiles.Num())
285 Вызывает LogStats()
286 Вызывает UE_LOGF(LogDataCompactifier, Display, "Manifests handling completed in %ls. Found %u references in manifests.", *FindAllReferencedFilesTimeStat.Refresh().GetAsString(), ReferencedFileSet.Num())
288 Возвращает bSuccess
```

<a id="sym-1498311"></a>

## BuildPatchServices::FPatchDataCompactifier::FindAllReferencedFiles::__anon3ca0d5580102

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 211 · function

```
BuildPatchServices::FPatchDataCompactifier::FindAllReferencedFiles::__anon3ca0d5580102()
```

Лямбда AST · строки 211–257

```
210 Захват лямбды — [&]
212 Объявляет — bool bEnumerateSuccess = true;
213 Объявляет — TSet<FReferencedFileData> ManifestReferences;
214 Объявляет — FFileStatData FileStatData = FileSystem->GetStatData(*Filename);
215 Объявляет — const bool bGotFileSize = FileStatData.FileSize >= 0;
216 Объявляет — const bool bFileStillExists = FileStatData.bIsValid;
217 Если (bGotFileSize)
219   Объявляет — BuildPatchServices::FPatchDataEnumerationConfiguration EnumerationConfig;
220   Записывает в EnumerationConfig.InputFile значение Filename
221   Записывает в EnumerationConfig.bIncludeSizes значение true
222   Объявляет — TUniquePtr<IPatchDataEnumeration> PatchDataEnumeration(FPatchDataEnumerationFactory::Create(EnumerationConfig));
223   Объявляет — TArray<FString> ManifestReferencesArray;
224   Записывает в bEnumerateSuccess значение PatchDataEnumeration->Run(ManifestReferencesArray)
225   Если (bEnumerateSuccess)
227     Вызывает ManifestReferences.Reserve(ManifestReferencesArray.Num())
228     Перебор — for (FString& Elem : ManifestReferencesArray)
230       Объявляет — FReferencedFileData FileData;
231       Объявляет — int32 BytesPos = Elem.Find("\t");
232       Если (BytesPos > 0)
234         Записывает в FileData.Size значение FCString::Atoi(*Elem + BytesPos + 1)
235         Вызывает Elem.LeftInline(BytesPos)
237       Иначе
239         Вызывает UE_LOGF(LogDataCompactifier, Warning, "Could not find a size position of %ls. Assuming 0 bytes.", *Elem)
241       Записывает в FileData.Name значение Configuration.CloudDirectory / Elem
242       Вызывает ManifestReferences.Add(MoveTemp(FileData))
246 Иначе
246   Если (bFileStillExists)
248     Вызывает UE_LOGF(LogDataCompactifier, Warning, "Could not determine size of %ls. Assuming 0 bytes.", *Filename)
249     Записывает в FileStatData.FileSize значение 0
251   Иначе
253     Вызывает UE_LOGF(LogDataCompactifier, Log, "File removed since enumeration %ls. Using 0 bytes.", *Filename)
254     Записывает в FileStatData.FileSize значение 0
256 Возвращает FManifestResult(bEnumerateSuccess, FileStatData.FileSize, MoveTemp(ManifestReferences))
```

<a id="sym-1498312"></a>

## BuildPatchServices::FPatchDataCompactifier::FindAllReferencedFiles::__anon3ca0d5580202

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 259 · function

```
BuildPatchServices::FPatchDataCompactifier::FindAllReferencedFiles::__anon3ca0d5580202(FManifestResult Result)
```

Лямбда AST · строки 259–272

```
258 Захват лямбды — [&]
260 Вызывает ManifestFilesStat.Accumulate(Result.FileSize)
261 Если (!Result.bSuccess)
263   Записывает в bSuccess значение false
264   Вызывает UE_LOGF(LogDataCompactifier, Error, "Failed to extract references from %ls.", *Filename)
266 Иначе
268   Объявляет — const int32 NumReferences = Result.References.Num();
269   Вызывает ReferencedFileSet.Append(MoveTemp(Result.References))
270   Вызывает UE_LOGF(LogDataCompactifier, Display, "Extracted %d references from %ls. Unioning with existing files, new count of %d.", NumReferences, *Filename, ReferencedFileSet.Num())
```

<a id="sym-1498313"></a>

## BuildPatchServices::FPatchDataCompactifier::FindAllReferencedFiles::__anon3ca0d5580302

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 280 · function

```
BuildPatchServices::FPatchDataCompactifier::FindAllReferencedFiles::__anon3ca0d5580302(uint64 Result, const FReferencedFileData& FileData)
```

Лямбда AST · строки 280–280

```
280 Захват лямбды — []
280 Возвращает Result + FileData.Size
```

<a id="sym-1498314"></a>

## BuildPatchServices::FPatchDataCompactifier::Run

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 291 · function

```
bool BuildPatchServices::FPatchDataCompactifier::Run()
```

AST · строки 291–424

```
293 Записывает в StartCompactifierTime значение FStatsCollector::GetCycles()
294 Объявляет — bool bSuccess = true;
297 Объявляет — TUniquePtr<FArchive> DeletedChunkOutput;
298 Если (!Configuration.DeletedChunkLogFile.IsEmpty())
300   Записывает в DeletedChunkOutput значение FileSystem->CreateFileWriter(*Configuration.DeletedChunkLogFile)
301   Если (!DeletedChunkOutput.IsValid())
303     Вызывает UE_LOGF(LogDataCompactifier, Error, "Could not open output file for writing %ls.", *Configuration.DeletedChunkLogFile)
304     Записывает в bSuccess значение false
308 Если (bSuccess)
311   Объявляет — FDateTime Cutoff = FDateTime::UtcNow() - FTimespan::FromDays(Configuration.DataAgeThreshold);
314   Объявляет — TArray<FString> AllFiles = FindAllFiles();
315   Если (AllFiles.Num() == 0)
317     Вызывает UE_LOGF(LogDataCompactifier, Log, "Could not find any file in the cloud directory %ls.", *Configuration.CloudDirectory)
318     Возвращает true
321   Объявляет — volatile FStatsCollector::FAtomicValue* AllFilesNum = StatsCollector->CreateStat(TEXT("Data Compactifier: All Files Num"), EStatFormat::Value);
322   Вызывает FStatsCollector::Accumulate(AllFilesNum, AllFiles.Num())
323   Вызывает FStatsCollector::SetAsPercentage(AllFilesProgress, 0)
326   Объявляет — int32 FirstNonManifest = Algo::Partition(AllFiles.GetData(), AllFiles.Num(), [&](const FString& Elem) { return Elem.EndsWith(TEXT(".manifest"), ESearchCase::IgnoreCase); });
329   Если (FirstNonManifest == 0)
331     Вызывает UE_LOGF(LogDataCompactifier, Log, "Could not find any manifest files. Proceeding to delete all mature data.")
334   Объявляет — float StatsLoggerTimeSeconds = 60.0f;
335   Вызывает GConfig->GetFloat(TEXT("BuildPatchServices"), TEXT("StatsLoggerTimeSeconds"), StatsLoggerTimeSeconds, GEngineIni)
338   Объявляет — FProcessingStats ProcessedFilesStat(*StatsCollector, TEXT("Processed Files"));
339   Объявляет — TSet<FReferencedFileData> ReferencedFileSet;
340   Записывает в bSuccess значение FindAllReferencedFiles(StatsLoggerTimeSeconds, FirstNonManifest, AllFiles, ProcessedFilesStat, ReferencedFileSet)
341   Если (bSuccess)
343     Объявляет — FProcessingStats UnreferencedFilesStat(*StatsCollector, TEXT("Unreferenced Files"));
344     Объявляет — FProcessingStats SkippedFilesStat(*StatsCollector, TEXT("Skipped Files"));
345     Объявляет — FProcessingStats NonPatchFilesStat(*StatsCollector, TEXT("Unknown Files"));
346     Объявляет — FProcessingStats DeletedFilesStat(*StatsCollector, TEXT("Deleted Files"));
348     Объявляет — FStatsTimeGuard HandleAllCloudFilesTimeStat(*StatsCollector, TEXT("Data Compactifier: Handle Cloud Files Time"));
351     Объявляет — FTaskScheduler<FDataFileResult, MaxFileHandlingThreads> DataFileTasks;
352     Вызывает UE_LOGF(LogDataCompactifier, Log, "Using %d queue depth for file handling operations.", MaxFileHandlingThreads)
353     Цикл — for (int32 FileIdx = FirstNonManifest; FileIdx < AllFiles.Num(); ++FileIdx)
355       Объявляет — const FString& Filename = AllFiles[FileIdx];
356       Если (ReferencedFileSet.ContainsByHash(GetTypeHash(Filename), Filename))
358         Переходит к следующей итерации — continue;
360       Объявляет — auto TaskFunc = [&]() { FFileStatData FileStatData = FileSystem->GetStatData(*Filename); const bool bGotFileSize = FileStatData.FileSize >= 0; const bool bFileStillExists = FileStatData.bIsValid; if (bGotFileSize) { bool bIsOldEnough = FileStatData.ModificationTime < Cutoff; bool bIsRecognisedFileType = IsPatchData(Filename); bool bShouldDelete = bIsOldEnough && bIsRecognisedFileType; if (bShouldDelete) { DeleteFile(Filename); } return FDataFileResult(bIsOldEnough, bIsRecognisedFileType, bShouldDelete, FileStatData.FileSize); } else if (bFileStillExists) { UE_LOGF(LogDataCompactifier, Warning, "Could not determine size of %ls. Assuming 0 bytes.", *Filename); } else { UE_LOGF(LogDataCompactifier, Log, "File removed since enumeration %ls. Using 0 bytes.", *Filename); } return FDataFileResult(); };
386       Объявляет — auto CompleteFunc = [&](FDataFileResult Result) { ProcessedFilesStat.Accumulate(Result.FileSize); UnreferencedFilesStat.Accumulate(Result.FileSize); if (!Result.bIsOldEnough) { SkippedFilesStat.Accumulate(Result.FileSize); } else if (!Result.bIsRecognisedFileType) { NonPatchFilesStat.Accumulate(Result.FileSize); } else if (Result.bShouldDelete) { DeletedFilesStat.Accumulate(Result.FileSize); if (DeletedChunkOutput.IsValid()) { FString OutputLine = Filename + TEXT("\r\n"); FTCHARToUTF8 UTF8String(*OutputLine); DeletedChunkOutput->Serialize((UTF8CHAR*)UTF8String.Get(), UTF8String.Length() * sizeof(UTF8CHAR)); } UE_LOGF(LogDataCompactifier, Log, "Deprecated data %ls%ls.", *Filename, Configuration.bRunPreview ? TEXT("") : TEXT(" deleted")); } };
411       Вызывает DataFileTasks.ScheduleTask(MoveTemp(TaskFunc), MoveTemp(CompleteFunc))
412       Вызывает HandleAllCloudFilesTimeStat.Refresh()
413       Вызывает FStatsCollector::SetAsPercentage(AllFilesProgress, (double)FileIdx / (double)AllFiles.Num())
414       Вызывает LogStats(StatsLoggerTimeSeconds)
416     Вызывает DataFileTasks.WaitAll()
417     Вызывает FStatsCollector::SetAsPercentage(AllFilesProgress, 1)
418     Вызывает UE_LOGF(LogDataCompactifier, Display, "Cloud files handling completed in %ls.", *HandleAllCloudFilesTimeStat.Refresh().GetAsString())
419     Вызывает LogStats()
423 Возвращает bSuccess
```

<a id="sym-1498315"></a>

## BuildPatchServices::FPatchDataCompactifier::Run::__anon3ca0d5580402

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 326 · function

```
BuildPatchServices::FPatchDataCompactifier::Run::__anon3ca0d5580402(const FString& Elem)
```

Лямбда AST · строки 326–326

```
326 Захват лямбды — [&]
326 Возвращает Elem.EndsWith(TEXT(".manifest"), ESearchCase::IgnoreCase)
```

<a id="sym-1498316"></a>

## BuildPatchServices::FPatchDataCompactifier::Run::__anon3ca0d5580502

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 361 · function

```
BuildPatchServices::FPatchDataCompactifier::Run::__anon3ca0d5580502()
```

Лямбда AST · строки 361–385

```
360 Захват лямбды — [&]
362 Объявляет — FFileStatData FileStatData = FileSystem->GetStatData(*Filename);
363 Объявляет — const bool bGotFileSize = FileStatData.FileSize >= 0;
364 Объявляет — const bool bFileStillExists = FileStatData.bIsValid;
365 Если (bGotFileSize)
367   Объявляет — bool bIsOldEnough = FileStatData.ModificationTime < Cutoff;
368   Объявляет — bool bIsRecognisedFileType = IsPatchData(Filename);
369   Объявляет — bool bShouldDelete = bIsOldEnough && bIsRecognisedFileType;
370   Если (bShouldDelete)
372     Вызывает DeleteFile(Filename)
374   Возвращает FDataFileResult(bIsOldEnough, bIsRecognisedFileType, bShouldDelete, FileStatData.FileSize)
376 Иначе
376   Если (bFileStillExists)
378     Вызывает UE_LOGF(LogDataCompactifier, Warning, "Could not determine size of %ls. Assuming 0 bytes.", *Filename)
380   Иначе
382     Вызывает UE_LOGF(LogDataCompactifier, Log, "File removed since enumeration %ls. Using 0 bytes.", *Filename)
384 Возвращает FDataFileResult()
```

<a id="sym-1498317"></a>

## BuildPatchServices::FPatchDataCompactifier::Run::__anon3ca0d5580602

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 387 · function

```
BuildPatchServices::FPatchDataCompactifier::Run::__anon3ca0d5580602(FDataFileResult Result)
```

Лямбда AST · строки 387–409

```
386 Захват лямбды — [&]
388 Вызывает ProcessedFilesStat.Accumulate(Result.FileSize)
389 Вызывает UnreferencedFilesStat.Accumulate(Result.FileSize)
390 Если (!Result.bIsOldEnough)
392   Вызывает SkippedFilesStat.Accumulate(Result.FileSize)
394 Иначе
394   Если (!Result.bIsRecognisedFileType)
396     Вызывает NonPatchFilesStat.Accumulate(Result.FileSize)
398   Иначе
398     Если (Result.bShouldDelete)
400       Вызывает DeletedFilesStat.Accumulate(Result.FileSize)
401       Если (DeletedChunkOutput.IsValid())
403         Объявляет — FString OutputLine = Filename + TEXT("\r\n");
404         Объявляет — FTCHARToUTF8 UTF8String(*OutputLine);
405         Вызывает DeletedChunkOutput->Serialize((UTF8CHAR*)UTF8String.Get(), UTF8String.Length() * sizeof(UTF8CHAR))
407       Вызывает UE_LOGF(LogDataCompactifier, Log, "Deprecated data %ls%ls.", *Filename, Configuration.bRunPreview ? TEXT("") : TEXT(" deleted"))
```

<a id="sym-1498318"></a>

## BuildPatchServices::FPatchDataCompactifier::DeleteFile

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 426 · function

```
void BuildPatchServices::FPatchDataCompactifier::DeleteFile(const FString & FilePath) const
```

AST · строки 426–432

```
428 Если (!Configuration.bRunPreview)
430   Вызывает FileSystem->DeleteFile(*FilePath)
```

<a id="sym-1498319"></a>

## BuildPatchServices::FPatchDataCompactifier::IsPatchData

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 434 · function

```
bool BuildPatchServices::FPatchDataCompactifier::IsPatchData(const FString & FilePath) const
```

AST · строки 434–440

```
436 Объявляет — static const TCHAR* ChunkFile = TEXT(".chunk");
437 Объявляет — static const TCHAR* DeltaFile = TEXT(".delta");
438 Объявляет — static const TCHAR* LegacyFile = TEXT(".file");
439 Возвращает FilePath.EndsWith(ChunkFile) || FilePath.EndsWith(DeltaFile) || FilePath.EndsWith(LegacyFile)
```

<a id="sym-1498320"></a>

## BuildPatchServices::FPatchDataCompactifierFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.cpp, строка 442 · function

```
IPatchDataCompactifier * BuildPatchServices::FPatchDataCompactifierFactory::Create(const FCompactifyConfiguration & Configuration)
```

AST · строки 442–445

```
444 Возвращает new FPatchDataCompactifier(Configuration)
```

<a id="sym-1498321"></a>

## BuildPatchServices::IPatchDataCompactifier::~IPatchDataCompactifier

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.h, строка 13 · prototype

```
BuildPatchServices::IPatchDataCompactifier::~IPatchDataCompactifier()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1498322"></a>

## BuildPatchServices::IPatchDataCompactifier::Run

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.h, строка 14 · prototype

```
bool BuildPatchServices::IPatchDataCompactifier::Run()
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498323"></a>

## BuildPatchServices::FPatchDataCompactifierFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Compactify/PatchDataCompactifier.h, строка 20 · prototype

```
IPatchDataCompactifier * BuildPatchServices::FPatchDataCompactifierFactory::Create(const FCompactifyConfiguration & Configuration)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498320)

<a id="sym-1498324"></a>

## BuildPatchServices::AsyncHelpers::MakePromiseKeeper

Source/Runtime/Online/BuildPatchServices/Private/Core/AsyncHelpers.h, строка 18 · function

```
TFunction<void ()> BuildPatchServices::AsyncHelpers::MakePromiseKeeper(const TSharedRef<TPromise<ResultType>,ESPMode::ThreadSafe> & Promise,const TFunction<ResultType (Args...)> & Function,Args...FuncArgs)
```

AST · строки 18–24

```
20 Возвращает [Promise, Function, FuncArgs...]() { Promise->SetValue(Function(FuncArgs...)); }
```

<a id="sym-1498325"></a>

## BuildPatchServices::AsyncHelpers::MakePromiseKeeper::__anon003a68680102

Source/Runtime/Online/BuildPatchServices/Private/Core/AsyncHelpers.h, строка 21 · function

```
BuildPatchServices::AsyncHelpers::MakePromiseKeeper::__anon003a68680102()
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — [Promise, Function, FuncArgs...]
22 Вызывает Promise->SetValue(Function(FuncArgs...))
```

<a id="sym-1498326"></a>

## BuildPatchServices::AsyncHelpers::MakePromiseKeeper

Source/Runtime/Online/BuildPatchServices/Private/Core/AsyncHelpers.h, строка 27 · function

```
TFunction<void ()> BuildPatchServices::AsyncHelpers::MakePromiseKeeper(const TSharedRef<TPromise<void>,ESPMode::ThreadSafe> & Promise,const TFunction<void (Args...)> & Function,Args...FuncArgs)
```

AST · строки 27–34

```
29 Возвращает [Promise, Function, FuncArgs...]() { Function(FuncArgs...); Promise->SetValue(); }
```

<a id="sym-1498327"></a>

## BuildPatchServices::AsyncHelpers::MakePromiseKeeper::__anon003a68680202

Source/Runtime/Online/BuildPatchServices/Private/Core/AsyncHelpers.h, строка 30 · function

```
BuildPatchServices::AsyncHelpers::MakePromiseKeeper::__anon003a68680202()
```

Лямбда AST · строки 30–33

```
29 Захват лямбды — [Promise, Function, FuncArgs...]
31 Вызывает Function(FuncArgs...)
32 Вызывает Promise->SetValue()
```

<a id="sym-1498328"></a>

## BuildPatchServices::AsyncHelpers::ExecuteOnGameThread

Source/Runtime/Online/BuildPatchServices/Private/Core/AsyncHelpers.h, строка 37 · function

```
TFuture<ResultType> BuildPatchServices::AsyncHelpers::ExecuteOnGameThread(const TFunction<ResultType (Args...)> & Function,Args...FuncArgs)
```

AST · строки 37–50

```
39 Объявляет — TSharedRef<TPromise<ResultType>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<ResultType>());
40 Объявляет — TFunction<void()> PromiseKeeper = MakePromiseKeeper(Promise, Function, FuncArgs...);
41 Если (!IsInGameThread())
43   Вызывает AsyncTask(ENamedThreads::GameThread, MoveTemp(PromiseKeeper))
45 Иначе
47   Вызывает PromiseKeeper()
49 Возвращает Promise->GetFuture()
```

<a id="sym-1498329"></a>

## BuildPatchServices::AsyncHelpers::ExecuteOnGameThread

Source/Runtime/Online/BuildPatchServices/Private/Core/AsyncHelpers.h, строка 53 · function

```
TFuture<ResultType> BuildPatchServices::AsyncHelpers::ExecuteOnGameThread(const TFunction<ResultType ()> & Function)
```

AST · строки 53–66

```
55 Объявляет — TSharedRef<TPromise<ResultType>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<ResultType>());
56 Объявляет — TFunction<void()> PromiseKeeper = MakePromiseKeeper(Promise, Function);
57 Если (!IsInGameThread())
59   Вызывает AsyncTask(ENamedThreads::GameThread, MoveTemp(PromiseKeeper))
61 Иначе
63   Вызывает PromiseKeeper()
65 Возвращает Promise->GetFuture()
```

<a id="sym-1498330"></a>

## BuildPatchServices::AsyncHelpers::ExecuteOnCustomThread

Source/Runtime/Online/BuildPatchServices/Private/Core/AsyncHelpers.h, строка 69 · function

```
TFuture<ResultType> BuildPatchServices::AsyncHelpers::ExecuteOnCustomThread(const TFunction<ResultType ()> & Function,TQueue<TFunction<void ()>,EQueueMode::Spsc> & CustomThreadQueue)
```

AST · строки 69–82

```
71 Объявляет — TSharedRef<TPromise<ResultType>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<ResultType>());
72 Объявляет — TFunction<void()> PromiseKeeper = MakePromiseKeeper(Promise, Function);
73 Если (!IsInGameThread())
75   Вызывает CustomThreadQueue.Enqueue(MoveTemp(PromiseKeeper))
77 Иначе
79   Вызывает PromiseKeeper()
81 Возвращает Promise->GetFuture()
```

<a id="sym-1498331"></a>

## BuildPatchServices::AsyncHelpers::LockFreePeak

Source/Runtime/Online/BuildPatchServices/Private/Core/AsyncHelpers.h, строка 97 · function

```
void BuildPatchServices::AsyncHelpers::LockFreePeak(volatile IntegerType * PeakValue,IntegerType NewSample)
```

AST · строки 97–108

```
99 Объявляет — IntegerType CurrentPeak;
100 Тело цикла — do
103   Записывает в CurrentPeak значение *PeakValue
100 Условие продолжения — (CurrentPeak < NewSample && FPlatformAtomics::InterlockedCompareExchange(PeakValue, NewSample, CurrentPeak) != CurrentPeak)
```

<a id="sym-1498332"></a>

## BuildPatchServices::FTaskScheduler::FTaskScheduler

Source/Runtime/Online/BuildPatchServices/Private/Core/AsyncHelpers.h, строка 134 · prototype

```
BuildPatchServices::FTaskScheduler::FTaskScheduler()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1498333"></a>

## BuildPatchServices::FTaskScheduler::FTaskScheduler

Source/Runtime/Online/BuildPatchServices/Private/Core/AsyncHelpers.h, строка 139 · function

```
BuildPatchServices::FTaskScheduler::FTaskScheduler(int32 InRuntimeLimitation)
```

AST · строки 139–142

```
139 Инициализирует — : FTaskScheduler(EAsyncExecution::ThreadPool, InRuntimeLimitation)
141 Пустое тело функции.
```

<a id="sym-1498334"></a>

## BuildPatchServices::FTaskScheduler::FTaskScheduler

Source/Runtime/Online/BuildPatchServices/Private/Core/AsyncHelpers.h, строка 148 · function

```
BuildPatchServices::FTaskScheduler::FTaskScheduler(EAsyncExecution InExecutionType,int32 InRuntimeLimitation=CompileTimeMaxTasks)
```

AST · строки 148–152

```
149 Инициализирует — : ExecutionType(InExecutionType) , MaxScheduledTasks(FMath::Clamp(InRuntimeLimitation, 1, CompileTimeMaxTasks))
151 Пустое тело функции.
```

<a id="sym-1498335"></a>

## BuildPatchServices::FTaskScheduler::ScheduleTask

Source/Runtime/Online/BuildPatchServices/Private/Core/AsyncHelpers.h, строка 161 · function

```
void BuildPatchServices::FTaskScheduler::ScheduleTask(TFunction<TResultType ()> && Task,FOnCompleteCb && OnComplete=nullptr)
```

AST · строки 161–189

```
163 Если (TaskFutures.Num() < MaxScheduledTasks)
166   Вызывает TaskFutures.Add(Async(ExecutionType, MoveTemp(Task)))
167   Вызывает TaskCompleteFuncs.Add(MoveTemp(OnComplete))
169 Иначе
172   Объявляет — int32 NewTaskIndex = SlotSearchCount;
173   Цикл — for (int32 i = 0; i < TaskFutures.Num(); i++)
175     Объявляет — const int32 TaskIdx = (SlotSearchCount + i) % TaskFutures.Num();
176     Если (TaskFutures[TaskIdx].IsReady())
178       Записывает в NewTaskIndex значение TaskIdx
179       Выходит из ближайшего цикла или switch — break;
182   Записывает в SlotSearchCount значение (SlotSearchCount + 1) % TaskFutures.Num()
184   Вызывает CompleteTask(*this, NewTaskIndex)
186   Записывает в TaskFutures[NewTaskIndex] значение Async(ExecutionType, MoveTemp(Task))
187   Записывает в TaskCompleteFuncs[NewTaskIndex] значение MoveTemp(OnComplete)
```

<a id="sym-1498336"></a>

## BuildPatchServices::FTaskScheduler::WaitAll

Source/Runtime/Online/BuildPatchServices/Private/Core/AsyncHelpers.h, строка 194 · function

```
void BuildPatchServices::FTaskScheduler::WaitAll()
```

AST · строки 194–202

```
196 Цикл — for (int32 i = 0; i < TaskFutures.Num(); i++)
198   Вызывает CompleteTask(*this, i)
200 Вызывает TaskFutures.Empty()
201 Вызывает TaskCompleteFuncs.Empty()
```

<a id="sym-1498337"></a>

## BuildPatchServices::FTaskScheduler::CompleteTask

Source/Runtime/Online/BuildPatchServices/Private/Core/AsyncHelpers.h, строка 207 · function

```
void BuildPatchServices::FTaskScheduler::CompleteTask(FTaskScheduler<TTaskResultType,Tasks> & Scheduler,int32 Idx)
```

AST · строки 207–214

```
209 Объявляет — TTaskResultType Result = Scheduler.TaskFutures[Idx].Get();
210 Если (Scheduler.TaskCompleteFuncs[Idx])
212   Вызывает Scheduler.TaskCompleteFuncs[Idx](MoveTemp(Result))
```

<a id="sym-1498338"></a>

## BuildPatchServices::FTaskScheduler::CompleteTask

Source/Runtime/Online/BuildPatchServices/Private/Core/AsyncHelpers.h, строка 217 · function

```
void BuildPatchServices::FTaskScheduler::CompleteTask(FTaskScheduler<void,Tasks> & Scheduler,int32 Idx)
```

AST · строки 217–224

```
219 Вызывает Scheduler.TaskFutures[Idx].Wait()
220 Если (Scheduler.TaskCompleteFuncs[Idx])
222   Вызывает Scheduler.TaskCompleteFuncs[Idx]()
```

<a id="sym-1498339"></a>

## BuildPatchServices::CreateTaskSchedulerLimitedByCoresNumber

Source/Runtime/Online/BuildPatchServices/Private/Core/AsyncHelpers.h, строка 241 · function

```
FTaskCoresScheduler<ResultType> BuildPatchServices::CreateTaskSchedulerLimitedByCoresNumber(EAsyncExecution ExecutionType=EAsyncExecution::ThreadPool)
```

AST · строки 241–245

```
243 Объявляет — static const int32 NumberOfCores = FPlatformMisc::NumberOfCoresIncludingHyperthreads();
244 Возвращает FTaskScheduler<ResultType, MaxThreads>(ExecutionType, NumberOfCores - 1)
```

<a id="sym-1498340"></a>

## BuildPatchServices::TBlockData::GetDataCount

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockData.h, строка 25 · function

```
int32 BuildPatchServices::TBlockData::GetDataCount() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает Data.Num()
```

<a id="sym-1498341"></a>

## BuildPatchServices::TBlockData::GetAllocatedSize

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockData.h, строка 30 · function

```
uint32 BuildPatchServices::TBlockData::GetAllocatedSize() const
```

Возвращает результат Data.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Data.GetAllocatedSize()
```

<a id="sym-1498342"></a>

## BuildPatchServices::TBlockData::CopyTo

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockData.h, строка 35 · function

```
void BuildPatchServices::TBlockData::CopyTo(TArray<ElementType> & OutData,const FBlockStructure & Structure) const
```

AST · строки 35–48

```
38 Вызывает check(BlockStructureHelpers::CountSize(DataStructure.Intersect(Structure)) == BlockStructureHelpers::CountSize(Structure))
41 Объявляет — const FBlockStructure LocalSpaceStructure = BlockStructureHelpers::SerializeIntersection(DataStructure, Structure);
42 Объявляет — const FBlockEntry* LocalSpaceBlock = LocalSpaceStructure.GetHead();
43 Цикл с условием — while (LocalSpaceBlock != nullptr)
45   Вызывает OutData.Append(Data.GetData() + LocalSpaceBlock->GetOffset(), LocalSpaceBlock->GetSize())
46   Записывает в LocalSpaceBlock значение LocalSpaceBlock->GetNext()
```

<a id="sym-1498343"></a>

## BuildPatchServices::TBlockData::AddData

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockData.h, строка 50 · function

```
void BuildPatchServices::TBlockData::AddData(const FBlockStructure & NewStructure,const TArray<ElementType> & NewData)
```

AST · строки 50–53

```
52 Вызывает AddData(NewStructure, NewData.GetData(), NewData.Num())
```

<a id="sym-1498344"></a>

## BuildPatchServices::TBlockData::AddData

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockData.h, строка 55 · function

```
void BuildPatchServices::TBlockData::AddData(const FBlockStructure & NewStructure,const ElementType * NewData,const int32 NewDataCount)
```

AST · строки 55–99

```
58 Вызывает check(BlockStructureHelpers::CountSize(DataStructure.Intersect(NewStructure)) == 0)
60 Вызывает check(BlockStructureHelpers::CountSize(NewStructure) == NewDataCount)
63 Объявляет — const uint64 NewStructureFirst = NewStructure.GetHead()->GetOffset();
64 Объявляет — const uint64 ThisStructureLast = DataStructure.GetTail() == nullptr ? 0 : DataStructure.GetTail()->GetOffset();
65 Объявляет — const bool bAppendOnly = NewStructureFirst >= ThisStructureLast;
66 Если (bAppendOnly)
68   Вызывает Data.Append(NewData, NewDataCount)
70 Иначе
72   Объявляет — TArray<ElementType> CombinedData;
73   Вызывает CombinedData.Reserve(NewDataCount + Data.Num())
74   Объявляет — TArray<FBlockToCopy> BlocksToCopy;
75   Объявляет — const FBlockEntry* Block = DataStructure.GetHead();
76   Объявляет — uint64 FirstByte = 0;
77   Цикл с условием — while (Block != nullptr)
79     Вызывает BlocksToCopy.Add(FBlockToCopy{Block->GetOffset(), FBlockRange::FromFirstAndSize(FirstByte, Block->GetSize()), Data.GetData()})
80     Обновляет FirstByte операцией += с Block->GetSize()
81     Записывает в Block значение Block->GetNext()
83   Записывает в Block значение NewStructure.GetHead()
84   Записывает в FirstByte значение 0
85   Цикл с условием — while (Block != nullptr)
87     Вызывает BlocksToCopy.Add(FBlockToCopy{Block->GetOffset(), FBlockRange::FromFirstAndSize(FirstByte, Block->GetSize()), NewData})
88     Обновляет FirstByte операцией += с Block->GetSize()
89     Записывает в Block значение Block->GetNext()
91   Вызывает Algo::SortBy(BlocksToCopy, [] (const FBlockToCopy& BlockToCopy) { return BlockToCopy.SortOffset; })
92   Перебор — for (const FBlockToCopy& BlockToCopy : BlocksToCopy)
94     Вызывает CombinedData.Append(BlockToCopy.DataPtr + BlockToCopy.CopyBlockRange.GetFirst(), BlockToCopy.CopyBlockRange.GetSize())
96   Записывает в Data значение MoveTemp(CombinedData)
98 Вызывает DataStructure.Add(NewStructure)
```

<a id="sym-1498345"></a>

## BuildPatchServices::TBlockData::AddData::__anona8b0387c0102

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockData.h, строка 91 · function

```
BuildPatchServices::TBlockData::AddData::__anona8b0387c0102(const FBlockToCopy& BlockToCopy)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — []
91 Возвращает BlockToCopy.SortOffset
```

<a id="sym-1498346"></a>

## BuildPatchServices::TBlockData::RemoveData

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockData.h, строка 101 · function

```
void BuildPatchServices::TBlockData::RemoveData(const FBlockStructure & Structure)
```

AST · строки 101–123

```
103 Объявляет — const FBlockStructure LocalSpaceStructure = BlockStructureHelpers::SerializeIntersection(DataStructure, Structure);
106 Объявляет — const uint64 StructureSize = BlockStructureHelpers::CountSize(Structure);
107 Объявляет — const uint64 DataStructureSize = BlockStructureHelpers::CountSize(DataStructure);
108 Объявляет — const uint64 LocalSpaceStructureSize = BlockStructureHelpers::CountSize(LocalSpaceStructure);
109 Объявляет — const uint64 IntersectSize = BlockStructureHelpers::CountSize(DataStructure.Intersect(Structure));
110 Вызывает check(IntersectSize == StructureSize)
111 Вызывает check(LocalSpaceStructureSize == StructureSize)
112 Вызывает check(DataStructureSize == Data.Num())
116 Объявляет — const FBlockEntry* LocalSpaceBlock = LocalSpaceStructure.GetTail();
117 Цикл с условием — while (LocalSpaceBlock != nullptr)
119   Вызывает Data.RemoveAt(LocalSpaceBlock->GetOffset(), LocalSpaceBlock->GetSize(), EAllowShrinking::No)
120   Записывает в LocalSpaceBlock значение LocalSpaceBlock->GetPrevious()
122 Вызывает DataStructure.Remove(Structure)
```

<a id="sym-1498347"></a>

## BuildPatchServices::FBlockRange::GetFirst

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockRange.h, строка 15 · function

```
uint64 BuildPatchServices::FBlockRange::GetFirst() const
```

AST · строки 15–19

```
17 Вызывает checkf(Size > 0, TEXT("Using GetFirst for a 0 size range is invalid."))
18 Возвращает First
```

<a id="sym-1498348"></a>

## BuildPatchServices::FBlockRange::GetLast

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockRange.h, строка 21 · function

```
uint64 BuildPatchServices::FBlockRange::GetLast() const
```

AST · строки 21–25

```
23 Вызывает checkf(Size > 0, TEXT("Using GetLast for a 0 size range is invalid."))
24 Возвращает First + (Size - 1)
```

<a id="sym-1498349"></a>

## BuildPatchServices::FBlockRange::GetSize

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockRange.h, строка 27 · function

```
uint64 BuildPatchServices::FBlockRange::GetSize() const
```

AST · строки 27–30

```
29 Возвращает Size
```

<a id="sym-1498350"></a>

## BuildPatchServices::FBlockRange::Overlaps

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockRange.h, строка 32 · function

```
bool BuildPatchServices::FBlockRange::Overlaps(const FBlockRange & Other) const
```

AST · строки 32–35

```
34 Возвращает GetSize() > 0 && Other.GetSize() > 0 && GetFirst() <= Other.GetLast() && GetLast() >= Other.GetFirst()
```

<a id="sym-1498351"></a>

## BuildPatchServices::FBlockRange::Touches

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockRange.h, строка 37 · function

```
bool BuildPatchServices::FBlockRange::Touches(const FBlockRange & Other) const
```

AST · строки 37–40

```
39 Возвращает GetSize() > 0 && Other.GetSize() > 0 && GetFirst() <= (Other.GetLast() + 1) && (GetLast() + 1) >= Other.GetFirst()
```

<a id="sym-1498352"></a>

## BuildPatchServices::FBlockRange::FromFirstAndSize

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockRange.h, строка 42 · function

```
FBlockRange BuildPatchServices::FBlockRange::FromFirstAndSize(uint64 InFirst,uint64 InSize)
```

AST · строки 42–49

```
44 Объявляет — FBlockRange BlockRange;
45 Записывает в BlockRange.First значение InFirst
46 Записывает в BlockRange.Size значение InSize
47 Вызывает checkf((BlockRange.GetSize() == 0) || (BlockRange.GetLast() >= BlockRange.GetFirst()), TEXT("Byte range has uint64 overflow."))
48 Возвращает BlockRange
```

<a id="sym-1498353"></a>

## BuildPatchServices::FBlockRange::FromFirstAndLast

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockRange.h, строка 51 · function

```
FBlockRange BuildPatchServices::FBlockRange::FromFirstAndLast(uint64 InFirst,uint64 InLast)
```

AST · строки 51–55

```
53 Вызывает checkf(InFirst <= InLast, TEXT("Invalid args, first must <= last."))
54 Возвращает FromFirstAndSize(InFirst, (InLast - InFirst) + 1)
```

<a id="sym-1498354"></a>

## BuildPatchServices::FBlockRange::FromIntersection

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockRange.h, строка 57 · function

```
FBlockRange BuildPatchServices::FBlockRange::FromIntersection(const FBlockRange & RangeA,const FBlockRange & RangeB)
```

AST · строки 57–61

```
59 Вызывает checkf(RangeA.Overlaps(RangeB), TEXT("Invalid args, ranges must overlap."))
60 Возвращает FromFirstAndLast(FMath::Max<uint64>(RangeA.GetFirst(), RangeB.GetFirst()), FMath::Min<uint64>(RangeA.GetLast(), RangeB.GetLast()))
```

<a id="sym-1498355"></a>

## BuildPatchServices::FBlockRange::FromMerge

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockRange.h, строка 63 · function

```
FBlockRange BuildPatchServices::FBlockRange::FromMerge(const FBlockRange & RangeA,const FBlockRange & RangeB)
```

AST · строки 63–67

```
65 Вызывает checkf(RangeA.Touches(RangeB), TEXT("Invalid args, ranges must overlap or touch."))
66 Возвращает FromFirstAndLast(FMath::Min<uint64>(RangeA.GetFirst(), RangeB.GetFirst()), FMath::Max<uint64>(RangeA.GetLast(), RangeB.GetLast()))
```

<a id="sym-1498356"></a>

## BuildPatchServices::operator ==

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockRange.h, строка 69 · function

```
bool BuildPatchServices::operator ==(const FBlockRange & Lhs,const FBlockRange & Rhs)
```

AST · строки 69–72

```
71 Возвращает Lhs.First == Rhs.First && Lhs.Size == Rhs.Size
```

<a id="sym-1498357"></a>

## BuildPatchServices::FBlockRange::FBlockRange

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockRange.h, строка 75 · function

```
BuildPatchServices::FBlockRange::FBlockRange()
```

AST · строки 75–79

```
76 Инициализирует — : First(0) , Size(0)
78 Пустое тело функции.
```

<a id="sym-1498358"></a>

## BuildPatchServices::FBlockEntry::FBlockEntry

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 6 · function

```
BuildPatchServices::FBlockEntry::FBlockEntry(uint64 InOffset,uint64 InSize)
```

AST · строки 6–11

```
7 Инициализирует — : Offset(InOffset) , Size(InSize) , Prev(nullptr) , Next(nullptr)
11 Пустое тело функции.
```

<a id="sym-1498359"></a>

## BuildPatchServices::FBlockEntry::~FBlockEntry

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 13 · function

```
BuildPatchServices::FBlockEntry::~FBlockEntry()
```

AST · строки 13–17

```
15 Записывает в Prev значение nullptr
16 Записывает в Next значение nullptr
```

<a id="sym-1498360"></a>

## BuildPatchServices::FBlockEntry::InsertBefore

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 19 · function

```
void BuildPatchServices::FBlockEntry::InsertBefore(FBlockEntry * NewEntry,FBlockEntry ** Head)
```

AST · строки 19–32

```
21 Записывает в NewEntry->Prev значение Prev
22 Записывает в NewEntry->Next значение this
23 Если (Prev != nullptr)
25   Записывает в Prev->Next значение NewEntry
27 Иначе
29   Записывает в (*Head) значение NewEntry
31 Записывает в Prev значение NewEntry
```

<a id="sym-1498361"></a>

## BuildPatchServices::FBlockEntry::InsertAfter

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 34 · function

```
void BuildPatchServices::FBlockEntry::InsertAfter(FBlockEntry * NewEntry,FBlockEntry ** Tail)
```

AST · строки 34–47

```
36 Записывает в NewEntry->Prev значение this
37 Записывает в NewEntry->Next значение Next
38 Если (Next != nullptr)
40   Записывает в Next->Prev значение NewEntry
42 Иначе
44   Записывает в (*Tail) значение NewEntry
46 Записывает в Next значение NewEntry
```

<a id="sym-1498362"></a>

## BuildPatchServices::FBlockEntry::Unlink

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 49 · function

```
void BuildPatchServices::FBlockEntry::Unlink(FBlockEntry ** Head,FBlockEntry ** Tail)
```

AST · строки 49–68

```
51 Если (Prev != nullptr)
53   Записывает в Prev->Next значение Next
55 Иначе
57   Записывает в (*Head) значение Next
59 Если (Next != nullptr)
61   Записывает в Next->Prev значение Prev
63 Иначе
65   Записывает в (*Tail) значение Prev
67 Операция — delete this
```

<a id="sym-1498363"></a>

## BuildPatchServices::FBlockEntry::Merge

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 70 · function

```
void BuildPatchServices::FBlockEntry::Merge(uint64 InOffset,uint64 InSize)
```

AST · строки 70–78

```
72 Вызывает checkSlow(InOffset <= (Offset + Size))
73 Вызывает checkSlow((InOffset + InSize) >= Offset)
74 Объявляет — uint64 NewOffset = FMath::Min(Offset, InOffset);
75 Объявляет — uint64 NewEnd = FMath::Max(InOffset + InSize, Offset + Size);
76 Записывает в Offset значение NewOffset
77 Записывает в Size значение NewEnd - NewOffset
```

<a id="sym-1498364"></a>

## BuildPatchServices::FBlockEntry::Chop

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 80 · function

```
void BuildPatchServices::FBlockEntry::Chop(uint64 InOffset,uint64 InSize,FBlockEntry ** Head,FBlockEntry ** Tail)
```

AST · строки 80–111

```
82 Объявляет — const uint64 End = Offset + Size;
83 Объявляет — const uint64 InEnd = InOffset + InSize;
84 Вызывает checkSlow(InOffset < End)
85 Вызывает checkSlow(InEnd > Offset)
88 Если (InOffset <= Offset && InEnd >= End)
90   Вызывает Unlink(Head, Tail)
93 Иначе
93   Если (InOffset > Offset && InEnd < End)
95     Вызывает InsertAfter(new FBlockEntry(InEnd, End - InEnd), Tail)
96     Записывает в Size значение InOffset - Offset
99   Иначе
99     Если (InOffset <= Offset && InEnd < End)
101       Записывает в Offset значение InEnd
102       Записывает в Size значение End - Offset
105     Иначе
108       Вызывает checkSlow(InOffset > Offset && InEnd >= End)
109       Записывает в Size значение InOffset - Offset
```

<a id="sym-1498365"></a>

## BuildPatchServices::FBlockEntry::GetOffset

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 113 · function

```
uint64 BuildPatchServices::FBlockEntry::GetOffset() const
```

AST · строки 113–116

```
115 Возвращает Offset
```

<a id="sym-1498366"></a>

## BuildPatchServices::FBlockEntry::GetSize

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 118 · function

```
uint64 BuildPatchServices::FBlockEntry::GetSize() const
```

AST · строки 118–121

```
120 Возвращает Size
```

<a id="sym-1498367"></a>

## BuildPatchServices::FBlockEntry::GetNext

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 123 · function

```
const FBlockEntry * BuildPatchServices::FBlockEntry::GetNext() const
```

AST · строки 123–126

```
125 Возвращает Next
```

<a id="sym-1498368"></a>

## BuildPatchServices::FBlockEntry::GetPrevious

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 128 · function

```
const FBlockEntry * BuildPatchServices::FBlockEntry::GetPrevious() const
```

AST · строки 128–131

```
130 Возвращает Prev
```

<a id="sym-1498369"></a>

## BuildPatchServices::FBlockStructure::FBlockStructure

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 133 · function

```
BuildPatchServices::FBlockStructure::FBlockStructure()
```

AST · строки 133–136

```
134 Инициализирует — : Head(nullptr) , Tail(nullptr)
136 Пустое тело функции.
```

<a id="sym-1498370"></a>

## BuildPatchServices::FBlockStructure::FBlockStructure

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 138 · function

```
BuildPatchServices::FBlockStructure::FBlockStructure(uint64 Offset,uint64 Size)
```

AST · строки 138–142

```
139 Инициализирует — : FBlockStructure()
141 Вызывает Add(Offset, Size)
```

<a id="sym-1498371"></a>

## BuildPatchServices::FBlockStructure::FBlockStructure

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 144 · function

```
BuildPatchServices::FBlockStructure::FBlockStructure(const FBlockStructure & CopyFrom)
```

AST · строки 144–149

```
145 Инициализирует — : Head(nullptr) , Tail(nullptr)
148 Вызывает Add(CopyFrom, ESearchDir::FromEnd)
```

<a id="sym-1498372"></a>

## BuildPatchServices::FBlockStructure::FBlockStructure

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 151 · function

```
BuildPatchServices::FBlockStructure::FBlockStructure(FBlockStructure && MoveFrom)
```

AST · строки 151–157

```
152 Инициализирует — : Head(MoveFrom.Head) , Tail(MoveFrom.Tail)
155 Записывает в MoveFrom.Head значение nullptr
156 Записывает в MoveFrom.Tail значение nullptr
```

<a id="sym-1498373"></a>

## BuildPatchServices::FBlockStructure::~FBlockStructure

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 159 · function

```
BuildPatchServices::FBlockStructure::~FBlockStructure()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает Empty()
```

<a id="sym-1498374"></a>

## BuildPatchServices::FBlockStructure::operator =

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 164 · function

```
FBlockStructure & BuildPatchServices::FBlockStructure::operator =(const FBlockStructure & CopyFrom)
```

Границы Ctags · строки 164–169

```
166 Вызывает Empty()
167 Вызывает Add(CopyFrom, ESearchDir::FromEnd)
168 Возвращает *this
```

<a id="sym-1498375"></a>

## BuildPatchServices::FBlockStructure::operator =

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 171 · function

```
FBlockStructure & BuildPatchServices::FBlockStructure::operator =(FBlockStructure && MoveFrom)
```

Границы Ctags · строки 171–179

```
173 Вызывает Empty()
174 Записывает в Head значение MoveFrom.Head
175 Записывает в Tail значение MoveFrom.Tail
176 Записывает в MoveFrom.Head значение nullptr
177 Записывает в MoveFrom.Tail значение nullptr
178 Возвращает *this
```

<a id="sym-1498376"></a>

## BuildPatchServices::FBlockStructure::GetHead

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 181 · function

```
const FBlockEntry * BuildPatchServices::FBlockStructure::GetHead() const
```

AST · строки 181–184

```
183 Возвращает Head
```

<a id="sym-1498377"></a>

## BuildPatchServices::FBlockStructure::GetTail

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 186 · function

```
const FBlockEntry * BuildPatchServices::FBlockStructure::GetTail() const
```

AST · строки 186–189

```
188 Возвращает Tail
```

<a id="sym-1498378"></a>

## BuildPatchServices::FBlockStructure::Empty

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 191 · function

```
void BuildPatchServices::FBlockStructure::Empty()
```

AST · строки 191–200

```
194 Цикл с условием — while (Head != nullptr)
196   Записывает в Tail значение Head->Next
197   Операция — delete Head
198   Записывает в Head значение Tail
```

<a id="sym-1498379"></a>

## BuildPatchServices::FBlockStructure::Add

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 202 · function

```
void BuildPatchServices::FBlockStructure::Add(uint64 Offset,uint64 Size,ESearchDir::Type SearchDir)
```

AST · строки 202–276

```
204 Если (Size > 0)
206   Если (Head != nullptr)
208     Если (SearchDir == ESearchDir::FromStart)
210       Объявляет — FBlockEntry* Entry = Head;
211       Цикл с условием — while (Entry != nullptr)
214         Если (Entry->Offset > (Offset + Size))
216           Вызывает Entry->InsertBefore(new FBlockEntry(Offset, Size), &Head)
217           Записывает в Entry значение nullptr
220         Иначе
220           Если (Offset > (Entry->Offset + Entry->Size))
222             Записывает в Entry значение Entry->Next
224             Если (Entry == nullptr)
226               Вызывает Tail->InsertAfter(new FBlockEntry(Offset, Size), &Tail)
230           Иначе
232             Вызывает Entry->Merge(Offset, Size)
233             Вызывает CollectOverlaps(Entry, SearchDir)
234             Записывает в Entry значение nullptr
238     Иначе
240       Объявляет — FBlockEntry* Entry = Tail;
241       Цикл с условием — while (Entry != nullptr)
244         Если (Offset > (Entry->Offset + Entry->Size))
246           Вызывает Entry->InsertAfter(new FBlockEntry(Offset, Size), &Tail)
247           Записывает в Entry значение nullptr
250         Иначе
250           Если (Entry->Offset > (Offset + Size))
252             Записывает в Entry значение Entry->Prev
254             Если (Entry == nullptr)
256               Вызывает Head->InsertBefore(new FBlockEntry(Offset, Size), &Head)
260           Иначе
262             Вызывает Entry->Merge(Offset, Size)
263             Вызывает CollectOverlaps(Entry, SearchDir)
264             Записывает в Entry значение nullptr
269   Иначе
272     Записывает в Head значение new FBlockEntry(Offset, Size)
273     Записывает в Tail значение Head
```

<a id="sym-1498380"></a>

## BuildPatchServices::FBlockStructure::Add

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 278 · function

```
void BuildPatchServices::FBlockStructure::Add(const FBlockStructure & OtherStructure,ESearchDir::Type SearchDir)
```

AST · строки 278–286

```
280 Объявляет — const FBlockEntry* Block = OtherStructure.GetHead();
281 Цикл с условием — while (Block != nullptr)
283   Вызывает Add(Block->GetOffset(), Block->GetSize(), SearchDir)
284   Записывает в Block значение Block->GetNext()
```

<a id="sym-1498381"></a>

## BuildPatchServices::FBlockStructure::Add

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 288 · function

```
void BuildPatchServices::FBlockStructure::Add(const FBlockRange & BlockRange,ESearchDir::Type SearchDir)
```

AST · строки 288–291

```
290 Вызывает Add(BlockRange.GetFirst(), BlockRange.GetSize(), SearchDir)
```

<a id="sym-1498382"></a>

## BuildPatchServices::FBlockStructure::Remove

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 293 · function

```
void BuildPatchServices::FBlockStructure::Remove(uint64 Offset,uint64 Size,ESearchDir::Type SearchDir)
```

AST · строки 293–333

```
295 Если (Size > 0)
297   Если (Head != nullptr)
299     Объявляет — FBlockEntry* LastTest = nullptr;
300     Объявляет — FBlockEntry* Entry = (SearchDir == ESearchDir::FromStart) ? Head : Tail;
301     Цикл с условием — while (Entry != nullptr)
304       Если (Entry->Offset >= (Offset + Size))
306         Если (LastTest == Entry->Prev)
308           Завершает вызов без значения
310         Записывает в LastTest значение Entry
311         Записывает в Entry значение Entry->Prev
314       Иначе
314         Если (Offset >= (Entry->Offset + Entry->Size))
316           Если (LastTest == Entry->Next)
318             Завершает вызов без значения
320           Записывает в LastTest значение Entry
321           Записывает в Entry значение Entry->Next
324         Иначе
326           Объявляет — FBlockEntry* Next = (SearchDir == ESearchDir::FromStart) ? Entry->Next : Entry->Prev;
327           Вызывает Entry->Chop(Offset, Size, &Head, &Tail)
328           Записывает в Entry значение Next
```

<a id="sym-1498383"></a>

## BuildPatchServices::FBlockStructure::Remove

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 335 · function

```
void BuildPatchServices::FBlockStructure::Remove(const FBlockStructure & OtherStructure,ESearchDir::Type SearchDir)
```

AST · строки 335–343

```
337 Объявляет — const FBlockEntry* Block = OtherStructure.GetHead();
338 Цикл с условием — while (Block != nullptr)
340   Вызывает Remove(Block->GetOffset(), Block->GetSize(), SearchDir)
341   Записывает в Block значение Block->GetNext()
```

<a id="sym-1498384"></a>

## BuildPatchServices::FBlockStructure::Remove

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 345 · function

```
void BuildPatchServices::FBlockStructure::Remove(const FBlockRange & BlockRange,ESearchDir::Type SearchDir)
```

AST · строки 345–348

```
347 Вызывает Remove(BlockRange.GetFirst(), BlockRange.GetSize(), SearchDir)
```

<a id="sym-1498385"></a>

## BuildPatchServices::FBlockStructure::SelectSerialBytes

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 350 · function

```
uint64 BuildPatchServices::FBlockStructure::SelectSerialBytes(uint64 FirstByteIdx,uint64 Count,FBlockStructure & OutputStructure) const
```

AST · строки 350–372

```
352 Объявляет — uint64 StartByte = 0;
353 Объявляет — uint64 EndByte = 0;
354 Объявляет — uint64 OutputCount = 0;
355 Объявляет — const FBlockEntry* InputBlock = Head;
356 Цикл с условием — while (InputBlock != nullptr && OutputCount < Count)
358   Обновляет EndByte операцией += с InputBlock->GetSize()
359   Если (EndByte > FirstByteIdx)
362     Объявляет — const uint64 SelectOffset = FirstByteIdx > StartByte ? FirstByteIdx - StartByte : 0;
363     Объявляет — const uint64 SelectStart = InputBlock->GetOffset() + SelectOffset;
364     Объявляет — const uint64 SelectSize = FMath::Min<uint64>(InputBlock->GetSize() - SelectOffset, Count - OutputCount);
365     Вызывает OutputStructure.Add(SelectStart, SelectSize, ESearchDir::FromEnd)
366     Обновляет OutputCount операцией += с SelectSize
368   Обновляет StartByte операцией += с InputBlock->GetSize()
369   Записывает в InputBlock значение InputBlock->GetNext()
371 Возвращает OutputCount
```

<a id="sym-1498386"></a>

## BuildPatchServices::FBlockStructure::Intersect

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 374 · function

```
FBlockStructure BuildPatchServices::FBlockStructure::Intersect(const FBlockStructure & OtherStructure) const
```

AST · строки 374–396

```
376 Объявляет — FBlockStructure Result;
377 Если (Head && OtherStructure.Head)
379   Вызывает Result.Add(OtherStructure)
380   Объявляет — const FBlockEntry* Block = Head;
381   Цикл с условием — while (Block != nullptr)
383     Объявляет — uint64 Offset = Block->Prev ? Block->Prev->Offset + Block->Prev->Size : 0;
384     Объявляет — uint64 Size = Block->Offset - Offset;
385     Вызывает Result.Remove(Offset, Size)
386     Записывает в Block значение Block->Next
388   Объявляет — uint64 EndA = Tail->Offset + Tail->Size;
389   Объявляет — uint64 EndB = OtherStructure.Tail->Offset + OtherStructure.Tail->Size;
390   Если (EndA < EndB)
392     Вызывает Result.Remove(EndA, EndB - EndA)
395 Возвращает Result
```

<a id="sym-1498387"></a>

## BuildPatchServices::FBlockStructure::ToString

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 398 · function

```
FString BuildPatchServices::FBlockStructure::ToString(uint64 BlockCountLimit) const
```

AST · строки 398–434

```
400 Объявляет — FString Output;
401 Если (Head != nullptr)
403   Объявляет — uint64 NumSkippedBlocks = 0;
404   Объявляет — bool bIsFirst = true;
405   Объявляет — const FBlockEntry* InputBlock = Head;
406   Цикл с условием — while (InputBlock != nullptr)
408     Если (BlockCountLimit > 0)
410       Операция — --BlockCountLimit
411       Если (bIsFirst)
413         Записывает в bIsFirst значение false
415       Иначе
417         Обновляет Output операцией += с TEXT("-")
419       Обновляет Output операцией += с FString::Printf(TEXT("[%llu,%llu]"), InputBlock->GetOffset(), InputBlock->GetSize())
421     Иначе
423       Операция — ++NumSkippedBlocks
425     Записывает в InputBlock значение InputBlock->GetNext()
427   Если (NumSkippedBlocks > 0)
429     Обновляет Output операцией += с FString::Printf(TEXT(".. %llu more"), NumSkippedBlocks)
431   Обновляет Output операцией += с TEXT(".")
433 Возвращает Output
```

<a id="sym-1498388"></a>

## BuildPatchServices::FBlockStructure::CollectOverlaps

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 436 · function

```
void BuildPatchServices::FBlockStructure::CollectOverlaps(FBlockEntry * From,ESearchDir::Type SearchDir)
```

AST · строки 436–476

```
438 Если (SearchDir == ESearchDir::FromStart)
440   Объявляет — FBlockEntry* Entry = From->Next;
441   Цикл с условием — while (Entry != nullptr)
443     Вызывает checkSlow(Entry->Offset >= From->Offset)
445     Если (Entry->Offset <= (From->Offset + From->Size))
447       Вызывает From->Merge(Entry->Offset, Entry->Size)
448       Вызывает Entry->Unlink(&Head, &Tail)
449       Записывает в Entry значение From->Next
451     Иначе
453       Записывает в Entry значение nullptr
457 Иначе
459   Объявляет — FBlockEntry* Entry = From->Prev;
460   Цикл с условием — while (Entry != nullptr)
462     Вызывает checkSlow((Entry->Offset + Entry->Size) <= (From->Offset + From->Size))
464     Если ((Entry->Offset + Entry->Size) >= From->Offset)
466       Вызывает From->Merge(Entry->Offset, Entry->Size)
467       Вызывает Entry->Unlink(&Head, &Tail)
468       Записывает в Entry значение From->Prev
470     Иначе
472       Записывает в Entry значение nullptr
```

<a id="sym-1498389"></a>

## BuildPatchServices::BlockStructureHelpers::CountSize

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 478 · function

```
uint64 BuildPatchServices::BlockStructureHelpers::CountSize(const FBlockStructure & Structure)
```

AST · строки 478–488

```
480 Объявляет — uint64 Count = 0;
481 Объявляет — const FBlockEntry* Block = Structure.GetHead();
482 Цикл с условием — while (Block != nullptr)
484   Обновляет Count операцией += с Block->GetSize()
485   Записывает в Block значение Block->GetNext()
487 Возвращает Count
```

<a id="sym-1498390"></a>

## BuildPatchServices::BlockStructureHelpers::HasIntersection

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 490 · function

```
bool BuildPatchServices::BlockStructureHelpers::HasIntersection(const FBlockStructure & ByteStructure,const FBlockStructure & Intersection)
```

AST · строки 490–493

```
492 Возвращает ByteStructure.Intersect(Intersection).GetHead() != nullptr
```

<a id="sym-1498391"></a>

## BuildPatchServices::BlockStructureHelpers::SerializeIntersection

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.cpp, строка 495 · function

```
FBlockStructure BuildPatchServices::BlockStructureHelpers::SerializeIntersection(const FBlockStructure & ByteStructure,const FBlockStructure & Intersection)
```

AST · строки 495–524

```
497 Объявляет — FBlockStructure SerialByteRanges;
498 Объявляет — const FBlockStructure ActualIntersection = ByteStructure.Intersect(Intersection);
499 Объявляет — const FBlockEntry* ByteBlock = ByteStructure.GetHead();
500 Объявляет — const FBlockEntry* IntersectionBlock = ActualIntersection.GetHead();
501 Объявляет — uint64 ByteCount = 0;
502 Цикл с условием — while (ByteBlock != nullptr && IntersectionBlock != nullptr)
504   Объявляет — const FBlockRange& ByteBlockRange = ByteBlock->AsRange();
505   Объявляет — const FBlockRange& IntersectionBlockRange = IntersectionBlock->AsRange();
506   Вызывает check(IntersectionBlockRange.GetFirst() >= ByteBlockRange.GetFirst())
507   Если (ByteBlockRange.Overlaps(IntersectionBlockRange))
510     Объявляет — const FBlockRange SerialByteRange = FBlockRange::FromFirstAndSize(ByteCount + (IntersectionBlockRange.GetFirst() - ByteBlockRange.GetFirst()), IntersectionBlockRange.GetSize());
511     Вызывает SerialByteRanges.Add(SerialByteRange)
514     Записывает в IntersectionBlock значение IntersectionBlock->GetNext()
516   Иначе
519     Обновляет ByteCount операцией += с ByteBlockRange.GetSize()
520     Записывает в ByteBlock значение ByteBlock->GetNext()
523 Возвращает SerialByteRanges
```

<a id="sym-1498392"></a>

## BuildPatchServices::FBlockEntry::FBlockEntry

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 13 · prototype

```
BuildPatchServices::FBlockEntry::FBlockEntry(uint64 InOffset,uint64 InSize)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498358)

<a id="sym-1498393"></a>

## BuildPatchServices::FBlockEntry::~FBlockEntry

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 14 · prototype

```
BuildPatchServices::FBlockEntry::~FBlockEntry()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498359)

<a id="sym-1498394"></a>

## BuildPatchServices::FBlockEntry::GetOffset

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 16 · prototype

```
uint64 BuildPatchServices::FBlockEntry::GetOffset() const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498365)

<a id="sym-1498395"></a>

## BuildPatchServices::FBlockEntry::GetSize

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 17 · prototype

```
uint64 BuildPatchServices::FBlockEntry::GetSize() const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498366)

<a id="sym-1498396"></a>

## BuildPatchServices::FBlockEntry::GetNext

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 18 · prototype

```
const FBlockEntry * BuildPatchServices::FBlockEntry::GetNext() const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498367)

<a id="sym-1498397"></a>

## BuildPatchServices::FBlockEntry::GetPrevious

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 19 · prototype

```
const FBlockEntry * BuildPatchServices::FBlockEntry::GetPrevious() const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498368)

<a id="sym-1498398"></a>

## BuildPatchServices::FBlockEntry::AsRange

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 20 · function

```
FBlockRange BuildPatchServices::FBlockEntry::AsRange() const
```

Возвращает результат FBlockRange::FromFirstAndSize с аргументами Offset, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает FBlockRange::FromFirstAndSize(Offset, Size)
```

<a id="sym-1498399"></a>

## BuildPatchServices::FBlockEntry::InsertBefore

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 23 · prototype

```
void BuildPatchServices::FBlockEntry::InsertBefore(FBlockEntry * NewEntry,FBlockEntry ** Head)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498360)

<a id="sym-1498400"></a>

## BuildPatchServices::FBlockEntry::InsertAfter

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 24 · prototype

```
void BuildPatchServices::FBlockEntry::InsertAfter(FBlockEntry * NewEntry,FBlockEntry ** Tail)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498361)

<a id="sym-1498401"></a>

## BuildPatchServices::FBlockEntry::Unlink

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 25 · prototype

```
void BuildPatchServices::FBlockEntry::Unlink(FBlockEntry ** Head,FBlockEntry ** Tail)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498362)

<a id="sym-1498402"></a>

## BuildPatchServices::FBlockEntry::Merge

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 26 · prototype

```
void BuildPatchServices::FBlockEntry::Merge(uint64 InOffset,uint64 InSize)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498363)

<a id="sym-1498403"></a>

## BuildPatchServices::FBlockEntry::Chop

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 27 · prototype

```
void BuildPatchServices::FBlockEntry::Chop(uint64 InOffset,uint64 InSize,FBlockEntry ** Head,FBlockEntry ** Tail)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498364)

<a id="sym-1498404"></a>

## BuildPatchServices::FBlockStructure::FBlockStructure

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 39 · prototype

```
BuildPatchServices::FBlockStructure::FBlockStructure()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498369)

<a id="sym-1498405"></a>

## BuildPatchServices::FBlockStructure::FBlockStructure

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 40 · prototype

```
BuildPatchServices::FBlockStructure::FBlockStructure(uint64 Offset,uint64 Size)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498370)

<a id="sym-1498406"></a>

## BuildPatchServices::FBlockStructure::FBlockStructure

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 41 · prototype

```
BuildPatchServices::FBlockStructure::FBlockStructure(const FBlockStructure &)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498371)

<a id="sym-1498407"></a>

## BuildPatchServices::FBlockStructure::FBlockStructure

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 42 · prototype

```
BuildPatchServices::FBlockStructure::FBlockStructure(FBlockStructure &&)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498372)

<a id="sym-1498408"></a>

## BuildPatchServices::FBlockStructure::~FBlockStructure

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 43 · prototype

```
BuildPatchServices::FBlockStructure::~FBlockStructure()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498373)

<a id="sym-1498409"></a>

## BuildPatchServices::FBlockStructure::operator =

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 44 · prototype

```
FBlockStructure & BuildPatchServices::FBlockStructure::operator =(const FBlockStructure &)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498374)

<a id="sym-1498410"></a>

## BuildPatchServices::FBlockStructure::operator =

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 45 · prototype

```
FBlockStructure & BuildPatchServices::FBlockStructure::operator =(FBlockStructure &&)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498375)

<a id="sym-1498411"></a>

## BuildPatchServices::FBlockStructure::GetHead

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 47 · prototype

```
const FBlockEntry * BuildPatchServices::FBlockStructure::GetHead() const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498376)

<a id="sym-1498412"></a>

## BuildPatchServices::FBlockStructure::GetTail

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 48 · prototype

```
const FBlockEntry * BuildPatchServices::FBlockStructure::GetTail() const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498377)

<a id="sym-1498413"></a>

## BuildPatchServices::FBlockStructure::Empty

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 53 · prototype

```
void BuildPatchServices::FBlockStructure::Empty()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498378)

Комментарий исходника

```
Empty the structure of all blocks.
```

<a id="sym-1498414"></a>

## BuildPatchServices::FBlockStructure::Add

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 62 · prototype

```
void BuildPatchServices::FBlockStructure::Add(uint64 Offset,uint64 Size,ESearchDir::Type SearchDir=ESearchDir::FromStart)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498379)

Комментарий исходника

```
Add a block to this structure. Any overlap will be merged, growing existing blocks where necessary.
@param   Offset      The offset of the block.
@param   Size        The size of the block.
@param   SearchDir   The direction in which to search, default FromStart. If you know which is faster then
                     specify this explicitly.
```

<a id="sym-1498415"></a>

## BuildPatchServices::FBlockStructure::Add

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 70 · prototype

```
void BuildPatchServices::FBlockStructure::Add(const FBlockRange & BlockRange,ESearchDir::Type SearchDir=ESearchDir::FromStart)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498381)

Комментарий исходника

```
Add a block to this structure. Any overlap will be merged, growing existing blocks where necessary.
@param   BlockRange  The range of the block.
@param   SearchDir   The direction in which to search, default FromStart. If you know which is faster then
                     specify this explicitly.
```

<a id="sym-1498416"></a>

## BuildPatchServices::FBlockStructure::Add

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 78 · prototype

```
void BuildPatchServices::FBlockStructure::Add(const FBlockStructure & OtherStructure,ESearchDir::Type SearchDir=ESearchDir::FromStart)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498380)

Комментарий исходника

```
Add another structure to this structure. Any overlap will be merged, growing existing blocks where necessary.
@param   OtherStructure      The other structure.
@param   SearchDir           The direction in which to search, default FromStart. If you know which is faster then
                             specify this explicitly.
```

<a id="sym-1498417"></a>

## BuildPatchServices::FBlockStructure::Remove

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 87 · prototype

```
void BuildPatchServices::FBlockStructure::Remove(uint64 Offset,uint64 Size,ESearchDir::Type SearchDir=ESearchDir::FromStart)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498382)

Комментарий исходника

```
Remove a block from this structure. Any overlap will shrink existing blocks, or remove where necessary.
@param   Offset      The offset of the block.
@param   Size        The size of the block.
@param   SearchDir   The direction in which to search, default FromStart. If you know which is faster then
                     specify this explicitly.
```

<a id="sym-1498418"></a>

## BuildPatchServices::FBlockStructure::Remove

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 95 · prototype

```
void BuildPatchServices::FBlockStructure::Remove(const FBlockRange & BlockRange,ESearchDir::Type SearchDir=ESearchDir::FromStart)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498384)

Комментарий исходника

```
Remove a block from this structure. Any overlap will shrink existing blocks, or remove where necessary.
@param   BlockRange  The range of the block.
@param   SearchDir   The direction in which to search, default FromStart. If you know which is faster then
                     specify this explicitly.
```

<a id="sym-1498419"></a>

## BuildPatchServices::FBlockStructure::Remove

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 103 · prototype

```
void BuildPatchServices::FBlockStructure::Remove(const FBlockStructure & OtherStructure,ESearchDir::Type SearchDir=ESearchDir::FromStart)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498383)

Комментарий исходника

```
Remove another structure from this structure. Any overlap will shrink existing blocks, or remove where necessary.
@param   OtherStructure      The other structure.
@param   SearchDir           The direction in which to search, default FromStart. If you know which is faster then
                             specify this explicitly.
```

<a id="sym-1498420"></a>

## BuildPatchServices::FBlockStructure::SelectSerialBytes

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 116 · prototype

```
uint64 BuildPatchServices::FBlockStructure::SelectSerialBytes(uint64 FirstByte,uint64 Count,FBlockStructure & OutputStructure) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498385)

Комментарий исходника

```
Starting from the nth byte in the structure, not including gaps, select a number of bytes into the provided structure.
e.g for the structure [Offset, Size] MyStructure: [ 0,10]-[20,10]-[40,10]
    MyStructure.SelectSerialBytes(15, 10, SerialStruct);
    would result in SerialStruct representing [25, 5]-[40, 5]

@param   FirstByte           The first byte to select, zero indexed.
@param   Count               The number of bytes to provide.
@param   OutputStructure     The structure receiving the blocks.
@return the number of bytes selected.
```

<a id="sym-1498421"></a>

## BuildPatchServices::FBlockStructure::Intersect

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 128 · prototype

```
FBlockStructure BuildPatchServices::FBlockStructure::Intersect(const FBlockStructure & OtherStructure) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498386)

Комментарий исходника

```
Get the intersection of this block structure and another.
e.g for the structures [Offset, Size] MyStructure: [ 0,10]-[20,10]-[40,10]
                               and OtherStructure: [25,10]-[45,10]-[50,10]
    Intersection = MyStructure.Intersect(OtherStructure);
    would result in Intersection representing [25, 5]-[45, 5]

@param   OtherStructure      The structure to intersect with.
@return structure of blocks representing the overlap between this and other.
```

<a id="sym-1498422"></a>

## BuildPatchServices::FBlockStructure::ToString

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 139 · prototype

```
FString BuildPatchServices::FBlockStructure::ToString(uint64 BlockCountLimit=20) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498387)

Комментарий исходника

```
Get a string representation of this block structure, with ability to limit the number of blocks to stringify.
The string is formatted "[Offset,Size]-[Offset,Size].. %d more."
e.g. "[0,10]-[20,10]-[40,10]."
     "[0,10]-[20,10]-[40,10].. 300 more."

@param   BlockCountLimit     The maximum number of blocks to include in the string.
@return a string representation of this block structure.
```

<a id="sym-1498423"></a>

## BuildPatchServices::FBlockStructure::CollectOverlaps

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 144 · prototype

```
void BuildPatchServices::FBlockStructure::CollectOverlaps(FBlockEntry * First,ESearchDir::Type SearchDir)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498388)

<a id="sym-1498424"></a>

## BuildPatchServices::BlockStructureHelpers::CountSize

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 149 · prototype

```
uint64 BuildPatchServices::BlockStructureHelpers::CountSize(const FBlockStructure & Structure)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498389)

<a id="sym-1498425"></a>

## BuildPatchServices::BlockStructureHelpers::HasIntersection

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 150 · prototype

```
bool BuildPatchServices::BlockStructureHelpers::HasIntersection(const FBlockStructure & ByteStructure,const FBlockStructure & Intersection)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498390)

<a id="sym-1498426"></a>

## BuildPatchServices::BlockStructureHelpers::SerializeIntersection

Source/Runtime/Online/BuildPatchServices/Private/Core/BlockStructure.h, строка 151 · prototype

```
FBlockStructure BuildPatchServices::BlockStructureHelpers::SerializeIntersection(const FBlockStructure & ByteStructure,const FBlockStructure & Intersection)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498391)

<a id="sym-1498427"></a>

## BuildPatchServices::TFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Core/Factory.h, строка 36 · prototype

```
Product * BuildPatchServices::TFactory::Create(DependencyTypes...Dependencies)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498428"></a>

## BuildPatchServices::FFileSpan::FFileSpan

Source/Runtime/Online/BuildPatchServices/Private/Core/FileSpan.h, строка 12 · function

```
BuildPatchServices::FFileSpan::FFileSpan(const FString & InFilename,uint64 InSize,uint64 InStartIdx,bool InIsUnixExecutable,const FString & InSymlinkTarget)
```

AST · строки 12–19

```
13 Инициализирует — : Filename(InFilename) , Size(InSize) , StartIdx(InStartIdx) , IsUnixExecutable(InIsUnixExecutable) , SymlinkTarget(InSymlinkTarget)
18 Пустое тело функции.
```

<a id="sym-1498429"></a>

## BuildPatchServices::FFileSpan::FFileSpan

Source/Runtime/Online/BuildPatchServices/Private/Core/FileSpan.h, строка 21 · function

```
BuildPatchServices::FFileSpan::FFileSpan(const FFileSpan & CopyFrom)
```

AST · строки 21–32

```
22 Инициализирует — : Filename(CopyFrom.Filename) , Size(CopyFrom.Size) , StartIdx(CopyFrom.StartIdx) , MD5Hash(CopyFrom.MD5Hash) , SHA1Hash(CopyFrom.SHA1Hash) , SHA256Hash(CopyFrom.SHA256Hash) , MIMEType(CopyFrom.MIMEType) , IsUnixExecutable(CopyFrom.IsUnixExecutable) , SymlinkTarget(CopyFrom.SymlinkTarget)
31 Пустое тело функции.
```

<a id="sym-1498430"></a>

## BuildPatchServices::FFileSpan::FFileSpan

Source/Runtime/Online/BuildPatchServices/Private/Core/FileSpan.h, строка 34 · function

```
BuildPatchServices::FFileSpan::FFileSpan(FFileSpan && MoveFrom)
```

AST · строки 34–45

```
35 Инициализирует — : Filename(MoveTemp(MoveFrom.Filename)) , Size(MoveTemp(MoveFrom.Size)) , StartIdx(MoveTemp(MoveFrom.StartIdx)) , MD5Hash(MoveTemp(MoveFrom.MD5Hash)) , SHA1Hash(MoveTemp(MoveFrom.SHA1Hash)) , SHA256Hash(MoveTemp(MoveFrom.SHA256Hash)) , MIMEType(MoveTemp(MoveFrom.MIMEType)) , IsUnixExecutable(MoveTemp(MoveFrom.IsUnixExecutable)) , SymlinkTarget(MoveTemp(MoveFrom.SymlinkTarget))
44 Пустое тело функции.
```

<a id="sym-1498431"></a>

## BuildPatchServices::FFileSpan::FFileSpan

Source/Runtime/Online/BuildPatchServices/Private/Core/FileSpan.h, строка 47 · function

```
BuildPatchServices::FFileSpan::FFileSpan()
```

AST · строки 47–52

```
48 Инициализирует — : Size(0) , StartIdx(0) , IsUnixExecutable(false)
51 Пустое тело функции.
```

<a id="sym-1498432"></a>

## BuildPatchServices::FFileSpan::operator =

Source/Runtime/Online/BuildPatchServices/Private/Core/FileSpan.h, строка 54 · function

```
FFileSpan & BuildPatchServices::FFileSpan::operator =(const FFileSpan & CopyFrom)
```

Границы Ctags · строки 54–66

```
56 Записывает в Filename значение CopyFrom.Filename
57 Записывает в Size значение CopyFrom.Size
58 Записывает в StartIdx значение CopyFrom.StartIdx
59 Записывает в MD5Hash значение CopyFrom.MD5Hash
60 Записывает в SHA1Hash значение CopyFrom.SHA1Hash
61 Записывает в SHA256Hash значение CopyFrom.SHA256Hash
62 Записывает в MIMEType значение CopyFrom.MIMEType
63 Записывает в IsUnixExecutable значение CopyFrom.IsUnixExecutable
64 Записывает в SymlinkTarget значение CopyFrom.SymlinkTarget
65 Возвращает *this
```

<a id="sym-1498433"></a>

## BuildPatchServices::FFileSpan::operator =

Source/Runtime/Online/BuildPatchServices/Private/Core/FileSpan.h, строка 68 · function

```
FFileSpan & BuildPatchServices::FFileSpan::operator =(FFileSpan && MoveFrom)
```

Границы Ctags · строки 68–80

```
70 Записывает в Filename значение MoveTemp(MoveFrom.Filename)
71 Записывает в Size значение MoveTemp(MoveFrom.Size)
72 Записывает в StartIdx значение MoveTemp(MoveFrom.StartIdx)
73 Записывает в MD5Hash значение MoveTemp(MoveFrom.MD5Hash)
74 Записывает в SHA1Hash значение MoveTemp(MoveFrom.SHA1Hash)
75 Записывает в SHA256Hash значение MoveTemp(MoveFrom.SHA256Hash)
76 Записывает в MIMEType значение MoveTemp(MoveFrom.MIMEType)
77 Записывает в IsUnixExecutable значение MoveTemp(MoveFrom.IsUnixExecutable)
78 Записывает в SymlinkTarget значение MoveTemp(MoveFrom.SymlinkTarget)
79 Возвращает *this
```

<a id="sym-1498434"></a>

## BuildPatchServices::FMeanValue::FMeanValue

Source/Runtime/Online/BuildPatchServices/Private/Core/MeanValue.h, строка 16 · function

```
BuildPatchServices::FMeanValue::FMeanValue()
```

AST · строки 16–21

```
17 Инициализирует — : ReliabilityCount(10) , Count(0) , Total(0) , TotalSqs(0)
21 Пустое тело функции.
```

<a id="sym-1498435"></a>

## BuildPatchServices::FMeanValue::FMeanValue

Source/Runtime/Online/BuildPatchServices/Private/Core/MeanValue.h, строка 23 · function

```
BuildPatchServices::FMeanValue::FMeanValue(uint64 InReliabilityCount)
```

AST · строки 23–28

```
24 Инициализирует — : ReliabilityCount(InReliabilityCount) , Count(0) , Total(0) , TotalSqs(0)
28 Пустое тело функции.
```

<a id="sym-1498436"></a>

## BuildPatchServices::FMeanValue::Reset

Source/Runtime/Online/BuildPatchServices/Private/Core/MeanValue.h, строка 30 · function

```
void BuildPatchServices::FMeanValue::Reset()
```

AST · строки 30–35

```
32 Записывает в Count значение 0
33 Записывает в Total значение 0
34 Записывает в TotalSqs значение 0
```

<a id="sym-1498437"></a>

## BuildPatchServices::FMeanValue::IsReliable

Source/Runtime/Online/BuildPatchServices/Private/Core/MeanValue.h, строка 37 · function

```
bool BuildPatchServices::FMeanValue::IsReliable() const
```

Результат определяет оператор > для левого операнда Count и правого операнда ReliabilityCount.

AST · строки 37–40

```
39 Возвращает Count > ReliabilityCount
```

<a id="sym-1498438"></a>

## BuildPatchServices::FMeanValue::GetValues

Source/Runtime/Online/BuildPatchServices/Private/Core/MeanValue.h, строка 42 · function

```
void BuildPatchServices::FMeanValue::GetValues(double & Mean,double & Std) const
```

AST · строки 42–46

```
44 Записывает в Mean значение GetMean()
45 Записывает в Std значение GetStd(Mean)
```

<a id="sym-1498439"></a>

## BuildPatchServices::FMeanValue::AddSample

Source/Runtime/Online/BuildPatchServices/Private/Core/MeanValue.h, строка 48 · function

```
void BuildPatchServices::FMeanValue::AddSample(double Sample)
```

AST · строки 48–53

```
50 Обновляет Total операцией += с Sample
51 Обновляет TotalSqs операцией += с Sample * Sample
52 Операция — ++Count
```

<a id="sym-1498440"></a>

## BuildPatchServices::FMeanValue::GetMean

Source/Runtime/Online/BuildPatchServices/Private/Core/MeanValue.h, строка 56 · function

```
double BuildPatchServices::FMeanValue::GetMean() const
```

AST · строки 56–60

```
58 Вызывает checkSlow(Count > 0)
59 Возвращает Total / Count
```

<a id="sym-1498441"></a>

## BuildPatchServices::FMeanValue::GetStd

Source/Runtime/Online/BuildPatchServices/Private/Core/MeanValue.h, строка 62 · function

```
double BuildPatchServices::FMeanValue::GetStd(double Mean) const
```

AST · строки 62–65

```
64 Возвращает FMath::Sqrt((TotalSqs / Count) - (Mean * Mean))
```

<a id="sym-1498442"></a>

## BuildPatchServices::IPlatform::~IPlatform

Source/Runtime/Online/BuildPatchServices/Private/Core/Platform.h, строка 18 · prototype

```
BuildPatchServices::IPlatform::~IPlatform()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1498443"></a>

## BuildPatchServices::IPlatform::ExecElevatedProcess

Source/Runtime/Online/BuildPatchServices/Private/Core/Platform.h, строка 28 · prototype

```
bool BuildPatchServices::IPlatform::ExecElevatedProcess(const TCHAR * URL,const TCHAR * Params,int32 * OutReturnCode)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498444"></a>

## BuildPatchServices::IPlatform::Sleep

Source/Runtime/Online/BuildPatchServices/Private/Core/Platform.h, строка 34 · prototype

```
void BuildPatchServices::IPlatform::Sleep(float Seconds)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498445"></a>

## BuildPatchServices::IPlatform::GetLastError

Source/Runtime/Online/BuildPatchServices/Private/Core/Platform.h, строка 39 · prototype

```
uint32 BuildPatchServices::IPlatform::GetLastError()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498446"></a>

## BuildPatchServices::TPlatform::ExecElevatedProcess

Source/Runtime/Online/BuildPatchServices/Private/Core/Platform.h, строка 49 · function

```
bool BuildPatchServices::TPlatform::ExecElevatedProcess(const TCHAR * URL,const TCHAR * Params,int32 * OutReturnCode)
```

Возвращает результат FPlatformProcessImpl::ExecElevatedProcess с аргументами URL, Params, OutReturnCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FPlatformProcessImpl::ExecElevatedProcess(URL, Params, OutReturnCode)
```

<a id="sym-1498447"></a>

## BuildPatchServices::TPlatform::Sleep

Source/Runtime/Online/BuildPatchServices/Private/Core/Platform.h, строка 54 · function

```
void BuildPatchServices::TPlatform::Sleep(float Seconds)
```

Передаёт управление FPlatformProcessImpl::SleepNoStats с аргументами Seconds. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает FPlatformProcessImpl::SleepNoStats(Seconds)
```

<a id="sym-1498448"></a>

## BuildPatchServices::TPlatform::GetLastError

Source/Runtime/Online/BuildPatchServices/Private/Core/Platform.h, строка 59 · function

```
uint32 BuildPatchServices::TPlatform::GetLastError()
```

Возвращает результат FPlatformMiscImpl::GetLastError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает FPlatformMiscImpl::GetLastError()
```

<a id="sym-1498449"></a>

## BuildPatchServices::FPlatformFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Core/Platform.h, строка 79 · function

```
IPlatform * BuildPatchServices::FPlatformFactory::Create()
```

AST · строки 79–82

```
81 Возвращает new FPlatform()
```

<a id="sym-1498450"></a>

## BuildPatchServices::TProcessTimer::TProcessTimer

Source/Runtime/Online/BuildPatchServices/Private/Core/ProcessTimer.h, строка 21 · function

```
BuildPatchServices::TProcessTimer::TProcessTimer()
```

AST · строки 21–28

```
22 Инициализирует — : ThreadLock() , StartCycles(0) , Cycles(0) , bIsRunning(false) , bIsPaused(false)
27 Пустое тело функции.
```

<a id="sym-1498451"></a>

## BuildPatchServices::TProcessTimer::GetSeconds

Source/Runtime/Online/BuildPatchServices/Private/Core/ProcessTimer.h, строка 34 · function

```
double BuildPatchServices::TProcessTimer::GetSeconds()
```

AST · строки 34–50

```
36 Если (bThreadSafe)
38   Вызывает ThreadLock.Lock()
40 Объявляет — double Seconds = FCyclesProvider::CyclesToSeconds(Cycles);
41 Если (bIsRunning && !bIsPaused)
43   Обновляет Seconds операцией += с FCyclesProvider::CyclesToSeconds(FCyclesProvider::GetCycles() - StartCycles)
45 Если (bThreadSafe)
47   Вызывает ThreadLock.Unlock()
49 Возвращает Seconds
```

<a id="sym-1498452"></a>

## BuildPatchServices::TProcessTimer::Start

Source/Runtime/Online/BuildPatchServices/Private/Core/ProcessTimer.h, строка 55 · function

```
void BuildPatchServices::TProcessTimer::Start()
```

AST · строки 55–73

```
57 Если (bThreadSafe)
59   Вызывает ThreadLock.Lock()
61 Если (!bIsRunning)
63   Записывает в bIsRunning значение true
64   Если (!bIsPaused)
66     Записывает в StartCycles значение FCyclesProvider::GetCycles()
69 Если (bThreadSafe)
71   Вызывает ThreadLock.Unlock()
```

<a id="sym-1498453"></a>

## BuildPatchServices::TProcessTimer::Stop

Source/Runtime/Online/BuildPatchServices/Private/Core/ProcessTimer.h, строка 78 · function

```
void BuildPatchServices::TProcessTimer::Stop()
```

AST · строки 78–96

```
80 Если (bThreadSafe)
82   Вызывает ThreadLock.Lock()
84 Если (bIsRunning)
86   Записывает в bIsRunning значение false
87   Если (!bIsPaused)
89     Обновляет Cycles операцией += с FCyclesProvider::GetCycles() - StartCycles
92 Если (bThreadSafe)
94   Вызывает ThreadLock.Unlock()
```

<a id="sym-1498454"></a>

## BuildPatchServices::TProcessTimer::SetPause

Source/Runtime/Online/BuildPatchServices/Private/Core/ProcessTimer.h, строка 102 · function

```
void BuildPatchServices::TProcessTimer::SetPause(bool bPause)
```

AST · строки 102–131

```
104 Если (bThreadSafe)
106   Вызывает ThreadLock.Lock()
108 Если (bIsPaused != bPause)
110   Записывает в bIsPaused значение bPause
111   Если (bIsPaused)
113     Если (bIsRunning)
115       Обновляет Cycles операцией += с FCyclesProvider::GetCycles() - StartCycles
116       Записывает в StartCycles значение 0
119   Иначе
121     Если (bIsRunning)
123       Записывает в StartCycles значение FCyclesProvider::GetCycles()
127 Если (bThreadSafe)
129   Вызывает ThreadLock.Unlock()
```

<a id="sym-1498455"></a>

## BuildPatchServices::TProcessTimer::Reset

Source/Runtime/Online/BuildPatchServices/Private/Core/ProcessTimer.h, строка 133 · function

```
void BuildPatchServices::TProcessTimer::Reset()
```

AST · строки 133–147

```
135 Если (bThreadSafe)
137   Вызывает ThreadLock.Lock()
139 Записывает в StartCycles значение 0
140 Записывает в Cycles значение 0
141 Записывает в bIsRunning значение false
142 Записывает в bIsPaused значение false
143 Если (bThreadSafe)
145   Вызывает ThreadLock.Unlock()
```

<a id="sym-1498456"></a>

## TRingBuffer::TRingBuffer

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 14 · prototype

```
TRingBuffer::TRingBuffer(uint32 BufferDataSize)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498481)

Комментарий исходника

```
Constructor
```

<a id="sym-1498457"></a>

## TRingBuffer::~TRingBuffer

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 19 · prototype

```
TRingBuffer::~TRingBuffer()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498482)

Комментарий исходника

```
Default Destructor
```

<a id="sym-1498458"></a>

## TRingBuffer::Empty

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 24 · prototype

```
void TRingBuffer::Empty()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498483)

Комментарий исходника

```
Clears memory and indexes
```

<a id="sym-1498459"></a>

## TRingBuffer::Enqueue

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 30 · prototype

```
void TRingBuffer::Enqueue(const DataType & Val)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498484)

Комментарий исходника

```
Pushes a data word to the end of the FIFO. WILL OVERWRITE OLDEST if full.
@param Val	The data word to push
```

<a id="sym-1498460"></a>

## TRingBuffer::Enqueue

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 37 · prototype

```
void TRingBuffer::Enqueue(const DataType * ValBuf,const uint32 & BufLen)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498485)

Комментарий исходника

```
Pushes a buffer of data words to the end of the FIFO. WILL OVERWRITE OLDEST if full.
@param ValBuf		The buffer pointer
@param BufLen		The length to copy
```

<a id="sym-1498461"></a>

## TRingBuffer::Dequeue

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 44 · prototype

```
bool TRingBuffer::Dequeue(DataType & ValOut)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498486)

Комментарий исходника

```
Take the next data word from the FIFO buffer.
@param OUT	ValOut	The variable to receive the data word
@return	true if the buffer was not empty, false otherwise.
```

<a id="sym-1498462"></a>

## TRingBuffer::Dequeue

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 52 · prototype

```
uint32 TRingBuffer::Dequeue(DataType * ValBuf,const uint32 & BufLen)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498487)

Комментарий исходника

```
Take the next set of data words from the FIFO buffer.
@param ValBuf		The buffer to receive the data
@param BufLen		The number of words requested
@return	the number of words actually copied
```

<a id="sym-1498463"></a>

## TRingBuffer::Peek

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 59 · prototype

```
bool TRingBuffer::Peek(DataType & ValOut) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498488)

Комментарий исходника

```
Get the next data word from the FIFO buffer without removing it.
@param OUT	ValOut	The variable to receive the data word
@return	true if the buffer was not empty, false otherwise.
```

<a id="sym-1498464"></a>

## TRingBuffer::Peek

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 67 · prototype

```
uint32 TRingBuffer::Peek(DataType * ValBuf,const uint32 & BufLen) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498489)

Комментарий исходника

```
Get the next set of data words from the FIFO buffer without removing them.
@param ValBuf		The buffer to receive the data
@param BufLen		The number of words requested
@return	the number of words actually copied
```

<a id="sym-1498465"></a>

## TRingBuffer::SerialCompare

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 75 · prototype

```
int32 TRingBuffer::SerialCompare(const DataType * SerialBuffer,uint32 CompareLen) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498490)

Комментарий исходника

```
Compare the memory in the FIFO to the memory in the given buffer
@param SerialBuffer	The buffer containing data to compare
@param CompareLen		The number of words to compare
@return	< 0 if data < SerialBuffer.. 0 if data == SerialBuffer... > 0 if data > SerialBuffer
```

<a id="sym-1498466"></a>

## TRingBuffer::GetShaHash

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 81 · prototype

```
void TRingBuffer::GetShaHash(FSHAHash & OutHash) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498491)

Комментарий исходника

```
Get the SHA1 hash for the data currently in the FIFO
@param OutHash	Receives the SHA hash
```

<a id="sym-1498467"></a>

## TRingBuffer::Serialize

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 87 · prototype

```
void TRingBuffer::Serialize(DataType * SerialBuffer) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498492)

Комментарий исходника

```
Serializes the internal buffer into the given buffer
@param SerialBuffer	A preallocated buffer to copy data into
```

<a id="sym-1498468"></a>

## TRingBuffer::operator []

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 94 · prototype

```
const DataType & TRingBuffer::operator [](const int32 & Index) const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498493)

Комментарий исходника

```
Square bracket operators for accessing data in the buffer by FIFO index. [0] returns the next entry in the FIFO that would get provided by Dequeue or Peek.
@param Index	The index into the FIFO buffer
@return	The data word
```

<a id="sym-1498469"></a>

## TRingBuffer::operator []

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 95 · prototype

```
DataType & TRingBuffer::operator [](const int32 & Index)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498494)

<a id="sym-1498470"></a>

## TRingBuffer::Top

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 101 · prototype

```
const DataType & TRingBuffer::Top() const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498495)

Комментарий исходника

```
Gets the last data word in the FIFO (i.e. most recently pushed).
@return	The last data word
```

<a id="sym-1498471"></a>

## TRingBuffer::Top

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 102 · prototype

```
DataType & TRingBuffer::Top()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498496)

<a id="sym-1498472"></a>

## TRingBuffer::Bottom

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 108 · prototype

```
const DataType & TRingBuffer::Bottom() const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498497)

Комментарий исходника

```
Gets the first data word in the FIFO (i.e. oldest).
@return	The first data word
```

<a id="sym-1498473"></a>

## TRingBuffer::Bottom

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 109 · prototype

```
DataType & TRingBuffer::Bottom()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498498)

<a id="sym-1498474"></a>

## TRingBuffer::TopIndex

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 115 · prototype

```
uint32 TRingBuffer::TopIndex() const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498499)

Комментарий исходника

```
Gets the buffer index that the last data word is stored in.
@return	The index of Top()
```

<a id="sym-1498475"></a>

## TRingBuffer::BottomIndex

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 121 · prototype

```
uint32 TRingBuffer::BottomIndex() const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498500)

Комментарий исходника

```
Gets the buffer index that the first data word is stored in.
@return	The index of Bottom()
```

<a id="sym-1498476"></a>

## TRingBuffer::NextIndex

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 127 · prototype

```
uint32 TRingBuffer::NextIndex() const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498501)

Комментарий исходника

```
Gets the buffer index that the next enqueued word will get stored in.
@return	The index that the next enqueued word will have
```

<a id="sym-1498477"></a>

## TRingBuffer::RingDataSize

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 133 · prototype

```
uint32 TRingBuffer::RingDataSize() const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498502)

Комментарий исходника

```
Gets the size of the data buffer.
@return	Template arg BufferDataSize
```

<a id="sym-1498478"></a>

## TRingBuffer::RingDataUsage

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 139 · prototype

```
uint32 TRingBuffer::RingDataUsage() const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498503)

Комментарий исходника

```
Gets the number of words currently in the FIFO.
@return	data size
```

<a id="sym-1498479"></a>

## TRingBuffer::TotalDataPushed

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 145 · prototype

```
uint64 TRingBuffer::TotalDataPushed() const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498504)

Комментарий исходника

```
Gets the total number of words that have been pushed through this buffer since clearing
@return	total length of data passed through
```

<a id="sym-1498480"></a>

## TRingBuffer::TRingBuffer

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 149 · prototype

```
TRingBuffer::TRingBuffer()
```

Явное объявление · строки 149–149

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1498481"></a>

## TRingBuffer::TRingBuffer

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 170 · function

```
TRingBuffer::TRingBuffer(uint32 InBufferDataSize)
```

AST · строки 170–175

```
171 Инициализирует — : BufferDataSize(InBufferDataSize)
173 Записывает в Data значение new DataType[BufferDataSize]
174 Вызывает Empty()
```

<a id="sym-1498482"></a>

## TRingBuffer::~TRingBuffer

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 178 · function

```
TRingBuffer::~TRingBuffer()
```

AST · строки 178–181

```
180 Операция — delete[] Data
```

<a id="sym-1498483"></a>

## TRingBuffer::Empty

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 184 · function

```
void TRingBuffer::Empty()
```

AST · строки 184–190

```
186 Вызывает FMemory::Memzero(Data, sizeof(DataType)* BufferDataSize)
187 Записывает в NumDataAvailable значение 0
188 Записывает в DataIndex значение 0
189 Записывает в TotalNumDataPushed значение 0
```

<a id="sym-1498484"></a>

## TRingBuffer::Enqueue

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 193 · function

```
void TRingBuffer::Enqueue(const DataType & Val)
```

AST · строки 193–204

```
195 Записывает в Data[DataIndex++] значение Val
197 Если (DataIndex == BufferDataSize)
199   Записывает в DataIndex значение 0
202 Операция — ++TotalNumDataPushed
203 Записывает в NumDataAvailable значение FMath::Clamp< uint32 >(NumDataAvailable + 1, 0, BufferDataSize)
```

<a id="sym-1498485"></a>

## TRingBuffer::Enqueue

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 207 · function

```
void TRingBuffer::Enqueue(const DataType * ValBuf,const uint32 & BufLen)
```

AST · строки 207–223

```
209 Вызывает check(BufLen <= BufferDataSize)
210 Объявляет — const uint32 FirstPartLen = BufferDataSize - DataIndex;
211 Вызывает FMemory::Memcpy(Data + DataIndex, ValBuf, sizeof(DataType)* FMath::Min(FirstPartLen, BufLen))
212 Если (FirstPartLen < BufLen)
214   Вызывает FMemory::Memcpy(Data, ValBuf + FirstPartLen, sizeof(DataType)* (BufLen - FirstPartLen))
216 Обновляет DataIndex операцией += с BufLen
217 Если (DataIndex >= BufferDataSize)
219   Обновляет DataIndex операцией -= с BufferDataSize
221 Обновляет TotalNumDataPushed операцией += с BufLen
222 Записывает в NumDataAvailable значение FMath::Clamp<uint32>(NumDataAvailable + BufLen, 0, BufferDataSize)
```

<a id="sym-1498486"></a>

## TRingBuffer::Dequeue

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 226 · function

```
bool TRingBuffer::Dequeue(DataType & ValOut)
```

AST · строки 226–237

```
228 Если (Peek(ValOut))
230   Записывает в NumDataAvailable значение FMath::Clamp< uint32 >(NumDataAvailable - 1, 0, BufferDataSize)
231   Возвращает true
233 Иначе
235   Возвращает false
```

<a id="sym-1498487"></a>

## TRingBuffer::Dequeue

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 240 · function

```
uint32 TRingBuffer::Dequeue(DataType * ValBuf,const uint32 & BufLen)
```

AST · строки 240–245

```
242 Объявляет — const uint32 DataProvided = Peek(ValBuf, BufLen);
243 Обновляет NumDataAvailable операцией -= с DataProvided
244 Возвращает DataProvided
```

<a id="sym-1498488"></a>

## TRingBuffer::Peek

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 248 · function

```
bool TRingBuffer::Peek(DataType & ValOut) const
```

AST · строки 248–259

```
250 Если (NumDataAvailable > 0)
252   Записывает в ValOut значение Bottom()
253   Возвращает true
255 Иначе
257   Возвращает false
```

<a id="sym-1498489"></a>

## TRingBuffer::Peek

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 262 · function

```
uint32 TRingBuffer::Peek(DataType * ValBuf,const uint32 & BufLen) const
```

AST · строки 262–273

```
264 Объявляет — const uint32 DataProvided = FMath::Min(BufLen, NumDataAvailable);
265 Объявляет — const uint32 BottomIdx = BottomIndex();
266 Объявляет — const uint32 BottomPartLen = BufferDataSize - BottomIdx;
267 Вызывает FMemory::Memcpy(ValBuf, Data + BottomIdx, sizeof(DataType)* FMath::Min(BottomPartLen, DataProvided))
268 Если (BottomPartLen < DataProvided)
270   Вызывает FMemory::Memcpy(ValBuf + BottomPartLen, Data, sizeof(DataType)* (DataProvided - BottomPartLen))
272 Возвращает DataProvided
```

<a id="sym-1498490"></a>

## TRingBuffer::SerialCompare

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 276 · function

```
int32 TRingBuffer::SerialCompare(const DataType * SerialBuffer,uint32 CompareLen) const
```

AST · строки 276–286

```
278 Вызывает check(CompareLen <= BufferDataSize)
279 Объявляет — const uint32 FirstPartLen = BufferDataSize - DataIndex;
280 Объявляет — int32 FirstCmp = FMemory::Memcmp(Data + BottomIndex(), SerialBuffer, sizeof(DataType)* FMath::Min(FirstPartLen, CompareLen));
281 Если (FirstCmp != 0 || FirstPartLen >= CompareLen)
283   Возвращает FirstCmp
285 Возвращает FMemory::Memcmp(Data, &SerialBuffer[FirstPartLen], sizeof(DataType)* (CompareLen - FirstPartLen))
```

<a id="sym-1498491"></a>

## TRingBuffer::GetShaHash

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 289 · function

```
void TRingBuffer::GetShaHash(FSHAHash & OutHash) const
```

AST · строки 289–300

```
291 Объявляет — const uint32 FirstPartLen = FMath::Min(BufferDataSize - DataIndex, NumDataAvailable);
292 Объявляет — FSHA1 Sha;
293 Вызывает Sha.Update(Data + BottomIndex(), sizeof(DataType) * FirstPartLen)
294 Если (FirstPartLen < NumDataAvailable)
296   Вызывает Sha.Update(Data, sizeof(DataType) * (NumDataAvailable - FirstPartLen))
298 Вызывает Sha.Final()
299 Вызывает Sha.GetHash(OutHash.Hash)
```

<a id="sym-1498492"></a>

## TRingBuffer::Serialize

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 303 · function

```
void TRingBuffer::Serialize(DataType * SerialBuffer) const
```

AST · строки 303–309

```
305 Объявляет — const uint32 BottomIdx = BottomIndex();
306 Объявляет — const uint32 BottomPartLen = BufferDataSize - BottomIdx;
307 Вызывает FMemory::Memcpy(SerialBuffer, Data + BottomIdx, sizeof(DataType)* BottomPartLen)
308 Вызывает FMemory::Memcpy(SerialBuffer + BottomPartLen, Data, sizeof(DataType)* (BufferDataSize - BottomPartLen))
```

<a id="sym-1498493"></a>

## TRingBuffer::operator []

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 312 · function

```
const DataType & TRingBuffer::operator [](const int32 & Index) const
```

Границы Ctags · строки 312–315

```
314 Возвращает Data[(BottomIndex() + Index) % BufferDataSize]
```

<a id="sym-1498494"></a>

## TRingBuffer::operator []

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 318 · function

```
DataType & TRingBuffer::operator [](const int32 & Index)
```

Границы Ctags · строки 318–321

```
320 Возвращает Data[(BottomIndex() + Index) % BufferDataSize]
```

<a id="sym-1498495"></a>

## TRingBuffer::Top

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 324 · function

```
const DataType & TRingBuffer::Top() const
```

Границы Ctags · строки 324–327

```
326 Возвращает Data[TopIndex()]
```

<a id="sym-1498496"></a>

## TRingBuffer::Top

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 330 · function

```
DataType & TRingBuffer::Top()
```

Границы Ctags · строки 330–333

```
332 Возвращает Data[TopIndex()]
```

<a id="sym-1498497"></a>

## TRingBuffer::Bottom

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 336 · function

```
const DataType & TRingBuffer::Bottom() const
```

Границы Ctags · строки 336–339

```
338 Возвращает Data[BottomIndex()]
```

<a id="sym-1498498"></a>

## TRingBuffer::Bottom

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 342 · function

```
DataType & TRingBuffer::Bottom()
```

Границы Ctags · строки 342–345

```
344 Возвращает Data[BottomIndex()]
```

<a id="sym-1498499"></a>

## TRingBuffer::TopIndex

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 348 · function

```
uint32 TRingBuffer::TopIndex() const
```

AST · строки 348–351

```
350 Возвращает (DataIndex + BufferDataSize - 1) % BufferDataSize
```

<a id="sym-1498500"></a>

## TRingBuffer::BottomIndex

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 354 · function

```
uint32 TRingBuffer::BottomIndex() const
```

AST · строки 354–357

```
356 Возвращает (DataIndex + BufferDataSize - NumDataAvailable) % BufferDataSize
```

<a id="sym-1498501"></a>

## TRingBuffer::NextIndex

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 360 · function

```
uint32 TRingBuffer::NextIndex() const
```

AST · строки 360–363

```
362 Возвращает DataIndex
```

<a id="sym-1498502"></a>

## TRingBuffer::RingDataSize

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 366 · function

```
uint32 TRingBuffer::RingDataSize() const
```

AST · строки 366–369

```
368 Возвращает BufferDataSize
```

<a id="sym-1498503"></a>

## TRingBuffer::RingDataUsage

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 372 · function

```
uint32 TRingBuffer::RingDataUsage() const
```

AST · строки 372–375

```
374 Возвращает NumDataAvailable
```

<a id="sym-1498504"></a>

## TRingBuffer::TotalDataPushed

Source/Runtime/Online/BuildPatchServices/Private/Core/RingBuffer.h, строка 378 · function

```
uint64 TRingBuffer::TotalDataPushed() const
```

AST · строки 378–381

```
380 Возвращает TotalNumDataPushed
```

<a id="sym-1498505"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogChunkData,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1498506"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogChunkData,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1498507"></a>

## BuildPatchServices::ToString

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 34 · function

```
const TCHAR * BuildPatchServices::ToString(const EChunkLoadResult & ChunkLoadResult)
```

AST · строки 34–63

```
36 Выбор ветви — switch (ChunkLoadResult)
38   Ветка EChunkLoadResult::Success
39     Возвращает TEXT("Success")
40   Ветка EChunkLoadResult::OpenFileFail
41     Возвращает TEXT("OpenFileFail")
42   Ветка EChunkLoadResult::BadArchive
43     Возвращает TEXT("BadArchive")
44   Ветка EChunkLoadResult::CorruptHeader
45     Возвращает TEXT("CorruptHeader")
46   Ветка EChunkLoadResult::IncorrectFileSize
47     Возвращает TEXT("IncorrectFileSize")
48   Ветка EChunkLoadResult::UnsupportedStorage
49     Возвращает TEXT("UnsupportedStorage")
50   Ветка EChunkLoadResult::MissingHashInfo
51     Возвращает TEXT("MissingHashInfo")
52   Ветка EChunkLoadResult::SerializationError
53     Возвращает TEXT("SerializationError")
54   Ветка EChunkLoadResult::DecompressFailure
55     Возвращает TEXT("DecompressFailure")
56   Ветка EChunkLoadResult::HashCheckFailed
57     Возвращает TEXT("HashCheckFailed")
58   Ветка EChunkLoadResult::Aborted
59     Возвращает TEXT("Aborted")
60   Ветка default
61     Возвращает TEXT("Unknown")
```

<a id="sym-1498508"></a>

## BuildPatchServices::ToString

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 65 · function

```
const TCHAR * BuildPatchServices::ToString(const EChunkSaveResult & ChunkSaveResult)
```

AST · строки 65–85

```
67 Операция — static_assert((uint32)EChunkSaveResult::InvalidOrMax == 6, "Please adjust the switch below for new values.");
68 Выбор ветви — switch (ChunkSaveResult)
70   Ветка EChunkSaveResult::Success
71     Возвращает TEXT("Success")
72   Ветка EChunkSaveResult::FileCreateFail
73     Возвращает TEXT("FileCreateFail")
74   Ветка EChunkSaveResult::BadArchive
75     Возвращает TEXT("BadArchive")
76   Ветка EChunkSaveResult::SerializationError
77     Возвращает TEXT("SerializationError")
78   Ветка EChunkSaveResult::MissingEncryptionKey
79     Возвращает TEXT("MissingEncryptionKey")
80   Ветка EChunkSaveResult::EncryptionFail
81     Возвращает TEXT("EncryptionFail")
82   Ветка default
83     Возвращает TEXT("Unknown")
```

<a id="sym-1498509"></a>

## BuildPatchServices::ConsideredFailure

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 87 · function

```
bool BuildPatchServices::ConsideredFailure(const EChunkLoadResult & ChunkLoadResult)
```

AST · строки 87–90

```
89 Возвращает ChunkLoadResult != EChunkLoadResult::Success && ChunkLoadResult != EChunkLoadResult::MissingSecretKey
```

<a id="sym-1498510"></a>

## BuildPatchServices::ConsideredFailure

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 92 · function

```
bool BuildPatchServices::ConsideredFailure(const EChunkSaveResult & ChunkSaveResult)
```

Результат определяет оператор != для левого операнда ChunkSaveResult и правого операнда EChunkSaveResult::Success.

AST · строки 92–95

```
94 Возвращает ChunkSaveResult != EChunkSaveResult::Success
```

<a id="sym-1498511"></a>

## BuildPatchServices::HeaderHelpers::ZeroHeader

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 133 · function

```
void BuildPatchServices::HeaderHelpers::ZeroHeader(FChunkHeader & Header)
```

Передаёт управление FMemory::Memzero с аргументами Header. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает FMemory::Memzero(Header)
```

<a id="sym-1498512"></a>

## BuildPatchServices::HeaderHelpers::ZeroHeader

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 138 · function

```
void BuildPatchServices::HeaderHelpers::ZeroHeader(FChunkDatabaseHeader & Header)
```

AST · строки 138–144

```
140 Записывает в Header.Version значение 0
141 Записывает в Header.HeaderSize значение 0
142 Записывает в Header.DataSize значение 0
143 Вызывает Header.Contents.Empty()
```

<a id="sym-1498513"></a>

## BuildPatchServices::HeaderHelpers::FeatureLevelToChunkVersion

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 146 · function

```
EChunkVersion BuildPatchServices::HeaderHelpers::FeatureLevelToChunkVersion(EFeatureLevel FeatureLevel)
```

AST · строки 146–183

```
148 Операция — static_assert((uint32)EFeatureLevel::Latest == 24, "Please adjust the switch below for new feature levels.");
149 Выбор ветви — switch (FeatureLevel)
151   Ветка BuildPatchServices::EFeatureLevel::Original
152   Ветка BuildPatchServices::EFeatureLevel::CustomFields
153   Ветка BuildPatchServices::EFeatureLevel::StartStoringVersion
154   Ветка BuildPatchServices::EFeatureLevel::DataFileRenames
155   Ветка BuildPatchServices::EFeatureLevel::StoresIfChunkOrFileData
156   Ветка BuildPatchServices::EFeatureLevel::StoresDataGroupNumbers
157   Ветка BuildPatchServices::EFeatureLevel::ChunkCompressionSupport
158   Ветка BuildPatchServices::EFeatureLevel::StoresPrerequisitesInfo
159   Ветка BuildPatchServices::EFeatureLevel::StoresChunkFileSizes
160   Ветка BuildPatchServices::EFeatureLevel::StoredAsCompressedUClass
161   Ветка BuildPatchServices::EFeatureLevel::UNUSED_0
162   Ветка BuildPatchServices::EFeatureLevel::UNUSED_1
163     Возвращает EChunkVersion::Original
164   Ветка BuildPatchServices::EFeatureLevel::StoresChunkDataShaHashes
165   Ветка BuildPatchServices::EFeatureLevel::StoresPrerequisiteIds
166     Возвращает EChunkVersion::StoresShaAndHashType
167   Ветка BuildPatchServices::EFeatureLevel::StoredAsBinaryData
168   Ветка BuildPatchServices::EFeatureLevel::VariableSizeChunksWithoutWindowSizeChunkInfo
169   Ветка BuildPatchServices::EFeatureLevel::VariableSizeChunks
170   Ветка BuildPatchServices::EFeatureLevel::UsesRuntimeGeneratedBuildId
171   Ветка BuildPatchServices::EFeatureLevel::UsesBuildTimeGeneratedBuildId
172   Ветка BuildPatchServices::EFeatureLevel::StoresFileMD5HashesAndMIMEType
173   Ветка BuildPatchServices::EFeatureLevel::StoresFileSHA256Hashes
174   Ветка BuildPatchServices::EFeatureLevel::StoresUninstallActions
175     Возвращает EChunkVersion::StoresDataSizeUncompressed
176   Ветка BuildPatchServices::EFeatureLevel::ChunkEncryptionSupport
177   Ветка BuildPatchServices::EFeatureLevel::ChunksStoredBySecret
178   Ветка BuildPatchServices::EFeatureLevel::ManifestEncryptionSupport
179     Возвращает EChunkVersion::StoresEncryptionData
181 Вызывает checkf(false, TEXT("Unhandled FeatureLevel %s"), LexToString(FeatureLevel))
182 Возвращает EChunkVersion::Invalid
```

<a id="sym-1498514"></a>

## BuildPatchServices::FChunkHeader::FChunkHeader

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 186 · function

```
BuildPatchServices::FChunkHeader::FChunkHeader()
```

AST · строки 186–195

```
187 Инициализирует — : Version((uint32)EChunkVersion::Latest) , HeaderSize(ChunkHeaderVersionSizes[(uint32)EChunkVersion::Latest]) , DataSizeCompressed(0) , DataSizeUncompressed(1024 * 1024) , StoredAs(EChunkStorageFlags::RawData) , HashType(EChunkHashFlags::RollingPoly64) , RollingHash(0)
194 Пустое тело функции.
```

<a id="sym-1498515"></a>

## BuildPatchServices::operator <<

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 197 · function

```
FArchive & BuildPatchServices::operator <<(FArchive & Ar,FChunkHeader & Header)
```

Границы Ctags · строки 197–290

```
199 Если (Ar.IsError())
201   Возвращает Ar
204 Объявляет — const int64 StartPos = Ar.Tell();
205 Объявляет — const int64 ArchiveSizeLeft = Ar.TotalSize() - StartPos;
206 Объявляет — uint32 ExpectedSerializedBytes = 0;
208 Объявляет — bool bSuccess = Ar.IsSaving() || (ArchiveSizeLeft >= ChunkHeaderVersionSizes[(uint32)EChunkVersion::Original]);
209 Если (bSuccess)
211   Записывает в Header.HeaderSize значение ChunkHeaderVersionSizes[Header.Version]
212   Объявляет — uint32 Magic = CHUNK_HEADER_MAGIC;
213   Объявляет — uint8 StoredAs = (uint8)Header.StoredAs;
214   Операция — Ar << Magic << Header.Version << Header.HeaderSize << Header.DataSizeCompressed << Header.Guid << Header.RollingHash << StoredAs
221   Записывает в Header.StoredAs значение (EChunkStorageFlags)StoredAs
222   Записывает в bSuccess значение Magic == CHUNK_HEADER_MAGIC && !Ar.IsError()
223   Записывает в ExpectedSerializedBytes значение ChunkHeaderVersionSizes[(uint32)EChunkVersion::Original]
226   Если (bSuccess && Header.Version >= (uint32)EChunkVersion::StoresShaAndHashType)
228     Записывает в bSuccess значение Ar.IsSaving() || (ArchiveSizeLeft >= ChunkHeaderVersionSizes[(uint32)EChunkVersion::StoresShaAndHashType])
229     Если (bSuccess)
231       Объявляет — uint8 HashType = (uint8)Header.HashType;
232       Вызывает Ar.Serialize(Header.SHAHash.Hash, FSHA1::DigestSize)
233       Операция — Ar << HashType
234       Записывает в Header.HashType значение (EChunkHashFlags)HashType
235       Записывает в bSuccess значение !Ar.IsError()
237     Записывает в ExpectedSerializedBytes значение ChunkHeaderVersionSizes[(uint32)EChunkVersion::StoresShaAndHashType]
241   Если (bSuccess && Header.Version >= (uint32)EChunkVersion::StoresDataSizeUncompressed)
243     Записывает в bSuccess значение Ar.IsSaving() || (ArchiveSizeLeft >= ChunkHeaderVersionSizes[(uint32)EChunkVersion::StoresDataSizeUncompressed])
244     Если (bSuccess)
246       Операция — Ar << Header.DataSizeUncompressed
247       Записывает в bSuccess значение !Ar.IsError()
249     Записывает в ExpectedSerializedBytes значение ChunkHeaderVersionSizes[(uint32)EChunkVersion::StoresDataSizeUncompressed]
253   Если (bSuccess && Header.Version >= (uint32)EChunkVersion::StoresEncryptionData)
255     Записывает в bSuccess значение Ar.IsSaving() || (ArchiveSizeLeft >= ChunkHeaderVersionSizes[(uint32)EChunkVersion::StoresEncryptionData])
256     Если (bSuccess)
258       Операция — Ar << Header.EncryptionSecretId
259       Вызывает Ar.Serialize(Header.AESAuthTag.AuthTag, AES256_GCM_AuthTagSizeInBytes)
260       Записывает в bSuccess значение !Ar.IsError()
262     Записывает в ExpectedSerializedBytes значение ChunkHeaderVersionSizes[(uint32)EChunkVersion::StoresEncryptionData]
268 Записывает в bSuccess значение bSuccess && (Ar.Tell() - StartPos) == ExpectedSerializedBytes
270 Если (bSuccess)
273   Объявляет — const int64 DataLocation = StartPos + Header.HeaderSize;
274   Если (Ar.Tell() != DataLocation)
276     Вызывает Ar.Seek(DataLocation)
279 Иначе
282   Если (Ar.IsLoading())
284     Вызывает HeaderHelpers::ZeroHeader(Header)
286   Вызывает Ar.SetError()
289 Возвращает Ar
```

<a id="sym-1498516"></a>

## BuildPatchServices::FChunkPart::FChunkPart

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 294 · function

```
BuildPatchServices::FChunkPart::FChunkPart()
```

AST · строки 294–299

```
295 Инициализирует — : Guid() , Offset(0) , Size(0)
298 Пустое тело функции.
```

<a id="sym-1498517"></a>

## BuildPatchServices::FChunkPart::FChunkPart

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 301 · function

```
BuildPatchServices::FChunkPart::FChunkPart(const FGuid & InGuid,const uint32 InOffset,const uint32 InSize)
```

AST · строки 301–306

```
302 Инициализирует — : Guid(InGuid) , Offset(InOffset) , Size(InSize)
305 Пустое тело функции.
```

<a id="sym-1498518"></a>

## BuildPatchServices::operator <<

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 308 · function

```
FArchive & BuildPatchServices::operator <<(FArchive & Ar,FChunkPart & ChunkPart)
```

Границы Ctags · строки 308–340

```
310 Если (Ar.IsError())
312   Возвращает Ar
315 Объявляет — const int64 StartPos = Ar.Tell();
316 Объявляет — uint32 DataSize = 0;
318 Операция — Ar << DataSize
319 Операция — Ar << ChunkPart.Guid
320 Операция — Ar << ChunkPart.Offset
321 Операция — Ar << ChunkPart.Size
324 Если (!Ar.IsError() && Ar.IsSaving())
326   Объявляет — const int64 EndPos = Ar.Tell();
327   Записывает в DataSize значение EndPos - StartPos
328   Вызывает Ar.Seek(StartPos)
329   Операция — Ar << DataSize
330   Вызывает Ar.Seek(EndPos)
334 Объявляет — const int64 DataLocation = StartPos + DataSize;
335 Если (Ar.Tell() != DataLocation)
337   Вызывает Ar.Seek(DataLocation)
339 Возвращает Ar
```

<a id="sym-1498519"></a>

## BuildPatchServices::FFileChunkPart::FFileChunkPart

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 344 · function

```
BuildPatchServices::FFileChunkPart::FFileChunkPart()
```

AST · строки 344–349

```
345 Инициализирует — : Filename() , FileOffset(0) , ChunkPart()
348 Пустое тело функции.
```

<a id="sym-1498520"></a>

## BuildPatchServices::FChunkDatabaseHeader::FChunkDatabaseHeader

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 375 · function

```
BuildPatchServices::FChunkDatabaseHeader::FChunkDatabaseHeader()
```

AST · строки 375–380

```
376 Инициализирует — : Version((uint32)EChunkDatabaseVersion::Latest) , HeaderSize(ChunkDatabaseHeaderVersionSizes[(uint32)EChunkDatabaseVersion::Latest]) , Contents()
379 Пустое тело функции.
```

<a id="sym-1498521"></a>

## BuildPatchServices::operator <<

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 382 · function

```
FArchive & BuildPatchServices::operator <<(FArchive & Ar,FChunkDatabaseHeader & Header)
```

Границы Ctags · строки 382–447

```
384 Если (Ar.IsError())
386   Возвращает Ar
389 Объявляет — const int64 StartPos = Ar.Tell();
390 Объявляет — const int64 ArchiveSizeLeft = Ar.TotalSize() - StartPos;
391 Объявляет — uint32 ExpectedSerializedBytes = 0;
393 Объявляет — bool bSuccess = Ar.IsSaving() || (ArchiveSizeLeft >= ChunkDatabaseHeaderVersionSizes[(uint32)EChunkDatabaseVersion::Original]);
394 Если (bSuccess)
396   Объявляет — uint32 Magic = CHUNKDB_HEADER_MAGIC;
398   Объявляет — static const uint32 ChunkEntrySize = 28;
399   Объявляет — int32 ChunkCount = Header.Contents.Num();
400   Записывает в Header.HeaderSize значение ChunkDatabaseHeaderVersionSizes[(uint32)EChunkDatabaseVersion::Original] + (ChunkCount * ChunkEntrySize)
401   Операция — Ar << Magic << Header.Version << Header.HeaderSize << Header.DataSize << ChunkCount
406   Записывает в bSuccess значение Magic == CHUNKDB_HEADER_MAGIC && !Ar.IsError()
407   Записывает в ExpectedSerializedBytes значение ChunkDatabaseHeaderVersionSizes[(uint32)EChunkDatabaseVersion::Original]
410   Если (bSuccess)
412     Вызывает Header.Contents.SetNumZeroed(ChunkCount)
413     Цикл — for (int32 ChunkIdx = 0; ChunkIdx < ChunkCount; ++ChunkIdx)
415       Объявляет — FChunkLocation& Location = Header.Contents[ChunkIdx];
416       Операция — Ar << Location.ChunkId << Location.ByteStart << Location.ByteSize
420     Обновляет ExpectedSerializedBytes операцией += с ChunkCount * ChunkEntrySize
426 Записывает в bSuccess значение bSuccess && (Ar.Tell() - StartPos) == ExpectedSerializedBytes
428 Если (bSuccess)
431   Объявляет — const int64 DataLocation = StartPos + Header.HeaderSize;
432   Если (Ar.Tell() != DataLocation)
434     Вызывает Ar.Seek(DataLocation)
437 Иначе
440   Если (Ar.IsLoading())
442     Вызывает HeaderHelpers::ZeroHeader(Header)
446 Возвращает Ar
```

<a id="sym-1498522"></a>

## BuildPatchServices::FScopeLockedChunkData::FScopeLockedChunkData

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 450 · function

```
BuildPatchServices::FScopeLockedChunkData::FScopeLockedChunkData(IChunkDataAccess * InChunkDataAccess)
```

AST · строки 450–454

```
451 Инициализирует — : ChunkDataAccess(InChunkDataAccess)
453 Вызывает ChunkDataAccess->GetDataLock(&ChunkData, &ChunkHeader)
```

<a id="sym-1498523"></a>

## BuildPatchServices::FScopeLockedChunkData::~FScopeLockedChunkData

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 456 · function

```
BuildPatchServices::FScopeLockedChunkData::~FScopeLockedChunkData()
```

Передаёт управление ChunkDataAccess->ReleaseDataLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 456–459

```
458 Вызывает ChunkDataAccess->ReleaseDataLock()
```

<a id="sym-1498524"></a>

## BuildPatchServices::FScopeLockedChunkData::GetHeader

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 461 · function

```
BuildPatchServices::FChunkHeader * BuildPatchServices::FScopeLockedChunkData::GetHeader() const
```

AST · строки 461–464

```
463 Возвращает ChunkHeader
```

<a id="sym-1498525"></a>

## BuildPatchServices::FScopeLockedChunkData::GetData

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 466 · function

```
uint8 * BuildPatchServices::FScopeLockedChunkData::GetData() const
```

AST · строки 466–469

```
468 Возвращает ChunkData
```

<a id="sym-1498526"></a>

## BuildPatchServices::FChunkDataAccess::FChunkDataAccess

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 475 · function

```
BuildPatchServices::FChunkDataAccess::FChunkDataAccess(uint32 DataSize)
```

AST · строки 475–479

```
477 Вызывает ChunkData.Reserve(DataSize)
478 Вызывает ChunkData.SetNumUninitialized(DataSize)
```

<a id="sym-1498527"></a>

## BuildPatchServices::FChunkDataAccess::~FChunkDataAccess

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 481 · function

```
BuildPatchServices::FChunkDataAccess::~FChunkDataAccess()
```

AST · строки 481–483

```
482 Пустое тело функции.
```

<a id="sym-1498528"></a>

## BuildPatchServices::FChunkDataAccess::GetDataLock

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 486 · function

```
void BuildPatchServices::FChunkDataAccess::GetDataLock(uint8 ** OutChunkData,FChunkHeader ** OutChunkHeader)
```

AST · строки 486–497

```
488 Вызывает ThreadLock.Lock()
489 Если (OutChunkData)
491   Записывает в (*OutChunkData) значение ChunkData.GetData()
493 Если (OutChunkHeader)
495   Записывает в (*OutChunkHeader) значение &ChunkHeader
```

<a id="sym-1498529"></a>

## BuildPatchServices::FChunkDataAccess::GetDataLock

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 498 · function

```
void BuildPatchServices::FChunkDataAccess::GetDataLock(const uint8 ** OutChunkData,const FChunkHeader ** OutChunkHeader) const
```

AST · строки 498–509

```
500 Вызывает ThreadLock.Lock()
501 Если (OutChunkData)
503   Записывает в (*OutChunkData) значение ChunkData.GetData()
505 Если (OutChunkHeader)
507   Записывает в (*OutChunkHeader) значение &ChunkHeader
```

<a id="sym-1498530"></a>

## BuildPatchServices::FChunkDataAccess::ReleaseDataLock

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 510 · function

```
void BuildPatchServices::FChunkDataAccess::ReleaseDataLock() const
```

Передаёт управление ThreadLock.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 510–513

```
512 Вызывает ThreadLock.Unlock()
```

<a id="sym-1498531"></a>

## BuildPatchServices::FChunkDataAccessFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 522 · function

```
IChunkDataAccess * BuildPatchServices::FChunkDataAccessFactory::Create(uint32 DataSize)
```

AST · строки 522–525

```
524 Возвращает new FChunkDataAccess(DataSize)
```

<a id="sym-1498532"></a>

## BuildPatchServices::FChunkDataSerialization::FChunkDataSerialization

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 534 · function

```
BuildPatchServices::FChunkDataSerialization::FChunkDataSerialization(IFileSystem * InFileSystem,ICrypto * InCrypto,FChunkDataSerializationConfig InConfig)
```

AST · строки 534–550

```
535 Инициализирует — : FileSystem(InFileSystem) , Crypto(InCrypto) , Config(InConfig) , WriteEncryptionSecretKey(Config.EncryptionSecrets.Find(Config.WriteEncryptionSecretId))
542 Вызывает GConfig->GetInt64(TEXT("BuildPatchTool"), TEXT("MinCompressionBytes"), MinCompressionBytes, GEngineIni)
543 Вызывает GConfig->GetInt(TEXT("BuildPatchTool"), TEXT("MinCompressionPct"), MinCompressionPct, GEngineIni)
545 Вызывает FParse::Value(FCommandLine::Get(), TEXT("MinCompressionPct="), MinCompressionPct)
546 Вызывает FParse::Value(FCommandLine::Get(), TEXT("MinCompressionBytes="), MinCompressionBytes)
548 Вызывает UE_LOGF(LogChunkData, Display, "Using MinCompressionPct=%d", MinCompressionPct)
549 Вызывает UE_LOGF(LogChunkData, Display, "Using MinCompressionBytes=%lld", MinCompressionBytes)
```

<a id="sym-1498533"></a>

## BuildPatchServices::FChunkDataSerialization::~FChunkDataSerialization

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 552 · function

```
BuildPatchServices::FChunkDataSerialization::~FChunkDataSerialization()
```

AST · строки 552–554

```
553 Пустое тело функции.
```

<a id="sym-1498534"></a>

## BuildPatchServices::FChunkDataSerialization::CheckChunkHash

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 556 · function

```
bool BuildPatchServices::FChunkDataSerialization::CheckChunkHash(const FChunkHeader & Header,const void * Data,uint64 DataLen)
```

AST · строки 556–573

```
559 Если (EnumHasAnyFlags(Header.HashType, EChunkHashFlags::Sha1))
561   Объявляет — FSHAHash ShaHashCheck;
562   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Chunk_ShaHash)
563   Вызывает FSHA1::HashBuffer(Data, DataLen, ShaHashCheck.Hash)
564   Возвращает ShaHashCheck == Header.SHAHash
567 Если (EnumHasAnyFlags(Header.HashType, EChunkHashFlags::RollingPoly64))
569   Возвращает Header.RollingHash == FRollingHash::GetHashForDataSet((const uint8*)Data, DataLen)
572 Возвращает false
```

<a id="sym-1498535"></a>

## BuildPatchServices::FChunkDataSerialization::ValidateAndRead

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 576 · function

```
bool BuildPatchServices::FChunkDataSerialization::ValidateAndRead(FArchive & InArchive,FMutableMemoryView InDestinationBuffer,FChunkHeader & OutHeader,FUniqueBuffer & OutCompressedBuffer) const
```

AST · строки 576–618

```
579 Операция — InArchive << OutHeader
581 Если (!OutHeader.Guid.IsValid() || // Must have a valid guid (!EnumHasAnyFlags(OutHeader.HashType, EChunkHashFlags::RollingPoly64) && !EnumHasAnyFlags(OutHeader.HashType, EChunkHashFlags::Sha1)) || // Must have a valid hash (InDestinationBuffer.GetSize() > OutHeader.DataSizeUncompressed))
585   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Failed to validate chunk. Header reported Guid=%ls HashType=%d StoredAs=%d UncompressedSize=%d DestinationSize=%llu", *WriteToString<64>(OutHeader.Guid), EnumToUnderlyingType(OutHeader.HashType), EnumToUnderlyingType(OutHeader.StoredAs), OutHeader.DataSizeUncompressed, InDestinationBuffer.GetSize())
591   Возвращает false
597 Объявляет — uint64 ReadSize;
598 Если (OutHeader.StoredAs == EChunkStorageFlags::RawData && InDestinationBuffer.GetSize() == OutHeader.DataSizeUncompressed)
601   Записывает в ReadSize значение InDestinationBuffer.GetSize()
602   Вызывает InArchive.Serialize(InDestinationBuffer.GetData(), InDestinationBuffer.GetSize())
604 Иначе
607   Записывает в ReadSize значение OutHeader.DataSizeCompressed
608   Записывает в OutCompressedBuffer значение FUniqueBuffer::Alloc(OutHeader.DataSizeCompressed)
609   Вызывает InArchive.Serialize(OutCompressedBuffer.GetData(), OutCompressedBuffer.GetSize())
612 Если (InArchive.IsError())
614   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Archive error while deserializing chunk %ls, ReadSize = %llu", *WriteToString<64>(OutHeader.Guid), ReadSize)
615   Возвращает false
617 Возвращает true
```

<a id="sym-1498536"></a>

## BuildPatchServices::FChunkDataSerialization::DecompressAndDecryptValidatedRead

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 620 · function

```
bool BuildPatchServices::FChunkDataSerialization::DecompressAndDecryptValidatedRead(const FChunkHeader & InHeader,FMutableMemoryView InDestinationBuffer,const FUniqueBuffer & InCompressedBuffer) const
```

AST · строки 620–709

```
622 Объявляет — FMutableMemoryView UseDestinationBuffer = InDestinationBuffer;
623 Объявляет — FMemoryView UseCompressedBuffer = InCompressedBuffer.GetView();
624 Объявляет — TArray<uint8> DecryptedData;
626 Объявляет — FUniqueBuffer TempDestinationBuffer;
627 Если (InHeader.DataSizeUncompressed != InDestinationBuffer.GetSize())
629   Записывает в TempDestinationBuffer значение FUniqueBuffer::Alloc(InHeader.DataSizeUncompressed)
630   Записывает в UseDestinationBuffer значение TempDestinationBuffer.GetView()
634 Если (EnumHasAllFlags(InHeader.StoredAs, EChunkStorageFlags::Encrypted))
636   Объявляет — const TArray<uint8>* EncryptionSecretKey = Config.EncryptionSecrets.Find(InHeader.EncryptionSecretId);
638   Если (EncryptionSecretKey == nullptr)
640     Вызывает UE_LOGF(LogChunkData, Error, "Decryption failed for chunk: %ls EncryptionSecretKey is empty.", *InHeader.Guid.ToString())
641     Возвращает false
645   Объявляет — const uint8* CompressedData = (const uint8*)InCompressedBuffer.GetData();
646   Объявляет — TArrayView<const uint8> Ciphertext(CompressedData, InCompressedBuffer.GetSize());
647   Объявляет — TArrayView<const uint8> InitializationVector(InHeader.SHAHash.Hash, AES256_GCM_InitializationVectorSizeInBytes);
648   Объявляет — TArrayView<const uint8> AESAuthTag(InHeader.AESAuthTag.AuthTag, AES256_GCM_AuthTagSizeInBytes);
649   Объявляет — bool bDecryptResult = false;
650   Объявляет — uint64 DecryptStartCycles = FStatsCollector::GetCycles();
651   Записывает в DecryptedData значение Crypto->Decrypt_AES_256_GCM(Ciphertext, *EncryptionSecretKey, InitializationVector, AESAuthTag, bDecryptResult)
653   Если (bDecryptResult)
655     Записывает в UseCompressedBuffer значение FMemoryView(DecryptedData.GetData(), DecryptedData.Num())
657   Иначе
659     Вызывает UE_LOGF(LogChunkData, Error, "Decryption failed for chunk: %ls (EncryptionSecretId=\"%ls\").", *InHeader.Guid.ToString(), *InHeader.EncryptionSecretId.ToString())
660     Возвращает false
664 Если (EnumHasAnyFlags(InHeader.StoredAs, EChunkStorageFlags::Compressed))
666   Если (!FCompression::UncompressMemory( NAME_Zlib, UseDestinationBuffer.GetData(), UseDestinationBuffer.GetSize(), UseCompressedBuffer.GetData(), UseCompressedBuffer.GetSize()))
673     Возвращает false
676 Иначе
676   Если (EnumHasAnyFlags(InHeader.StoredAs, EChunkStorageFlags::Encrypted))
679     Вызывает FMemory::Memcpy(UseDestinationBuffer.GetData(), UseCompressedBuffer.GetData(), FMath::Min(UseDestinationBuffer.GetSize(), UseCompressedBuffer.GetSize()))
684 Объявляет — FMemoryView HashCheckBuffer;
685 Если ((InHeader.StoredAs == EChunkStorageFlags::RawData) && (InHeader.DataSizeUncompressed != InDestinationBuffer.GetSize()))
688   Записывает в HashCheckBuffer значение InCompressedBuffer.GetView()
690 Иначе
692   Записывает в HashCheckBuffer значение UseDestinationBuffer
695 Объявляет — bool bHashMatches = CheckChunkHash(InHeader, HashCheckBuffer.GetData(), HashCheckBuffer.GetSize());
696 Если (bHashMatches && InHeader.DataSizeUncompressed != InDestinationBuffer.GetSize())
699   Если (InDestinationBuffer.GetSize() > TempDestinationBuffer.GetSize())
701     Вызывает UE_LOGF(LogChunkData, Error, "Invalid destination buffer size for chunk %ls", *WriteToString<64>(InHeader.Guid))
702     Возвращает false
705   Вызывает FMemory::Memcpy(InDestinationBuffer.GetData(), HashCheckBuffer.GetData(), InDestinationBuffer.GetSize())
708 Возвращает bHashMatches
```

<a id="sym-1498537"></a>

## BuildPatchServices::FChunkDataSerialization::LoadFromFile

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 711 · function

```
IChunkDataAccess * BuildPatchServices::FChunkDataSerialization::LoadFromFile(const FString & Filename,EChunkLoadResult & OutLoadResult) const
```

AST · строки 711–729

```
713 Объявляет — IChunkDataAccess* ChunkData = nullptr;
715 Объявляет — TUniquePtr<FArchive> FileReader(FileSystem->CreateFileReader(*Filename));
716 Объявляет — bool bSuccess = FileReader.IsValid();
717 Если (bSuccess)
719   Записывает в ChunkData значение Load(*FileReader, OutLoadResult)
721   Вызывает FileReader->Close()
723 Иначе
725   Записывает в OutLoadResult значение EChunkLoadResult::OpenFileFail
728 Возвращает ChunkData
```

<a id="sym-1498538"></a>

## BuildPatchServices::FChunkDataSerialization::LoadFromMemory

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 731 · function

```
IChunkDataAccess * BuildPatchServices::FChunkDataSerialization::LoadFromMemory(const TArray<uint8> & Memory,EChunkLoadResult & OutLoadResult) const
```

AST · строки 731–735

```
733 Объявляет — FMemoryReader MemoryReader(Memory);
734 Возвращает Load(MemoryReader, OutLoadResult)
```

<a id="sym-1498539"></a>

## BuildPatchServices::FChunkDataSerialization::LoadFromArchive

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 737 · function

```
IChunkDataAccess * BuildPatchServices::FChunkDataSerialization::LoadFromArchive(FArchive & Archive,EChunkLoadResult & OutLoadResult) const
```

AST · строки 737–749

```
739 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Chunk_LoadFromArchive)
740 Если (Archive.IsLoading())
742   Возвращает Load(Archive, OutLoadResult)
744 Иначе
746   Записывает в OutLoadResult значение EChunkLoadResult::BadArchive
747   Возвращает nullptr
```

<a id="sym-1498540"></a>

## BuildPatchServices::FChunkDataSerialization::SaveToFile

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 751 · function

```
EChunkSaveResult BuildPatchServices::FChunkDataSerialization::SaveToFile(const FString & Filename,IChunkDataAccess * ChunkDataAccess) const
```

AST · строки 751–764

```
753 Объявляет — EChunkSaveResult SaveResult;
754 Объявляет — TUniquePtr<FArchive> FileOut(FileSystem->CreateFileWriter(*Filename));
755 Если (FileOut.IsValid())
757   Записывает в SaveResult значение SaveToArchive(*FileOut, ChunkDataAccess)
759 Иначе
761   Записывает в SaveResult значение EChunkSaveResult::FileCreateFail
763 Возвращает SaveResult
```

<a id="sym-1498541"></a>

## BuildPatchServices::FChunkDataSerialization::SaveToMemory

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 766 · function

```
EChunkSaveResult BuildPatchServices::FChunkDataSerialization::SaveToMemory(TArray<uint8> & Memory,IChunkDataAccess * ChunkDataAccess) const
```

AST · строки 766–770

```
768 Объявляет — FMemoryWriter MemoryWriter(Memory);
769 Возвращает Save(MemoryWriter, ChunkDataAccess, true)
```

<a id="sym-1498542"></a>

## BuildPatchServices::FChunkDataSerialization::SaveToArchive

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 772 · function

```
EChunkSaveResult BuildPatchServices::FChunkDataSerialization::SaveToArchive(FArchive & Archive,IChunkDataAccess * ChunkDataAccess) const
```

AST · строки 772–782

```
774 Если (Archive.IsSaving())
776   Возвращает Save(Archive, ChunkDataAccess, true)
778 Иначе
780   Возвращает EChunkSaveResult::BadArchive
```

<a id="sym-1498543"></a>

## BuildPatchServices::FChunkDataSerialization::SaveToArchiveUncompressed

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 784 · function

```
EChunkSaveResult BuildPatchServices::FChunkDataSerialization::SaveToArchiveUncompressed(FArchive & Archive,IChunkDataAccess * ChunkDataAccess) const
```

AST · строки 784–794

```
786 Если (Archive.IsSaving())
788   Возвращает Save(Archive, ChunkDataAccess, false)
790 Иначе
792   Возвращает EChunkSaveResult::BadArchive
```

<a id="sym-1498544"></a>

## BuildPatchServices::FChunkDataSerialization::InjectShaToChunkData

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 796 · function

```
bool BuildPatchServices::FChunkDataSerialization::InjectShaToChunkData(TArray<uint8> & Memory,const FSHAHash & ShaHashData) const
```

AST · строки 796–825

```
798 Объявляет — const uint32 StoresShaAndHashTypeUint = (uint32)EChunkVersion::StoresShaAndHashType;
799 Объявляет — FMemoryReader MemoryReader(Memory);
801 Объявляет — FChunkHeader Header;
802 Операция — MemoryReader << Header
803 Если (MemoryReader.IsError())
805   Возвращает false
808 Если (EnumHasAnyFlags(Header.HashType, EChunkHashFlags::Sha1))
810   Возвращает true
813 Объявляет — FMemoryWriter MemoryWriter(Memory);
814 Вызывает EnumAddFlags(Header.HashType, EChunkHashFlags::Sha1)
815 Записывает в Header.SHAHash значение ShaHashData
816 Если (Header.Version < StoresShaAndHashTypeUint)
818   Объявляет — const uint32 StoresShaAndHashTypeHeaderSize = ChunkHeaderVersionSizes[StoresShaAndHashTypeUint];
819   Вызывает check(Header.HeaderSize <= StoresShaAndHashTypeHeaderSize)
820   Записывает в Header.Version значение StoresShaAndHashTypeUint
821   Вызывает Memory.InsertZeroed(0, StoresShaAndHashTypeHeaderSize - Header.HeaderSize)
823 Операция — MemoryWriter << Header
824 Возвращает !MemoryWriter.IsError()
```

<a id="sym-1498545"></a>

## BuildPatchServices::FChunkDataSerialization::Load

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 830 · function

```
IChunkDataAccess * BuildPatchServices::FChunkDataSerialization::Load(FArchive & Reader,EChunkLoadResult & OutLoadResult) const
```

AST · строки 830–1012

```
832 Объявляет — IChunkDataAccess* ChunkData = nullptr;
835 Объявляет — const int64 StartPos = Reader.Tell();
838 Объявляет — const int64 AvailableSize = Reader.TotalSize() - StartPos;
841 Объявляет — FChunkHeader HeaderCheck;
842 Операция — Reader << HeaderCheck
845 Объявляет — const uint64 FileSize = (uint64)HeaderCheck.HeaderSize + (uint64)HeaderCheck.DataSizeCompressed;
848 Если (IntFitsIn<uint32>(FileSize))
850   Если (HeaderCheck.Guid.IsValid())
852     Если (HeaderCheck.HashType != EChunkHashFlags::None)
854       Если ((HeaderCheck.HeaderSize + HeaderCheck.DataSizeCompressed) <= AvailableSize)
856         Объявляет — constexpr EChunkStorageFlags AllSupportedStorage = EChunkStorageFlags::Compressed | EChunkStorageFlags::Encrypted;
857         Если ((HeaderCheck.StoredAs & AllSupportedStorage) == HeaderCheck.StoredAs)
860           Записывает в ChunkData значение FChunkDataAccessFactory::Create(FileSize)
863           Объявляет — FChunkHeader* Header;
864           Объявляет — uint8* Data;
865           Вызывает ChunkData->GetDataLock(&Data, &Header)
866           Записывает в *Header значение HeaderCheck
870           Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Chunk_Serialize)
871           Вызывает Reader.Serialize(Data, Header->DataSizeCompressed)
873           Если (Reader.IsError() == false)
875             Записывает в OutLoadResult значение EChunkLoadResult::Success
877             Если (EnumHasAllFlags(Header->StoredAs, EChunkStorageFlags::Encrypted))
879               Объявляет — const TArray<uint8>* EncryptionSecretKey = Config.EncryptionSecrets.Find(Header->EncryptionSecretId);
880               Если (EncryptionSecretKey != nullptr)
883                 Объявляет — TArrayView<const uint8> Ciphertext(Data, Header->DataSizeCompressed);
884                 Объявляет — TArrayView<const uint8> InitializationVector(Header->SHAHash.Hash, AES256_GCM_InitializationVectorSizeInBytes);
885                 Объявляет — TArrayView<const uint8> AESAuthTag(Header->AESAuthTag.AuthTag, AES256_GCM_AuthTagSizeInBytes);
886                 Объявляет — bool bDecryptResult = false;
887                 Объявляет — uint64 DecryptStartCycles = FStatsCollector::GetCycles();
888                 Объявляет — TArray<uint8> DecryptedData = Crypto->Decrypt_AES_256_GCM(Ciphertext, *EncryptionSecretKey, InitializationVector, AESAuthTag, bDecryptResult);
890                 Если (bDecryptResult)
893                   Вызывает EnumRemoveFlags(Header->StoredAs, EChunkStorageFlags::Encrypted)
895                   Вызывает FMemory::Memcpy(Data, DecryptedData.GetData(), Header->DataSizeCompressed)
897                 Иначе
899                   Записывает в OutLoadResult значение EChunkLoadResult::DecryptionFailure
900                   Вызывает UE_LOGF(LogChunkData, Error, "Decryption failed for chunk: %ls (EncryptionSecretId=\"%ls\").", *Header->Guid.ToString(), *Header->EncryptionSecretId.ToString())
903               Иначе
905                 Записывает в OutLoadResult значение EChunkLoadResult::MissingSecretKey
906                 Вызывает UE_LOGF(LogChunkData, Verbose, "The security key is not ready for chunk: %ls (EncryptionSecretId=\"%ls\").", *Header->Guid.ToString(), *Header->EncryptionSecretId.ToString())
910             Если (OutLoadResult == EChunkLoadResult::Success && EnumHasAllFlags(Header->StoredAs, EChunkStorageFlags::Compressed))
913               Объявляет — IChunkDataAccess* NewChunkData = FChunkDataAccessFactory::Create(Header->DataSizeUncompressed);
915               Объявляет — FChunkHeader* NewHeader;
916               Объявляет — uint8* NewData;
917               Вызывает NewChunkData->GetDataLock(&NewData, &NewHeader)
919               Объявляет — bool bSuccess = FCompression::UncompressMemory( NAME_Zlib, NewData, Header->DataSizeUncompressed, Data, Header->DataSizeCompressed);
926               Если (bSuccess)
928                 Вызывает FMemory::Memcpy(*NewHeader, *Header)
929                 Вызывает EnumRemoveFlags(NewHeader->StoredAs, EChunkStorageFlags::Compressed)
930                 Записывает в NewHeader->DataSizeCompressed значение Header->DataSizeUncompressed
931                 Вызывает ChunkData->ReleaseDataLock()
932                 Операция — delete ChunkData
933                 Записывает в ChunkData значение NewChunkData
934                 Записывает в Header значение NewHeader
935                 Записывает в Data значение NewData
938               Иначе
940                 Записывает в OutLoadResult значение EChunkLoadResult::DecompressFailure
941                 Вызывает NewChunkData->ReleaseDataLock()
942                 Операция — delete NewChunkData
943                 Записывает в NewChunkData значение nullptr
948             Объявляет — bool bHasRollingHash = EnumHasAnyFlags(Header->HashType, EChunkHashFlags::RollingPoly64);
949             Объявляет — bool bHasSha1Hash = EnumHasAnyFlags(Header->HashType, EChunkHashFlags::Sha1);
950             Если (OutLoadResult == EChunkLoadResult::Success && bHasRollingHash && !bHasSha1Hash)
952               Если (Header->DataSizeCompressed != Header->DataSizeUncompressed || Header->RollingHash != FRollingHash::GetHashForDataSet(Data, Header->DataSizeUncompressed))
954                 Записывает в OutLoadResult значение EChunkLoadResult::HashCheckFailed
957             Объявляет — FSHAHash ShaHashCheck;
958             Если (OutLoadResult == EChunkLoadResult::Success && bHasSha1Hash)
960               Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Chunk_ShaHash)
961               Вызывает FSHA1::HashBuffer(Data, Header->DataSizeUncompressed, ShaHashCheck.Hash)
962               Если (!(ShaHashCheck == Header->SHAHash))
964                 Записывает в OutLoadResult значение EChunkLoadResult::HashCheckFailed
968           Иначе
970             Записывает в OutLoadResult значение EChunkLoadResult::SerializationError
973         Иначе
975           Записывает в OutLoadResult значение EChunkLoadResult::UnsupportedStorage
978       Иначе
980         Записывает в OutLoadResult значение EChunkLoadResult::IncorrectFileSize
983     Иначе
985       Записывает в OutLoadResult значение EChunkLoadResult::MissingHashInfo
988   Иначе
990     Записывает в OutLoadResult значение EChunkLoadResult::CorruptHeader
993 Иначе
995   Записывает в OutLoadResult значение EChunkLoadResult::FileSizeTooBig
998 Если (ChunkData != nullptr)
1001   Вызывает ChunkData->ReleaseDataLock()
1004   Если (ConsideredFailure(OutLoadResult))
1006     Операция — delete ChunkData
1007     Записывает в ChunkData значение nullptr
1011 Возвращает ChunkData
```

<a id="sym-1498546"></a>

## BuildPatchServices::FChunkDataSerialization::Save

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 1014 · function

```
EChunkSaveResult BuildPatchServices::FChunkDataSerialization::Save(FArchive & Writer,IChunkDataAccess * ChunkDataAccess,bool bTryCompress) const
```

AST · строки 1014–1112

```
1016 Объявляет — EChunkSaveResult SaveResult = EChunkSaveResult::Success;
1017 Объявляет — uint8* ChunkDataSource;
1018 Объявляет — FChunkHeader* ChunkAccessHeader;
1019 Вызывает ChunkDataAccess->GetDataLock(&ChunkDataSource, &ChunkAccessHeader)
1021 Объявляет — bool bDataIsCompressed = false;
1022 Объявляет — TArray<uint8> TempCompressedData;
1023 Объявляет — int64 CompressedSize = ChunkAccessHeader->DataSizeUncompressed;
1024 Если (Config.FeatureLevel >= EFeatureLevel::ChunkCompressionSupport && bTryCompress)
1026   Вызывает TempCompressedData.Empty(ChunkAccessHeader->DataSizeUncompressed)
1027   Вызывает TempCompressedData.AddUninitialized(ChunkAccessHeader->DataSizeUncompressed)
1029   Объявляет — const bool bCompressSuccess = FCompression::CompressMemoryIfWorthDecompressing ( NAME_Zlib, bDataIsCompressed, MinCompressionBytes, MinCompressionPct, TempCompressedData.GetData(), CompressedSize, ChunkDataSource, ChunkAccessHeader->DataSizeUncompressed, COMPRESS_BiasMemory );
1041   Записывает в bDataIsCompressed значение bDataIsCompressed && bCompressSuccess
1045 Если (bDataIsCompressed)
1047   Записывает в ChunkDataSource значение TempCompressedData.GetData()
1049 Иначе
1051   Записывает в CompressedSize значение ChunkAccessHeader->DataSizeUncompressed
1054 Объявляет — TArray<uint8> TempEncryptedData;
1055 Объявляет — TArray<uint8> TempEncryptionAuthTag;
1056 Объявляет — bool bDataIsEncrypted = Config.FeatureLevel >= EFeatureLevel::ChunkEncryptionSupport && Config.WriteEncryptionSecretId.IsValid();
1057 Если (bDataIsEncrypted)
1059   Если (WriteEncryptionSecretKey != nullptr)
1061     Объявляет — TArrayView<const uint8> SourceData(ChunkDataSource, CompressedSize);
1062     Объявляет — TArrayView<const uint8> InitializationVector(ChunkAccessHeader->SHAHash.Hash, AES256_GCM_InitializationVectorSizeInBytes);
1063     Объявляет — bool bEncryptResult = false;
1064     Записывает в TempEncryptedData значение Crypto->Encrypt_AES_256_GCM(SourceData, *WriteEncryptionSecretKey, InitializationVector, TempEncryptionAuthTag, bEncryptResult)
1065     Если (bEncryptResult)
1067       Записывает в ChunkDataSource значение TempEncryptedData.GetData()
1069     Иначе
1071       Записывает в SaveResult значение EChunkSaveResult::EncryptionFail
1074   Иначе
1076     Записывает в SaveResult значение EChunkSaveResult::MissingEncryptionKey
1080 Если (SaveResult == EChunkSaveResult::Success)
1083   Записывает в ChunkAccessHeader->Version значение (uint32)HeaderHelpers::FeatureLevelToChunkVersion(Config.FeatureLevel)
1084   Объявляет — const int64 StartPos = Writer.Tell();
1085   Операция — Writer << *ChunkAccessHeader
1086   Записывает в ChunkAccessHeader->HeaderSize значение Writer.Tell() - StartPos
1087   Записывает в ChunkAccessHeader->StoredAs значение bDataIsCompressed ? EChunkStorageFlags::Compressed : EChunkStorageFlags::RawData
1088   Если (bDataIsEncrypted)
1090     Обновляет ChunkAccessHeader->StoredAs операцией |= с EChunkStorageFlags::Encrypted
1091     Записывает в ChunkAccessHeader->EncryptionSecretId значение Config.WriteEncryptionSecretId
1092     Вызывает FMemory::Memcpy(ChunkAccessHeader->AESAuthTag.AuthTag, TempEncryptionAuthTag.GetData(), AES256_GCM_AuthTagSizeInBytes)
1094   Записывает в ChunkAccessHeader->DataSizeCompressed значение CompressedSize
1096   Если ((ChunkAccessHeader->HashType & EChunkHashFlags::RollingPoly64) == EChunkHashFlags::None)
1098     Записывает в ChunkAccessHeader->HashType значение EChunkHashFlags::RollingPoly64
1102   Вызывает Writer.Seek(StartPos)
1103   Операция — Writer << *ChunkAccessHeader
1104   Вызывает Writer.Serialize(ChunkDataSource, CompressedSize)
1105   Если (Writer.IsError())
1107     Записывает в SaveResult значение EChunkSaveResult::SerializationError
1110 Вызывает ChunkDataAccess->ReleaseDataLock()
1111 Возвращает SaveResult
```

<a id="sym-1498547"></a>

## BuildPatchServices::FChunkDataSerializationFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.cpp, строка 1122 · function

```
IChunkDataSerialization * BuildPatchServices::FChunkDataSerializationFactory::Create(IFileSystem * FileSystem,ICrypto * Crypto,FChunkDataSerializationConfig Config)
```

AST · строки 1122–1126

```
1124 Вызывает check(FileSystem != nullptr)
1125 Возвращает new FChunkDataSerialization(FileSystem, Crypto, Config)
```

<a id="sym-1498548"></a>

## BuildPatchServices::ENUM_CLASS_FLAGS

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 33 · prototype

```
BuildPatchServices::ENUM_CLASS_FLAGS(EChunkStorageFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1498549"></a>

## BuildPatchServices::ENUM_CLASS_FLAGS

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 51 · prototype

```
BuildPatchServices::ENUM_CLASS_FLAGS(EChunkHashFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1498550"></a>

## BuildPatchServices::ToString

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 104 · prototype

```
const TCHAR * BuildPatchServices::ToString(const EChunkLoadResult & ChunkLoadResult)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498507)

Комментарий исходника

```
A ToString implementation for EChunkLoadResult.
```

<a id="sym-1498551"></a>

## BuildPatchServices::ToString

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 134 · prototype

```
const TCHAR * BuildPatchServices::ToString(const EChunkSaveResult & ChunkSaveResult)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498508)

Комментарий исходника

```
A ToString implementation for EChunkSaveResult.
```

<a id="sym-1498552"></a>

## BuildPatchServices::FChunkHeader::FChunkHeader

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 141 · prototype

```
BuildPatchServices::FChunkHeader::FChunkHeader()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498514)

<a id="sym-1498553"></a>

## BuildPatchServices::PaddingChunk::IsPadding

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 186 · function

```
bool BuildPatchServices::PaddingChunk::IsPadding(const FGuid & Guid)
```

AST · строки 186–189

```
188 Возвращает Guid.A == ChunkIdA && Guid.B == ChunkIdB && Guid.C == ChunkIdC && Guid.D >= 0 && Guid.D <= 255
```

<a id="sym-1498554"></a>

## BuildPatchServices::PaddingChunk::GetPaddingByte

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 194 · function

```
uint8 BuildPatchServices::PaddingChunk::GetPaddingByte(const FGuid & Guid)
```

AST · строки 194–198

```
196 Вызывает check(IsPadding(Guid))
197 Возвращает Guid.D
```

<a id="sym-1498555"></a>

## BuildPatchServices::PaddingChunk::MakePaddingGuid

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 203 · function

```
FGuid BuildPatchServices::PaddingChunk::MakePaddingGuid(uint8 Byte)
```

Возвращает результат FGuid с аргументами ChunkIdA, ChunkIdB, ChunkIdC, Byte. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает FGuid(ChunkIdA, ChunkIdB, ChunkIdC, Byte)
```

<a id="sym-1498556"></a>

## BuildPatchServices::FChunkPart::FChunkPart

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 214 · prototype

```
BuildPatchServices::FChunkPart::FChunkPart()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498516)

<a id="sym-1498557"></a>

## BuildPatchServices::FChunkPart::FChunkPart

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 215 · prototype

```
BuildPatchServices::FChunkPart::FChunkPart(const FGuid & Guid,const uint32 Offset,const uint32 Size)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498517)

<a id="sym-1498558"></a>

## BuildPatchServices::FChunkPart::IsPadding

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 227 · function

```
bool BuildPatchServices::FChunkPart::IsPadding() const
```

Возвращает результат PaddingChunk::IsPadding с аргументами Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает PaddingChunk::IsPadding(Guid)
```

<a id="sym-1498559"></a>

## BuildPatchServices::FChunkPart::GetPaddingByte

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 235 · function

```
uint8 BuildPatchServices::FChunkPart::GetPaddingByte() const
```

Возвращает результат PaddingChunk::GetPaddingByte с аргументами Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает PaddingChunk::GetPaddingByte(Guid)
```

<a id="sym-1498560"></a>

## BuildPatchServices::FFileChunkPart::FFileChunkPart

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 254 · prototype

```
BuildPatchServices::FFileChunkPart::FFileChunkPart()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498519)

<a id="sym-1498561"></a>

## BuildPatchServices::FChunkDatabaseHeader::FChunkDatabaseHeader

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 305 · prototype

```
BuildPatchServices::FChunkDatabaseHeader::FChunkDatabaseHeader()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498520)

<a id="sym-1498562"></a>

## BuildPatchServices::IChunkDataAccess::~IChunkDataAccess

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 329 · prototype

```
BuildPatchServices::IChunkDataAccess::~IChunkDataAccess()
```

Явное объявление · строки 329–329

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1498563"></a>

## BuildPatchServices::IChunkDataAccess::GetDataLock

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 336 · prototype

```
void BuildPatchServices::IChunkDataAccess::GetDataLock(const uint8 ** OutChunkData,const FChunkHeader ** OutChunkHeader) const
```

Явное объявление · строки 336–336

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498564"></a>

## BuildPatchServices::IChunkDataAccess::GetDataLock

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 337 · prototype

```
void BuildPatchServices::IChunkDataAccess::GetDataLock(uint8 ** OutChunkData,FChunkHeader ** OutChunkHeader)
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498565"></a>

## BuildPatchServices::IChunkDataAccess::ReleaseDataLock

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 342 · prototype

```
void BuildPatchServices::IChunkDataAccess::ReleaseDataLock() const
```

Явное объявление · строки 342–342

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498566"></a>

## BuildPatchServices::FChunkDataAccessFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 356 · prototype

```
IChunkDataAccess * BuildPatchServices::FChunkDataAccessFactory::Create(uint32 DataSize)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498531)

Комментарий исходника

```
Creates a chunk data access class.
@param DataSize  The size of the data to be held in bytes.
@return the new IChunkDataAccess instance created.
```

<a id="sym-1498567"></a>

## BuildPatchServices::FScopeLockedChunkData::FScopeLockedChunkData

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 366 · prototype

```
BuildPatchServices::FScopeLockedChunkData::FScopeLockedChunkData(IChunkDataAccess * ChunkDataAccess)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498522)

<a id="sym-1498568"></a>

## BuildPatchServices::FScopeLockedChunkData::~FScopeLockedChunkData

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 367 · prototype

```
BuildPatchServices::FScopeLockedChunkData::~FScopeLockedChunkData()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498523)

<a id="sym-1498569"></a>

## BuildPatchServices::FScopeLockedChunkData::GetHeader

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 372 · prototype

```
FChunkHeader * BuildPatchServices::FScopeLockedChunkData::GetHeader() const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498524)

Комментарий исходника

```
@return the pointer to the chunk header.
```

<a id="sym-1498570"></a>

## BuildPatchServices::FScopeLockedChunkData::GetData

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 377 · prototype

```
uint8 * BuildPatchServices::FScopeLockedChunkData::GetData() const
```

[Разбор связанной реализации](symbols-1499.md#sym-1498525)

Комментарий исходника

```
@return the pointer to the chunk data.
```

<a id="sym-1498571"></a>

## BuildPatchServices::IChunkDataSerialization::~IChunkDataSerialization

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 394 · prototype

```
BuildPatchServices::IChunkDataSerialization::~IChunkDataSerialization()
```

Явное объявление · строки 394–394

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1498572"></a>

## BuildPatchServices::IChunkDataSerialization::LoadFromFile

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 402 · prototype

```
IChunkDataAccess * BuildPatchServices::IChunkDataSerialization::LoadFromFile(const FString & Filename,EChunkLoadResult & OutLoadResult) const
```

Явное объявление · строки 402–402

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498573"></a>

## BuildPatchServices::IChunkDataSerialization::LoadFromMemory

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 410 · prototype

```
IChunkDataAccess * BuildPatchServices::IChunkDataSerialization::LoadFromMemory(const TArray<uint8> & Memory,EChunkLoadResult & OutLoadResult) const
```

Явное объявление · строки 410–410

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498574"></a>

## BuildPatchServices::IChunkDataSerialization::LoadFromArchive

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 418 · prototype

```
IChunkDataAccess * BuildPatchServices::IChunkDataSerialization::LoadFromArchive(FArchive & Archive,EChunkLoadResult & OutLoadResult) const
```

Явное объявление · строки 418–418

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498575"></a>

## BuildPatchServices::IChunkDataSerialization::SaveToFile

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 426 · prototype

```
EChunkSaveResult BuildPatchServices::IChunkDataSerialization::SaveToFile(const FString & Filename,IChunkDataAccess * ChunkDataAccess) const
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498576"></a>

## BuildPatchServices::IChunkDataSerialization::SaveToMemory

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 434 · prototype

```
EChunkSaveResult BuildPatchServices::IChunkDataSerialization::SaveToMemory(TArray<uint8> & Memory,IChunkDataAccess * ChunkDataAccess) const
```

Явное объявление · строки 434–434

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498577"></a>

## BuildPatchServices::IChunkDataSerialization::SaveToArchive

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 442 · prototype

```
EChunkSaveResult BuildPatchServices::IChunkDataSerialization::SaveToArchive(FArchive & Archive,IChunkDataAccess * ChunkDataAccess) const
```

Явное объявление · строки 442–442

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498578"></a>

## BuildPatchServices::IChunkDataSerialization::SaveToArchiveUncompressed

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 445 · function

```
EChunkSaveResult BuildPatchServices::IChunkDataSerialization::SaveToArchiveUncompressed(FArchive & Archive,IChunkDataAccess * ChunkDataAccess) const
```

Возвращает результат SaveToArchive с аргументами Archive, ChunkDataAccess. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–448

```
447 Возвращает SaveToArchive(Archive, ChunkDataAccess)
```

<a id="sym-1498579"></a>

## BuildPatchServices::IChunkDataSerialization::ValidateAndRead

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 452 · prototype

```
bool BuildPatchServices::IChunkDataSerialization::ValidateAndRead(FArchive & InArchive,FMutableMemoryView InDestinationBuffer,FChunkHeader & OutHeader,FUniqueBuffer & OutCompressedBuffer) const
```

Явное объявление · строки 452–452

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498580"></a>

## BuildPatchServices::IChunkDataSerialization::DecompressAndDecryptValidatedRead

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 455 · prototype

```
bool BuildPatchServices::IChunkDataSerialization::DecompressAndDecryptValidatedRead(const FChunkHeader & InHeader,FMutableMemoryView InDestionationBuffer,const FUniqueBuffer & InCompressedBuffer) const
```

Явное объявление · строки 455–455

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498581"></a>

## BuildPatchServices::IChunkDataSerialization::InjectShaToChunkData

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 463 · prototype

```
bool BuildPatchServices::IChunkDataSerialization::InjectShaToChunkData(TArray<uint8> & Memory,const FSHAHash & ShaHashData) const
```

Явное объявление · строки 463–463

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498582"></a>

## BuildPatchServices::FChunkDataSerializationFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Data/ChunkData.h, строка 480 · prototype

```
IChunkDataSerialization * BuildPatchServices::FChunkDataSerializationFactory::Create(IFileSystem * FileSystem,ICrypto * Crypto,FChunkDataSerializationConfig Config)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498547)

<a id="sym-1498583"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogManifestData,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1498584"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogManifestData)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1498585"></a>

## BuildPatchServices::ManifestVersionHelpers::GetChunkSubdir

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 101 · function

```
const TCHAR * BuildPatchServices::ManifestVersionHelpers::GetChunkSubdir(EFeatureLevel FeatureLevel)
```

AST · строки 101–108

```
103 Возвращает FeatureLevel < EFeatureLevel::DataFileRenames ? TEXT("Chunks") : FeatureLevel < EFeatureLevel::ChunkCompressionSupport ? TEXT("ChunksV2") : FeatureLevel < EFeatureLevel::VariableSizeChunksWithoutWindowSizeChunkInfo ? TEXT("ChunksV3") : FeatureLevel < EFeatureLevel::ChunkEncryptionSupport ? TEXT("ChunksV4") : TEXT("ChunksV5")
```

<a id="sym-1498586"></a>

## BuildPatchServices::ManifestVersionHelpers::GetFileSubdir

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 110 · function

```
const TCHAR * BuildPatchServices::ManifestVersionHelpers::GetFileSubdir(EFeatureLevel FeatureLevel)
```

AST · строки 110–115

```
112 Возвращает FeatureLevel < EFeatureLevel::DataFileRenames ? TEXT("Files") : FeatureLevel < EFeatureLevel::StoresChunkDataShaHashes ? TEXT("FilesV2") : TEXT("FilesV3")
```

<a id="sym-1498587"></a>

## BuildPatchServices::ManifestVersionHelpers::FeatureLevelToManifestMetaVersion

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 117 · function

```
EManifestMetaVersion BuildPatchServices::ManifestVersionHelpers::FeatureLevelToManifestMetaVersion(EFeatureLevel FeatureLevel)
```

AST · строки 117–154

```
119 Операция — static_assert((uint32)EFeatureLevel::Latest == 24, "Please adjust the switch below for new feature levels.");
120 Выбор ветви — switch (FeatureLevel)
122   Ветка BuildPatchServices::EFeatureLevel::Original
123   Ветка BuildPatchServices::EFeatureLevel::CustomFields
124   Ветка BuildPatchServices::EFeatureLevel::StartStoringVersion
125   Ветка BuildPatchServices::EFeatureLevel::DataFileRenames
126   Ветка BuildPatchServices::EFeatureLevel::StoresIfChunkOrFileData
127   Ветка BuildPatchServices::EFeatureLevel::StoresDataGroupNumbers
128   Ветка BuildPatchServices::EFeatureLevel::ChunkCompressionSupport
129   Ветка BuildPatchServices::EFeatureLevel::StoresPrerequisitesInfo
130   Ветка BuildPatchServices::EFeatureLevel::StoresChunkFileSizes
131   Ветка BuildPatchServices::EFeatureLevel::StoredAsCompressedUClass
132   Ветка BuildPatchServices::EFeatureLevel::UNUSED_0
133   Ветка BuildPatchServices::EFeatureLevel::UNUSED_1
134   Ветка BuildPatchServices::EFeatureLevel::StoresChunkDataShaHashes
135   Ветка BuildPatchServices::EFeatureLevel::StoresPrerequisiteIds
136   Ветка BuildPatchServices::EFeatureLevel::StoredAsBinaryData
137   Ветка BuildPatchServices::EFeatureLevel::VariableSizeChunksWithoutWindowSizeChunkInfo
138   Ветка BuildPatchServices::EFeatureLevel::VariableSizeChunks
139   Ветка BuildPatchServices::EFeatureLevel::UsesRuntimeGeneratedBuildId
140     Возвращает EManifestMetaVersion::Original
141   Ветка BuildPatchServices::EFeatureLevel::UsesBuildTimeGeneratedBuildId
142   Ветка BuildPatchServices::EFeatureLevel::StoresFileMD5HashesAndMIMEType
143   Ветка BuildPatchServices::EFeatureLevel::StoresFileSHA256Hashes
144     Возвращает EManifestMetaVersion::SerialisesBuildId
145   Ветка BuildPatchServices::EFeatureLevel::StoresUninstallActions
146     Возвращает EManifestMetaVersion::SerialisesUnistallActions
147   Ветка BuildPatchServices::EFeatureLevel::ChunkEncryptionSupport
148   Ветка BuildPatchServices::EFeatureLevel::ChunksStoredBySecret
149   Ветка BuildPatchServices::EFeatureLevel::ManifestEncryptionSupport
150     Возвращает EManifestMetaVersion::SerialisesManifestEncryptionSecretId
152 Вызывает checkf(false, TEXT("Unhandled FeatureLevel %s"), LexToString(FeatureLevel))
153 Возвращает EManifestMetaVersion::Latest
```

<a id="sym-1498588"></a>

## BuildPatchServices::ManifestVersionHelpers::FeatureLevelToChunkDataListVersion

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 156 · function

```
EChunkDataListVersion BuildPatchServices::ManifestVersionHelpers::FeatureLevelToChunkDataListVersion(EFeatureLevel FeatureLevel)
```

AST · строки 156–191

```
158 Операция — static_assert((uint32)EFeatureLevel::Latest == 24, "Please adjust the switch below for new feature levels.");
159 Выбор ветви — switch (FeatureLevel)
161   Ветка BuildPatchServices::EFeatureLevel::Original
162   Ветка BuildPatchServices::EFeatureLevel::CustomFields
163   Ветка BuildPatchServices::EFeatureLevel::StartStoringVersion
164   Ветка BuildPatchServices::EFeatureLevel::DataFileRenames
165   Ветка BuildPatchServices::EFeatureLevel::StoresIfChunkOrFileData
166   Ветка BuildPatchServices::EFeatureLevel::StoresDataGroupNumbers
167   Ветка BuildPatchServices::EFeatureLevel::ChunkCompressionSupport
168   Ветка BuildPatchServices::EFeatureLevel::StoresPrerequisitesInfo
169   Ветка BuildPatchServices::EFeatureLevel::StoresChunkFileSizes
170   Ветка BuildPatchServices::EFeatureLevel::StoredAsCompressedUClass
171   Ветка BuildPatchServices::EFeatureLevel::UNUSED_0
172   Ветка BuildPatchServices::EFeatureLevel::UNUSED_1
173   Ветка BuildPatchServices::EFeatureLevel::StoresChunkDataShaHashes
174   Ветка BuildPatchServices::EFeatureLevel::StoresPrerequisiteIds
175   Ветка BuildPatchServices::EFeatureLevel::StoredAsBinaryData
176   Ветка BuildPatchServices::EFeatureLevel::VariableSizeChunksWithoutWindowSizeChunkInfo
177   Ветка BuildPatchServices::EFeatureLevel::VariableSizeChunks
178   Ветка BuildPatchServices::EFeatureLevel::UsesRuntimeGeneratedBuildId
179   Ветка BuildPatchServices::EFeatureLevel::UsesBuildTimeGeneratedBuildId
180   Ветка BuildPatchServices::EFeatureLevel::StoresFileMD5HashesAndMIMEType
181   Ветка BuildPatchServices::EFeatureLevel::StoresFileSHA256Hashes
182   Ветка BuildPatchServices::EFeatureLevel::StoresUninstallActions
183     Возвращает EChunkDataListVersion::Original
184   Ветка BuildPatchServices::EFeatureLevel::ChunkEncryptionSupport
185   Ветка BuildPatchServices::EFeatureLevel::ChunksStoredBySecret
186   Ветка BuildPatchServices::EFeatureLevel::ManifestEncryptionSupport
187     Возвращает EChunkDataListVersion::SerialisesAESAuthTag
189 Вызывает checkf(false, TEXT("Unhandled FeatureLevel %s"), LexToString(FeatureLevel))
190 Возвращает EChunkDataListVersion::Latest
```

<a id="sym-1498589"></a>

## BuildPatchServices::ManifestVersionHelpers::FeatureLevelToFileManifestListVersion

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 193 · function

```
EFileManifestListVersion BuildPatchServices::ManifestVersionHelpers::FeatureLevelToFileManifestListVersion(EFeatureLevel FeatureLevel)
```

AST · строки 193–229

```
195 Операция — static_assert((uint32)EFeatureLevel::Latest == 24, "Please adjust the switch below for new feature levels.");
196 Выбор ветви — switch (FeatureLevel)
198   Ветка BuildPatchServices::EFeatureLevel::Original
199   Ветка BuildPatchServices::EFeatureLevel::CustomFields
200   Ветка BuildPatchServices::EFeatureLevel::StartStoringVersion
201   Ветка BuildPatchServices::EFeatureLevel::DataFileRenames
202   Ветка BuildPatchServices::EFeatureLevel::StoresIfChunkOrFileData
203   Ветка BuildPatchServices::EFeatureLevel::StoresDataGroupNumbers
204   Ветка BuildPatchServices::EFeatureLevel::ChunkCompressionSupport
205   Ветка BuildPatchServices::EFeatureLevel::StoresPrerequisitesInfo
206   Ветка BuildPatchServices::EFeatureLevel::StoresChunkFileSizes
207   Ветка BuildPatchServices::EFeatureLevel::StoredAsCompressedUClass
208   Ветка BuildPatchServices::EFeatureLevel::UNUSED_0
209   Ветка BuildPatchServices::EFeatureLevel::UNUSED_1
210   Ветка BuildPatchServices::EFeatureLevel::StoresChunkDataShaHashes
211   Ветка BuildPatchServices::EFeatureLevel::StoresPrerequisiteIds
212   Ветка BuildPatchServices::EFeatureLevel::StoredAsBinaryData
213   Ветка BuildPatchServices::EFeatureLevel::VariableSizeChunksWithoutWindowSizeChunkInfo
214   Ветка BuildPatchServices::EFeatureLevel::VariableSizeChunks
215   Ветка BuildPatchServices::EFeatureLevel::UsesRuntimeGeneratedBuildId
216   Ветка BuildPatchServices::EFeatureLevel::UsesBuildTimeGeneratedBuildId
217     Возвращает EFileManifestListVersion::Original
218   Ветка BuildPatchServices::EFeatureLevel::StoresFileMD5HashesAndMIMEType
219     Возвращает EFileManifestListVersion::HasMD5AndMIMEType
220   Ветка BuildPatchServices::EFeatureLevel::StoresFileSHA256Hashes
221   Ветка BuildPatchServices::EFeatureLevel::StoresUninstallActions
222   Ветка BuildPatchServices::EFeatureLevel::ChunkEncryptionSupport
223   Ветка BuildPatchServices::EFeatureLevel::ChunksStoredBySecret
224   Ветка BuildPatchServices::EFeatureLevel::ManifestEncryptionSupport
225     Возвращает EFileManifestListVersion::HasSHA256
227 Вызывает checkf(false, TEXT("Unhandled FeatureLevel %s"), LexToString(FeatureLevel))
228 Возвращает EFileManifestListVersion::Latest
```

<a id="sym-1498590"></a>

## BuildPatchServices::ManifestVersionHelpers::FeatureLevelToEncryptedDataVersion

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 231 · function

```
EEncryptedDataVersion BuildPatchServices::ManifestVersionHelpers::FeatureLevelToEncryptedDataVersion(EFeatureLevel FeatureLevel)
```

AST · строки 231–265

```
233 Операция — static_assert((uint32)EFeatureLevel::Latest == 24, "Please adjust the switch below for new feature levels.");
234 Выбор ветви — switch (FeatureLevel)
236   Ветка BuildPatchServices::EFeatureLevel::Original
237   Ветка BuildPatchServices::EFeatureLevel::CustomFields
238   Ветка BuildPatchServices::EFeatureLevel::StartStoringVersion
239   Ветка BuildPatchServices::EFeatureLevel::DataFileRenames
240   Ветка BuildPatchServices::EFeatureLevel::StoresIfChunkOrFileData
241   Ветка BuildPatchServices::EFeatureLevel::StoresDataGroupNumbers
242   Ветка BuildPatchServices::EFeatureLevel::ChunkCompressionSupport
243   Ветка BuildPatchServices::EFeatureLevel::StoresPrerequisitesInfo
244   Ветка BuildPatchServices::EFeatureLevel::StoresChunkFileSizes
245   Ветка BuildPatchServices::EFeatureLevel::StoredAsCompressedUClass
246   Ветка BuildPatchServices::EFeatureLevel::UNUSED_0
247   Ветка BuildPatchServices::EFeatureLevel::UNUSED_1
248   Ветка BuildPatchServices::EFeatureLevel::StoresChunkDataShaHashes
249   Ветка BuildPatchServices::EFeatureLevel::StoresPrerequisiteIds
250   Ветка BuildPatchServices::EFeatureLevel::StoredAsBinaryData
251   Ветка BuildPatchServices::EFeatureLevel::VariableSizeChunksWithoutWindowSizeChunkInfo
252   Ветка BuildPatchServices::EFeatureLevel::VariableSizeChunks
253   Ветка BuildPatchServices::EFeatureLevel::UsesRuntimeGeneratedBuildId
254   Ветка BuildPatchServices::EFeatureLevel::UsesBuildTimeGeneratedBuildId
255   Ветка BuildPatchServices::EFeatureLevel::StoresFileMD5HashesAndMIMEType
256   Ветка BuildPatchServices::EFeatureLevel::StoresFileSHA256Hashes
257   Ветка BuildPatchServices::EFeatureLevel::StoresUninstallActions
258   Ветка BuildPatchServices::EFeatureLevel::ChunkEncryptionSupport
259   Ветка BuildPatchServices::EFeatureLevel::ChunksStoredBySecret
260   Ветка BuildPatchServices::EFeatureLevel::ManifestEncryptionSupport
261     Возвращает EEncryptedDataVersion::Original
263 Вызывает checkf(false, TEXT("Unhandled FeatureLevel %s"), LexToString(FeatureLevel))
264 Возвращает EEncryptedDataVersion::Latest
```

<a id="sym-1498591"></a>

## BuildPatchServices::ManifestDataHelpers::GetFullDataSize

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 270 · function

```
uint32 BuildPatchServices::ManifestDataHelpers::GetFullDataSize(const FManifestHeader & Header)
```

AST · строки 270–274

```
272 Объявляет — const bool bIsCompressed = EnumHasAllFlags(Header.StoredAs, EManifestStorageFlags::Compressed);
273 Возвращает Header.HeaderSize + (bIsCompressed ? Header.DataSizeCompressed : Header.DataSizeUncompressed)
```

<a id="sym-1498592"></a>

## BuildPatchServices::ManifestDataHelpers::CreateMemoryArchive

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 276 · function

```
TUniquePtr<FArchive> BuildPatchServices::ManifestDataHelpers::CreateMemoryArchive(bool bIsLoading,TArray<uint8> & Memory)
```

AST · строки 276–286

```
278 Если (bIsLoading)
280   Возвращает TUniquePtr<FArchive>(new FMemoryReader(Memory))
282 Иначе
284   Возвращает TUniquePtr<FArchive>(new FMemoryWriter(Memory))
```

<a id="sym-1498593"></a>

## BuildPatchServices::ManifestDataHelpers::CompressManifestMemory

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 288 · function

```
EManifestStorageFlags BuildPatchServices::ManifestDataHelpers::CompressManifestMemory(TArray<uint8> & Data)
```

AST · строки 288–327

```
290 Объявляет — const uint32 DataSizeUncompressed = Data.Num();
292 Объявляет — const FName CompressionFormat = NAME_Zlib;
293 Объявляет — const ECompressionFlags CompressionFlags = ECompressionFlags::COMPRESS_BiasMemory;
296 Объявляет — int MinCompressionBytes = 64 * 1024;
297 Объявляет — int MinCompressionPct = 10;
298 Вызывает GConfig->GetInt(TEXT("BuildPatchTool"), TEXT("MinCompressionBytes"), MinCompressionBytes, GEngineIni)
299 Вызывает GConfig->GetInt(TEXT("BuildPatchTool"), TEXT("MinCompressionPct"), MinCompressionPct, GEngineIni)
302 Объявляет — TArray<uint8> TempCompressed;
303 Объявляет — uint32 DataSizeCompressed = FCompression::CompressMemoryBound(CompressionFormat, DataSizeUncompressed, CompressionFlags);
304 Вызывает TempCompressed.AddUninitialized(DataSizeCompressed)
305 Объявляет — const bool bDataIsCompressed = FCompression::CompressMemoryIfWorthDecompressing( CompressionFormat, MinCompressionBytes, // bytes is the minimum worth compressing. MinCompressionPct, // percent is the minimum worth compressing. TempCompressed.GetData(), (int32&)DataSizeCompressed, Data.GetData(), Data.Num(), CompressionFlags);
314 Объявляет — EManifestStorageFlags StoredAs;
315 Если (bDataIsCompressed)
317   Вызывает TempCompressed.SetNum(DataSizeCompressed, EAllowShrinking::No)
318   Записывает в Data значение MoveTemp(TempCompressed)
319   Записывает в StoredAs значение EManifestStorageFlags::Compressed
321 Иначе
323   Записывает в DataSizeCompressed значение Data.Num()
324   Записывает в StoredAs значение EManifestStorageFlags::RawData
326 Возвращает StoredAs
```

<a id="sym-1498594"></a>

## BuildPatchServices::ManifestDataHelpers::UncompressManifestMemory

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 329 · function

```
bool BuildPatchServices::ManifestDataHelpers::UncompressManifestMemory(TArray<uint8> & Data,uint32 DataSizeUncompressed)
```

AST · строки 329–344

```
332 Объявляет — const FName CompressionFormat = NAME_Zlib;
333 Объявляет — const ECompressionFlags CompressionFlags = ECompressionFlags::COMPRESS_BiasMemory;
335 Объявляет — TArray<uint8> CompressedData = MoveTemp(Data);
336 Вызывает Data.AddUninitialized(DataSizeUncompressed)
337 Возвращает FCompression::UncompressMemory( CompressionFormat, Data.GetData(), Data.Num(), CompressedData.GetData(), CompressedData.Num(), CompressionFlags)
```

<a id="sym-1498595"></a>

## BuildPatchServices::ManifestDataHelpers::ObfuscateString

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 346 · function

```
FString BuildPatchServices::ManifestDataHelpers::ObfuscateString(const FString & String)
```

AST · строки 346–359

```
348 Если (String.Len() > 0)
350   Объявляет — FSHA1 Sha;
351   Объявляет — FSHAHash Hash;
352   Объявляет — FTCHARToUTF8 UTF8String(*String);
353   Вызывает FSHA1::HashBuffer((const uint8*)UTF8String.Get(), UTF8String.Length(), Hash.Hash)
354   Объявляет — FString ObfuscatedString;
355   Вызывает FBuildPatchUtils::SHAToBase32(Hash, ObfuscatedString)
356   Возвращает ObfuscatedString
358 Возвращает String
```

<a id="sym-1498596"></a>

## BuildPatchServices::ManifestDataHelpers::ObfuscateStrings

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 361 · function

```
TArray<FString> BuildPatchServices::ManifestDataHelpers::ObfuscateStrings(const TArray<FString> & Strings)
```

AST · строки 361–369

```
363 Объявляет — TArray<FString> Result = Strings;
364 Перебор — for (FString& Val : Result)
366   Записывает в Val значение ObfuscateString(Val)
368 Возвращает Result
```

<a id="sym-1498597"></a>

## BuildPatchServices::ManifestDataHelpers::ObfuscateStrings

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 371 · function

```
TSet<FString> BuildPatchServices::ManifestDataHelpers::ObfuscateStrings(const TSet<FString> & Strings)
```

AST · строки 371–379

```
373 Объявляет — TSet<FString> Result = Strings;
374 Перебор — for (FString& Val : Result)
376   Записывает в Val значение ObfuscateString(Val)
378 Возвращает Result
```

<a id="sym-1498598"></a>

## BuildPatchServices::operator <<

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 382 · function

```
FArchive & BuildPatchServices::operator <<(FArchive & Ar,FSHA256Signature & Hash)
```

Границы Ctags · строки 382–386

```
384 Вызывает Ar.Serialize(&Hash.Signature, sizeof(Hash.Signature))
385 Возвращает Ar
```

<a id="sym-1498599"></a>

## BuildPatchServices::FManifestHeader::FManifestHeader

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 391 · function

```
BuildPatchServices::FManifestHeader::FManifestHeader()
```

AST · строки 391–399

```
392 Инициализирует — : Version(EFeatureLevel::Latest) , HeaderSize(0) , DataSizeCompressed(0) , DataSizeUncompressed(0) , StoredAs(EManifestStorageFlags::RawData) , SHAHash()
398 Пустое тело функции.
```

<a id="sym-1498600"></a>

## BuildPatchServices::operator <<

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 401 · function

```
FArchive & BuildPatchServices::operator <<(FArchive & Ar,FManifestHeader & Header)
```

Границы Ctags · строки 401–481

```
403 Если (Ar.IsError())
405   Возвращает Ar
408 Объявляет — const int64 StartPos = Ar.Tell();
409 Объявляет — const int64 ArchiveSizeLeft = Ar.TotalSize() - StartPos;
410 Объявляет — uint32 ExpectedSerializedBytes = 0;
412 Объявляет — bool bSuccess = Ar.IsSaving() || (ArchiveSizeLeft >= ManifestHeaderVersionSizes[(int32)EFeatureLevel::Original]);
413 Если (bSuccess)
416   Объявляет — uint32 Magic = MANIFEST_HEADER_MAGIC;
417   Объявляет — uint8 StoredAs = (uint8)Header.StoredAs;
418   Записывает в Header.HeaderSize значение ManifestHeaderVersionSizes[(int32)Header.Version]
419   Операция — Ar << Magic
420   Операция — Ar << Header.HeaderSize
421   Операция — Ar << Header.DataSizeUncompressed
422   Операция — Ar << Header.DataSizeCompressed
423   Вызывает Ar.Serialize(Header.SHAHash.Hash, FSHA1::DigestSize)
424   Операция — Ar << StoredAs
425   Записывает в Header.StoredAs значение (EManifestStorageFlags)StoredAs
426   Записывает в bSuccess значение Magic == MANIFEST_HEADER_MAGIC && !Ar.IsError()
427   Записывает в ExpectedSerializedBytes значение ManifestHeaderVersionSizes[(int32)EFeatureLevel::Original]
430   Если (bSuccess && Header.HeaderSize > ManifestHeaderVersionSizes[(int32)EFeatureLevel::Original])
432     Объявляет — int32 Version = (int32)Header.Version;
433     Операция — Ar << Version
434     Записывает в Header.Version значение (EFeatureLevel)Version
435     Записывает в bSuccess значение !Ar.IsError()
436     Записывает в ExpectedSerializedBytes значение ManifestHeaderVersionSizes[(int32)EFeatureLevel::StoredAsBinaryData]
439   Иначе
439     Если (bSuccess && Ar.IsLoading())
441       Записывает в Header.Version значение EFeatureLevel::StoredAsCompressedUClass
446   Если (!Ar.IsError() && Header.Version >= EFeatureLevel::ChunkEncryptionSupport)
448     Операция — Ar << Header.EncryptionSecretId
449     Вызывает Ar.Serialize(Header.EncryptionAuthTag, AES256_GCM_AuthTagSizeInBytes)
450     Записывает в ExpectedSerializedBytes значение ManifestHeaderVersionSizes[(int32)EFeatureLevel::ChunkEncryptionSupport]
463 Записывает в bSuccess значение bSuccess && (Ar.Tell() - StartPos) == ExpectedSerializedBytes
465 Если (bSuccess)
468   Вызывает Ar.Seek(StartPos + Header.HeaderSize)
470 Иначе
473   Если (Ar.IsLoading())
475     Вызывает FMemory::Memzero(Header)
477   Вызывает Ar.SetError()
480 Возвращает Ar
```

<a id="sym-1498601"></a>

## BuildPatchServices::FManifestMeta::FManifestMeta

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 486 · function

```
BuildPatchServices::FManifestMeta::FManifestMeta()
```

AST · строки 486–492

```
487 Инициализирует — : FeatureLevel(BuildPatchServices::EFeatureLevel::Invalid) , bIsFileData(false) , AppID(INDEX_NONE) , BuildId(FBuildPatchUtils::GenerateNewBuildId())
491 Пустое тело функции.
```

<a id="sym-1498602"></a>

## BuildPatchServices::operator <<

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 494 · function

```
FArchive & BuildPatchServices::operator <<(FArchive & Ar,FManifestMeta & Meta)
```

Границы Ctags · строки 494–569

```
496 Если (Ar.IsError())
498   Возвращает Ar
502 Объявляет — const int64 StartPos = Ar.Tell();
503 Объявляет — uint32 DataSize = 0;
504 Объявляет — EManifestMetaVersion DataVersion = Ar.IsSaving() ? ManifestVersionHelpers::FeatureLevelToManifestMetaVersion(Meta.FeatureLevel) : EManifestMetaVersion::Latest;
506 Объявляет — uint8 DataVersionInt = (uint8)DataVersion;
507 Операция — Ar << DataSize
508 Операция — Ar << DataVersionInt
509 Записывает в DataVersion значение (EManifestMetaVersion)DataVersionInt
513 Если (!Ar.IsError() && DataVersion >= EManifestMetaVersion::Original)
515   Объявляет — int32 FeatureLevelInt = (int32)Meta.FeatureLevel;
516   Объявляет — uint8 IsFileDataInt = Meta.bIsFileData ? 1 : 0;
517   Операция — Ar << FeatureLevelInt
518   Операция — Ar << IsFileDataInt
519   Операция — Ar << Meta.AppID
520   Операция — Ar << Meta.AppName
521   Операция — Ar << Meta.BuildVersion
522   Операция — Ar << Meta.LaunchExe
523   Операция — Ar << Meta.LaunchCommand
524   Операция — Ar << Meta.PrereqIds
525   Операция — Ar << Meta.PrereqName
526   Операция — Ar << Meta.PrereqPath
527   Операция — Ar << Meta.PrereqArgs
528   Записывает в Meta.FeatureLevel значение (EFeatureLevel)FeatureLevelInt
529   Записывает в Meta.bIsFileData значение IsFileDataInt == 1
533 Если (!Ar.IsError() && DataVersion >= EManifestMetaVersion::SerialisesBuildId)
535   Операция — Ar << Meta.BuildId
538 Иначе
538   Если (!Ar.IsError() && Ar.IsLoading())
540     Записывает в Meta.BuildId значение FBuildPatchUtils::GetBackwardsCompatibleBuildId(Meta)
544 Если (!Ar.IsError() && DataVersion >= EManifestMetaVersion::SerialisesUnistallActions)
546   Операция — Ar << Meta.UninstallActionPath
547   Операция — Ar << Meta.UninstallActionArgs
557 Если (!Ar.IsError() && Ar.IsSaving())
559   Объявляет — const int64 EndPos = Ar.Tell();
560   Записывает в DataSize значение EndPos - StartPos
561   Вызывает Ar.Seek(StartPos)
562   Операция — Ar << DataSize
563   Вызывает Ar.Seek(EndPos)
567 Вызывает Ar.Seek(StartPos + DataSize)
568 Возвращает Ar
```

<a id="sym-1498603"></a>

## BuildPatchServices::FChunkDataList::FChunkDataList

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 574 · function

```
BuildPatchServices::FChunkDataList::FChunkDataList()
```

AST · строки 574–577

```
575 Инициализирует — : FeatureLevel(BuildPatchServices::EFeatureLevel::Invalid)
576 Пустое тело функции.
```

<a id="sym-1498604"></a>

## BuildPatchServices::operator <<

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 579 · function

```
FArchive & BuildPatchServices::operator <<(FArchive & Ar,FChunkDataList & ChunkDataList)
```

Границы Ctags · строки 579–650

```
581 Если (Ar.IsError())
583   Возвращает Ar
587 Объявляет — const int64 StartPos = Ar.Tell();
588 Объявляет — uint32 DataSize = 0;
589 Объявляет — EChunkDataListVersion DataVersion = Ar.IsSaving() ? ManifestVersionHelpers::FeatureLevelToChunkDataListVersion(ChunkDataList.FeatureLevel) : EChunkDataListVersion::Latest;
590 Объявляет — int32 ElementCount = ChunkDataList.ChunkList.Num();
592 Объявляет — uint8 DataVersionInt = (uint8)DataVersion;
593 Операция — Ar << DataSize
594 Операция — Ar << DataVersionInt
595 Операция — Ar << ElementCount
596 Записывает в DataVersion значение (EChunkDataListVersion)DataVersionInt
600 Вызывает ChunkDataList.ChunkList.AddDefaulted(ElementCount - ChunkDataList.ChunkList.Num())
601 Вызывает checkf(ElementCount == ChunkDataList.ChunkList.Num(), TEXT("Programmer error with count and array initialisation sync up."))
607 Если (!Ar.IsError() && DataVersion >= EChunkDataListVersion::Original)
609   Перебор — for (FChunkInfo& ChunkInfo : ChunkDataList.ChunkList)
609     Операция — Ar << ChunkInfo.Guid
610   Перебор — for (FChunkInfo& ChunkInfo : ChunkDataList.ChunkList)
610     Операция — Ar << ChunkInfo.Hash
611   Перебор — for (FChunkInfo& ChunkInfo : ChunkDataList.ChunkList)
611     Операция — Ar << ChunkInfo.ShaHash
612   Перебор — for (FChunkInfo& ChunkInfo : ChunkDataList.ChunkList)
612     Операция — Ar << ChunkInfo.GroupNumber
613   Перебор — for (FChunkInfo& ChunkInfo : ChunkDataList.ChunkList)
613     Операция — Ar << ChunkInfo.DataSizeUncompressed
614   Перебор — for (FChunkInfo& ChunkInfo : ChunkDataList.ChunkList)
614     Операция — Ar << ChunkInfo.FileSize
618 Если (!Ar.IsError() && DataVersion >= EChunkDataListVersion::SerialisesEncryptionSecretId)
620   Перебор — for (FChunkInfo& ChunkInfo : ChunkDataList.ChunkList)
620     Операция — Ar << ChunkInfo.EncryptionSecretId
622 Если (!Ar.IsError() && DataVersion >= EChunkDataListVersion::SerialisesCompressesDataSize)
624   Перебор — for (FChunkInfo& ChunkInfo : ChunkDataList.ChunkList)
624     Операция — Ar << ChunkInfo.DataSizeCompressed
626 Если (!Ar.IsError() && DataVersion >= EChunkDataListVersion::SerialisesAESAuthTag)
628   Перебор — for (FChunkInfo& ChunkInfo : ChunkDataList.ChunkList)
628     Вызывает Ar.Serialize(ChunkInfo.AESAuthTag.AuthTag, AES256_GCM_AuthTagSizeInBytes)
638 Если (!Ar.IsError() && Ar.IsSaving())
640   Объявляет — const int64 EndPos = Ar.Tell();
641   Записывает в DataSize значение EndPos - StartPos
642   Вызывает Ar.Seek(StartPos)
643   Операция — Ar << DataSize
644   Вызывает Ar.Seek(EndPos)
648 Вызывает Ar.Seek(StartPos + DataSize)
649 Возвращает Ar
```

<a id="sym-1498605"></a>

## BuildPatchServices::FFileManifest::FFileManifest

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 655 · function

```
BuildPatchServices::FFileManifest::FFileManifest()
```

AST · строки 655–659

```
656 Инициализирует — : FileMetaFlags(EFileMetaFlags::None) , FileSize(0)
658 Пустое тело функции.
```

<a id="sym-1498606"></a>

## BuildPatchServices::FFileManifestList::FFileManifestList

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 664 · function

```
BuildPatchServices::FFileManifestList::FFileManifestList()
```

AST · строки 664–667

```
665 Инициализирует — : FeatureLevel(BuildPatchServices::EFeatureLevel::Invalid)
666 Пустое тело функции.
```

<a id="sym-1498607"></a>

## BuildPatchServices::FFileManifestList::OnPostLoad

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 669 · function

```
void BuildPatchServices::FFileManifestList::OnPostLoad()
```

AST · строки 669–675

```
671 Перебор — for (FFileManifest& FileManifest : FileList)
673   Записывает в FileManifest.FileSize значение Algo::Accumulate<int64>(FileManifest.ChunkParts, 0, [](int64 Count, const FChunkPart& ChunkPart){ return Count + ChunkPart.Size; })
```

<a id="sym-1498608"></a>

## BuildPatchServices::FFileManifestList::OnPostLoad::__anon86925d940102

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 673 · function

```
BuildPatchServices::FFileManifestList::OnPostLoad::__anon86925d940102(int64 Count, const FChunkPart& ChunkPart)
```

Лямбда AST · строки 673–673

```
673 Захват лямбды — []
673 Возвращает Count + ChunkPart.Size
```

<a id="sym-1498609"></a>

## BuildPatchServices::operator <<

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 677 · function

```
FArchive & BuildPatchServices::operator <<(FArchive & Ar,FFileManifestList & FileDataList)
```

Границы Ctags · строки 677–755

```
679 Если (Ar.IsError())
681   Возвращает Ar
685 Объявляет — const int64 StartPos = Ar.Tell();
686 Объявляет — uint32 DataSize = 0;
687 Объявляет — EFileManifestListVersion DataVersion = Ar.IsSaving() ? ManifestVersionHelpers::FeatureLevelToFileManifestListVersion(FileDataList.FeatureLevel) : EFileManifestListVersion::Latest;
688 Объявляет — int32 ElementCount = FileDataList.FileList.Num();
690 Объявляет — uint8 DataVersionInt = (uint8)DataVersion;
691 Операция — Ar << DataSize
692 Операция — Ar << DataVersionInt
693 Операция — Ar << ElementCount
694 Записывает в DataVersion значение (EFileManifestListVersion)DataVersionInt
698 Вызывает FileDataList.FileList.AddDefaulted(ElementCount - FileDataList.FileList.Num())
699 Вызывает checkf(ElementCount == FileDataList.FileList.Num(), TEXT("Programmer error with count and array initialisation sync up."))
702 Если (!Ar.IsError() && DataVersion >= EFileManifestListVersion::Original)
704   Перебор — for (FFileManifest& FileManifest : FileDataList.FileList)
704     Операция — Ar << FileManifest.Filename
705   Перебор — for (FFileManifest& FileManifest : FileDataList.FileList)
705     Операция — Ar << FileManifest.SymlinkTarget
706   Перебор — for (FFileManifest& FileManifest : FileDataList.FileList)
706     Операция — Ar << FileManifest.SHA1Hash
707   Перебор — for (FFileManifest& FileManifest : FileDataList.FileList)
709     Объявляет — uint8 FileMetaFlagsInt = (uint8)FileManifest.FileMetaFlags;
710     Операция — Ar << FileMetaFlagsInt
711     Записывает в FileManifest.FileMetaFlags значение (EFileMetaFlags)FileMetaFlagsInt
713   Перебор — for (FFileManifest& FileManifest : FileDataList.FileList)
713     Операция — Ar << FileManifest.InstallTags
714   Перебор — for (FFileManifest& FileManifest : FileDataList.FileList)
714     Операция — Ar << FileManifest.ChunkParts
718 Если (!Ar.IsError() && DataVersion >= EFileManifestListVersion::HasMD5AndMIMEType)
720   Перебор — for (FFileManifest& FileManifest : FileDataList.FileList)
720     Операция — Ar << FileManifest.MD5Hash
721   Перебор — for (FFileManifest& FileManifest : FileDataList.FileList)
721     Операция — Ar << FileManifest.MIMEType
725 Если (!Ar.IsError() && DataVersion >= EFileManifestListVersion::HasSHA256)
727   Перебор — for (FFileManifest& FileManifest : FileDataList.FileList)
727     Операция — Ar << FileManifest.SHA256Hash
737 Если (!Ar.IsError() && Ar.IsSaving())
739   Объявляет — const int64 EndPos = Ar.Tell();
740   Записывает в DataSize значение EndPos - StartPos
741   Вызывает Ar.Seek(StartPos)
742   Операция — Ar << DataSize
743   Вызывает Ar.Seek(EndPos)
747 Если (!Ar.IsError() && Ar.IsLoading())
749   Вызывает FileDataList.OnPostLoad()
753 Вызывает Ar.Seek(StartPos + DataSize)
754 Возвращает Ar
```

<a id="sym-1498610"></a>

## BuildPatchServices::FCustomFields::FCustomFields

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 760 · function

```
BuildPatchServices::FCustomFields::FCustomFields()
```

AST · строки 760–763

```
761 Инициализирует — : FeatureLevel(BuildPatchServices::EFeatureLevel::Invalid)
762 Пустое тело функции.
```

<a id="sym-1498611"></a>

## BuildPatchServices::operator <<

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 765 · function

```
FArchive & BuildPatchServices::operator <<(FArchive & Ar,FCustomFields & CustomFields)
```

Границы Ctags · строки 765–830

```
767 Если (Ar.IsError())
769   Возвращает Ar
773 Объявляет — TArray<TTuple<FString, FString>> ArrayFields;
774 Вызывает ArrayFields.Reserve(CustomFields.Fields.Num())
775 Перебор — for (TTuple<FString, FString>& Field : CustomFields.Fields)
777   Вызывает ArrayFields.Emplace(MoveTemp(Field.Get<0>()), MoveTemp(Field.Get<1>()))
779 Вызывает CustomFields.Fields.Empty()
782 Объявляет — const int64 StartPos = Ar.Tell();
783 Объявляет — uint32 DataSize = 0;
784 Объявляет — EChunkDataListVersion DataVersion = EChunkDataListVersion::Latest;
785 Объявляет — int32 ElementCount = ArrayFields.Num();
787 Объявляет — uint8 DataVersionInt = (uint8)DataVersion;
788 Операция — Ar << DataSize
789 Операция — Ar << DataVersionInt
790 Операция — Ar << ElementCount
791 Записывает в DataVersion значение (EChunkDataListVersion)DataVersionInt
793 Вызывает ArrayFields.AddDefaulted(ElementCount - ArrayFields.Num())
794 Вызывает checkf(ElementCount == ArrayFields.Num(), TEXT("Programmer error with count and array initialisation sync up."))
797 Если (!Ar.IsError() && DataVersion >= EChunkDataListVersion::Original)
799   Перебор — for (TTuple<FString, FString>& Field : ArrayFields)
799     Операция — Ar << Field.Get<0>()
800   Перебор — for (TTuple<FString, FString>& Field : ArrayFields)
800     Операция — Ar << Field.Get<1>()
810 Если (!Ar.IsError() && Ar.IsSaving())
812   Объявляет — const int64 EndPos = Ar.Tell();
813   Записывает в DataSize значение EndPos - StartPos
814   Вызывает Ar.Seek(StartPos)
815   Операция — Ar << DataSize
816   Вызывает Ar.Seek(EndPos)
820 Вызывает CustomFields.Fields.Empty(ArrayFields.Num())
821 Перебор — for (TTuple<FString, FString>& Field : ArrayFields)
823   Вызывает CustomFields.Fields.Add(MoveTemp(Field.Get<0>()), MoveTemp(Field.Get<1>()))
825 Вызывает ArrayFields.Empty()
828 Вызывает Ar.Seek(StartPos + DataSize)
829 Возвращает Ar
```

<a id="sym-1498612"></a>

## BuildPatchServices::FEncryptedData::FEncryptedData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 835 · function

```
BuildPatchServices::FEncryptedData::FEncryptedData()
```

AST · строки 835–838

```
836 Инициализирует — : FeatureLevel(BuildPatchServices::EFeatureLevel::Invalid)
837 Пустое тело функции.
```

<a id="sym-1498613"></a>

## BuildPatchServices::operator <<

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 840 · function

```
FArchive & BuildPatchServices::operator <<(FArchive & Ar,FEncryptedData & EncryptedData)
```

Границы Ctags · строки 840–889

```
842 Если (Ar.IsError())
844   Возвращает Ar
848 Если (EncryptedData.FeatureLevel < EFeatureLevel::ManifestEncryptionSupport)
850   Возвращает Ar
854 Объявляет — const int64 StartPos = Ar.Tell();
855 Объявляет — uint32 DataSize = 0;
856 Объявляет — EEncryptedDataVersion DataVersion = Ar.IsSaving() ? ManifestVersionHelpers::FeatureLevelToEncryptedDataVersion(EncryptedData.FeatureLevel) : EEncryptedDataVersion::Latest;
858 Объявляет — uint8 DataVersionInt = (uint8)DataVersion;
859 Операция — Ar << DataSize
860 Операция — Ar << DataVersionInt
861 Записывает в DataVersion значение (EEncryptedDataVersion)DataVersionInt
865 Если (!Ar.IsError() && DataVersion >= EEncryptedDataVersion::Original)
867   Операция — Ar << EncryptedData.Data
877 Если (!Ar.IsError() && Ar.IsSaving())
879   Объявляет — const int64 EndPos = Ar.Tell();
880   Записывает в DataSize значение EndPos - StartPos
881   Вызывает Ar.Seek(StartPos)
882   Операция — Ar << DataSize
883   Вызывает Ar.Seek(EndPos)
887 Вызывает Ar.Seek(StartPos + DataSize)
888 Возвращает Ar
```

<a id="sym-1498614"></a>

## BuildPatchServices::FManifestData::Init

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 893 · function

```
void BuildPatchServices::FManifestData::Init()
```

AST · строки 893–912

```
895 Ветка препроцессора — #if !BUILDPATCHSERVICES_NOUOBJECT
896   Вызывает FManifestUObject::Init()
899 Ветка препроцессора — #if DO_CHECK && !UE_BUILD_SHIPPING
901   Перебор — for (EFeatureLevel FeatureLevel : TEnumRange<EFeatureLevel>())
903     Объявляет — FManifestHeader Header;
904     Записывает в Header.Version значение FeatureLevel
905     Объявляет — TArray<uint8> Data;
906     Объявляет — FMemoryWriter Ar(Data);
907     Операция — Ar << Header
908     Вызывает check(Header.HeaderSize == Data.Num())
909     Вызывает check(Header.HeaderSize == ManifestHeaderVersionSizes[(int32)FeatureLevel])
```

<a id="sym-1498615"></a>

## BuildPatchServices::FManifestData::Serialize

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.cpp, строка 914 · function

```
bool BuildPatchServices::FManifestData::Serialize(FArchive & Ar,FBuildPatchAppManifest & AppManifest,BuildPatchServices::EFeatureLevel SaveFormat)
```

AST · строки 914–1104

```
916 Объявляет — const EFeatureLevel OriginalFormat = AppManifest.GetFeatureLevel();
917 Если (Ar.IsError())
919   Возвращает false
923 Если (Ar.IsSaving() && OriginalFormat > EFeatureLevel::Latest)
925   Вызывает UE_LOGF(LogManifestData, Error, "FManifestData::Serialize: Trying to save an unrecognized format, Latest format %d, Original format %d", static_cast<uint32>(EFeatureLevel::Latest), static_cast<uint32>(OriginalFormat))
927   Вызывает Ar.SetError()
928   Возвращает false
930 Объявляет — bool bSuccess = true;
932 Если (Ar.IsSaving() && SaveFormat < EFeatureLevel::StoredAsBinaryData)
934   Записывает в bSuccess значение FManifestUObject::SaveToArchive(Ar, AppManifest)
936 Иначе
938   Объявляет — const int64 StartPos = Ar.Tell();
939   Объявляет — FManifestHeader Header;
940   Записывает в Header.Version значение SaveFormat
943   Если (Ar.IsLoading())
945     Операция — Ar << Header
946     Записывает в bSuccess значение !Ar.IsError()
947     Записывает в AppManifest.EncryptionSecretId значение Header.EncryptionSecretId
948     Вызывает FMemory::Memcpy(AppManifest.EncryptionAuthTag.AuthTag, Header.EncryptionAuthTag, AES256_GCM_AuthTagSizeInBytes)
951   Иначе
953     Записывает в Header.EncryptionSecretId значение AppManifest.EncryptionSecretId
954     Вызывает FMemory::Memcpy(Header.EncryptionAuthTag, AppManifest.EncryptionAuthTag.AuthTag, AES256_GCM_AuthTagSizeInBytes)
958   Если (Ar.IsLoading() && Header.Version < EFeatureLevel::StoredAsBinaryData)
960     Объявляет — const uint32 FullDataSize = ManifestDataHelpers::GetFullDataSize(Header);
961     Объявляет — TArray<uint8> FullData;
962     Вызывает FullData.AddUninitialized(FullDataSize)
963     Вызывает Ar.Seek(StartPos)
964     Вызывает Ar.Serialize(FullData.GetData(), FullDataSize)
965     Записывает в bSuccess значение FManifestUObject::LoadFromMemory(FullData, AppManifest)
967     Записывает в AppManifest.bNeedsResaving значение true
969   Иначе
971     Объявляет — TArray<uint8> ManifestRawData;
973     Если (bSuccess && Ar.IsLoading())
976       Вызывает ManifestRawData.AddUninitialized(Header.DataSizeCompressed)
977       Вызывает Ar.Serialize(ManifestRawData.GetData(), Header.DataSizeCompressed)
978       Записывает в bSuccess значение !Ar.IsError()
981     Если (bSuccess && Ar.IsLoading() && EnumHasAllFlags(Header.StoredAs, EManifestStorageFlags::Compressed))
983       Записывает в bSuccess значение ManifestDataHelpers::UncompressManifestMemory(ManifestRawData, Header.DataSizeUncompressed)
986     Если (bSuccess && Ar.IsLoading())
988       Объявляет — FSHAHash DataHash;
989       Вызывает FSHA1::HashBuffer(ManifestRawData.GetData(), ManifestRawData.Num(), DataHash.Hash)
990       Записывает в bSuccess значение DataHash == Header.SHAHash
992     Если (bSuccess)
995       Если (Ar.IsSaving())
997         Записывает в AppManifest.ManifestMeta.FeatureLevel значение SaveFormat
998         Записывает в AppManifest.ChunkDataList.FeatureLevel значение SaveFormat
999         Записывает в AppManifest.FileManifestList.FeatureLevel значение SaveFormat
1000         Записывает в AppManifest.CustomFields.FeatureLevel значение SaveFormat
1001         Записывает в AppManifest.EncryptedData.FeatureLevel значение SaveFormat
1005       Объявляет — TUniquePtr<FArchive> RawAr = ManifestDataHelpers::CreateMemoryArchive(Ar.IsLoading(), ManifestRawData);
1007       Операция — *RawAr << AppManifest.ManifestMeta
1010       Если (Ar.IsLoading())
1012         Записывает в AppManifest.ChunkDataList.FeatureLevel значение AppManifest.ManifestMeta.FeatureLevel
1013         Записывает в AppManifest.FileManifestList.FeatureLevel значение AppManifest.ManifestMeta.FeatureLevel
1014         Записывает в AppManifest.CustomFields.FeatureLevel значение AppManifest.ManifestMeta.FeatureLevel
1015         Записывает в AppManifest.EncryptedData.FeatureLevel значение AppManifest.ManifestMeta.FeatureLevel
1018       Операция — *RawAr << AppManifest.ChunkDataList
1019       Операция — *RawAr << AppManifest.FileManifestList
1020       Операция — *RawAr << AppManifest.CustomFields
1021       Записывает в bSuccess значение !RawAr->IsError()
1024       Если (bSuccess && Header.Version >= EFeatureLevel::ManifestEncryptionSupport)
1026         Если (Header.EncryptionSecretId.IsValid())
1028           Операция — *RawAr << AppManifest.EncryptedData
1029           Записывает в bSuccess значение !RawAr->IsError()
1030           Записывает в AppManifest.bIsManifestEncrypted значение AppManifest.EncryptedData.Data.Num() > 0
1042       Если (Ar.IsSaving())
1044         Записывает в AppManifest.ManifestMeta.FeatureLevel значение OriginalFormat
1045         Записывает в AppManifest.ChunkDataList.FeatureLevel значение OriginalFormat
1046         Записывает в AppManifest.FileManifestList.FeatureLevel значение OriginalFormat
1047         Записывает в AppManifest.CustomFields.FeatureLevel значение OriginalFormat
1048         Записывает в AppManifest.EncryptedData.FeatureLevel значение OriginalFormat
1052     Если (bSuccess && Ar.IsSaving())
1054       Объявляет — FSHAHash DataHash;
1055       Вызывает FSHA1::HashBuffer(ManifestRawData.GetData(), ManifestRawData.Num(), DataHash.Hash)
1056       Записывает в Header.SHAHash значение DataHash
1059     Если (bSuccess && Ar.IsSaving())
1061       Записывает в Header.DataSizeUncompressed значение ManifestRawData.Num()
1062       Записывает в Header.StoredAs значение ManifestDataHelpers::CompressManifestMemory(ManifestRawData)
1063       Записывает в Header.DataSizeCompressed значение ManifestRawData.Num()
1066     Если (bSuccess && Ar.IsSaving() && AppManifest.EncryptionSecretId.IsValid())
1068       Записывает в Header.EncryptionSecretId значение AppManifest.EncryptionSecretId
1069       Вызывает FMemory::Memcpy(Header.EncryptionAuthTag, AppManifest.EncryptionAuthTag.AuthTag, AES256_GCM_AuthTagSizeInBytes)
1070       Если (AppManifest.bIsManifestEncrypted)
1072         Вызывает EnumAddFlags(Header.StoredAs, EManifestStorageFlags::Encrypted)
1076     Если (bSuccess && Ar.IsSaving())
1078       Вызывает Ar.Seek(StartPos)
1079       Операция — Ar << Header
1080       Вызывает Ar.Serialize(ManifestRawData.GetData(), ManifestRawData.Num())
1081       Вызывает Ar.Flush()
1082       Записывает в bSuccess значение !Ar.IsError()
1085     Если (bSuccess && Ar.IsLoading())
1087       Вызывает AppManifest.FileManifestList.OnPostLoad()
1088       Вызывает AppManifest.InitLookups()
1092   Объявляет — const int64 DataLocation = StartPos + Header.HeaderSize + Header.DataSizeCompressed;
1093   Если (bSuccess && Ar.Tell() != DataLocation)
1095     Вызывает Ar.Seek(DataLocation)
1098 Записывает в bSuccess значение bSuccess && !Ar.IsError()
1099 Если (!bSuccess)
1101   Вызывает Ar.SetError()
1103 Возвращает bSuccess
```

<a id="sym-1498616"></a>

## BuildPatchServices::ENUM_CLASS_FLAGS

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 31 · prototype

```
BuildPatchServices::ENUM_CLASS_FLAGS(EManifestStorageFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1498617"></a>

## BuildPatchServices::ManifestVersionHelpers::GetChunkSubdir

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 43 · prototype

```
const TCHAR * BuildPatchServices::ManifestVersionHelpers::GetChunkSubdir(EFeatureLevel FeatureLevel)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498585)

Комментарий исходника

```
Get the chunk subdirectory for used for a specific manifest version, e.g. Chunks, ChunksV2 etc.
@param FeatureLevel   The version of the manifest.
@return the subdirectory name that this manifest version will access.
```

<a id="sym-1498618"></a>

## BuildPatchServices::ManifestVersionHelpers::GetFileSubdir

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 50 · prototype

```
const TCHAR * BuildPatchServices::ManifestVersionHelpers::GetFileSubdir(EFeatureLevel FeatureLevel)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498586)

Комментарий исходника

```
Get the file data subdirectory for used for a specific manifest version, e.g. Files, FilesV2 etc.
@param FeatureLevel   The version of the manifest.
@return the subdirectory name that this manifest version will access.
```

<a id="sym-1498619"></a>

## BuildPatchServices::ManifestDataHelpers::CompressManifestMemory

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 55 · prototype

```
EManifestStorageFlags BuildPatchServices::ManifestDataHelpers::CompressManifestMemory(TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498593)

<a id="sym-1498620"></a>

## BuildPatchServices::ManifestDataHelpers::UncompressManifestMemory

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 56 · prototype

```
bool BuildPatchServices::ManifestDataHelpers::UncompressManifestMemory(TArray<uint8> & Data,uint32 DataSizeUncompressed)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498594)

<a id="sym-1498621"></a>

## BuildPatchServices::ManifestDataHelpers::ObfuscateString

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 57 · prototype

```
FString BuildPatchServices::ManifestDataHelpers::ObfuscateString(const FString & String)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498595)

<a id="sym-1498622"></a>

## BuildPatchServices::ManifestDataHelpers::ObfuscateStrings

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 58 · prototype

```
TArray<FString> BuildPatchServices::ManifestDataHelpers::ObfuscateStrings(const TArray<FString> & String)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498596)

<a id="sym-1498623"></a>

## BuildPatchServices::ManifestDataHelpers::ObfuscateStrings

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 59 · prototype

```
TSet<FString> BuildPatchServices::ManifestDataHelpers::ObfuscateStrings(const TSet<FString> & Strings)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498597)

<a id="sym-1498624"></a>

## BuildPatchServices::FManifestHeader::FManifestHeader

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 65 · prototype

```
BuildPatchServices::FManifestHeader::FManifestHeader()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498599)

<a id="sym-1498625"></a>

## BuildPatchServices::FManifestMeta::FManifestMeta

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 93 · prototype

```
BuildPatchServices::FManifestMeta::FManifestMeta()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498601)

<a id="sym-1498626"></a>

## BuildPatchServices::FChunkDataList::FChunkDataList

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 141 · prototype

```
BuildPatchServices::FChunkDataList::FChunkDataList()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498603)

<a id="sym-1498627"></a>

## BuildPatchServices::FFileManifest::FFileManifest

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 157 · prototype

```
BuildPatchServices::FFileManifest::FFileManifest()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498605)

<a id="sym-1498628"></a>

## BuildPatchServices::FFileManifestList::FFileManifestList

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 184 · prototype

```
BuildPatchServices::FFileManifestList::FFileManifestList()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498606)

<a id="sym-1498629"></a>

## BuildPatchServices::FFileManifestList::OnPostLoad

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 197 · prototype

```
void BuildPatchServices::FFileManifestList::OnPostLoad()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498607)

Комментарий исходника

```
Helper to sort and calculate file sizes after loading.
```

<a id="sym-1498630"></a>

## BuildPatchServices::FCustomFields::FCustomFields

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 204 · prototype

```
BuildPatchServices::FCustomFields::FCustomFields()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498610)

<a id="sym-1498631"></a>

## BuildPatchServices::FEncryptedData::FEncryptedData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 220 · prototype

```
BuildPatchServices::FEncryptedData::FEncryptedData()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498612)

<a id="sym-1498632"></a>

## BuildPatchServices::FManifestData::Init

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 237 · prototype

```
void BuildPatchServices::FManifestData::Init()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498614)

<a id="sym-1498633"></a>

## BuildPatchServices::FManifestData::Serialize

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 238 · prototype

```
bool BuildPatchServices::FManifestData::Serialize(FArchive & Ar,FBuildPatchAppManifest & AppManifest,BuildPatchServices::EFeatureLevel SaveFormat=BuildPatchServices::EFeatureLevel::Latest)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498615)

<a id="sym-1498634"></a>

## ENUM_RANGE_BY_FIRST_AND_LAST

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestData.h, строка 242 · prototype

```
ENUM_RANGE_BY_FIRST_AND_LAST(BuildPatchServices::EFeatureLevel,BuildPatchServices::EFeatureLevel::Original,BuildPatchServices::EFeatureLevel::Latest)
```

[Одноимённые определения макроса](macros.md#macro-512)

<a id="sym-1498635"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogManifestUObject,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1498636"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogManifestUObject)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1498637"></a>

## FCustomFieldData::FCustomFieldData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 25 · function

```
FCustomFieldData::FCustomFieldData()
```

AST · строки 25–29

```
26 Инициализирует — : Key(TEXT("")) , Value(TEXT(""))
28 Пустое тело функции.
```

<a id="sym-1498638"></a>

## FCustomFieldData::FCustomFieldData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 31 · function

```
FCustomFieldData::FCustomFieldData(const FString & InKey,const FString & InValue)
```

AST · строки 31–35

```
32 Инициализирует — : Key(InKey) , Value(InValue)
34 Пустое тело функции.
```

<a id="sym-1498639"></a>

## FSHAHashData::FSHAHashData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 39 · function

```
FSHAHashData::FSHAHashData()
```

Передаёт управление FMemory::Memset с аргументами Hash, 0, FSHA1::DigestSize. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает FMemory::Memset(Hash, 0, FSHA1::DigestSize)
```

<a id="sym-1498640"></a>

## FChunkInfoData::FChunkInfoData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 46 · function

```
FChunkInfoData::FChunkInfoData()
```

AST · строки 46–53

```
47 Инициализирует — : Guid() , Hash(0) , ShaHash() , FileSize(0) , GroupNumber(0)
52 Пустое тело функции.
```

<a id="sym-1498641"></a>

## FChunkPartData::FChunkPartData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 57 · function

```
FChunkPartData::FChunkPartData()
```

AST · строки 57–62

```
58 Инициализирует — : Guid() , Offset(0) , Size(0)
61 Пустое тело функции.
```

<a id="sym-1498642"></a>

## FFileManifestData::FFileManifestData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 66 · function

```
FFileManifestData::FFileManifestData()
```

AST · строки 66–73

```
67 Инициализирует — : Filename(TEXT("")) , bIsUnixExecutable(false) , SymlinkTarget(TEXT("")) , bIsReadOnly(false) , bIsCompressed(false)
72 Пустое тело функции.
```

<a id="sym-1498643"></a>

## UBuildPatchManifest::UBuildPatchManifest

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 77 · function

```
UBuildPatchManifest::UBuildPatchManifest(const FObjectInitializer & ObjectInitializer)
```

AST · строки 77–94

```
78 Инициализирует — : Super(ObjectInitializer) , ManifestFileVersion(static_cast<uint8>(BuildPatchServices::EFeatureLevel::Invalid)) , bIsFileData(false) , AppID(INDEX_NONE) , AppName(TEXT("")) , BuildVersion(TEXT("")) , LaunchExe(TEXT("")) , LaunchCommand(TEXT("")) , PrereqIds() , PrereqName(TEXT("")) , PrereqPath(TEXT("")) , PrereqArgs(TEXT("")) , FileManifestList() , ChunkList() , CustomFields()
93 Пустое тело функции.
```

<a id="sym-1498644"></a>

## UBuildPatchManifest::~UBuildPatchManifest

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 96 · function

```
UBuildPatchManifest::~UBuildPatchManifest()
```

AST · строки 96–98

```
97 Пустое тело функции.
```

<a id="sym-1498645"></a>

## ManifestUObjectHelpers::CreateUBuildPatchManifestFromAsync

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 102 · function

```
UBuildPatchManifest * ManifestUObjectHelpers::CreateUBuildPatchManifestFromAsync()
```

AST · строки 102–108

```
104 Объявляет — FGCScopeGuard GCGuard;
105 Объявляет — UBuildPatchManifest* Data = NewObject<UBuildPatchManifest>();
106 Вызывает Data->AddToRoot()
107 Возвращает Data
```

<a id="sym-1498646"></a>

## ManifestUObjectHelpers::FromChunkPartData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 110 · function

```
BuildPatchServices::FChunkPart ManifestUObjectHelpers::FromChunkPartData(const FChunkPartData & Input)
```

AST · строки 110–117

```
112 Объявляет — BuildPatchServices::FChunkPart Output;
113 Записывает в Output.Guid значение Input.Guid
114 Записывает в Output.Offset значение Input.Offset
115 Записывает в Output.Size значение Input.Size
116 Возвращает Output
```

<a id="sym-1498647"></a>

## ManifestUObjectHelpers::FromFileManifestData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 119 · function

```
BuildPatchServices::FFileManifest ManifestUObjectHelpers::FromFileManifestData(const FFileManifestData & Input)
```

AST · строки 119–132

```
121 Объявляет — BuildPatchServices::FFileManifest Output;
122 Записывает в Output.Filename значение Input.Filename
123 Вызывает FMemory::Memcpy(Output.SHA1Hash.Hash, Input.FileHash.Hash, FSHA1::DigestSize)
124 Вызывает Output.ChunkParts.Empty(Input.FileChunkParts.Num())
125 Вызывает Algo::Transform(Input.FileChunkParts, Output.ChunkParts, &ManifestUObjectHelpers::FromChunkPartData)
126 Записывает в Output.InstallTags значение Input.InstallTags
127 Записывает в Output.SymlinkTarget значение Input.SymlinkTarget
128 Обновляет Output.FileMetaFlags операцией |= с Input.bIsReadOnly ? EFileMetaFlags::ReadOnly : EFileMetaFlags::None
129 Обновляет Output.FileMetaFlags операцией |= с Input.bIsCompressed ? EFileMetaFlags::Compressed : EFileMetaFlags::None
130 Обновляет Output.FileMetaFlags операцией |= с Input.bIsUnixExecutable ? EFileMetaFlags::UnixExecutable : EFileMetaFlags::None
131 Возвращает Output
```

<a id="sym-1498648"></a>

## ManifestUObjectHelpers::FromChunkInfoData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 134 · function

```
BuildPatchServices::FChunkInfo ManifestUObjectHelpers::FromChunkInfoData(const FChunkInfoData & Input)
```

AST · строки 134–143

```
136 Объявляет — BuildPatchServices::FChunkInfo Output;
137 Записывает в Output.Guid значение Input.Guid
138 Записывает в Output.Hash значение Input.Hash
139 Вызывает FMemory::Memcpy(Output.ShaHash.Hash, Input.ShaHash.Hash, FSHA1::DigestSize)
140 Записывает в Output.FileSize значение Input.FileSize
141 Записывает в Output.GroupNumber значение Input.GroupNumber
142 Возвращает Output
```

<a id="sym-1498649"></a>

## ManifestUObjectHelpers::ToChunkPartData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 145 · function

```
FChunkPartData ManifestUObjectHelpers::ToChunkPartData(const BuildPatchServices::FChunkPart & Input)
```

AST · строки 145–152

```
147 Объявляет — FChunkPartData Output;
148 Записывает в Output.Guid значение Input.Guid
149 Записывает в Output.Offset значение Input.Offset
150 Записывает в Output.Size значение Input.Size
151 Возвращает Output
```

<a id="sym-1498650"></a>

## ManifestUObjectHelpers::ToFileManifestData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 154 · function

```
FFileManifestData ManifestUObjectHelpers::ToFileManifestData(const BuildPatchServices::FFileManifest & Input)
```

AST · строки 154–167

```
156 Объявляет — FFileManifestData Output;
157 Записывает в Output.Filename значение Input.Filename
158 Вызывает FMemory::Memcpy(Output.FileHash.Hash, Input.SHA1Hash.Hash, FSHA1::DigestSize)
159 Вызывает Output.FileChunkParts.Empty(Input.ChunkParts.Num())
160 Вызывает Algo::Transform(Input.ChunkParts, Output.FileChunkParts, &ManifestUObjectHelpers::ToChunkPartData)
161 Записывает в Output.InstallTags значение Input.InstallTags
162 Записывает в Output.bIsUnixExecutable значение EnumHasAllFlags(Input.FileMetaFlags, EFileMetaFlags::UnixExecutable)
163 Записывает в Output.SymlinkTarget значение Input.SymlinkTarget
164 Записывает в Output.bIsReadOnly значение EnumHasAllFlags(Input.FileMetaFlags, EFileMetaFlags::ReadOnly)
165 Записывает в Output.bIsCompressed значение EnumHasAllFlags(Input.FileMetaFlags, EFileMetaFlags::Compressed)
166 Возвращает Output
```

<a id="sym-1498651"></a>

## ManifestUObjectHelpers::ToChunkInfoData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 169 · function

```
FChunkInfoData ManifestUObjectHelpers::ToChunkInfoData(const BuildPatchServices::FChunkInfo & Input)
```

AST · строки 169–178

```
171 Объявляет — FChunkInfoData Output;
172 Записывает в Output.Guid значение Input.Guid
173 Записывает в Output.Hash значение Input.Hash
174 Вызывает FMemory::Memcpy(Output.ShaHash.Hash, Input.ShaHash.Hash, FSHA1::DigestSize)
175 Записывает в Output.FileSize значение Input.FileSize
176 Записывает в Output.GroupNumber значение Input.GroupNumber
177 Возвращает Output
```

<a id="sym-1498652"></a>

## ManifestUObjectHelpers::ToCustomFieldData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 180 · function

```
FCustomFieldData ManifestUObjectHelpers::ToCustomFieldData(const TPair<FString,FString> & Input)
```

AST · строки 180–186

```
182 Объявляет — FCustomFieldData Output;
183 Записывает в Output.Key значение Input.Key
184 Записывает в Output.Value значение Input.Value
185 Возвращает Output
```

<a id="sym-1498653"></a>

## FManifestWriter::FManifestWriter

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 195 · function

```
FManifestWriter::FManifestWriter()
```

AST · строки 195–201

```
196 Инициализирует — : FArchive() , Offset(0)
199 Вызывает this->SetIsPersistent(false)
200 Вызывает this->SetIsSaving(true)
```

<a id="sym-1498654"></a>

## FManifestWriter::Seek

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 203 · function

```
void FManifestWriter::Seek(int64 InPos)
```

Выполняет присваивание Offset из InPos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–206

```
205 Записывает в Offset значение InPos
```

<a id="sym-1498655"></a>

## FManifestWriter::Tell

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 208 · function

```
int64 FManifestWriter::Tell()
```

AST · строки 208–211

```
210 Возвращает Offset
```

<a id="sym-1498656"></a>

## FManifestWriter::GetArchiveName

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 213 · function

```
FString FManifestWriter::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FManifestWriter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает TEXT("FManifestWriter")
```

<a id="sym-1498657"></a>

## FManifestWriter::operator <<

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 218 · function

```
FArchive & FManifestWriter::operator <<(FName & N)
```

Границы Ctags · строки 218–227

```
220 Если (!FNameIndexLookup.Contains(N))
222   Объявляет — const int32 ArNameIndex = FNameIndexLookup.Num();
223   Вызывает FNameIndexLookup.Add(N, ArNameIndex)
225 Операция — *this << FNameIndexLookup[N]
226 Возвращает *this
```

<a id="sym-1498658"></a>

## FManifestWriter::Serialize

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 229 · function

```
void FManifestWriter::Serialize(void * Data,int64 Num)
```

AST · строки 229–248

```
231 Если (Num && !IsError())
233   Объявляет — const int64 NumBytesToAdd = Offset + Num - Bytes.Num();
234   Если (NumBytesToAdd > 0)
236     Объявляет — const int64 NewArrayCount = Bytes.Num() + NumBytesToAdd;
237     Если (NewArrayCount >= MAX_int32)
239       Вызывает SetError()
240       Завершает вызов без значения
242     Вызывает Bytes.AddUninitialized((int32)NumBytesToAdd)
244   Вызывает check((Offset + Num) <= Bytes.Num())
245   Вызывает FMemory::Memcpy(&Bytes[Offset], Data, Num)
246   Обновляет Offset операцией += с Num
```

<a id="sym-1498659"></a>

## FManifestWriter::TotalSize

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 250 · function

```
int64 FManifestWriter::TotalSize()
```

Возвращает результат Bytes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает Bytes.Num()
```

<a id="sym-1498660"></a>

## FManifestWriter::Finalize

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 255 · function

```
void FManifestWriter::Finalize()
```

AST · строки 255–271

```
257 Объявляет — TArray<uint8> FinalData;
258 Объявляет — FMemoryWriter NameTableWriter(FinalData);
259 Объявляет — int32 NumNames = FNameIndexLookup.Num();
260 Вызывает check(NumNames <= MANIFEST_MAX_NAMES)
261 Операция — NameTableWriter << NumNames
262 Перебор — for (auto& MapEntry : FNameIndexLookup)
264   Объявляет — FName& Name = MapEntry.Key;
265   Объявляет — int32& Index = MapEntry.Value;
266   Операция — NameTableWriter << Name
267   Операция — NameTableWriter << Index
269 Вызывает FinalData.Append(Bytes)
270 Записывает в Bytes значение MoveTemp(FinalData)
```

<a id="sym-1498661"></a>

## FManifestWriter::GetBytes

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 273 · function

```
TArray<uint8> & FManifestWriter::GetBytes()
```

Границы Ctags · строки 273–276

```
275 Возвращает Bytes
```

<a id="sym-1498662"></a>

## FManifestReader::FManifestReader

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 290 · function

```
FManifestReader::FManifestReader(const TArray<uint8> & InBytes)
```

AST · строки 290–321

```
291 Инициализирует — : FArchive() , Offset(0) , Bytes(InBytes)
295 Вызывает this->SetIsPersistent(false)
296 Вызывает this->SetIsLoading(true)
299 Объявляет — FMemoryReader NameTableReader(InBytes);
300 Объявляет — int32 NumNames;
301 Операция — NameTableReader << NumNames
304 Если (NumNames < MANIFEST_MAX_NAMES)
306   Вызывает FNameLookup.Empty(NumNames)
307   Цикл — for (; NumNames > 0; --NumNames)
309     Объявляет — FName Name;
310     Объявляет — int32 Index;
311     Операция — NameTableReader << Name
312     Операция — NameTableReader << Index
313     Вызывает FNameLookup.Add(Index, Name)
316 Иначе
318   Вызывает SetError()
320 Записывает в Offset значение NameTableReader.Tell()
```

<a id="sym-1498663"></a>

## FManifestReader::GetArchiveName

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 323 · function

```
FString FManifestReader::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FManifestReader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает TEXT("FManifestReader")
```

<a id="sym-1498664"></a>

## FManifestReader::Seek

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 328 · function

```
void FManifestReader::Seek(int64 InPos)
```

AST · строки 328–332

```
330 Вызывает check(InPos <= Bytes.Num())
331 Записывает в Offset значение InPos
```

<a id="sym-1498665"></a>

## FManifestReader::Tell

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 334 · function

```
int64 FManifestReader::Tell()
```

AST · строки 334–337

```
336 Возвращает Offset
```

<a id="sym-1498666"></a>

## FManifestReader::operator <<

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 339 · function

```
FArchive & FManifestReader::operator <<(FName & N)
```

Границы Ctags · строки 339–361

```
341 Если (IsError())
343   Записывает в N значение NAME_None
345 Иначе
348   Объявляет — int32 ArNameIndex;
349   Операция — *this << ArNameIndex
350   Если (FNameLookup.Contains(ArNameIndex))
352     Записывает в N значение FNameLookup[ArNameIndex]
354   Иначе
356     Записывает в N значение NAME_None
357     Вызывает SetError()
360 Возвращает *this
```

<a id="sym-1498667"></a>

## FManifestReader::Serialize

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 363 · function

```
void FManifestReader::Serialize(void * Data,int64 Num)
```

AST · строки 363–378

```
365 Если (Num && !IsError())
368   Если (Offset + Num <= Bytes.Num())
370     Вызывает FMemory::Memcpy(Data, &Bytes[Offset], Num)
371     Обновляет Offset операцией += с Num
373   Иначе
375     Вызывает SetError()
```

<a id="sym-1498668"></a>

## FManifestReader::TotalSize

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 380 · function

```
int64 FManifestReader::TotalSize()
```

Возвращает результат Bytes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает Bytes.Num()
```

<a id="sym-1498669"></a>

## FManifestUObject::Init

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 394 · function

```
void FManifestUObject::Init()
```

AST · строки 394–404

```
396 Ветка препроцессора — #if !BUILDPATCHSERVICES_NOUOBJECT
401   Вызывает check(IsInGameThread())
402   Вызывает NewObject<UBuildPatchManifest>()
```

<a id="sym-1498670"></a>

## FManifestUObject::LoadFromMemory

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 406 · function

```
bool FManifestUObject::LoadFromMemory(const TArray<uint8> & DataInput,FBuildPatchAppManifest & AppManifest)
```

AST · строки 406–464

```
408 Объявляет — using namespace BuildPatchServices;
409 Ветка препроцессора — #if !BUILDPATCHSERVICES_NOUOBJECT
411   Объявляет — FMemoryReader ManifestFile(DataInput);
412   Объявляет — FManifestHeader Header;
413   Операция — ManifestFile << Header
414   Объявляет — const int32 SignedHeaderSize = Header.HeaderSize;
415   Если (!ManifestFile.IsError() && DataInput.Num() > SignedHeaderSize)
417     Объявляет — FSHAHash DataHash;
418     Вызывает FSHA1::HashBuffer(&DataInput[Header.HeaderSize], DataInput.Num() - Header.HeaderSize, DataHash.Hash)
419     Если (DataHash == Header.SHAHash)
421       Объявляет — const bool bIsCompressed = EnumHasAllFlags(Header.StoredAs, EManifestStorageFlags::Compressed);
422       Объявляет — TArray<uint8> UncompressedData;
423       Если (bIsCompressed && (Header.DataSizeCompressed + Header.HeaderSize) == DataInput.Num())
425         Вызывает UncompressedData.AddUninitialized(Header.DataSizeUncompressed)
426         Если (!FCompression::UncompressMemory( NAME_Zlib, UncompressedData.GetData(), Header.DataSizeUncompressed, &DataInput[Header.HeaderSize], DataInput.Num() - Header.HeaderSize, COMPRESS_BiasMemory))
434           Возвращает false
437       Иначе
437         Если ((Header.DataSizeUncompressed + Header.HeaderSize) == DataInput.Num())
439           Вызывает UncompressedData.Append(&DataInput[Header.HeaderSize], Header.DataSizeUncompressed)
441         Иначе
443           Возвращает false
445       Объявляет — FManifestReader ManifestData(UncompressedData);
446       Возвращает LoadInternal(ManifestData, AppManifest)
448     Иначе
450       Возвращает false
453   Иначе
455     Возвращает false
458   Ветка препроцессора — #else // !BUILDPATCHSERVICES_NOUOBJECT
460     Вызывает UE_LOGF(LogManifestUObject, Error, "FManifestUObject::LoadFromMemory called but UObjects are disabled for BuildPatchServices")
461     Возвращает false
```

<a id="sym-1498671"></a>

## FManifestUObject::SaveToArchive

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 466 · function

```
bool FManifestUObject::SaveToArchive(FArchive & Ar,const FBuildPatchAppManifest & AppManifest)
```

AST · строки 466–520

```
468 Объявляет — using namespace BuildPatchServices;
469 Ветка препроцессора — #if !BUILDPATCHSERVICES_NOUOBJECT
471   Если (Ar.IsSaving())
473     Объявляет — FManifestWriter ManifestData;
474     Объявляет — bool bSaveOk = SaveInternal(ManifestData, AppManifest);
475     Вызывает ManifestData.Finalize()
476     Если (bSaveOk && !ManifestData.IsError())
478       Объявляет — int32 DataSize = ManifestData.TotalSize();
479       Объявляет — TArray<uint8> TempCompressed;
480       Вызывает TempCompressed.AddUninitialized(DataSize)
481       Объявляет — int32 CompressedSize = DataSize;
482       Объявляет — bool bDataIsCompressed = FCompression::CompressMemory( NAME_Zlib, TempCompressed.GetData(), CompressedSize, ManifestData.GetBytes().GetData(), DataSize, COMPRESS_BiasMemory);
489       Вызывает TempCompressed.SetNum(CompressedSize)
491       Объявляет — TArray<uint8>& FileData = bDataIsCompressed ? TempCompressed : ManifestData.GetBytes();
493       Объявляет — FManifestHeader Header;
494       Записывает в Header.Version значение AppManifest.ManifestMeta.FeatureLevel
495       Записывает в Header.StoredAs значение bDataIsCompressed ? EManifestStorageFlags::Compressed : EManifestStorageFlags::RawData
496       Записывает в Header.DataSizeUncompressed значение DataSize
497       Записывает в Header.DataSizeCompressed значение bDataIsCompressed ? CompressedSize : Header.DataSizeUncompressed
498       Вызывает FSHA1::HashBuffer(FileData.GetData(), FileData.Num(), Header.SHAHash.Hash)
501       Операция — Ar << Header
502       Вызывает Ar.Serialize(FileData.GetData(), FileData.Num())
504     Иначе
506       Вызывает Ar.SetError()
508     Возвращает !Ar.IsError()
510   Вызывает Ar.SetError()
511   Возвращает false
513   Ветка препроцессора — #else // !BUILDPATCHSERVICES_NOUOBJECT
515     Вызывает UE_LOGF(LogManifestUObject, Error, "FManifestUObject::SaveToArchive called but UObjects are disabled for BuildPatchServices")
516     Вызывает Ar.SetError()
517     Возвращает false
```

<a id="sym-1498672"></a>

## FManifestUObject::LoadInternal

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 522 · function

```
bool FManifestUObject::LoadInternal(FArchive & Ar,FBuildPatchAppManifest & AppManifest)
```

AST · строки 522–603

```
524 Объявляет — using namespace BuildPatchServices;
525 Ветка препроцессора — #if !BUILDPATCHSERVICES_NOUOBJECT
527   Объявляет — UBuildPatchManifest* Data = ManifestUObjectHelpers::CreateUBuildPatchManifestFromAsync();
531   Объявляет — FPackageFileVersion Version = FPackageFileVersion::CreateUE4Version(VER_UE4_STRUCT_GUID_IN_PROPERTY_TAG - 1);
532   Вызывает Ar.SetUEVer(Version)
534   Если (Ar.IsLoading())
536     Вызывает Data->Serialize(Ar)
538     Вызывает AppManifest.DestroyData()
539     Записывает в AppManifest.ManifestMeta.FeatureLevel значение static_cast<EFeatureLevel>(Data->ManifestFileVersion)
540     Записывает в AppManifest.ManifestMeta.bIsFileData значение MoveTemp(Data->bIsFileData)
541     Записывает в AppManifest.ManifestMeta.AppID значение MoveTemp(Data->AppID)
542     Записывает в AppManifest.ManifestMeta.AppName значение MoveTemp(Data->AppName)
543     Записывает в AppManifest.ManifestMeta.BuildVersion значение MoveTemp(Data->BuildVersion)
544     Записывает в AppManifest.ManifestMeta.LaunchExe значение MoveTemp(Data->LaunchExe)
545     Записывает в AppManifest.ManifestMeta.LaunchCommand значение MoveTemp(Data->LaunchCommand)
546     Записывает в AppManifest.ManifestMeta.PrereqIds значение MoveTemp(Data->PrereqIds)
547     Записывает в AppManifest.ManifestMeta.PrereqName значение MoveTemp(Data->PrereqName)
548     Записывает в AppManifest.ManifestMeta.PrereqPath значение MoveTemp(Data->PrereqPath)
549     Записывает в AppManifest.ManifestMeta.PrereqArgs значение MoveTemp(Data->PrereqArgs)
551     Вызывает AppManifest.FileManifestList.FileList.Empty(Data->FileManifestList.Num())
552     Вызывает Algo::Transform(Data->FileManifestList, AppManifest.FileManifestList.FileList, &ManifestUObjectHelpers::FromFileManifestData)
554     Вызывает AppManifest.ChunkDataList.ChunkList.Empty(Data->ChunkList.Num())
555     Вызывает Algo::Transform(Data->ChunkList, AppManifest.ChunkDataList.ChunkList, &ManifestUObjectHelpers::FromChunkInfoData)
557     Вызывает AppManifest.CustomFields.Fields.Empty(Data->CustomFields.Num())
558     Перебор — for (const FCustomFieldData& CustomField : Data->CustomFields)
560       Вызывает AppManifest.CustomFields.Fields.Add(CustomField.Key, CustomField.Value)
565     Если (AppManifest.ManifestMeta.FeatureLevel == EFeatureLevel::Invalid)
567       Записывает в AppManifest.ManifestMeta.FeatureLevel значение EFeatureLevel::StoredAsCompressedUClass
571     Вызывает AppManifest.FileManifestList.OnPostLoad()
574     Вызывает AppManifest.InitLookups()
576   Иначе
578     Вызывает Ar.SetError()
582   Вызывает Data->AppName.Empty()
583   Вызывает Data->BuildVersion.Empty()
584   Вызывает Data->LaunchExe.Empty()
585   Вызывает Data->LaunchCommand.Empty()
586   Вызывает Data->PrereqIds.Empty()
587   Вызывает Data->PrereqName.Empty()
588   Вызывает Data->PrereqPath.Empty()
589   Вызывает Data->PrereqArgs.Empty()
590   Вызывает Data->FileManifestList.Empty()
591   Вызывает Data->ChunkList.Empty()
592   Вызывает Data->CustomFields.Empty()
594   Вызывает Data->RemoveFromRoot()
595   Возвращает !Ar.IsError()
597   Ветка препроцессора — #else // !BUILDPATCHSERVICES_NOUOBJECT
599     Вызывает UE_LOGF(LogManifestUObject, Error, "FManifestUObject::SerializeInternal called but UObjects are disabled for BuildPatchServices")
600     Возвращает false
```

<a id="sym-1498673"></a>

## FManifestUObject::SaveInternal

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.cpp, строка 605 · function

```
bool FManifestUObject::SaveInternal(FArchive & Ar,const FBuildPatchAppManifest & AppManifest)
```

AST · строки 605–671

```
607 Ветка препроцессора — #if !BUILDPATCHSERVICES_NOUOBJECT
609   Объявляет — UBuildPatchManifest* Data = ManifestUObjectHelpers::CreateUBuildPatchManifestFromAsync();
613   Объявляет — FPackageFileVersion Version = FPackageFileVersion::CreateUE4Version(VER_UE4_STRUCT_GUID_IN_PROPERTY_TAG - 1);
614   Вызывает Ar.SetUEVer(Version)
616   Если (Ar.IsLoading())
618     Вызывает Ar.SetError()
620   Иначе
622     Записывает в Data->ManifestFileVersion значение static_cast<uint8>(AppManifest.ManifestMeta.FeatureLevel)
623     Записывает в Data->bIsFileData значение AppManifest.ManifestMeta.bIsFileData
624     Записывает в Data->AppID значение AppManifest.ManifestMeta.AppID
625     Записывает в Data->AppName значение AppManifest.ManifestMeta.AppName
626     Записывает в Data->BuildVersion значение AppManifest.ManifestMeta.BuildVersion
627     Записывает в Data->LaunchExe значение AppManifest.ManifestMeta.LaunchExe
628     Записывает в Data->LaunchCommand значение AppManifest.ManifestMeta.LaunchCommand
629     Записывает в Data->PrereqIds значение AppManifest.ManifestMeta.PrereqIds
630     Записывает в Data->PrereqName значение AppManifest.ManifestMeta.PrereqName
631     Записывает в Data->PrereqPath значение AppManifest.ManifestMeta.PrereqPath
632     Записывает в Data->PrereqArgs значение AppManifest.ManifestMeta.PrereqArgs
634     Вызывает Data->FileManifestList.Empty(AppManifest.FileManifestList.FileList.Num())
635     Вызывает Algo::Transform(AppManifest.FileManifestList.FileList, Data->FileManifestList, &ManifestUObjectHelpers::ToFileManifestData)
637     Вызывает Data->ChunkList.Empty(AppManifest.ChunkDataList.ChunkList.Num())
638     Вызывает Algo::Transform(AppManifest.ChunkDataList.ChunkList, Data->ChunkList, &ManifestUObjectHelpers::ToChunkInfoData)
640     Вызывает Data->CustomFields.Empty(AppManifest.CustomFields.Fields.Num())
641     Перебор — for (const TPair<FString, FString>& CustomField : AppManifest.CustomFields.Fields)
643       Вызывает Data->CustomFields.Add(ManifestUObjectHelpers::ToCustomFieldData(CustomField))
646     Вызывает Data->Serialize(Ar)
650   Вызывает Data->AppName.Empty()
651   Вызывает Data->BuildVersion.Empty()
652   Вызывает Data->LaunchExe.Empty()
653   Вызывает Data->LaunchCommand.Empty()
654   Вызывает Data->PrereqIds.Empty()
655   Вызывает Data->PrereqName.Empty()
656   Вызывает Data->PrereqPath.Empty()
657   Вызывает Data->PrereqArgs.Empty()
658   Вызывает Data->FileManifestList.Empty()
659   Вызывает Data->ChunkList.Empty()
660   Вызывает Data->CustomFields.Empty()
662   Вызывает Data->RemoveFromRoot()
663   Возвращает !Ar.IsError()
665   Ветка препроцессора — #else // !BUILDPATCHSERVICES_NOUOBJECT
667     Вызывает UE_LOGF(LogManifestUObject, Error, "FManifestUObject::SerializeInternal called but UObjects are disabled for BuildPatchServices")
668     Возвращает false
```

<a id="sym-1498674"></a>

## FCustomFieldData::FCustomFieldData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.h, строка 27 · prototype

```
GENERATED_USTRUCT_BODY () FCustomFieldData::FCustomFieldData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1498675"></a>

## FCustomFieldData::FCustomFieldData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.h, строка 28 · prototype

```
FCustomFieldData::FCustomFieldData(const FString & Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498638)

<a id="sym-1498676"></a>

## FSHAHashData::FSHAHashData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.h, строка 43 · prototype

```
GENERATED_USTRUCT_BODY () FSHAHashData::FSHAHashData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1498677"></a>

## FChunkInfoData::FChunkInfoData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.h, строка 57 · prototype

```
GENERATED_USTRUCT_BODY () FChunkInfoData::FChunkInfoData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1498678"></a>

## FChunkPartData::FChunkPartData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.h, строка 81 · prototype

```
GENERATED_USTRUCT_BODY () FChunkPartData::FChunkPartData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1498679"></a>

## FFileManifestData::FFileManifestData

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.h, строка 99 · prototype

```
GENERATED_USTRUCT_BODY () FFileManifestData::FFileManifestData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1498680"></a>

## UBuildPatchManifest::~UBuildPatchManifest

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.h, строка 132 · prototype

```
UBuildPatchManifest::~UBuildPatchManifest()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498644)

<a id="sym-1498681"></a>

## FManifestUObject::Init

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.h, строка 181 · prototype

```
void FManifestUObject::Init()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498669)

<a id="sym-1498682"></a>

## FManifestUObject::LoadFromMemory

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.h, строка 182 · prototype

```
bool FManifestUObject::LoadFromMemory(const TArray<uint8> & DataInput,FBuildPatchAppManifest & AppManifest)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498670)

<a id="sym-1498683"></a>

## FManifestUObject::SaveToArchive

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.h, строка 183 · prototype

```
bool FManifestUObject::SaveToArchive(FArchive & Ar,const FBuildPatchAppManifest & AppManifest)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498671)

<a id="sym-1498684"></a>

## FManifestUObject::LoadInternal

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.h, строка 186 · prototype

```
bool FManifestUObject::LoadInternal(FArchive & Ar,FBuildPatchAppManifest & AppManifest)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498672)

<a id="sym-1498685"></a>

## FManifestUObject::SaveInternal

Source/Runtime/Online/BuildPatchServices/Private/Data/ManifestUObject.h, строка 187 · prototype

```
bool FManifestUObject::SaveInternal(FArchive & Ar,const FBuildPatchAppManifest & AppManifest)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498673)

<a id="sym-1498686"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 32 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDiffManifests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1498687"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY(LogDiffManifests)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1498688"></a>

## BuildPatchServices::DiffHelpers::FSimConfig::FSimConfig

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 51 · function

```
BuildPatchServices::DiffHelpers::FSimConfig::FSimConfig()
```

AST · строки 51–58

```
52 Инициализирует — : InstallMode(EInstallMode::DestructiveInstall) , DownloadSpeed(0) , DiskReadSpeed(0) , DiskWriteSpeed(0) , BackupSerialisationSpeed(0) , FileCreateTime(0)
58 Пустое тело функции.
```

<a id="sym-1498689"></a>

## BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 68 · function

```
TArray<double> BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient(const FBuildPatchAppManifestRef & CurrentManifest,const TSet<FString> & InCurrentTags,const FBuildPatchAppManifestRef & InstallManifest,const TSet<FString> & InInstallTags,const TArray<FSimConfig> & SimConfigs)
```

AST · строки 68–284

```
71 Объявляет — TSet<FString> CurrentTags = InCurrentTags;
72 Объявляет — TSet<FString> InstallTags = InInstallTags;
73 Если (CurrentTags.Num() == 0)
75   Вызывает CurrentManifest->GetFileTagList(CurrentTags)
77 Если (InstallTags.Num() == 0)
79   Вызывает InstallManifest->GetFileTagList(InstallTags)
81 Вызывает CurrentTags.Add(TEXT(""))
82 Вызывает InstallTags.Add(TEXT(""))
85 Объявляет — TSet<FString> FilesInstalled;
86 Объявляет — TSet<FGuid> ChunksInstalled;
87 Вызывает CurrentManifest->GetTaggedFileList(CurrentTags, FilesInstalled)
89 Объявляет — TSet<FGuid> ChunksReferenced;
90 Вызывает CurrentManifest->GetChunksRequiredForFiles(FilesInstalled, ChunksReferenced)
91 Вызывает CurrentManifest->EnumerateProducibleChunks(CurrentTags, ChunksReferenced, ChunksInstalled)
95 Объявляет — TSet<FString> FilesToBuild;
96 Объявляет — TSet<FGuid> ChunksNeeded;
98 Объявляет — TSet<FString> TaggedFiles;
99 Вызывает InstallManifest->GetTaggedFileList(InstallTags, TaggedFiles)
100 Перебор — for (FString& TaggedFile : TaggedFiles)
102   Объявляет — const FFileManifest* const OldFile = CurrentManifest->GetFileManifest(TaggedFile);
103   Объявляет — const FFileManifest* const NewFile = InstallManifest->GetFileManifest(TaggedFile);
104   Если (!OldFile || OldFile->SHA1Hash != NewFile->SHA1Hash || !FilesInstalled.Contains(TaggedFile))
106     Вызывает FilesToBuild.Add(MoveTemp(TaggedFile))
110 Вызывает CurrentManifest->GetChunksRequiredForFiles(FilesToBuild, ChunksNeeded)
113 Объявляет — TArray<FGuid> ChunkReferences;
114 Перебор — for (const FString& FileToBuild : FilesToBuild)
116   Объявляет — const FFileManifest* const FileManifest = InstallManifest->GetFileManifest(FileToBuild);
117   Перебор — for (const FChunkPart& ChunkPart : FileManifest->ChunkParts)
119     Вызывает ChunkReferences.Add(ChunkPart.Guid)
122 Объявляет — TUniquePtr<IChunkReferenceTracker> ChunkReferenceTracker(FChunkReferenceTrackerFactory::Create(ChunkReferences));
125 Операция — struct FInstallTimeSim { public: FInstallTimeSim(const IChunkReferenceTracker& InChunkReferenceTracker, const FBuildPatchAppManifest& InInstallManifest, const TSet<FGuid>& InChunksInstalled, const FSimConfig& InConfig) : ChunkReferenceTracker(InChunkReferenceTracker) , InstallManifest(InInstallManifest) , ChunksInstalled(InChunksInstalled) , Config(InConfig) , Timer(0.0) { } void CreateFile() { Timer += Config.FileCreateTime; } void TickDownloads() { // Complete downloads. while (DownloadChunks.Num() > 0 && DownloadChunks[0].Get<0>() <= Timer) { LoadedChunks.Add(DownloadChunks[0].Get<1>()); DownloadChunks.RemoveAt(0); } // Queue up some more downloads once our in-flight list is getting emptied. if (DownloadChunks.Num() < 50) { TSet<FGuid> DownloadingChunks; Algo::Transform(DownloadChunks, DownloadingChunks, [](const TTuple<double, FGuid>& Elem) { return Elem.Get<1>(); }); TFunction<bool(const FGuid&)> SelectPredicate = [&](const FGuid& ChunkId) { return !ChunksInstalled.Contains(ChunkId); }; TArray<FGuid> BatchLoadChunks = ChunkReferenceTracker.SelectFromNextReferences(100, SelectPredicate); TFunction<bool(const FGuid&)> RemovePredicate = [&](const FGuid& ChunkId) { return DownloadingChunks.Contains(ChunkId) || LoadedChunks.Contains(ChunkId) || BackupChunks.Contains(ChunkId); }; BatchLoadChunks.RemoveAll(RemovePredicate); double DownloadTime = FMath::Max(DownloadChunks.Num() > 0 ? DownloadChunks.Last().Get<0>() : 0, Timer); for (const FGuid& BatchLoadChunk : BatchLoadChunks) { DownloadTime += (double)InstallManifest.GetChunkInfo(BatchLoadChunk)->FileSize / Config.DownloadSpeed; DownloadChunks.Emplace(DownloadTime, BatchLoadChunk); } } } void GetChunk(const FChunkInfo& ChunkInfo) { if (!LoadedChunks.Contains(ChunkInfo.Guid)) { if (BackupChunks.Contains(ChunkInfo.Guid)) { Timer += (double)ChunkInfo.FileSize / Config.DiskReadSpeed; LoadedChunks.Add(ChunkInfo.Guid); } else if (ChunksInstalled.Contains(ChunkInfo.Guid)) { Timer += (double)ChunkInfo.DataSizeUncompressed / Config.DiskReadSpeed; LoadedChunks.Add(ChunkInfo.Guid); } else { // figure out when this chunk will finish downloading for (int32 DownloadChunkIdx = 0; DownloadChunkIdx < DownloadChunks.Num(); ++DownloadChunkIdx) { const double& TimeDownloaded = DownloadChunks[DownloadChunkIdx].Get<0>(); const FGuid& ChunkId = DownloadChunks[DownloadChunkIdx].Get<1>(); if (ChunkInfo.Guid == ChunkId) { Timer = TimeDownloaded; LoadedChunks.Add(ChunkId); DownloadChunks.RemoveAt(DownloadChunkIdx); break; } } } checkf(LoadedChunks.Contains(ChunkInfo.Guid), TEXT("Logic error with timer simulation.")); } } void WriteData(uint32 Size) { Timer += (double)Size / Config.DiskWriteSpeed; } void EvaluateDestruction(const FFileManifest& OldFile) { if (Config.InstallMode == EInstallMode::DestructiveInstall) { // Collect all chunks in this file. TSet<FGuid> FileManifestChunks; Algo::Transform(OldFile.ChunkParts, FileManifestChunks, &FChunkPart::Guid); FileManifestChunks = FileManifestChunks.Intersect(ChunksInstalled); // Select all chunks still required from this file. TFunction<bool(const FGuid&)> SelectPredicate = [&](const FGuid& ChunkId) { return !LoadedChunks.Contains(ChunkId) && FileManifestChunks.Contains(ChunkId); }; TArray<FGuid> BatchLoadChunks = ChunkReferenceTracker.GetNextReferences(TNumericLimits<int32>::Max(), SelectPredicate); for (const FGuid& BatchLoadChunk : BatchLoadChunks) { // Load it from disk. Timer += (double)InstallManifest.GetChunkInfo(BatchLoadChunk)->DataSizeUncompressed / Config.BackupSerialisationSpeed; // Save it to backup. Timer += (double)InstallManifest.GetChunkInfo(BatchLoadChunk)->FileSize / Config.BackupSerialisationSpeed; BackupChunks.Add(BatchLoadChunk); } } } double GetTimer() const { return Timer; } // Dependencies const IChunkReferenceTracker& ChunkReferenceTracker; const FBuildPatchAppManifest& InstallManifest; const TSet<FGuid>& ChunksInstalled; const FSimConfig Config; // Tracking double Timer; TSet<FGuid> LoadedChunks; TSet<FGuid> BackupChunks; TArray<TTuple<double, FGuid>> DownloadChunks; }
247 Объявляет — TArray<FInstallTimeSim> TimeSims;
248 Перебор — for (const FSimConfig& SimConfig : SimConfigs)
250   Вызывает TimeSims.Emplace(*ChunkReferenceTracker.Get(), InstallManifest.Get(), ChunksInstalled, SimConfig)
252 Перебор — for (const FString& FileToBuild : FilesToBuild)
255   Перебор — for (FInstallTimeSim& TimeSim : TimeSims)
255     Вызывает TimeSim.CreateFile()
258   Объявляет — const FFileManifest& NewFileManifest = *InstallManifest->GetFileManifest(FileToBuild);
259   Перебор — for (const FChunkPart& ChunkPart : NewFileManifest.ChunkParts)
262     Перебор — for (FInstallTimeSim& TimeSim : TimeSims)
262       Вызывает TimeSim.TickDownloads()
265     Объявляет — const FChunkInfo& ChunkInfo = *InstallManifest->GetChunkInfo(ChunkPart.Guid);
266     Перебор — for (FInstallTimeSim& TimeSim : TimeSims)
266       Вызывает TimeSim.GetChunk(ChunkInfo)
269     Перебор — for (FInstallTimeSim& TimeSim : TimeSims)
269       Вызывает TimeSim.WriteData(ChunkPart.Size)
270     Вызывает ChunkReferenceTracker->PopReference(ChunkPart.Guid)
273   Если (FilesInstalled.Contains(FileToBuild))
275     Объявляет — const FFileManifest& OldFileManifest = *CurrentManifest->GetFileManifest(FileToBuild);
276     Перебор — for (FInstallTimeSim& TimeSim : TimeSims)
276       Вызывает TimeSim.EvaluateDestruction(OldFileManifest)
281 Объявляет — TArray<double> Results;
282 Перебор — for (FInstallTimeSim& TimeSim : TimeSims)
282   Вызывает Results.Add(TimeSim.GetTimer())
283 Возвращает Results
```

<a id="sym-1498690"></a>

## BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::FInstallTimeSim

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 128 · function

```
BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::FInstallTimeSim(const IChunkReferenceTracker & InChunkReferenceTracker,const FBuildPatchAppManifest & InInstallManifest,const TSet<FGuid> & InChunksInstalled,const FSimConfig & InConfig)
```

AST · строки 128–134

```
129 Инициализирует — : ChunkReferenceTracker(InChunkReferenceTracker) , InstallManifest(InInstallManifest) , ChunksInstalled(InChunksInstalled) , Config(InConfig) , Timer(0.0)
134 Пустое тело функции.
```

<a id="sym-1498691"></a>

## BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::CreateFile

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 136 · function

```
void BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::CreateFile()
```

AST · строки 136–139

```
138 Обновляет Timer операцией += с Config.FileCreateTime
```

<a id="sym-1498692"></a>

## BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::TickDownloads

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 141 · function

```
void BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::TickDownloads()
```

AST · строки 141–165

```
144 Цикл с условием — while (DownloadChunks.Num() > 0 && DownloadChunks[0].Get<0>() <= Timer)
146   Вызывает LoadedChunks.Add(DownloadChunks[0].Get<1>())
147   Вызывает DownloadChunks.RemoveAt(0)
150 Если (DownloadChunks.Num() < 50)
152   Объявляет — TSet<FGuid> DownloadingChunks;
153   Вызывает Algo::Transform(DownloadChunks, DownloadingChunks, [](const TTuple<double, FGuid>& Elem) { return Elem.Get<1>(); })
154   Объявляет — TFunction<bool(const FGuid&)> SelectPredicate = [&](const FGuid& ChunkId) { return !ChunksInstalled.Contains(ChunkId); };
155   Объявляет — TArray<FGuid> BatchLoadChunks = ChunkReferenceTracker.SelectFromNextReferences(100, SelectPredicate);
156   Объявляет — TFunction<bool(const FGuid&)> RemovePredicate = [&](const FGuid& ChunkId) { return DownloadingChunks.Contains(ChunkId) || LoadedChunks.Contains(ChunkId) || BackupChunks.Contains(ChunkId); };
157   Вызывает BatchLoadChunks.RemoveAll(RemovePredicate)
158   Объявляет — double DownloadTime = FMath::Max(DownloadChunks.Num() > 0 ? DownloadChunks.Last().Get<0>() : 0, Timer);
159   Перебор — for (const FGuid& BatchLoadChunk : BatchLoadChunks)
161     Обновляет DownloadTime операцией += с (double)InstallManifest.GetChunkInfo(BatchLoadChunk)->FileSize / Config.DownloadSpeed
162     Вызывает DownloadChunks.Emplace(DownloadTime, BatchLoadChunk)
```

<a id="sym-1498693"></a>

## BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::TickDownloads::__anon95ae38830102

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 153 · function

```
BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::TickDownloads::__anon95ae38830102(const TTuple<double, FGuid>& Elem)
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — []
153 Возвращает Elem.Get<1>()
```

<a id="sym-1498694"></a>

## BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::TickDownloads::__anon95ae38830202

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 154 · function

```
BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::TickDownloads::__anon95ae38830202(const FGuid& ChunkId)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — [&]
154 Возвращает !ChunksInstalled.Contains(ChunkId)
```

<a id="sym-1498695"></a>

## BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::TickDownloads::__anon95ae38830302

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 156 · function

```
BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::TickDownloads::__anon95ae38830302(const FGuid& ChunkId)
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [&]
156 Возвращает DownloadingChunks.Contains(ChunkId) || LoadedChunks.Contains(ChunkId) || BackupChunks.Contains(ChunkId)
```

<a id="sym-1498696"></a>

## BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::GetChunk

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 167 · function

```
void BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::GetChunk(const FChunkInfo & ChunkInfo)
```

AST · строки 167–199

```
169 Если (!LoadedChunks.Contains(ChunkInfo.Guid))
171   Если (BackupChunks.Contains(ChunkInfo.Guid))
173     Обновляет Timer операцией += с (double)ChunkInfo.FileSize / Config.DiskReadSpeed
174     Вызывает LoadedChunks.Add(ChunkInfo.Guid)
176   Иначе
176     Если (ChunksInstalled.Contains(ChunkInfo.Guid))
178       Обновляет Timer операцией += с (double)ChunkInfo.DataSizeUncompressed / Config.DiskReadSpeed
179       Вызывает LoadedChunks.Add(ChunkInfo.Guid)
181     Иначе
184       Цикл — for (int32 DownloadChunkIdx = 0; DownloadChunkIdx < DownloadChunks.Num(); ++DownloadChunkIdx)
186         Объявляет — const double& TimeDownloaded = DownloadChunks[DownloadChunkIdx].Get<0>();
187         Объявляет — const FGuid& ChunkId = DownloadChunks[DownloadChunkIdx].Get<1>();
188         Если (ChunkInfo.Guid == ChunkId)
190           Записывает в Timer значение TimeDownloaded
191           Вызывает LoadedChunks.Add(ChunkId)
192           Вызывает DownloadChunks.RemoveAt(DownloadChunkIdx)
193           Выходит из ближайшего цикла или switch — break;
197   Вызывает checkf(LoadedChunks.Contains(ChunkInfo.Guid), TEXT("Logic error with timer simulation."))
```

<a id="sym-1498697"></a>

## BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::WriteData

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 201 · function

```
void BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::WriteData(uint32 Size)
```

AST · строки 201–204

```
203 Обновляет Timer операцией += с (double)Size / Config.DiskWriteSpeed
```

<a id="sym-1498698"></a>

## BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::EvaluateDestruction

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 206 · function

```
void BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::EvaluateDestruction(const FFileManifest & OldFile)
```

AST · строки 206–226

```
208 Если (Config.InstallMode == EInstallMode::DestructiveInstall)
211   Объявляет — TSet<FGuid> FileManifestChunks;
212   Вызывает Algo::Transform(OldFile.ChunkParts, FileManifestChunks, &FChunkPart::Guid)
213   Записывает в FileManifestChunks значение FileManifestChunks.Intersect(ChunksInstalled)
215   Объявляет — TFunction<bool(const FGuid&)> SelectPredicate = [&](const FGuid& ChunkId) { return !LoadedChunks.Contains(ChunkId) && FileManifestChunks.Contains(ChunkId); };
216   Объявляет — TArray<FGuid> BatchLoadChunks = ChunkReferenceTracker.GetNextReferences(TNumericLimits<int32>::Max(), SelectPredicate);
217   Перебор — for (const FGuid& BatchLoadChunk : BatchLoadChunks)
220     Обновляет Timer операцией += с (double)InstallManifest.GetChunkInfo(BatchLoadChunk)->DataSizeUncompressed / Config.BackupSerialisationSpeed
222     Обновляет Timer операцией += с (double)InstallManifest.GetChunkInfo(BatchLoadChunk)->FileSize / Config.BackupSerialisationSpeed
223     Вызывает BackupChunks.Add(BatchLoadChunk)
```

<a id="sym-1498699"></a>

## BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::EvaluateDestruction::__anon95ae38830402

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 215 · function

```
BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::EvaluateDestruction::__anon95ae38830402(const FGuid& ChunkId)
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — [&]
215 Возвращает !LoadedChunks.Contains(ChunkId) && FileManifestChunks.Contains(ChunkId)
```

<a id="sym-1498700"></a>

## BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::GetTimer

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 228 · function

```
double BuildPatchServices::DiffHelpers::CalculateInstallTimeCoefficient::FInstallTimeSim::GetTimer() const
```

AST · строки 228–231

```
230 Возвращает Timer
```

<a id="sym-1498701"></a>

## BuildPatchServices::FDiffManifests::FDiffManifests

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 291 · prototype

```
BuildPatchServices::FDiffManifests::FDiffManifests(const FDiffManifestsConfiguration & InConfiguration)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498707)

<a id="sym-1498702"></a>

## BuildPatchServices::FDiffManifests::~FDiffManifests

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 292 · prototype

```
BuildPatchServices::FDiffManifests::~FDiffManifests()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498708)

<a id="sym-1498703"></a>

## BuildPatchServices::FDiffManifests::Run

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 295 · prototype

```
bool BuildPatchServices::FDiffManifests::Run()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498709)

Комментарий исходника

```
IChunkDeltaOptimiser interface begin.
```

<a id="sym-1498704"></a>

## BuildPatchServices::FDiffManifests::AsyncRun

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 299 · prototype

```
bool BuildPatchServices::FDiffManifests::AsyncRun()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498713)

<a id="sym-1498705"></a>

## BuildPatchServices::FDiffManifests::HandleDownloadComplete

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 300 · prototype

```
void BuildPatchServices::FDiffManifests::HandleDownloadComplete(int32 RequestId,const FDownloadRef & Download)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498715)

<a id="sym-1498706"></a>

## BuildPatchServices::FDiffManifests::ExportPatchDescriptorFiles

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 302 · prototype

```
void BuildPatchServices::FDiffManifests::ExportPatchDescriptorFiles(const TSet<FString> & InstallTags,const FBuildPatchAppManifestPtr & OldManifest,const FBuildPatchAppManifestPtr & NewManifest)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498712)

<a id="sym-1498707"></a>

## BuildPatchServices::FDiffManifests::FDiffManifests

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 330 · function

```
BuildPatchServices::FDiffManifests::FDiffManifests(const FDiffManifestsConfiguration & InConfiguration)
```

AST · строки 330–350

```
331 Инициализирует — : Configuration(InConfiguration) , DownloadCompleteDelegate(FDownloadCompleteDelegate::CreateRaw(this, &FDiffManifests::HandleDownloadComplete)) , DownloadProgressDelegate() , FileSystem(FFileSystemFactory::Create()) , HttpManager(FHttpManagerFactory::Create()) , ChunkDataSizeProvider(FChunkDataSizeProviderFactory::Create({})) , DownloadSpeedRecorder(FSpeedRecorderFactory::Create()) , InstallerAnalytics(FInstallerAnalyticsFactory::Create(nullptr)) , DownloadServiceStatistics(FDownloadServiceStatisticsFactory::Create(DownloadSpeedRecorder, ChunkDataSizeProvider, InstallerAnalytics)) , DownloadService(FDownloadServiceFactory::Create(HttpManager, FileSystem, DownloadServiceStatistics, InstallerAnalytics)) , StatsCollector(FStatsCollectorFactory::Create()) , bShouldRun(true) , RequestIdManifestA(INDEX_NONE) , RequestIdManifestB(INDEX_NONE) , FutureManifestA(PromiseManifestA.GetFuture()) , FutureManifestB(PromiseManifestB.GetFuture()) , MessagePump(FMessagePumpFactory::Create()) , MessageHandlers(Configuration.MessageHandlers)
349 Пустое тело функции.
```

<a id="sym-1498708"></a>

## BuildPatchServices::FDiffManifests::~FDiffManifests

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 352 · function

```
BuildPatchServices::FDiffManifests::~FDiffManifests()
```

AST · строки 352–364

```
354 Если (!FutureManifestA.IsReady())
356   Вызывает PromiseManifestA.SetValue(FBuildPatchAppManifestPtr())
357   Вызывает FutureManifestA.Wait()
359 Если (!FutureManifestB.IsReady())
361   Вызывает PromiseManifestB.SetValue(FBuildPatchAppManifestPtr())
362   Вызывает FutureManifestB.Wait()
```

<a id="sym-1498709"></a>

## BuildPatchServices::FDiffManifests::Run

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 366 · function

```
bool BuildPatchServices::FDiffManifests::Run()
```

AST с фрагментами · строки 366–421

```
369 Операция — ON_SCOPE_EXIT { GLog->FlushThreadedLogs(); }
375 Вызывает FHttpModule::Get()
378 Если ( !DownloadService->RequestFile(Configuration.ManifestAUri, DownloadCompleteDelegate, DownloadProgressDelegate, &RequestIdManifestA) || !DownloadService->RequestFile(Configuration.ManifestBUri, DownloadCompleteDelegate, DownloadProgressDelegate, &RequestIdManifestB))
381   Возвращает false
385 Объявляет — TFuture<bool> Thread = Async(EAsyncExecution::Thread, [this]() { return AsyncRun(); });
388 Объявляет — double DeltaTime = 0.0;
389 Объявляет — double LastTime = FPlatformTime::Seconds();
392 Объявляет — float MainsFramerate = 100.0f;
393 Объявляет — const float MainsFrameTime = 1.0f / MainsFramerate;
396 Цикл с условием — while (bShouldRun)
399   Операция — GFrameCounter++
402   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
403   Вызывает FTSTicker::GetCoreTicker().Tick(DeltaTime)
406   Вызывает MessagePump->PumpMessages(MessageHandlers)
408   Вызывает GLog->FlushThreadedLogs()
411   Вызывает FPlatformProcess::Sleep(FMath::Max<float>(0.0f, MainsFrameTime - (FPlatformTime::Seconds() - LastTime)))
414   Объявляет — const double AppTime = FPlatformTime::Seconds();
415   Записывает в DeltaTime значение AppTime - LastTime
416   Записывает в LastTime значение AppTime
420 Возвращает Thread.Get()
```

<a id="sym-1498710"></a>

## BuildPatchServices::FDiffManifests::Run::__anon95ae38830502

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 385 · function

```
BuildPatchServices::FDiffManifests::Run::__anon95ae38830502()
```

Лямбда AST · строки 385–385

```
385 Захват лямбды — [this]
385 Возвращает AsyncRun()
```

<a id="sym-1498711"></a>

## BuildPatchServices::WriteStringsToFile

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 423 · function

```
void BuildPatchServices::WriteStringsToFile(const TUtf8StringBuilder<1024> & Listing,const FString & FileName)
```

AST · строки 423–438

```
425 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(*FileName, 0));
426 Если (!Ar)
428   Вызывает UE_LOGF(LogTemp, Warning, "Unable to open output file: %ls", *FileName)
430 Иначе
432   Объявляет — FUtf8StringView OutputView = MakeStringView(Listing);
433   Объявляет — UTF8CHAR UTF8BOM[] = { (UTF8CHAR)0xEF, (UTF8CHAR)0xBB, (UTF8CHAR)0xBF };
434   Вызывает Ar->Serialize(&UTF8BOM, sizeof(UTF8BOM))
435   Вызывает Ar->Serialize((void*)OutputView.GetData(), OutputView.Len() * sizeof(UTF8CHAR))
436   Вызывает Ar->Close()
```

<a id="sym-1498712"></a>

## BuildPatchServices::FDiffManifests::ExportPatchDescriptorFiles

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 440 · function

```
void BuildPatchServices::FDiffManifests::ExportPatchDescriptorFiles(const TSet<FString> & InstallTags,const FBuildPatchAppManifestPtr & OldManifest,const FBuildPatchAppManifestPtr & NewManifest)
```

AST · строки 440–596

```
442 Вызывает UE_LOGF(LogDiffManifests, Display, "Generating PatchDescription Files for %d tags and writing to %ls", InstallTags.Num(), *Configuration.OutputPatchDescriptorPath)
449 Перебор — for (const FString& InstallTag : InstallTags)
451   Вызывает UE_LOGF(LogDiffManifests, Display, "%ls:", *InstallTag)
452   Объявляет — TSet<FString> CurrentInstallTag;
453   Вызывает CurrentInstallTag.Add(InstallTag)
455   Объявляет — TSet<FString> OldFiles;
456   Вызывает OldManifest->GetTaggedFileList(CurrentInstallTag, OldFiles)
458   Объявляет — TArray<FString> NewFiles;
459   Вызывает NewManifest->GetTaggedFileList(CurrentInstallTag, NewFiles)
463   Объявляет — TSet<FString> FilesToPatch;
464   Перебор — for (const FString& NewFile : NewFiles)
466     Если (!OldFiles.Contains(NewFile))
468       Вызывает FilesToPatch.Add(NewFile)
469       Переходит к следующей итерации — continue;
473     Объявляет — FSHAHash NewHash;
474     Объявляет — FSHAHash OldHash;
475     Объявляет — bool bNewHashExists = NewManifest->GetFileHash(NewFile, NewHash);
476     Объявляет — bool bOldHashExists = OldManifest->GetFileHash(NewFile, OldHash);
478     Если (!bNewHashExists || !bOldHashExists)
480       Вызывает UE_LOGF(LogDiffManifests, Error, "Hash missing for file! %ls Old: %d New: %d", *NewFile, bOldHashExists, bNewHashExists)
481       Переходит к следующей итерации — continue;
484     Если (NewHash != OldHash)
486       Вызывает FilesToPatch.Add(NewFile)
491   Объявляет — TSet<FGuid> ChunksForNewFiles;
492   Вызывает NewManifest->GetChunksRequiredForFiles(FilesToPatch, ChunksForNewFiles)
495   Объявляет — TSet<FGuid> ChunksOnDisk;
496   Объявляет — TSet<FGuid> ChunksForOldFiles;
497   Вызывает OldManifest->GetChunksRequiredForFiles(OldFiles, ChunksForOldFiles)
498   Вызывает OldManifest->EnumerateProducibleChunks(CurrentInstallTag, ChunksForOldFiles, ChunksOnDisk)
500   Объявляет — const TSet<FGuid> ChunksToDownload = ChunksForNewFiles.Difference(ChunksOnDisk);
501   Объявляет — uint64 TotalNewChunkBytes = 0;
502   Объявляет — uint64 TotalNewChunkDownloadBytes = 0;
504   Перебор — for (const FGuid& Guid : ChunksToDownload)
506     Объявляет — const BuildPatchServices::FChunkInfo* ChunkInfo = NewManifest->GetChunkInfo(Guid);
507     Обновляет TotalNewChunkBytes операцией += с ChunkInfo->DataSizeUncompressed
508     Обновляет TotalNewChunkDownloadBytes операцией += с ChunkInfo->FileSize
513   Вызывает UE_LOGF(LogDiffManifests, Display, "    Chunk uncompressed / download sizes: %ls, %ls", *FText::AsNumber(TotalNewChunkBytes).ToString(), *FText::AsNumber(TotalNewChunkDownloadBytes).ToString() )
521   Объявляет — uint64 TotalBytesWritten = 0;
522   Объявляет — uint64 TotalNewBytes = 0;
523   Объявляет — TSet<FGuid> ReferencedChunks;
524   Перебор — for (const FString& PatchFile : FilesToPatch)
526     Объявляет — const FFileManifest* FileManifest = NewManifest->GetFileManifest(PatchFile);
528     Объявляет — TArray<TPair<uint64, bool>> MatchedOrNot;
530     Объявляет — uint64 FileOffset = 0;
531     Перебор — for (const FChunkPart& ChunkPart : FileManifest->ChunkParts)
533       Если (ChunksOnDisk.Contains(ChunkPart.Guid))
536         Если (!MatchedOrNot.Num() || !MatchedOrNot.Top().Value)
538           Вызывает MatchedOrNot.Emplace(FileOffset, true)
541       Иначе
543         Вызывает ReferencedChunks.Add(ChunkPart.Guid)
544         Обновляет TotalNewBytes операцией += с ChunkPart.Size
547         Если (!MatchedOrNot.Num() || MatchedOrNot.Top().Value)
549           Вызывает MatchedOrNot.Emplace(FileOffset, false)
552       Обновляет FileOffset операцией += с ChunkPart.Size
554     Обновляет TotalBytesWritten операцией += с FileOffset
557     Объявляет — TUtf8StringBuilder<1024> Listing;
558     Цикл — for (int32 i = 0; i < MatchedOrNot.Num(); i++)
560       Объявляет — uint64 Offset = MatchedOrNot[i].Key;
561       Объявляет — bool bIsMatch = MatchedOrNot[i].Value;
563       Объявляет — uint64 End = FileOffset;
564       Если (i < MatchedOrNot.Num() - 1)
566         Записывает в End значение MatchedOrNot[i+1].Key
569       Если (bIsMatch)
574         Вызывает Listing.Appendf(UTF8TEXT("M,%llu,%llu,0\r\n"), Offset, End-Offset)
576       Иначе
578         Вызывает Listing.Appendf(UTF8TEXT("N,%llu,%llu\r\n"), Offset, End-Offset)
582     Объявляет — const FString FileName = (Configuration.OutputPatchDescriptorPath / PatchFile) + ".patch";
584     Вызывает WriteStringsToFile(Listing, FileName)
589   Вызывает UE_LOGF(LogDiffManifests, Display, "    Tag patches %d files, with %ls new uncompressed bytes out of %ls total bytes (%.1f %%).", FilesToPatch.Num(), *FText::AsNumber(TotalNewBytes).ToString(), *FText::AsNumber(TotalBytesWritten).ToString(), TotalBytesWritten ? (100.0f * TotalNewBytes / TotalBytesWritten) : 0 )
```

<a id="sym-1498713"></a>

## BuildPatchServices::FDiffManifests::AsyncRun

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 598 · function

```
bool BuildPatchServices::FDiffManifests::AsyncRun()
```

AST · строки 598–1049

```
600 Объявляет — FBuildPatchAppManifestPtr ManifestA = FutureManifestA.Get();
601 Объявляет — FBuildPatchAppManifestPtr OriginalManifestB = FutureManifestB.Get();
602 Объявляет — bool bSuccess = true;
603 Если (ManifestA.IsValid() == false)
605   Вызывает UE_LOGF(LogDiffManifests, Error, "Could not download ManifestA from %ls.", *Configuration.ManifestAUri)
606   Записывает в bSuccess значение false
608 Если (OriginalManifestB.IsValid() == false)
610   Вызывает UE_LOGF(LogDiffManifests, Error, "Could not download ManifestB from %ls.", *Configuration.ManifestBUri)
611   Записывает в bSuccess значение false
613 Если (bSuccess)
615   Объявляет — TArray<FString> CloudDirectories = Configuration.CloudDirs.Num() == 0 ? TArray<FString>{ FPaths::GetPath(Configuration.ManifestBUri) } : Configuration.CloudDirs;
618   Объявляет — FOptimisedDeltaConfiguration OptimisedDeltaConfiguration(OriginalManifestB.ToSharedRef());
619   Записывает в OptimisedDeltaConfiguration.SourceManifest значение ManifestA
620   Записывает в OptimisedDeltaConfiguration.DeltaPolicy значение Configuration.bRequireOptimizedDelta ? EDeltaPolicy::Expect : EDeltaPolicy::TryFetchContinueWithout
621   Записывает в OptimisedDeltaConfiguration.RetriesNumber значение CloudDirectories.Num()
622   Записывает в OptimisedDeltaConfiguration.DeltaFilenameTrailer значение Configuration.DeltaFilenameTrailer
624   Объявляет — TSharedRef<IUriProvider, ESPMode::ThreadSafe> UriProvider = FUriProviderFactory::Create(MessagePump.Get(), CloudDirectories);
625   Объявляет — FOptimisedDeltaDependencies OptimisedDeltaDependencies(MoveTemp(UriProvider));
626   Записывает в OptimisedDeltaDependencies.DownloadService значение DownloadService.Get()
627   Записывает в OptimisedDeltaDependencies.UriProvider значение MoveTemp(UriProvider)
629   Объявляет — TSharedRef<IOptimisedDelta> OptimisedDelta(FOptimisedDeltaFactory::Create(OptimisedDeltaConfiguration, MoveTemp(OptimisedDeltaDependencies)));
630   Если (OptimisedDelta->GetResult().HasError())
632     Вызывает UE_LOGF(LogDiffManifests, Error, "Optimized delta not found and RequireOptimizedDelta was passed - failing")
633     Записывает в bShouldRun значение false
634     Возвращает false
636   Объявляет — FBuildPatchAppManifestPtr OptimisedDeltaManifestB = OptimisedDelta->GetResult().GetValue();
637   Объявляет — const int32 MetaDownloadBytes = OptimisedDelta->GetMetaDownloadSize();
639   Объявляет — TSet<FString> TagsA, TagsB;
640   Вызывает ManifestA->GetFileTagList(TagsA)
641   Если (Configuration.TagSetA.Num() > 0)
643     Записывает в TagsA значение TagsA.Intersect(Configuration.TagSetA)
645   Вызывает OptimisedDeltaManifestB->GetFileTagList(TagsB)
646   Если (Configuration.TagSetB.Num() > 0)
648     Записывает в TagsB значение TagsB.Intersect(Configuration.TagSetB)
651   Если (Configuration.OutputPatchDescriptorPath.Len())
654     Вызывает ExportPatchDescriptorFiles(TagsB, ManifestA, OptimisedDeltaManifestB)
656     Если (Configuration.bOnlyPatchDescriptors)
659       Записывает в bShouldRun значение false
660       Возвращает true
664   Объявляет — int64 NewChunksCount = 0;
665   Объявляет — int64 TotalChunkSize = 0;
666   Объявляет — TSet<FString> TaggedFileSetA;
667   Объявляет — TSet<FString> TaggedFileSetB;
668   Объявляет — TSet<FGuid> ChunkSetA;
669   Объявляет — TSet<FGuid> ChunkSetB;
670   Вызывает ManifestA->GetTaggedFileList(TagsA, TaggedFileSetA)
671   Вызывает ManifestA->GetChunksRequiredForFiles(TaggedFileSetA, ChunkSetA)
672   Вызывает OptimisedDeltaManifestB->GetTaggedFileList(TagsB, TaggedFileSetB)
673   Вызывает OptimisedDeltaManifestB->GetChunksRequiredForFiles(TaggedFileSetB, ChunkSetB)
674   Объявляет — TArray<FString> NewChunkPaths;
675   Перебор — for (FGuid& ChunkB : ChunkSetB)
677     Если (ChunkSetA.Contains(ChunkB) == false)
679       Операция — ++NewChunksCount
680       Объявляет — int32 ChunkFileSize = OptimisedDeltaManifestB->GetDataSize(ChunkB);
681       Обновляет TotalChunkSize операцией += с ChunkFileSize
682       Вызывает NewChunkPaths.Add(FBuildPatchUtils::GetDataFilename(OptimisedDeltaManifestB.ToSharedRef(), ChunkB))
683       Вызывает UE_LOGF(LogDiffManifests, Verbose, "New chunk discovered: Size: %10d, Path: %ls", ChunkFileSize, *NewChunkPaths.Last())
687   Вызывает UE_LOGF(LogDiffManifests, Log, "New chunks:  %lld", NewChunksCount)
688   Вызывает UE_LOGF(LogDiffManifests, Log, "Total bytes: %lld", TotalChunkSize)
690   Объявляет — TSet<FString> NewFilePaths = TaggedFileSetB.Difference(TaggedFileSetA);
691   Объявляет — TSet<FString> RemovedFilePaths = TaggedFileSetA.Difference(TaggedFileSetB);
692   Объявляет — TSet<FString> ChangedFilePaths;
693   Объявляет — TSet<FString> UnchangedFilePaths;
695   Объявляет — const TSet<FString>& SetToIterate = TaggedFileSetB.Num() > TaggedFileSetA.Num() ? TaggedFileSetA : TaggedFileSetB;
696   Перебор — for (const FString& TaggedFile : SetToIterate)
698     Если (!RemovedFilePaths.Contains(TaggedFile) && !NewFilePaths.Contains(TaggedFile))
700       Объявляет — FSHAHash FileHashA;
701       Объявляет — FSHAHash FileHashB;
702       Если (ManifestA->GetFileHash(TaggedFile, FileHashA) && OptimisedDeltaManifestB->GetFileHash(TaggedFile, FileHashB))
704         Если (FileHashA == FileHashB)
706           Вызывает UnchangedFilePaths.Add(TaggedFile)
708         Иначе
710           Вызывает ChangedFilePaths.Add(TaggedFile)
717   Объявляет — const FNumberFormattingOptions SizeFormattingOptions = FNumberFormattingOptions().SetMaximumFractionalDigits(3).SetMinimumFractionalDigits(3);
718   Объявляет — const FNumberFormattingOptions PercentFormat = FNumberFormattingOptions().SetMaximumFractionalDigits(1).SetMinimumFractionalDigits(1).SetRoundingMode(ERoundingMode::ToZero);
720   Объявляет — const int64 DownloadSizeA = ManifestA->GetDownloadSize(TagsA);
721   Объявляет — const int64 BuildSizeA = ManifestA->GetBuildSize(TagsA);
722   Объявляет — const int64 DownloadSizeB = OriginalManifestB->GetDownloadSize(TagsB);
723   Объявляет — const int64 BuildSizeB = OriginalManifestB->GetBuildSize(TagsB);
724   Объявляет — const int64 DeltaDownloadSize = OptimisedDeltaManifestB->GetDeltaDownloadSize(TagsB, ManifestA.ToSharedRef(), TagsA) + MetaDownloadBytes;
725   Объявляет — const int64 TempDiskSpaceReq = FileConstructorHelpers::CalculateRequiredDiskSpace(ManifestA, OptimisedDeltaManifestB.ToSharedRef(), EInstallMode::DestructiveInstall, TagsB);
728   Объявляет — TMap<FString, int64> TagDownloadImpactA;
729   Объявляет — TMap<FString, int64> TagBuildImpactA;
730   Объявляет — TMap<FString, int64> TagDownloadImpactB;
731   Объявляет — TMap<FString, int64> TagBuildImpactB;
732   Объявляет — TMap<FString, int64> TagDeltaImpact;
733   Перебор — for (const FString& Tag : TagsA)
735     Объявляет — TSet<const FFileManifest*> TaggedManifests = ManifestA->GetTaggedFileManifests(TSet<FString>{ Tag });
736     Вызывает TagDownloadImpactA.Add(Tag, ManifestA->GetDownloadSize(TaggedManifests))
737     Вызывает TagBuildImpactA.Add(Tag, ManifestA->GetBuildSize(TaggedManifests))
740   Объявляет — TSet<const FFileManifest*> TaggedManifestsA = ManifestA->GetTaggedFileManifests(TagsA);
741   Объявляет — TSet<FString> FilesInstalled;
742   Вызывает Algo::Transform(TaggedManifestsA, FilesInstalled, [](const FFileManifest* File) { return File->Filename; })
743   Объявляет — TSet<FGuid> ChunksRequired;
744   Объявляет — TSet<FGuid> ChunksInstalled;
745   Вызывает ManifestA->GetChunksRequiredForFiles(FilesInstalled, ChunksRequired)
746   Вызывает ManifestA->EnumerateProducibleChunks(TaggedManifestsA, ChunksRequired, ChunksInstalled)
748   Перебор — for (const FString& Tag : TagsB)
750     Объявляет — TSet<const FFileManifest*> TaggedManifests = OriginalManifestB->GetTaggedFileManifests(TSet<FString>{ Tag });
751     Вызывает TagDownloadImpactB.Add(Tag, OriginalManifestB->GetDownloadSize(TaggedManifests))
752     Вызывает TagBuildImpactB.Add(Tag, OriginalManifestB->GetBuildSize(TaggedManifests))
753     Вызывает TagDeltaImpact.Add(Tag, OptimisedDeltaManifestB->GetDeltaDownloadSize(TaggedManifests, ManifestA.ToSharedRef(), FilesInstalled, ChunksInstalled))
755   Если (MetaDownloadBytes > 0)
757     Обновляет TagDeltaImpact.FindOrAdd(TEXT("")) операцией += с MetaDownloadBytes
761   Объявляет — TMap<FString, int64> CompareTagSetDeltaImpact;
762   Объявляет — TMap<FString, int64> CompareTagSetBuildImpactA;
763   Объявляет — TMap<FString, int64> CompareTagSetDownloadSizeA;
764   Объявляет — TMap<FString, int64> CompareTagSetBuildImpactB;
765   Объявляет — TMap<FString, int64> CompareTagSetDownloadSizeB;
766   Объявляет — TMap<FString, int64> CompareTagSetTempDiskSpaceReqs;
767   Объявляет — TSet<FString> CompareTagSetKeys;
769   Цикл — for (int32 TagSetIndex = 0; TagSetIndex < Configuration.CompareTagSetsA.Num(); TagSetIndex++)
771     Объявляет — const TSet<FString>& OldTagSet = Configuration.CompareTagSetsA[TagSetIndex];
774     Объявляет — const TSet<FString>* NewTagSet = &OldTagSet;
775     Если (TagSetIndex < Configuration.CompareTagSetsB.Num())
777       Записывает в NewTagSet значение &Configuration.CompareTagSetsB[TagSetIndex]
780     Объявляет — TArray<FString> TagArrayCompare = NewTagSet->Array();
781     Вызывает Algo::Sort(TagArrayCompare)
782     Объявляет — FString TagSetString = FString::Join(TagArrayCompare, TEXT(", "));
783     Если (&OldTagSet != NewTagSet)
785       Объявляет — TArray<FString> OldTagArray = OldTagSet.Array();
786       Вызывает Algo::Sort(OldTagArray)
787       Объявляет — FString OldTagSetString = FString::Join(OldTagArray, TEXT(", "));
788       Записывает в TagSetString значение OldTagSetString + TEXT(" -> ") + TagSetString
791     Вызывает CompareTagSetKeys.Add(TagSetString)
793     Вызывает CompareTagSetDeltaImpact.Add(TagSetString, OptimisedDeltaManifestB->GetDeltaDownloadSize(*NewTagSet, ManifestA.ToSharedRef(), OldTagSet) + MetaDownloadBytes)
794     Вызывает CompareTagSetBuildImpactB.Add(TagSetString, OriginalManifestB->GetBuildSize(*NewTagSet))
795     Вызывает CompareTagSetDownloadSizeB.Add(TagSetString, OriginalManifestB->GetDownloadSize(*NewTagSet))
797     Вызывает CompareTagSetBuildImpactA.Add(TagSetString, ManifestA->GetBuildSize(OldTagSet))
798     Вызывает CompareTagSetDownloadSizeA.Add(TagSetString, ManifestA->GetDownloadSize(OldTagSet))
799     Вызывает CompareTagSetTempDiskSpaceReqs.Add(TagSetString, FileConstructorHelpers::CalculateRequiredDiskSpace(ManifestA, OptimisedDeltaManifestB.ToSharedRef(), EInstallMode::DestructiveInstall, *NewTagSet))
803   Вызывает UE_LOGF(LogDiffManifests, Display, "%ls %ls:", *ManifestA->GetAppName(), *ManifestA->GetVersionString())
804   Вызывает UE_LOGF(LogDiffManifests, Display, "    Download Size:   %20ls bytes (%10ls, %11ls)", *FText::AsNumber(DownloadSizeA).ToString(), *FText::AsMemory(DownloadSizeA, &SizeFormattingOptions, nullptr, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(DownloadSizeA, &SizeFormattingOptions, nullptr, EMemoryUnitStandard::IEC).ToString())
805   Вызывает UE_LOGF(LogDiffManifests, Display, "    Build Size:      %20ls bytes (%10ls, %11ls)", *FText::AsNumber(BuildSizeA).ToString(), *FText::AsMemory(BuildSizeA, &SizeFormattingOptions, nullptr, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(BuildSizeA, &SizeFormattingOptions, nullptr, EMemoryUnitStandard::IEC).ToString())
806   Вызывает UE_LOGF(LogDiffManifests, Display, "%ls %ls:", *OriginalManifestB->GetAppName(), *OriginalManifestB->GetVersionString())
807   Вызывает UE_LOGF(LogDiffManifests, Display, "    Download Size:   %20ls bytes (%10ls, %11ls)", *FText::AsNumber(DownloadSizeB).ToString(), *FText::AsMemory(DownloadSizeB, &SizeFormattingOptions, nullptr, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(DownloadSizeB, &SizeFormattingOptions, nullptr, EMemoryUnitStandard::IEC).ToString())
808   Вызывает UE_LOGF(LogDiffManifests, Display, "    Build Size:      %20ls bytes (%10ls, %11ls)", *FText::AsNumber(BuildSizeB).ToString(), *FText::AsMemory(BuildSizeB, &SizeFormattingOptions, nullptr, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(BuildSizeB, &SizeFormattingOptions, nullptr, EMemoryUnitStandard::IEC).ToString())
809   Вызывает UE_LOGF(LogDiffManifests, Display, "%ls %ls -> %ls %ls:", *ManifestA->GetAppName(), *ManifestA->GetVersionString(), *OptimisedDeltaManifestB->GetAppName(), *OptimisedDeltaManifestB->GetVersionString())
810   Вызывает UE_LOGF(LogDiffManifests, Display, "    Delta Size:      %20ls bytes (%10ls, %11ls)", *FText::AsNumber(DeltaDownloadSize).ToString(), *FText::AsMemory(DeltaDownloadSize, &SizeFormattingOptions, nullptr, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(DeltaDownloadSize, &SizeFormattingOptions, nullptr, EMemoryUnitStandard::IEC).ToString())
811   Вызывает UE_LOGF(LogDiffManifests, Display, "    Temp Disk Space: %20ls bytes (%10ls, %11ls)", *FText::AsNumber(TempDiskSpaceReq).ToString(), *FText::AsMemory(TempDiskSpaceReq, &SizeFormattingOptions, nullptr, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(TempDiskSpaceReq, &SizeFormattingOptions, nullptr, EMemoryUnitStandard::IEC).ToString())
812   Вызывает UE_LOGF(LogDiffManifests, Display, "")
814   Объявляет — const FString UntaggedLog(TEXT("(untagged)"));
815   Перебор — for (const FString& Tag : TagsB)
817     Вызывает UE_LOGF(LogDiffManifests, Display, "%ls Impact:", *(Tag.IsEmpty() ? UntaggedLog : Tag))
818     Вызывает UE_LOGF(LogDiffManifests, Display, "    Individual Download Size:  %20ls bytes (%10ls, %11ls)", *FText::AsNumber(TagDownloadImpactB[Tag]).ToString(), *FText::AsMemory(TagDownloadImpactB[Tag], &SizeFormattingOptions, nullptr, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(TagDownloadImpactB[Tag], &SizeFormattingOptions, nullptr, EMemoryUnitStandard::IEC).ToString())
819     Вызывает UE_LOGF(LogDiffManifests, Display, "    Individual Build Size:     %20ls bytes (%10ls, %11ls)", *FText::AsNumber(TagBuildImpactB[Tag]).ToString(), *FText::AsMemory(TagBuildImpactB[Tag], &SizeFormattingOptions, nullptr, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(TagBuildImpactB[Tag], &SizeFormattingOptions, nullptr, EMemoryUnitStandard::IEC).ToString())
820     Вызывает UE_LOGF(LogDiffManifests, Display, "    Individual Delta Size:     %20ls bytes (%10ls, %11ls)", *FText::AsNumber(TagDeltaImpact[Tag]).ToString(), *FText::AsMemory(TagDeltaImpact[Tag], &SizeFormattingOptions, nullptr, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(TagDeltaImpact[Tag], &SizeFormattingOptions, nullptr, EMemoryUnitStandard::IEC).ToString())
823   Перебор — for (const FString& TagSet : CompareTagSetKeys)
825     Объявляет — const FString& TagSetDisplay = TagSet.IsEmpty() || TagSet.StartsWith(TEXT(",")) ? UntaggedLog + TagSet : TagSet;
826     Вызывает UE_LOGF(LogDiffManifests, Display, "Impact of TagSet: %ls", *TagSetDisplay)
827     Вызывает UE_LOGF(LogDiffManifests, Display, "    Download Size:    %20ls bytes (%10ls, %11ls)", *FText::AsNumber(CompareTagSetDownloadSizeB[TagSet]).ToString(), *FText::AsMemory(CompareTagSetDownloadSizeB[TagSet], &SizeFormattingOptions, nullptr, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(CompareTagSetDownloadSizeB[TagSet], &SizeFormattingOptions, nullptr, EMemoryUnitStandard::IEC).ToString())
828     Вызывает UE_LOGF(LogDiffManifests, Display, "    Build Size:       %20ls bytes (%10ls, %11ls)", *FText::AsNumber(CompareTagSetBuildImpactB[TagSet]).ToString(), *FText::AsMemory(CompareTagSetBuildImpactB[TagSet], &SizeFormattingOptions, nullptr, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(CompareTagSetBuildImpactB[TagSet], &SizeFormattingOptions, nullptr, EMemoryUnitStandard::IEC).ToString())
829     Вызывает UE_LOGF(LogDiffManifests, Display, "    Delta Size:       %20ls bytes (%10ls, %11ls)", *FText::AsNumber(CompareTagSetDeltaImpact[TagSet]).ToString(), *FText::AsMemory(CompareTagSetDeltaImpact[TagSet], &SizeFormattingOptions, nullptr, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(CompareTagSetDeltaImpact[TagSet], &SizeFormattingOptions, nullptr, EMemoryUnitStandard::IEC).ToString())
830     Вызывает UE_LOGF(LogDiffManifests, Display, "    Temp Disk Space:  %20ls bytes (%10ls, %11ls)", *FText::AsNumber(CompareTagSetTempDiskSpaceReqs[TagSet]).ToString(), *FText::AsMemory(CompareTagSetTempDiskSpaceReqs[TagSet], &SizeFormattingOptions, nullptr, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(CompareTagSetTempDiskSpaceReqs[TagSet], &SizeFormattingOptions, nullptr, EMemoryUnitStandard::IEC).ToString())
833   Объявляет — TArray<double> InstallTimeCoefficients;
834   Если (Configuration.bSimulateInstallTimes)
837     Объявляет — TArray<DiffHelpers::FSimConfig> SimConfigs;
839     Записывает в SimConfigs.AddDefaulted_GetRef().InstallMode значение EInstallMode::DestructiveInstall
840     Записывает в SimConfigs.AddDefaulted_GetRef().InstallMode значение EInstallMode::NonDestructiveInstall
841     Записывает в SimConfigs[0].DownloadSpeed значение SimConfigs[1].DownloadSpeed = 1200000.0
842     Записывает в SimConfigs[0].DiskReadSpeed значение SimConfigs[1].DiskReadSpeed = 30000000.0
843     Записывает в SimConfigs[0].DiskWriteSpeed значение SimConfigs[1].DiskWriteSpeed = 25000000.0
845     Записывает в SimConfigs[0].BackupSerialisationSpeed значение SimConfigs[1].BackupSerialisationSpeed = 10000000.0
847     Записывает в SimConfigs.AddDefaulted_GetRef().InstallMode значение EInstallMode::DestructiveInstall
848     Записывает в SimConfigs.AddDefaulted_GetRef().InstallMode значение EInstallMode::NonDestructiveInstall
849     Записывает в SimConfigs[2].DownloadSpeed значение SimConfigs[3].DownloadSpeed = 3500000.0
850     Записывает в SimConfigs[2].DiskReadSpeed значение SimConfigs[3].DiskReadSpeed = 145000000.0
851     Записывает в SimConfigs[2].DiskWriteSpeed значение SimConfigs[3].DiskWriteSpeed = 75000000.0
853     Записывает в SimConfigs[2].BackupSerialisationSpeed значение SimConfigs[3].BackupSerialisationSpeed = 20000000.0
855     Записывает в SimConfigs.AddDefaulted_GetRef().InstallMode значение EInstallMode::DestructiveInstall
856     Записывает в SimConfigs.AddDefaulted_GetRef().InstallMode значение EInstallMode::NonDestructiveInstall
857     Записывает в SimConfigs[4].DownloadSpeed значение SimConfigs[5].DownloadSpeed = 13000000.0
858     Записывает в SimConfigs[4].DiskReadSpeed значение SimConfigs[5].DiskReadSpeed = 295000000.0
859     Записывает в SimConfigs[4].DiskWriteSpeed значение SimConfigs[5].DiskWriteSpeed = 125000000.0
861     Записывает в SimConfigs[4].BackupSerialisationSpeed значение SimConfigs[5].BackupSerialisationSpeed = 40000000.0
864     Записывает в InstallTimeCoefficients значение DiffHelpers::CalculateInstallTimeCoefficient(ManifestA.ToSharedRef(), TagsA, OptimisedDeltaManifestB.ToSharedRef(), TagsB, SimConfigs)
865     Вызывает checkf(6 == InstallTimeCoefficients.Num() && 6 == SimConfigs.Num(), TEXT("Unexpected result size from CalculateInstallTimeCoefficient."))
866     Вызывает UE_LOGF(LogDiffManifests, Display, "")
867     Вызывает UE_LOGF(LogDiffManifests, Display, "Install time coefficients are not accurate timing representations, but are comparable from patch to patch.")
868     Вызывает UE_LOGF(LogDiffManifests, Display, "They can be used to spot out of the ordinary time requirements for installing an update.")
869     Вызывает UE_LOGF(LogDiffManifests, Display, "Install Time Coefficients:")
870     Вызывает UE_LOGF(LogDiffManifests, Display, "    Low-Spec  DestructiveInstall:    %ls", *FPlatformTime::PrettyTime(InstallTimeCoefficients[0]))
871     Вызывает UE_LOGF(LogDiffManifests, Display, "    Low-Spec  NonDestructiveInstall: %ls", *FPlatformTime::PrettyTime(InstallTimeCoefficients[1]))
872     Вызывает UE_LOGF(LogDiffManifests, Display, "    Mid-Spec  DestructiveInstall:    %ls", *FPlatformTime::PrettyTime(InstallTimeCoefficients[2]))
873     Вызывает UE_LOGF(LogDiffManifests, Display, "    Mid-Spec  NonDestructiveInstall: %ls", *FPlatformTime::PrettyTime(InstallTimeCoefficients[3]))
874     Вызывает UE_LOGF(LogDiffManifests, Display, "    High-Spec DestructiveInstall:    %ls", *FPlatformTime::PrettyTime(InstallTimeCoefficients[4]))
875     Вызывает UE_LOGF(LogDiffManifests, Display, "    High-Spec NonDestructiveInstall: %ls", *FPlatformTime::PrettyTime(InstallTimeCoefficients[5]))
879   Вызывает UE_LOGF(LogDiffManifests, Display, "")
880   Если (MetaDownloadBytes > 0)
882     Объявляет — const int64 OriginalDeltaDownloadSize = OriginalManifestB->GetDeltaDownloadSize({}, ManifestA.ToSharedRef());
883     Объявляет — const int64 OptimisedDeltaDownloadSize = OptimisedDeltaManifestB->GetDeltaDownloadSize({}, ManifestA.ToSharedRef()) + MetaDownloadBytes;
884     Если (OptimisedDeltaDownloadSize < OriginalDeltaDownloadSize)
886       Вызывает UE_LOGF(LogDiffManifests, Display, "Delta optimisation achieved a download size improvement of %ls.", *FText::AsPercent(1.0 - ((double)OptimisedDeltaDownloadSize / (double)OriginalDeltaDownloadSize), &PercentFormat).ToString())
887       Вызывает UE_LOGF(LogDiffManifests, Display, "    Original:  %20ls bytes (%10ls, %11ls).", *FText::AsNumber(OriginalDeltaDownloadSize).ToString(), *FText::AsMemory(OriginalDeltaDownloadSize, &SizeFormattingOptions, nullptr, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(OriginalDeltaDownloadSize, &SizeFormattingOptions, nullptr, EMemoryUnitStandard::IEC).ToString())
888       Вызывает UE_LOGF(LogDiffManifests, Display, "    Optimised: %20ls bytes (%10ls, %11ls).", *FText::AsNumber(OptimisedDeltaDownloadSize).ToString(), *FText::AsMemory(OptimisedDeltaDownloadSize, &SizeFormattingOptions, nullptr, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(OptimisedDeltaDownloadSize, &SizeFormattingOptions, nullptr, EMemoryUnitStandard::IEC).ToString())
890     Иначе
892       Вызывает UE_LOGF(LogDiffManifests, Display, "Delta optimisation was completed but did not find an improvement.")
895   Иначе
897     Вызывает UE_LOGF(LogDiffManifests, Display, "Delta optimisation has not been completed for patching %ls %ls to %ls %ls.", *ManifestA->GetAppName(), *ManifestA->GetVersionString(), *OriginalManifestB->GetAppName(), *OriginalManifestB->GetVersionString())
901   Если (bSuccess && Configuration.OutputFilePath.IsEmpty() == false)
903     Объявляет — FString JsonOutput;
904     Объявляет — TSharedRef<FDiffJsonWriter> Writer = FDiffJsonWriterFactory::Create(&JsonOutput);
905     Вызывает Writer->WriteObjectStart()
907     Вызывает Writer->WriteObjectStart(TEXT("ManifestA"))
909     Вызывает Writer->WriteValue(TEXT("AppName"), ManifestA->GetAppName())
910     Вызывает Writer->WriteValue(TEXT("AppId"), static_cast<int32>(ManifestA->GetAppID()))
911     Вызывает Writer->WriteValue(TEXT("VersionString"), ManifestA->GetVersionString())
912     Вызывает Writer->WriteValue(TEXT("DownloadSize"), DownloadSizeA)
913     Вызывает Writer->WriteValue(TEXT("BuildSize"), BuildSizeA)
914     Вызывает Writer->WriteObjectStart(TEXT("IndividualTagDownloadSizes"))
915     Перебор — for (const TPair<FString, int64>& Pair : TagDownloadImpactA)
917       Вызывает Writer->WriteValue(Pair.Key, Pair.Value)
919     Вызывает Writer->WriteObjectEnd()
920     Вызывает Writer->WriteObjectStart("CompareTagSetDownloadSizes")
921     Перебор — for (const TPair<FString, int64>& Pair : CompareTagSetDownloadSizeA)
923       Вызывает Writer->WriteValue(Pair.Key, Pair.Value)
925     Вызывает Writer->WriteObjectEnd()
926     Вызывает Writer->WriteObjectStart(TEXT("IndividualTagBuildSizes"))
927     Перебор — for (const TPair<FString, int64>& Pair : TagBuildImpactA)
929       Вызывает Writer->WriteValue(Pair.Key, Pair.Value)
931     Вызывает Writer->WriteObjectEnd()
932     Вызывает Writer->WriteObjectStart("CompareTagSetBuildSizes")
933     Перебор — for (const TPair<FString, int64>& Pair : CompareTagSetBuildImpactA)
935       Вызывает Writer->WriteValue(Pair.Key, Pair.Value)
937     Вызывает Writer->WriteObjectEnd()
939     Вызывает Writer->WriteObjectEnd()
940     Вызывает Writer->WriteObjectStart(TEXT("ManifestB"))
942     Вызывает Writer->WriteValue(TEXT("AppName"), OriginalManifestB->GetAppName())
943     Вызывает Writer->WriteValue(TEXT("AppId"), static_cast<int32>(OriginalManifestB->GetAppID()))
944     Вызывает Writer->WriteValue(TEXT("VersionString"), OriginalManifestB->GetVersionString())
945     Вызывает Writer->WriteValue(TEXT("DownloadSize"), DownloadSizeB)
946     Вызывает Writer->WriteValue(TEXT("BuildSize"), BuildSizeB)
947     Вызывает Writer->WriteObjectStart(TEXT("IndividualTagDownloadSizes"))
948     Перебор — for (const TPair<FString, int64>& Pair : TagDownloadImpactB)
950       Вызывает Writer->WriteValue(Pair.Key, Pair.Value)
952     Вызывает Writer->WriteObjectEnd()
953     Вызывает Writer->WriteObjectStart("CompareTagSetDownloadSizes")
954     Перебор — for (const TPair<FString, int64>& Pair : CompareTagSetDownloadSizeB)
956       Вызывает Writer->WriteValue(Pair.Key, Pair.Value)
958     Вызывает Writer->WriteObjectEnd()
959     Вызывает Writer->WriteObjectStart(TEXT("IndividualTagBuildSizes"))
960     Перебор — for (const TPair<FString, int64>& Pair : TagBuildImpactB)
962       Вызывает Writer->WriteValue(Pair.Key, Pair.Value)
964     Вызывает Writer->WriteObjectEnd()
965     Вызывает Writer->WriteObjectStart("CompareTagSetBuildSizes")
966     Перебор — for (const TPair<FString, int64>& Pair : CompareTagSetBuildImpactB)
968       Вызывает Writer->WriteValue(Pair.Key, Pair.Value)
970     Вызывает Writer->WriteObjectEnd()
972     Вызывает Writer->WriteObjectEnd()
973     Вызывает Writer->WriteObjectStart(TEXT("Differential"))
975     Вызывает Writer->WriteArrayStart(TEXT("NewFilePaths"))
976     Перебор — for (const FString& NewFilePath : NewFilePaths)
978       Вызывает Writer->WriteValue(NewFilePath)
980     Вызывает Writer->WriteArrayEnd()
981     Вызывает Writer->WriteArrayStart(TEXT("RemovedFilePaths"))
982     Перебор — for (const FString& RemovedFilePath : RemovedFilePaths)
984       Вызывает Writer->WriteValue(RemovedFilePath)
986     Вызывает Writer->WriteArrayEnd()
987     Вызывает Writer->WriteArrayStart(TEXT("ChangedFilePaths"))
988     Перебор — for (const FString& ChangedFilePath : ChangedFilePaths)
990       Вызывает Writer->WriteValue(ChangedFilePath)
992     Вызывает Writer->WriteArrayEnd()
993     Вызывает Writer->WriteArrayStart(TEXT("UnchangedFilePaths"))
994     Перебор — for (const FString& UnchangedFilePath : UnchangedFilePaths)
996       Вызывает Writer->WriteValue(UnchangedFilePath)
998     Вызывает Writer->WriteArrayEnd()
999     Вызывает Writer->WriteArrayStart(TEXT("NewChunkPaths"))
1000     Перебор — for (const FString& NewChunkPath : NewChunkPaths)
1002       Вызывает Writer->WriteValue(NewChunkPath)
1004     Вызывает Writer->WriteArrayEnd()
1005     Вызывает Writer->WriteValue(TEXT("TotalChunkSize"), TotalChunkSize)
1006     Вызывает Writer->WriteValue(TEXT("DeltaDownloadSize"), DeltaDownloadSize)
1007     Вызывает Writer->WriteValue(TEXT("TempDiskSpaceReq"), TempDiskSpaceReq)
1008     Вызывает Writer->WriteObjectStart(TEXT("IndividualTagDeltaSizes"))
1009     Перебор — for (const TPair<FString, int64>& Pair : TagDeltaImpact)
1011       Вызывает Writer->WriteValue(Pair.Key, Pair.Value)
1013     Вызывает Writer->WriteObjectEnd()
1014     Вызывает Writer->WriteObjectStart(TEXT("CompareTagSetDeltaSizes"))
1015     Перебор — for (const TPair<FString, int64>& Pair : CompareTagSetDeltaImpact)
1017       Вызывает Writer->WriteValue(Pair.Key, Pair.Value)
1019     Вызывает Writer->WriteObjectEnd()
1020     Вызывает Writer->WriteObjectStart(TEXT("CompareTagSetTempDiskSpaceReqs"))
1021     Перебор — for (const TPair<FString, int64>& Pair : CompareTagSetTempDiskSpaceReqs)
1023       Вызывает Writer->WriteValue(Pair.Key, Pair.Value)
1025     Вызывает Writer->WriteObjectEnd()
1026     Если (Configuration.bSimulateInstallTimes)
1028       Вызывает Writer->WriteArrayStart(TEXT("InstallTimeCoefficients"))
1029       Перебор — for (const double& InstallTimeCoefficient : InstallTimeCoefficients)
1031         Вызывает Writer->WriteValue(InstallTimeCoefficient)
1033       Вызывает Writer->WriteArrayEnd()
1036     Вызывает Writer->WriteObjectEnd()
1038     Вызывает Writer->WriteObjectEnd()
1039     Вызывает Writer->Close()
1040     Записывает в bSuccess значение FFileHelper::SaveStringToFile(JsonOutput, *Configuration.OutputFilePath)
1041     Если (!bSuccess)
1043       Вызывает UE_LOGF(LogDiffManifests, Error, "Could not save output to %ls", *Configuration.OutputFilePath)
1047 Записывает в bShouldRun значение false
1048 Возвращает bSuccess
```

<a id="sym-1498714"></a>

## BuildPatchServices::FDiffManifests::AsyncRun::__anon95ae38830602

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 742 · function

```
BuildPatchServices::FDiffManifests::AsyncRun::__anon95ae38830602(const FFileManifest* File)
```

Лямбда AST · строки 742–742

```
742 Захват лямбды — []
742 Возвращает File->Filename
```

<a id="sym-1498715"></a>

## BuildPatchServices::FDiffManifests::HandleDownloadComplete

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 1051 · function

```
void BuildPatchServices::FDiffManifests::HandleDownloadComplete(int32 RequestId,const FDownloadRef & Download)
```

AST · строки 1051–1077

```
1053 Объявляет — TPromise<FBuildPatchAppManifestPtr>* RelevantPromisePtr = RequestId == RequestIdManifestA ? &PromiseManifestA : RequestId == RequestIdManifestB ? &PromiseManifestB : nullptr;
1054 Если (RelevantPromisePtr != nullptr)
1056   Если (Download->ResponseSuccessful())
1058     Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [Download, RelevantPromisePtr]() { FBuildPatchAppManifestPtr Manifest = MakeShareable(new FBuildPatchAppManifest()); if (!Manifest->DeserializeFromData(Download->GetData())) { Manifest.Reset(); } RelevantPromisePtr->SetValue(Manifest); })
1068   Иначе
1070     Вызывает RelevantPromisePtr->SetValue(FBuildPatchAppManifestPtr())
1073 Иначе
1075   Вызывает UE_LOGF(LogDiffManifests, Error, "HandleDownloadComplete RequestId %d not tracked.", RequestId)
```

<a id="sym-1498716"></a>

## BuildPatchServices::FDiffManifests::HandleDownloadComplete::__anon95ae38830702

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 1059 · function

```
BuildPatchServices::FDiffManifests::HandleDownloadComplete::__anon95ae38830702()
```

Лямбда AST · строки 1059–1066

```
1058 Захват лямбды — [Download, RelevantPromisePtr]
1060 Объявляет — FBuildPatchAppManifestPtr Manifest = MakeShareable(new FBuildPatchAppManifest());
1061 Если (!Manifest->DeserializeFromData(Download->GetData()))
1063   Вызывает Manifest.Reset()
1065 Вызывает RelevantPromisePtr->SetValue(Manifest)
```

<a id="sym-1498717"></a>

## BuildPatchServices::FDiffManifestsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.cpp, строка 1079 · function

```
IDiffManifests * BuildPatchServices::FDiffManifestsFactory::Create(const FDiffManifestsConfiguration & Configuration)
```

AST · строки 1079–1082

```
1081 Возвращает new FDiffManifests(Configuration)
```

<a id="sym-1498718"></a>

## BuildPatchServices::IDiffManifests::~IDiffManifests

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.h, строка 13 · prototype

```
BuildPatchServices::IDiffManifests::~IDiffManifests()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1498719"></a>

## BuildPatchServices::IDiffManifests::Run

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.h, строка 14 · prototype

```
bool BuildPatchServices::IDiffManifests::Run()
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498720"></a>

## BuildPatchServices::FDiffManifestsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Diffing/DiffManifests.h, строка 20 · prototype

```
IDiffManifests * BuildPatchServices::FDiffManifestsFactory::Create(const FDiffManifestsConfiguration & Configuration)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498717)

<a id="sym-1498721"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogDataEnumeration)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1498722"></a>

## EnumerationHelpers::ToHexString

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 19 · function

```
FString EnumerationHelpers::ToHexString(const DataType & DataVal)
```

AST · строки 19–23

```
21 Объявляет — const void* AsBuffer = &DataVal;
22 Возвращает BytesToHex(static_cast<const uint8*>(AsBuffer), sizeof(DataType))
```

<a id="sym-1498723"></a>

## EnumerationHelpers::IsChunkDbData

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 25 · function

```
bool EnumerationHelpers::IsChunkDbData(FArchive & Archive)
```

AST · строки 25–34

```
27 Объявляет — using namespace BuildPatchServices;
28 Объявляет — const int64 ArPos = Archive.Tell();
29 Объявляет — FChunkDatabaseHeader ChunkDbHeader;
30 Операция — Archive << ChunkDbHeader
31 Объявляет — bool bIsChunkDb = ChunkDbHeader.Version > 0;
32 Вызывает Archive.Seek(ArPos)
33 Возвращает bIsChunkDb
```

<a id="sym-1498724"></a>

## EnumerationHelpers::LoadManifest

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 36 · function

```
TUniquePtr<FBuildPatchAppManifest> EnumerationHelpers::LoadManifest(FArchive & Archive)
```

AST · строки 36–48

```
38 Объявляет — TUniquePtr<FBuildPatchAppManifest> Manifest(new FBuildPatchAppManifest());
39 Объявляет — TArray<uint8> FileData;
40 Вызывает Archive.Seek(0)
41 Вызывает FileData.AddUninitialized(Archive.TotalSize())
42 Вызывает Archive.Serialize(FileData.GetData(), Archive.TotalSize())
43 Если (Archive.IsError() || !Manifest->DeserializeFromData(FileData))
45   Вызывает Manifest.Reset()
47 Возвращает Manifest
```

<a id="sym-1498725"></a>

## EnumerationHelpers::AppendManifestDataList

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 50 · function

```
void EnumerationHelpers::AppendManifestDataList(FBuildPatchAppManifest & Manifest,TArray<FString> & OutFiles,TSet<FGuid> & DeDupeSet,bool bIncludeSizes)
```

AST с фрагментами · строки 50–71

```
52 Объявляет — TArray<FGuid> DataList;
53 Вызывает Manifest.GetDataList(DataList)
54 Вызывает UE_LOGF(LogDataEnumeration, Verbose, "Data file list:-")
55 Перебор — for (FGuid& DataGuid : DataList)
57   Объявляет — bool bAlreadyInSet = false;
58   Вызывает DeDupeSet.Add(DataGuid, &bAlreadyInSet)
59   Если (!bAlreadyInSet)
61     Объявляет — FString OutputLine = FBuildPatchUtils::GetDataFilename(Manifest, DataGuid);
62     Если (bIncludeSizes)
64       Объявляет — uint64 FileSize = Manifest.GetDataSize(DataGuid);
65       Обновляет OutputLine операцией += с FString::Printf(TEXT("\t%" UINT64_FMT), FileSize)
67     Вызывает UE_LOGF(LogDataEnumeration, Verbose, "%ls", *OutputLine)
68     Вызывает OutFiles.Add(MoveTemp(OutputLine))
```

<a id="sym-1498726"></a>

## BuildPatchServices::FPatchDataEnumeration::FPatchDataEnumeration

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 81 · prototype

```
BuildPatchServices::FPatchDataEnumeration::FPatchDataEnumeration(FPatchDataEnumerationConfiguration InConfiguration)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498733)

<a id="sym-1498727"></a>

## BuildPatchServices::FPatchDataEnumeration::~FPatchDataEnumeration

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 82 · prototype

```
BuildPatchServices::FPatchDataEnumeration::~FPatchDataEnumeration()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498734)

<a id="sym-1498728"></a>

## BuildPatchServices::FPatchDataEnumeration::Run

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 85 · prototype

```
bool BuildPatchServices::FPatchDataEnumeration::Run()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498735)

Комментарий исходника

```
IPatchDataEnumeration interface begin.
```

<a id="sym-1498729"></a>

## BuildPatchServices::FPatchDataEnumeration::Run

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 86 · prototype

```
bool BuildPatchServices::FPatchDataEnumeration::Run(TArray<FString> & OutFiles)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498736)

<a id="sym-1498730"></a>

## BuildPatchServices::FPatchDataEnumeration::RunInternal

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 90 · prototype

```
bool BuildPatchServices::FPatchDataEnumeration::RunInternal(FArchive & Archive,TArray<FString> & OutFiles)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498737)

<a id="sym-1498731"></a>

## BuildPatchServices::FPatchDataEnumeration::EnumerateManifestData

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 91 · prototype

```
bool BuildPatchServices::FPatchDataEnumeration::EnumerateManifestData(FArchive & Archive,TArray<FString> & OutFiles)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498738)

<a id="sym-1498732"></a>

## BuildPatchServices::FPatchDataEnumeration::EnumerateChunkDbData

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 92 · prototype

```
bool BuildPatchServices::FPatchDataEnumeration::EnumerateChunkDbData(FArchive & Archive,TArray<FString> & OutFiles)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498739)

<a id="sym-1498733"></a>

## BuildPatchServices::FPatchDataEnumeration::FPatchDataEnumeration

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 100 · function

```
BuildPatchServices::FPatchDataEnumeration::FPatchDataEnumeration(FPatchDataEnumerationConfiguration InConfiguration)
```

AST · строки 100–105

```
101 Инициализирует — : Configuration(MoveTemp(InConfiguration)) , CloudDir(FPaths::GetPath(Configuration.InputFile)) , FileSystem(FFileSystemFactory::Create())
104 Пустое тело функции.
```

<a id="sym-1498734"></a>

## BuildPatchServices::FPatchDataEnumeration::~FPatchDataEnumeration

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 107 · function

```
BuildPatchServices::FPatchDataEnumeration::~FPatchDataEnumeration()
```

AST · строки 107–109

```
108 Пустое тело функции.
```

<a id="sym-1498735"></a>

## BuildPatchServices::FPatchDataEnumeration::Run

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 111 · function

```
bool BuildPatchServices::FPatchDataEnumeration::Run()
```

AST · строки 111–130

```
113 Объявляет — TArray<FString> FullOutputList;
114 Объявляет — bool bSuccess = Run(FullOutputList);
115 Если (bSuccess)
117   Объявляет — FString FullOutput = FString::Join(FullOutputList, TEXT("\r\n"));
118   Если (FFileHelper::SaveStringToFile(FullOutput, *Configuration.OutputFile))
120     Вызывает UE_LOGF(LogDataEnumeration, Log, "Saved out to %ls", *Configuration.OutputFile)
121     Записывает в bSuccess значение true
123   Иначе
125     Вызывает UE_LOGF(LogDataEnumeration, Error, "Failed to save output %ls", *Configuration.OutputFile)
126     Записывает в bSuccess значение false
129 Возвращает bSuccess
```

<a id="sym-1498736"></a>

## BuildPatchServices::FPatchDataEnumeration::Run

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 132 · function

```
bool BuildPatchServices::FPatchDataEnumeration::Run(TArray<FString> & FullOutputList)
```

AST · строки 132–145

```
134 Объявляет — bool bSuccess = false;
135 Объявляет — TUniquePtr<FArchive> File = FileSystem->CreateFileReader(*Configuration.InputFile);
136 Если (File.IsValid())
138   Записывает в bSuccess значение RunInternal(*File, FullOutputList)
140 Иначе
142   Вызывает UE_LOGF(LogDataEnumeration, Error, "Failed to open the file %ls", *Configuration.InputFile)
144 Возвращает bSuccess
```

<a id="sym-1498737"></a>

## BuildPatchServices::FPatchDataEnumeration::RunInternal

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 147 · function

```
bool BuildPatchServices::FPatchDataEnumeration::RunInternal(FArchive & Archive,TArray<FString> & OutFiles)
```

AST · строки 147–159

```
149 Объявляет — bool bEnumerationOk = false;
150 Если (EnumerationHelpers::IsChunkDbData(Archive))
152   Записывает в bEnumerationOk значение EnumerateChunkDbData(Archive, OutFiles)
154 Иначе
156   Записывает в bEnumerationOk значение EnumerateManifestData(Archive, OutFiles)
158 Возвращает bEnumerationOk
```

<a id="sym-1498738"></a>

## BuildPatchServices::FPatchDataEnumeration::EnumerateManifestData

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 161 · function

```
bool BuildPatchServices::FPatchDataEnumeration::EnumerateManifestData(FArchive & Archive,TArray<FString> & OutFiles)
```

AST с фрагментами · строки 161–221

```
163 Объявляет — using namespace BuildPatchServices;
164 Объявляет — bool bSuccess = false;
165 Объявляет — TUniquePtr<FBuildPatchAppManifest> Manifest = EnumerationHelpers::LoadManifest(Archive);
166 Если (Manifest.IsValid())
168   Записывает в bSuccess значение true
169   Объявляет — TArray<TUniquePtr<FBuildPatchAppManifest>> DeltaFiles;
170   Объявляет — const FString DeltaOptimisationsRoot = CloudDir / FBuildPatchUtils::GetChunkDeltaDirectory(*Manifest.Get());
171   Объявляет — TArray<FString> DeltaOptimisationFiles;
172   Вызывает FileSystem->FindFilesRecursively(DeltaOptimisationFiles, *DeltaOptimisationsRoot)
173   Перебор — for (const FString& DeltaOptimisationFile : DeltaOptimisationFiles)
175     Объявляет — TUniquePtr<FArchive> File = FileSystem->CreateFileReader(*DeltaOptimisationFile);
176     Если (File.IsValid())
178       Объявляет — TUniquePtr<FBuildPatchAppManifest>& DeltaFile = DeltaFiles.Add_GetRef(EnumerationHelpers::LoadManifest(*File.Get()));
179       Если (DeltaFile.IsValid())
181         Объявляет — FString OutputLine = DeltaOptimisationFile.RightChop(CloudDir.Len() + 1);
182         Если (Configuration.bIncludeSizes)
184           Объявляет — uint64 FileSize = File->TotalSize();
185           Обновляет OutputLine операцией += с FString::Printf(TEXT("\t%" UINT64_FMT), FileSize)
187         Вызывает UE_LOGF(LogDataEnumeration, Verbose, "%ls", *OutputLine)
188         Вызывает OutFiles.Add(MoveTemp(OutputLine))
190       Иначе
192         Вызывает UE_LOGF(LogDataEnumeration, Error, "Failed to deserialise delta %ls", *DeltaOptimisationFile)
193         Записывает в bSuccess значение false
196     Иначе
198       Вызывает UE_LOGF(LogDataEnumeration, Error, "Failed to load delta %ls", *DeltaOptimisationFile)
199       Записывает в bSuccess значение false
202   Если (bSuccess)
204     Объявляет — TSet<FGuid> VisitedDataSet;
205     Вызывает EnumerationHelpers::AppendManifestDataList(*Manifest.Get(), OutFiles, VisitedDataSet, Configuration.bIncludeSizes)
206     Перебор — for (const TUniquePtr<FBuildPatchAppManifest>& DeltaFile : DeltaFiles)
208       Объявляет — FBuildPatchAppManifestPtr MergedManifest = FBuildMergeManifests::MergeDeltaManifest(*Manifest.Get(), *DeltaFile.Get());
209       Если (MergedManifest.IsValid())
211         Вызывает EnumerationHelpers::AppendManifestDataList(*MergedManifest.Get(), OutFiles, VisitedDataSet, Configuration.bIncludeSizes)
216 Иначе
218   Вызывает UE_LOGF(LogDataEnumeration, Error, "Failed to extract a manifest data from archive")
220 Возвращает bSuccess
```

<a id="sym-1498739"></a>

## BuildPatchServices::FPatchDataEnumeration::EnumerateChunkDbData

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 223 · function

```
bool BuildPatchServices::FPatchDataEnumeration::EnumerateChunkDbData(FArchive & Archive,TArray<FString> & OutFiles)
```

AST с фрагментами · строки 223–265

```
225 Объявляет — using namespace BuildPatchServices;
226 Объявляет — bool bSuccess = false;
227 Объявляет — FChunkDatabaseHeader ChunkDbHeader;
228 Операция — Archive << ChunkDbHeader
229 Если (!Archive.IsError())
231   Записывает в bSuccess значение true
232   Вызывает UE_LOGF(LogDataEnumeration, Verbose, "Data file list:-")
233   Перебор — for (const FChunkLocation& Location : ChunkDbHeader.Contents)
235     Объявляет — FChunkHeader ChunkHeader;
236     Вызывает Archive.Seek(Location.ByteStart)
237     Операция — Archive << ChunkHeader
238     Объявляет — FString OutputLine = FString::Printf(TEXT("%s\t%s\t%s"), *Location.ChunkId.ToString(), *EnumerationHelpers::ToHexString(ChunkHeader.RollingHash), *ChunkHeader.SHAHash.ToString());
239     Если (Configuration.bIncludeSizes)
241       Обновляет OutputLine операцией += с FString::Printf(TEXT("\t%u"), Location.ByteSize)
243     Вызывает UE_LOGF(LogDataEnumeration, Verbose, "%ls", *OutputLine)
244     Вызывает OutFiles.Add(MoveTemp(OutputLine))
246     Если (!ChunkHeader.Guid.IsValid())
248       Вызывает UE_LOG(LogDataEnumeration, Error, TEXT("Invalid chunk header for %s at %" UINT64_FMT), *Location.ChunkId.ToString(), Location.ByteStart)
249       Записывает в bSuccess значение false
252     Если (Archive.IsError())
254       Вызывает UE_LOG(LogDataEnumeration, Error, TEXT("Serialization error when reading at byte %" UINT64_FMT ". Aborting."), Location.ByteStart)
255       Записывает в bSuccess значение false
256       Выходит из ближайшего цикла или switch — break;
260 Иначе
262   Вызывает UE_LOGF(LogDataEnumeration, Error, "Archive serialization failed because of internal error")
264 Возвращает bSuccess
```

<a id="sym-1498740"></a>

## BuildPatchServices::FPatchDataEnumerationFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.cpp, строка 267 · function

```
IPatchDataEnumeration * BuildPatchServices::FPatchDataEnumerationFactory::Create(FPatchDataEnumerationConfiguration Configuration)
```

AST · строки 267–270

```
269 Возвращает new FPatchDataEnumeration(MoveTemp(Configuration))
```

<a id="sym-1498741"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataEnumeration,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1498742"></a>

## BuildPatchServices::FPatchDataEnumerationFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Enumeration/PatchDataEnumeration.h, строка 16 · prototype

```
IPatchDataEnumeration * BuildPatchServices::FPatchDataEnumerationFactory::Create(FPatchDataEnumerationConfiguration Configuration)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498740)

<a id="sym-1498743"></a>

## BuildPatchServices::FBuildDataVerifier::FBuildDataVerifier

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildDataVerifier.h, строка 24 · function

```
BuildPatchServices::FBuildDataVerifier::FBuildDataVerifier(IFileSystem * InFileSystem,IChunkDataSerialization * InChunkDataSerialization,const FString & InBuildLocation,const FString & InOtherBuildLocation,const FString & InCloudDir,const FBuildPatchAppManifest & InManifest,const FBuildPatchAppManifest & InOtherManifest)
```

AST · строки 24–35

```
25 Инициализирует — : FileSystem(InFileSystem) , ChunkDataSerialization(InChunkDataSerialization) , BuildLocation(InBuildLocation) , OtherBuildLocation(InOtherBuildLocation) , CloudDir(InCloudDir) , Manifest(InManifest) , OtherManifest(InOtherManifest) , BuildFiles(ListHelpers::GetFileList(Manifest)) , OtherBuildFiles(ListHelpers::GetFileList(OtherManifest))
34 Пустое тело функции.
```

<a id="sym-1498744"></a>

## BuildPatchServices::FBuildDataVerifier::LoadFile

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildDataVerifier.h, строка 37 · function

```
FArchive * BuildPatchServices::FBuildDataVerifier::LoadFile(const FString & BuildFile,bool bUseOther)
```

AST · строки 37–47

```
39 Объявляет — const FString FullFilename = bUseOther ? OtherBuildLocation / BuildFile : BuildLocation / BuildFile;
40 Объявляет — TUniquePtr<FArchive>& LoadedFile = LoadedFiles.FindOrAdd(FullFilename);
41 Если (LoadedFile.IsValid() == false)
43   Записывает в LoadedFile значение FileSystem->CreateFileReader(*FullFilename)
45 Вызывает check(LoadedFile.IsValid())
46 Возвращает LoadedFile.Get()
```

<a id="sym-1498745"></a>

## BuildPatchServices::FBuildDataVerifier::GetChunkData

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildDataVerifier.h, строка 49 · function

```
void BuildPatchServices::FBuildDataVerifier::GetChunkData(const FChunkPart & ChunkPart,TArray<uint8> & OutData,FParallelChunkWriterSummaries * ChunkWriterSummaries=nullptr)
```

AST · строки 49–76

```
51 Если (ChunkPart.IsPadding())
53   Вызывает OutData.AddUninitialized(ChunkPart.Size)
54   Объявляет — uint8* DataStart = OutData.GetData() + (OutData.Num() - ChunkPart.Size);
55   Вызывает FMemory::Memset(DataStart, ChunkPart.GetPaddingByte(), ChunkPart.Size)
56   Завершает вызов без значения
58 Если (LoadedChunks.Contains(ChunkPart.Guid) == false)
60   Объявляет — EChunkLoadResult ChunkLoadResult;
61   Объявляет — FString DataFilename;
62   Если (ChunkWriterSummaries && ChunkWriterSummaries->ChunkOutputHashes.Contains(ChunkPart.Guid))
64     Записывает в DataFilename значение FBuildPatchUtils::GetChunkNewFilename(ChunkWriterSummaries->FeatureLevel, CloudDir, ChunkPart.Guid, ChunkWriterSummaries->ChunkOutputHashes[ChunkPart.Guid])
66   Иначе
68     Объявляет — const FBuildPatchAppManifest* ManifestRequired = Manifest.GetChunkInfo(ChunkPart.Guid) == nullptr ? &OtherManifest : &Manifest;
69     Записывает в DataFilename значение FBuildPatchUtils::GetDataFilename(*ManifestRequired, CloudDir, ChunkPart.Guid)
71   Вызывает LoadedChunks.Emplace(ChunkPart.Guid, ChunkDataSerialization->LoadFromFile(DataFilename, ChunkLoadResult))
72   Вызывает check(ChunkLoadResult == EChunkLoadResult::Success)
74 Объявляет — FScopeLockedChunkData ChunkDataAccess(LoadedChunks[ChunkPart.Guid].Get());
75 Вызывает OutData.Append(ChunkDataAccess.GetData() + ChunkPart.Offset, ChunkPart.Size)
```

<a id="sym-1498746"></a>

## BuildPatchServices::FBuildDataVerifier::GetFileData

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildDataVerifier.h, строка 78 · function

```
void BuildPatchServices::FBuildDataVerifier::GetFileData(const FString & BuildFilename,const FBlockRange & BlockRange,TArray<uint8> & OutData,bool bUseOther=false)
```

AST · строки 78–86

```
80 Вызывает TestBuffer.SetNumUninitialized(BlockRange.GetSize(), EAllowShrinking::No)
81 Объявляет — FArchive* BuildFile = LoadFile(BuildFilename, bUseOther);
82 Вызывает BuildFile->Seek(BlockRange.GetFirst())
83 Вызывает BuildFile->Serialize(TestBuffer.GetData(), BlockRange.GetSize())
84 Вызывает check(BuildFile->IsError() == false)
85 Вызывает OutData.Append(TestBuffer.GetData(), BlockRange.GetSize())
```

<a id="sym-1498747"></a>

## BuildPatchServices::FBuildDataVerifier::GetBuildData

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildDataVerifier.h, строка 88 · function

```
void BuildPatchServices::FBuildDataVerifier::GetBuildData(const FBlockRange & BlockRange,TArray<uint8> & OutData,bool bUseOther=false)
```

AST · строки 88–121

```
90 Объявляет — uint64 BuildFileFirst = 0;
91 Объявляет — uint64 ChunkPartFirst = 0;
92 Перебор — for (const FString& BuildFilename : (bUseOther ? OtherBuildFiles : BuildFiles))
94   Объявляет — const FFileManifest* FileManifest = (bUseOther ? OtherManifest : Manifest).GetFileManifest(BuildFilename);
95   Вызывает check(FileManifest != nullptr)
96   Объявляет — const FBlockRange FileRange = FBlockRange::FromFirstAndSize(BuildFileFirst, FileManifest->FileSize);
97   Если (FileRange.Overlaps(BlockRange))
99     Записывает в ChunkPartFirst значение FileRange.GetFirst()
100     Перебор — for (const FChunkPart& ChunkPart : FileManifest->ChunkParts)
102       Объявляет — const FBlockRange ChunkPartRange = FBlockRange::FromFirstAndSize(ChunkPartFirst, ChunkPart.Size);
103       Если (ChunkPartRange.Overlaps(BlockRange))
105         Объявляет — const FBlockRange BuildBytesRange = FBlockRange::FromIntersection(BlockRange, ChunkPartRange);
106         Объявляет — const int64 FileSeek = BuildBytesRange.GetFirst() - FileRange.GetFirst();
107         Объявляет — const int64 DataIndex = BuildBytesRange.GetFirst() - BlockRange.GetFirst();
108         Вызывает TestBuffer.SetNumUninitialized(BuildBytesRange.GetSize(), EAllowShrinking::No)
109         Объявляет — FArchive* BuildFile = LoadFile(BuildFilename, bUseOther);
110         Вызывает BuildFile->Seek(FileSeek)
111         Вызывает BuildFile->Serialize(TestBuffer.GetData(), BuildBytesRange.GetSize())
112         Вызывает check(BuildFile->IsError() == false)
113         Вызывает OutData.Append(TestBuffer.GetData(), BuildBytesRange.GetSize())
115       Обновляет ChunkPartFirst операцией += с ChunkPartRange.GetSize()
117     Вызывает check(ChunkPartFirst == (BuildFileFirst + FileRange.GetSize()))
119   Обновляет BuildFileFirst операцией += с FileRange.GetSize()
```

<a id="sym-1498748"></a>

## BuildPatchServices::FBuildDataVerifier::GetBuildData

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildDataVerifier.h, строка 123 · function

```
void BuildPatchServices::FBuildDataVerifier::GetBuildData(const FBlockStructure & BlockStructure,TArray<uint8> & OutData,bool bUseOther=false)
```

AST · строки 123–134

```
125 Объявляет — uint64 ExpectedSize = OutData.Num();
126 Объявляет — const FBlockEntry* BlockEntry = BlockStructure.GetHead();
127 Цикл с условием — while (BlockEntry)
129   Вызывает GetBuildData(BlockEntry->AsRange(), OutData, bUseOther)
130   Обновляет ExpectedSize операцией += с BlockEntry->GetSize()
131   Записывает в BlockEntry значение BlockEntry->GetNext()
133 Вызывает check(OutData.Num() == ExpectedSize)
```

<a id="sym-1498749"></a>

## BuildPatchServices::FBuildDataVerifier::CheckDataAndAssert

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildDataVerifier.h, строка 136 · function

```
void BuildPatchServices::FBuildDataVerifier::CheckDataAndAssert(const FBlockStructure & BlockStructure,const uint8 * Data)
```

AST · строки 136–145

```
138 Если (BuildLocation.IsEmpty())
140   Завершает вызов без значения
142 Объявляет — TArray<uint8> BuildData;
143 Вызывает GetBuildData(BlockStructure, BuildData)
144 Вызывает check(FMemory::Memcmp(BuildData.GetData(), Data, BuildData.Num()) == 0)
```

<a id="sym-1498750"></a>

## BuildPatchServices::FBuildDataVerifier::CheckDataAndAssert

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildDataVerifier.h, строка 147 · function

```
void BuildPatchServices::FBuildDataVerifier::CheckDataAndAssert(const FBlockStructure & BlockStructure,const FSHAHash & SHAHash)
```

AST · строки 147–156

```
149 Если (BuildLocation.IsEmpty())
151   Завершает вызов без значения
153 Объявляет — TArray<uint8> BuildData;
154 Вызывает GetBuildData(BlockStructure, BuildData)
155 Вызывает check(SHAHash == DeltaOptimiseHelpers::GetShaForDataSet(BuildData))
```

<a id="sym-1498751"></a>

## BuildPatchServices::FBuildDataVerifier::CheckDataAndAssert

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildDataVerifier.h, строка 158 · function

```
void BuildPatchServices::FBuildDataVerifier::CheckDataAndAssert(const IDeltaChunkEnumeration * DeltaChunkEnumeration,const FChunkBuildReference & ChunkBuildReference)
```

AST · строки 158–177

```
160 Если (BuildLocation.IsEmpty())
162   Завершает вызов без значения
165 Объявляет — const FChunkPart& FirstChunkPart = ChunkBuildReference.Get<0>()[0];
166 Объявляет — const FFilenameId& FilenameId = ChunkBuildReference.Get<1>();
167 Объявляет — const uint64& FileOffset = ChunkBuildReference.Get<3>();
168 Объявляет — const FString& Filename = DeltaChunkEnumeration->GetFilename(FilenameId);
170 Объявляет — TArray<uint8> ChunkData;
171 Вызывает GetChunkData(FirstChunkPart, ChunkData)
173 Объявляет — TArray<uint8> FileData;
174 Вызывает GetFileData(Filename, FBlockRange::FromFirstAndSize(FileOffset, FirstChunkPart.Size), FileData)
176 Вызывает check(FMemory::Memcmp(ChunkData.GetData(), FileData.GetData(), ChunkData.Num()) == 0)
```

<a id="sym-1498752"></a>

## BuildPatchServices::FBuildDataVerifier::CheckDataAndAssert

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildDataVerifier.h, строка 179 · function

```
void BuildPatchServices::FBuildDataVerifier::CheckDataAndAssert(const FBlockStructure & BlockStructure,const FBlockStructure & OtherBlockStructure)
```

AST · строки 179–191

```
181 Если (BuildLocation.IsEmpty())
183   Завершает вызов без значения
185 Объявляет — TArray<uint8> BuildData;
186 Объявляет — TArray<uint8> OtherBuildData;
187 Вызывает GetBuildData(BlockStructure, BuildData, false)
188 Вызывает GetBuildData(OtherBlockStructure, OtherBuildData, true)
189 Вызывает check(BuildData.Num() == OtherBuildData.Num())
190 Вызывает check(FMemory::Memcmp(BuildData.GetData(), OtherBuildData.GetData(), BuildData.Num()) == 0)
```

<a id="sym-1498753"></a>

## BuildPatchServices::FBuildDataVerifier::CheckDataAndAssert

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildDataVerifier.h, строка 193 · function

```
void BuildPatchServices::FBuildDataVerifier::CheckDataAndAssert(const FFileManifestList & FileManifestList,FParallelChunkWriterSummaries * ChunkWriterSummaries=nullptr)
```

AST · строки 193–219

```
195 Если (BuildLocation.IsEmpty())
197   Завершает вызов без значения
199 Объявляет — TArray<uint8> BuildBuffer;
200 Объявляет — TArray<uint8> ChunkBuffer;
201 Объявляет — uint64 ChunkPartStart = 0;
202 Перебор — for (const FFileManifest& FileManifest : FileManifestList.FileList)
204   Перебор — for (const FChunkPart& ChunkPart : FileManifest.ChunkParts)
206     Вызывает check(ChunkWriterSummaries == nullptr || ChunkPart.Guid.IsValid())
207     Если (ChunkPart.Guid.IsValid())
209       Вызывает BuildBuffer.SetNumUninitialized(0, EAllowShrinking::No)
210       Вызывает ChunkBuffer.SetNumUninitialized(0, EAllowShrinking::No)
211       Объявляет — FBlockRange ChunkPartRange = FBlockRange::FromFirstAndSize(ChunkPartStart, ChunkPart.Size);
212       Вызывает GetBuildData(ChunkPartRange, BuildBuffer)
213       Вызывает GetChunkData(ChunkPart, ChunkBuffer, ChunkWriterSummaries)
214       Вызывает check(FMemory::Memcmp(BuildBuffer.GetData(), ChunkBuffer.GetData(), ChunkPart.Size) == 0)
216     Обновляет ChunkPartStart операцией += с ChunkPart.Size
```

<a id="sym-1498754"></a>

## BuildPatchServices::FBuildDataVerifier::CheckDataAndAssert

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildDataVerifier.h, строка 221 · function

```
void BuildPatchServices::FBuildDataVerifier::CheckDataAndAssert(const FBlockStructure & BlockStructure,const FChunkPart & ChunkPart,bool bUseOther=false)
```

AST · строки 221–240

```
223 Если (BuildLocation.IsEmpty())
225   Завершает вызов без значения
227 Объявляет — TArray<uint8> BuildData;
228 Объявляет — TArray<uint8> ChunkData;
229 Вызывает GetBuildData(BlockStructure, BuildData, bUseOther)
230 Если (ChunkPart.Guid.IsValid())
232   Вызывает GetChunkData(ChunkPart, ChunkData)
233   Вызывает check(BuildData.Num() == ChunkData.Num())
234   Вызывает check(FMemory::Memcmp(BuildData.GetData(), ChunkData.GetData(), BuildData.Num()) == 0)
236 Иначе
238   Вызывает check(BuildData.Num() == ChunkPart.Size)
```

<a id="sym-1498755"></a>

## BuildPatchServices::FBuildDataVerifier::CheckDataAndAssert

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildDataVerifier.h, строка 242 · function

```
void BuildPatchServices::FBuildDataVerifier::CheckDataAndAssert(FChunkSearcher::FChunkDList & ChunkDList,bool bUseOther=false)
```

AST · строки 242–268

```
244 Если (BuildLocation.IsEmpty())
246   Завершает вызов без значения
248 Объявляет — TArray<uint8> BuildData;
249 Объявляет — TArray<uint8> ChunkData;
250 Объявляет — FChunkSearcher::FChunkDListNode* ChunkNode = ChunkDList.GetHead();
251 Цикл с условием — while (ChunkNode)
253   Вызывает BuildData.SetNumUninitialized(0, EAllowShrinking::No)
254   Вызывает ChunkData.SetNumUninitialized(0, EAllowShrinking::No)
255   Вызывает GetBuildData(ChunkNode->GetValue().BuildRange, BuildData, bUseOther)
256   Если (ChunkNode->GetValue().ChunkPart.Guid.IsValid())
258     Вызывает GetChunkData(ChunkNode->GetValue().ChunkPart, ChunkData)
259     Вызывает check(BuildData.Num() == ChunkData.Num())
260     Вызывает check(FMemory::Memcmp(BuildData.GetData(), ChunkData.GetData(), BuildData.Num()) == 0)
262   Иначе
264     Вызывает check(BuildData.Num() == ChunkNode->GetValue().ChunkPart.Size)
266   Записывает в ChunkNode значение ChunkNode->GetNextNode()
```

<a id="sym-1498756"></a>

## BuildPatchServices::FBuildDataVerifier::CheckDataAndAssert

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildDataVerifier.h, строка 270 · function

```
void BuildPatchServices::FBuildDataVerifier::CheckDataAndAssert(const FScannerFilesList & ChunkDList,const IDeltaChunkEnumeration * DeltaChunkEnumeration,const TArray<uint8> & ScannerData,bool bUseOther=false)
```

AST · строки 270–293

```
272 Если (BuildLocation.IsEmpty())
274   Завершает вызов без значения
276 Объявляет — const FScannerFilesListNode* Node = ChunkDList.GetHead();
277 Цикл с условием — while (Node)
279   Объявляет — const FScannerFileElement& Element = Node->GetValue();
281   Объявляет — const FBlockRange& ScanDataRange = Element.Get<0>();
282   Объявляет — const FFilenameId& FilenameId = Element.Get<1>();
283   Объявляет — const uint64& FileOffset = Element.Get<3>();
284   Объявляет — const FString& Filename = DeltaChunkEnumeration->GetFilename(FilenameId);
286   Объявляет — TArray<uint8> FileData;
287   Вызывает GetFileData(Filename, FBlockRange::FromFirstAndSize(FileOffset, ScanDataRange.GetSize()), FileData)
289   Вызывает check(FMemory::Memcmp(ScannerData.GetData() + ScanDataRange.GetFirst(), FileData.GetData(), ScanDataRange.GetSize()) == 0)
291   Записывает в Node значение Node->GetNextNode()
```

<a id="sym-1498757"></a>

## BuildPatchServices::FBuildDataVerifier::FindDifferences

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildDataVerifier.h, строка 295 · function

```
void BuildPatchServices::FBuildDataVerifier::FindDifferences(const FFileManifestList & FileManifestList,FChunkSearcher::FFileDListNode * FileHead)
```

AST · строки 295–320

```
297 Объявляет — FChunkSearcher::FFileDListNode* FileNode = FileHead;
298 Объявляет — uint64 BuildFileFirst = 0;
299 Объявляет — uint64 ChunkPartFirst = 0;
300 Перебор — for (const FFileManifest& FileManifest : FileManifestList.FileList)
302   Объявляет — const FBlockRange FileRange = FBlockRange::FromFirstAndSize(BuildFileFirst, FileManifest.FileSize);
303   Вызывает check(FileNode->GetValue().Manifest->Filename == FileManifest.Filename)
304   Вызывает check(FileNode->GetValue().BuildRange == FileRange)
305   Вызывает check(FileManifest.ChunkParts.Num() == FileNode->GetValue().ChunkParts.Num())
306   Объявляет — FChunkSearcher::FChunkDListNode* ChunkNode = FileNode->GetValue().ChunkParts.GetHead();
307   Перебор — for (const FChunkPart& ChunkPart : FileManifest.ChunkParts)
309     Объявляет — const FBlockRange ChunkPartRange = FBlockRange::FromFirstAndSize(ChunkPartFirst, ChunkPart.Size);
310     Вызывает check(ChunkPart.Guid == ChunkNode->GetValue().ChunkPart.Guid)
311     Вызывает check(ChunkPart.Offset == ChunkNode->GetValue().ChunkPart.Offset)
312     Вызывает check(ChunkPart.Size == ChunkNode->GetValue().ChunkPart.Size)
313     Вызывает check(ChunkPartRange == ChunkNode->GetValue().BuildRange)
314     Обновляет ChunkPartFirst операцией += с ChunkPart.Size
315     Записывает в ChunkNode значение ChunkNode->GetNextNode()
317   Обновляет BuildFileFirst операцией += с FileRange.GetSize()
318   Записывает в FileNode значение FileNode->GetNextNode()
```

<a id="sym-1498758"></a>

## BuildPatchServices::FBuildDataVerifier::FindDifferences

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildDataVerifier.h, строка 322 · function

```
void BuildPatchServices::FBuildDataVerifier::FindDifferences(const FFileManifestList & FileManifestListA,const FFileManifestList & FileManifestListB)
```

AST · строки 322–354

```
324 Объявляет — uint64 BuildFileFirst = 0;
325 Объявляет — uint64 ChunkPartFirst = 0;
326 Вызывает check(FileManifestListA.FileList.Num() == FileManifestListB.FileList.Num())
327 Цикл — for (int32 FileManifestIdx = 0; FileManifestIdx < FileManifestListA.FileList.Num(); ++FileManifestIdx)
329   Объявляет — const FFileManifest& FileManifestA = FileManifestListA.FileList[FileManifestIdx];
330   Объявляет — const FFileManifest& FileManifestB = FileManifestListB.FileList[FileManifestIdx];
331   Объявляет — const FBlockRange FileRangeA = FBlockRange::FromFirstAndSize(BuildFileFirst, FileManifestA.FileSize);
332   Объявляет — const FBlockRange FileRangeB = FBlockRange::FromFirstAndSize(BuildFileFirst, FileManifestB.FileSize);
334   Вызывает check(FileManifestA.Filename == FileManifestB.Filename)
335   Вызывает check(FileRangeA == FileRangeB)
336   Вызывает check(FileManifestA.ChunkParts.Num() == FileManifestB.ChunkParts.Num())
338   Цикл — for (int32 ChunkPartIdx = 0; ChunkPartIdx < FileManifestA.ChunkParts.Num(); ++ChunkPartIdx)
340     Объявляет — const FChunkPart& ChunkPartA = FileManifestA.ChunkParts[ChunkPartIdx];
341     Объявляет — const FChunkPart& ChunkPartB = FileManifestB.ChunkParts[ChunkPartIdx];
342     Объявляет — const FBlockRange ChunkPartRangeA = FBlockRange::FromFirstAndSize(ChunkPartFirst, ChunkPartA.Size);
343     Объявляет — const FBlockRange ChunkPartRangeB = FBlockRange::FromFirstAndSize(ChunkPartFirst, ChunkPartB.Size);
345     Вызывает check(ChunkPartA.Guid == ChunkPartB.Guid)
346     Вызывает check(ChunkPartA.Offset == ChunkPartB.Offset)
347     Вызывает check(ChunkPartA.Size == ChunkPartB.Size)
348     Вызывает check(ChunkPartRangeA == ChunkPartRangeB)
350     Обновляет ChunkPartFirst операцией += с ChunkPartRangeA.GetSize()
352   Обновляет BuildFileFirst операцией += с FileRangeA.GetSize()
```

<a id="sym-1498759"></a>

## BuildPatchServices::IBuildStreamer::~IBuildStreamer

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildStreamer.h, строка 20 · prototype

```
BuildPatchServices::IBuildStreamer::~IBuildStreamer()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1498760"></a>

## BuildPatchServices::IBuildStreamer::DequeueData

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildStreamer.h, строка 29 · prototype

```
uint32 BuildPatchServices::IBuildStreamer::DequeueData(uint8 * Buffer,uint32 ReqSize,bool WaitForData=true)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498761"></a>

## BuildPatchServices::IBuildStreamer::IsEndOfData

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildStreamer.h, строка 35 · prototype

```
bool BuildPatchServices::IBuildStreamer::IsEndOfData() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498762"></a>

## BuildPatchServices::IDirectoryBuildStreamer::GetBuildSize

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildStreamer.h, строка 47 · prototype

```
uint64 BuildPatchServices::IDirectoryBuildStreamer::GetBuildSize() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498763"></a>

## BuildPatchServices::IDirectoryBuildStreamer::GetAllFiles

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildStreamer.h, строка 54 · prototype

```
TArray<FFileSpan> BuildPatchServices::IDirectoryBuildStreamer::GetAllFiles() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498764"></a>

## BuildPatchServices::IDirectoryBuildStreamer::HasAborted

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildStreamer.h, строка 60 · prototype

```
bool BuildPatchServices::IDirectoryBuildStreamer::HasAborted() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498765"></a>

## BuildPatchServices::IManifestBuildStreamer::GetBlockStructure

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildStreamer.h, строка 76 · prototype

```
const FBlockStructure & BuildPatchServices::IManifestBuildStreamer::GetBlockStructure() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498766"></a>

## BuildPatchServices::FBuildStreamerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildStreamer.h, строка 126 · prototype

```
IDirectoryBuildStreamer * BuildPatchServices::FBuildStreamerFactory::Create(FDirectoryBuildStreamerConfig Config,FDirectoryBuildStreamerDependencies Dependencies)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499252)

Комментарий исходника

```
Factory for constructing a build streamer based on a directory of files.
@param Config        The configuration struct.
@param Dependencies  The dependencies struct.
@return the constructed build streamer.
```

<a id="sym-1498767"></a>

## BuildPatchServices::FBuildStreamerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/BuildStreamer.h, строка 134 · prototype

```
IManifestBuildStreamer * BuildPatchServices::FBuildStreamerFactory::Create(FManifestBuildStreamerConfig Config,FManifestBuildStreamerDependencies Dependencies)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499292)

Комментарий исходника

```
Factory for constructing a build streamer based on an existing manifest and block ranges.
@param Config        The configuration struct.
@param Dependencies  The dependencies struct.
@return the constructed build streamer.
```

<a id="sym-1498768"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChunkDatabaseWriter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1498769"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogChunkDatabaseWriter)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1498770"></a>

## BuildPatchServices::CountTotalChunks

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 27 · function

```
uint64 BuildPatchServices::CountTotalChunks(const FChunkDbWriterConfig & Configuration)
```

AST · строки 27–35

```
29 Объявляет — uint64 NumDataMessages = 0;
30 Перебор — for (const FChunkDatabaseFile& ChunkDatabaseFile : Configuration.ChunkDatabaseList)
32   Обновляет NumDataMessages операцией += с ChunkDatabaseFile.DataList.Num()
34 Возвращает NumDataMessages
```

<a id="sym-1498771"></a>

## BuildPatchServices::FDataMessage::FDataMessage

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 43 · function

```
BuildPatchServices::FDataMessage::FDataMessage(FString InFilename,int64 MessageId)
```

AST · строки 43–51

```
44 Инициализирует — : Filename(InFilename) , DataInfo(MessageId)
47 Если (Filename.IsEmpty() || MessageId >= 0)
49   Вызывает UE_LOGF(LogChunkDatabaseWriter, Error, "Created action message with no filename or position as ID, WILL RESULT IN ERROR.")
```

<a id="sym-1498772"></a>

## BuildPatchServices::FDataMessage::FDataMessage

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 53 · function

```
BuildPatchServices::FDataMessage::FDataMessage(int64 InPos)
```

AST · строки 53–62

```
54 Инициализирует — : Filename() , DataInfo(InPos)
57 Если (InPos < 0)
59   Вызывает UE_LOGF(LogChunkDatabaseWriter, Error, "Created data message with message ID, WILL RESULT IN ERROR.")
61 Вызывает Memory.Reset(DataMessageBufferSize)
```

<a id="sym-1498773"></a>

## BuildPatchServices::FDataMessage::FDataMessage

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 70 · function

```
BuildPatchServices::FDataMessage::FDataMessage()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1498774"></a>

## BuildPatchServices::FChunkDatabaseWriter::FChunkDatabaseWriter

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 77 · prototype

```
BuildPatchServices::FChunkDatabaseWriter::FChunkDatabaseWriter(FChunkDbWriterConfig Configuration,IChunkSource & ChunkSource,IFileSystem & FileSystem,IInstallerError & InstallerError,IChunkReferenceTracker & ChunkReferenceTracker,IChunkDataSerialization & ChunkDataSerialization,IFileConstructorStat & FileConstructorStat,TFunction<void (float)> OnProgress,TFunction<void (bool)> OnComplete)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498783)

<a id="sym-1498775"></a>

## BuildPatchServices::FChunkDatabaseWriter::~FChunkDatabaseWriter

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 79 · prototype

```
BuildPatchServices::FChunkDatabaseWriter::~FChunkDatabaseWriter()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498786)

<a id="sym-1498776"></a>

## BuildPatchServices::FChunkDatabaseWriter::SetPaused

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 82 · function

```
void BuildPatchServices::FChunkDatabaseWriter::SetPaused(bool bInIsPaused)
```

Выполняет присваивание bIsPaused из bInIsPaused. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в bIsPaused значение bInIsPaused
```

<a id="sym-1498777"></a>

## BuildPatchServices::FChunkDatabaseWriter::Abort

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 87 · function

```
void BuildPatchServices::FChunkDatabaseWriter::Abort()
```

Выполняет присваивание bShouldCancel из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–90

```
89 Записывает в bShouldCancel значение true
```

<a id="sym-1498778"></a>

## BuildPatchServices::FChunkDatabaseWriter::Reset

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 92 · function

```
void BuildPatchServices::FChunkDatabaseWriter::Reset()
```

Выполняет присваивание bShouldCancel из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в bShouldCancel значение false
```

<a id="sym-1498779"></a>

## BuildPatchServices::FChunkDatabaseWriter::ProcessingWorkerThread

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 99 · prototype

```
void BuildPatchServices::FChunkDatabaseWriter::ProcessingWorkerThread()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498787)

<a id="sym-1498780"></a>

## BuildPatchServices::FChunkDatabaseWriter::OutputWorkerThread

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 100 · prototype

```
void BuildPatchServices::FChunkDatabaseWriter::OutputWorkerThread()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498790)

<a id="sym-1498781"></a>

## BuildPatchServices::FChunkDatabaseWriter::HandleProgress

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 101 · prototype

```
void BuildPatchServices::FChunkDatabaseWriter::HandleProgress(float Progress)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498791)

<a id="sym-1498782"></a>

## BuildPatchServices::FChunkDatabaseWriter::HandleComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 102 · prototype

```
void BuildPatchServices::FChunkDatabaseWriter::HandleComplete(bool bSuccess)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498792)

<a id="sym-1498783"></a>

## BuildPatchServices::FChunkDatabaseWriter::FChunkDatabaseWriter

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 125 · function

```
BuildPatchServices::FChunkDatabaseWriter::FChunkDatabaseWriter(FChunkDbWriterConfig InConfiguration,IChunkSource & InChunkSource,IFileSystem & InFileSystem,IInstallerError & InInstallerError,IChunkReferenceTracker & InChunkReferenceTracker,IChunkDataSerialization & InChunkDataSerialization,IFileConstructorStat & InFileConstructorStat,TFunction<void (float)> InOnProgress,TFunction<void (bool)> InOnComplete)
```

AST · строки 125–148

```
126 Инициализирует — : Configuration(InConfiguration) , TotalNumChunks(CountTotalChunks(Configuration)) , ChunkSource(InChunkSource) , FileSystem(InFileSystem) , InstallerError(InInstallerError) , ChunkReferenceTracker(InChunkReferenceTracker) , ChunkDataSerialization(InChunkDataSerialization) , FileConstructorStat(InFileConstructorStat) , OnProgressFn(MoveTemp(InOnProgress)) , OnCompleteFn(MoveTemp(InOnComplete)) , bShouldCancel(false) , bProcessingComplete(false)
139 Записывает в ThreadTrigger значение FPlatformProcess::GetSynchEventFromPool(true)
140 Записывает в ProcessingWorkerFuture значение Async(EAsyncExecution::Thread, [this]() { ProcessingWorkerThread(); })
144 Записывает в OutputWorkerFuture значение Async(EAsyncExecution::Thread, [this]() { OutputWorkerThread(); })
```

<a id="sym-1498784"></a>

## BuildPatchServices::FChunkDatabaseWriter::FChunkDatabaseWriter::__anon407fc5800102

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 141 · function

```
BuildPatchServices::FChunkDatabaseWriter::FChunkDatabaseWriter::__anon407fc5800102()
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — [this]
142 Вызывает ProcessingWorkerThread()
```

<a id="sym-1498785"></a>

## BuildPatchServices::FChunkDatabaseWriter::FChunkDatabaseWriter::__anon407fc5800202

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 145 · function

```
BuildPatchServices::FChunkDatabaseWriter::FChunkDatabaseWriter::__anon407fc5800202()
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [this]
146 Вызывает OutputWorkerThread()
```

<a id="sym-1498786"></a>

## BuildPatchServices::FChunkDatabaseWriter::~FChunkDatabaseWriter

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 150 · function

```
BuildPatchServices::FChunkDatabaseWriter::~FChunkDatabaseWriter()
```

AST · строки 150–156

```
152 Записывает в bShouldCancel значение true
153 Вызывает ProcessingWorkerFuture.Wait()
154 Вызывает OutputWorkerFuture.Wait()
155 Вызывает FPlatformProcess::ReturnSynchEventToPool(ThreadTrigger)
```

<a id="sym-1498787"></a>

## BuildPatchServices::FChunkDatabaseWriter::ProcessingWorkerThread

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 158 · function

```
void BuildPatchServices::FChunkDatabaseWriter::ProcessingWorkerThread()
```

AST · строки 158–301

```
160 Объявляет — bool bSuccess = true;
163 Цикл — for (int32 ChunkDatabaseIdx = 0; ChunkDatabaseIdx < Configuration.ChunkDatabaseList.Num() && bSuccess && !bShouldCancel && !InstallerError.HasError(); ++ChunkDatabaseIdx)
165   Объявляет — const FChunkDatabaseFile& ChunkDatabaseFile = Configuration.ChunkDatabaseList[ChunkDatabaseIdx];
166   Вызывает UE_LOGF(LogChunkDatabaseWriter, Log, "Start processing chunk database %ls", *ChunkDatabaseFile.DatabaseFilename)
169   Объявляет — const FString CreateFilename = ChunkDatabaseFile.DatabaseFilename + (Configuration.bUseTempFile ? TEXT("tmp") : TEXT(""));
170   Вызывает DataPipe.Enqueue(MakeShareable(new FDataMessage(CreateFilename, FDataMessage::CreateFileId)))
171   Вызывает MessageCount.Increment()
172   Вызывает ThreadTrigger->Trigger()
175   Объявляет — FChunkDatabaseHeader ChunkDbHeader;
176   Вызывает Algo::Transform(ChunkDatabaseFile.DataList, ChunkDbHeader.Contents, [](const FGuid& DataId) { return FChunkLocation{DataId, 0, 0}; })
182   Объявляет — TUniquePtr<FDataMessage> DataMessage;
183   Объявляет — TUniquePtr<FMemoryWriter> MemoryWriter;
184   Объявляет — uint64 LastHeaderWrite = 0;
185   Объявляет — int64 FileDataPos = 0;
186   Объявляет — auto SendHeaderMessage = [&]() { DataMessage.Reset(new FDataMessage(0)); MemoryWriter.Reset(new FMemoryWriter(DataMessage->Memory)); ChunkDbHeader.DataSize = FileDataPos - ChunkDbHeader.HeaderSize; *MemoryWriter << ChunkDbHeader; int64 NumBytesSent = DataMessage->Memory.Num(); DataPipe.Enqueue(MakeShareable(DataMessage.Release())); MessageCount.Increment(); ThreadTrigger->Trigger(); LastHeaderWrite = FStatsCollector::GetCycles(); return NumBytesSent; };
199   Записывает в FileDataPos значение SendHeaderMessage()
202   Цикл — for (int32 ChunkDataIdx = 0; ChunkDataIdx < ChunkDatabaseFile.DataList.Num() && bSuccess && !bShouldCancel && !InstallerError.HasError(); ChunkDataIdx++)
204     Объявляет — const FGuid& ChunkDataId = ChunkDatabaseFile.DataList[ChunkDataIdx];
205     Объявляет — IChunkDataAccess* ChunkDataAccess = ChunkSource.Get(ChunkDataId);
206     Записывает в bSuccess значение ChunkDataAccess != nullptr
207     Если (bSuccess)
210       Вызывает DataMessage.Reset(new FDataMessage(FileDataPos))
211       Вызывает MemoryWriter.Reset(new FMemoryWriter(DataMessage->Memory))
214       Объявляет — EChunkSaveResult SaveResult;
215       Если (Configuration.bReserialise)
217         Записывает в SaveResult значение ChunkDataSerialization.SaveToArchive(*MemoryWriter, ChunkDataAccess)
219       Иначе
221         Объявляет — FScopeLockedChunkData LockedChunkData(ChunkDataAccess);
222         Операция — *MemoryWriter << *LockedChunkData.GetHeader()
223         Вызывает MemoryWriter->Serialize(LockedChunkData.GetData(), LockedChunkData.GetHeader()->DataSizeCompressed)
224         Записывает в SaveResult значение MemoryWriter->IsError() ? EChunkSaveResult::SerializationError : EChunkSaveResult::Success
226       Записывает в bSuccess значение SaveResult == EChunkSaveResult::Success
227       Если (!bSuccess)
229         Объявляет — const TCHAR* ErrorCode = SaveResult == EChunkSaveResult::FileCreateFail ? ConstructionErrorCodes::FileCreateFail : SaveResult == EChunkSaveResult::SerializationError ? ConstructionErrorCodes::SerializationError : ConstructionErrorCodes::UnknownFail;
232         Вызывает InstallerError.SetError(EBuildPatchInstallError::FileConstructionFail, ErrorCode)
236       Объявляет — FChunkLocation& Location = ChunkDbHeader.Contents[ChunkDataIdx];
237       Записывает в Location.ByteStart значение FileDataPos
238       Записывает в Location.ByteSize значение DataMessage->Memory.Num()
241       Обновляет FileDataPos операцией += с Location.ByteSize
244       Цикл с условием — while (MessageCount.GetValue() > Configuration.BufferEnqueueMax && !bShouldCancel)
246         Вызывает FPlatformProcess::Sleep(0.1f)
250       Вызывает DataPipe.Enqueue(MakeShareable(DataMessage.Release()))
251       Вызывает MessageCount.Increment()
252       Вызывает ThreadTrigger->Trigger()
255       Записывает в bSuccess значение ChunkReferenceTracker.PopReference(ChunkDataId)
256       Если (!bSuccess)
258         Вызывает InstallerError.SetError(EBuildPatchInstallError::InitializationError, InitializationErrorCodes::ChunkReferenceTracking)
260       Иначе
260         Если (Configuration.HeaderUpdateFrequency > 0.0f)
263           Объявляет — uint64 CurrentCycles = FStatsCollector::GetCycles();
264           Если (Configuration.HeaderUpdateFrequency <= FStatsCollector::CyclesToSeconds(CurrentCycles - LastHeaderWrite))
266             Вызывает SendHeaderMessage()
270     Если (!bSuccess)
272       Вызывает UE_LOGF(LogChunkDatabaseWriter, Error, "    Failed chunk %ls", *ChunkDataId.ToString())
274       Вызывает InstallerError.SetError(EBuildPatchInstallError::FileConstructionFail, ConstructionErrorCodes::UnknownFail)
277     Цикл с условием — while (bIsPaused && !bShouldCancel)
279       Вызывает FPlatformProcess::Sleep(0.5f)
282   Если (bSuccess)
285     Вызывает SendHeaderMessage()
289   Если (Configuration.bUseTempFile)
291     Вызывает DataPipe.Enqueue(MakeShareable(new FDataMessage(ChunkDatabaseFile.DatabaseFilename, FDataMessage::RenameFileId)))
292     Вызывает MessageCount.Increment()
293     Вызывает ThreadTrigger->Trigger()
298 Записывает в bProcessingComplete значение true
299 Вызывает ThreadTrigger->Trigger()
300 Вызывает UE_LOGF(LogChunkDatabaseWriter, Log, "Processer complete! bSuccess:%d", bSuccess)
```

<a id="sym-1498788"></a>

## BuildPatchServices::FChunkDatabaseWriter::ProcessingWorkerThread::__anon407fc5800302

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 177 · function

```
BuildPatchServices::FChunkDatabaseWriter::ProcessingWorkerThread::__anon407fc5800302(const FGuid& DataId)
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — []
178 Возвращает FChunkLocation{DataId, 0, 0}
```

<a id="sym-1498789"></a>

## BuildPatchServices::FChunkDatabaseWriter::ProcessingWorkerThread::__anon407fc5800402

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 187 · function

```
BuildPatchServices::FChunkDatabaseWriter::ProcessingWorkerThread::__anon407fc5800402()
```

Лямбда AST · строки 187–198

```
186 Захват лямбды — [&]
188 Вызывает DataMessage.Reset(new FDataMessage(0))
189 Вызывает MemoryWriter.Reset(new FMemoryWriter(DataMessage->Memory))
190 Записывает в ChunkDbHeader.DataSize значение FileDataPos - ChunkDbHeader.HeaderSize
191 Операция — *MemoryWriter << ChunkDbHeader
192 Объявляет — int64 NumBytesSent = DataMessage->Memory.Num();
193 Вызывает DataPipe.Enqueue(MakeShareable(DataMessage.Release()))
194 Вызывает MessageCount.Increment()
195 Вызывает ThreadTrigger->Trigger()
196 Записывает в LastHeaderWrite значение FStatsCollector::GetCycles()
197 Возвращает NumBytesSent
```

<a id="sym-1498790"></a>

## BuildPatchServices::FChunkDatabaseWriter::OutputWorkerThread

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 303 · function

```
void BuildPatchServices::FChunkDatabaseWriter::OutputWorkerThread()
```

AST · строки 303–434

```
305 Объявляет — bool bSuccess = true;
306 Объявляет — const float TotalNumChunksFloat = TotalNumChunks;
307 Объявляет — float ProcessedNumChunksFloat = 0;
308 Объявляет — TArray<FString> FilesCreated;
309 Объявляет — TSharedPtr<FDataMessage, ESPMode::ThreadSafe> DataMessage;
310 Объявляет — TUniquePtr<FArchive> CurrentFile;
311 Цикл с условием — while (bSuccess && !bShouldCancel && !InstallerError.HasError())
314   Если (DataPipe.Dequeue(DataMessage))
316     Вызывает MessageCount.Decrement()
318     Если (DataMessage->DataInfo == FDataMessage::CreateFileId)
320       Если (CurrentFile.IsValid())
322         Вызывает FileConstructorStat.OnFileCompleted(CurrentFile->GetArchiveName(), !CurrentFile->IsError())
324       Вызывает UE_LOGF(LogChunkDatabaseWriter, Log, "Writing chunk database %ls", *DataMessage->Filename)
325       Объявляет — ISpeedRecorder::FRecord ActivityRecord;
326       Вызывает FileConstructorStat.OnFileStarted(DataMessage->Filename, 0)
327       Вызывает FileConstructorStat.OnBeforeAdminister()
328       Записывает в ActivityRecord.CyclesStart значение FStatsCollector::GetCycles()
329       Записывает в CurrentFile значение FileSystem.CreateFileWriter(*DataMessage->Filename)
330       Записывает в ActivityRecord.CyclesEnd значение FStatsCollector::GetCycles()
331       Записывает в ActivityRecord.Size значение 0
332       Вызывает FileConstructorStat.OnAfterAdminister(ActivityRecord)
333       Вызывает FilesCreated.Add(DataMessage->Filename)
334       Если (CurrentFile.IsValid() == false)
336         Записывает в bSuccess значение false
337         Вызывает UE_LOGF(LogChunkDatabaseWriter, Error, "Failed to create file with name %ls", *DataMessage->Filename)
338         Вызывает InstallerError.SetError(EBuildPatchInstallError::FileConstructionFail, ConstructionErrorCodes::FileCreateFail)
342     Иначе
342       Если (CurrentFile.IsValid() && DataMessage->DataInfo >= 0)
344         Если (CurrentFile->Tell() != DataMessage->DataInfo)
346           Объявляет — ISpeedRecorder::FRecord ActivityRecord;
347           Вызывает FileConstructorStat.OnBeforeAdminister()
348           Записывает в ActivityRecord.CyclesStart значение FStatsCollector::GetCycles()
349           Вызывает CurrentFile->Seek(DataMessage->DataInfo)
350           Записывает в ActivityRecord.CyclesEnd значение FStatsCollector::GetCycles()
351           Записывает в ActivityRecord.Size значение 0
352           Вызывает FileConstructorStat.OnAfterAdminister(ActivityRecord)
354         Объявляет — ISpeedRecorder::FRecord ActivityRecord;
355         Вызывает FileConstructorStat.OnBeforeWrite()
356         Записывает в ActivityRecord.CyclesStart значение FStatsCollector::GetCycles()
357         Вызывает CurrentFile->Serialize(DataMessage->Memory.GetData(), DataMessage->Memory.Num())
358         Записывает в ActivityRecord.Size значение DataMessage->Memory.Num()
359         Записывает в ActivityRecord.CyclesEnd значение FStatsCollector::GetCycles()
360         Вызывает FileConstructorStat.OnAfterWrite(ActivityRecord)
361         Вызывает FileConstructorStat.OnFileProgress(CurrentFile->GetArchiveName(), CurrentFile->TotalSize())
362         Обновляет ProcessedNumChunksFloat операцией += с 1.0f
363         Вызывает HandleProgress(ProcessedNumChunksFloat / TotalNumChunksFloat)
366       Иначе
366         Если (CurrentFile.IsValid() && DataMessage->DataInfo == FDataMessage::RenameFileId)
368           Объявляет — const FString OldFilename = CurrentFile->GetArchiveName();
369           Записывает в bSuccess значение CurrentFile->Close()
370           Вызывает CurrentFile.Reset()
371           Вызывает FileConstructorStat.OnFileCompleted(OldFilename, bSuccess)
372           Если (bSuccess)
374             Объявляет — ISpeedRecorder::FRecord ActivityRecord;
375             Вызывает FileConstructorStat.OnBeforeAdminister()
376             Записывает в ActivityRecord.CyclesStart значение FStatsCollector::GetCycles()
377             Вызывает FileSystem.MoveFile(*DataMessage->Filename, *OldFilename)
378             Записывает в ActivityRecord.CyclesEnd значение FStatsCollector::GetCycles()
379             Записывает в ActivityRecord.Size значение 0
380             Вызывает FileConstructorStat.OnAfterAdminister(ActivityRecord)
381             Вызывает UE_LOGF(LogChunkDatabaseWriter, Log, "Chunk database complete, renamed %ls", *DataMessage->Filename)
383           Иначе
385             Вызывает UE_LOGF(LogChunkDatabaseWriter, Error, "Serialisation error reported on file close %ls", *OldFilename)
386             Вызывает InstallerError.SetError(EBuildPatchInstallError::FileConstructionFail, ConstructionErrorCodes::SerializationError)
390         Иначе
392           Записывает в bSuccess значение false
393           Вызывает UE_LOGF(LogChunkDatabaseWriter, Error, "Output fail, message without a file")
394           Вызывает InstallerError.SetError(EBuildPatchInstallError::FileConstructionFail, ConstructionErrorCodes::MissingFileInfo)
398   Иначе
398     Если (bProcessingComplete)
400       Выходит из ближайшего цикла или switch — break;
403     Иначе
405       Вызывает ThreadTrigger->Wait(1000)
406       Вызывает ThreadTrigger->Reset()
411 Если (CurrentFile.IsValid())
413   Вызывает FileConstructorStat.OnFileCompleted(CurrentFile->GetArchiveName(), !CurrentFile->IsError())
415 Вызывает CurrentFile.Reset()
418 Записывает в bSuccess значение bSuccess && !bShouldCancel && !InstallerError.HasError()
419 Вызывает UE_LOGF(LogChunkDatabaseWriter, Log, "Writer complete! bSuccess:%d", bSuccess)
422 Если (!bSuccess && Configuration.bDeleteFilesOnFailure)
424   Вызывает UE_LOGF(LogChunkDatabaseWriter, Error, "Chunkdb generation failed. All created files will be deleted.")
425   Перебор — for (const FString& FileToDelete : FilesCreated)
427     Вызывает FileSystem.DeleteFile(*FileToDelete)
428     Вызывает UE_LOGF(LogChunkDatabaseWriter, Log, "Deleted %ls", *FileToDelete)
433 Вызывает HandleComplete(bSuccess)
```

<a id="sym-1498791"></a>

## BuildPatchServices::FChunkDatabaseWriter::HandleProgress

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 436 · function

```
void BuildPatchServices::FChunkDatabaseWriter::HandleProgress(float Progress)
```

AST · строки 436–446

```
438 Если (Configuration.bCallbackOnMainThread)
440   Вызывает AsyncHelpers::ExecuteOnGameThread(OnProgressFn, Progress).Wait()
442 Иначе
444   Вызывает OnProgressFn(Progress)
```

<a id="sym-1498792"></a>

## BuildPatchServices::FChunkDatabaseWriter::HandleComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 448 · function

```
void BuildPatchServices::FChunkDatabaseWriter::HandleComplete(bool bSuccess)
```

AST · строки 448–458

```
450 Если (Configuration.bCallbackOnMainThread)
452   Вызывает AsyncHelpers::ExecuteOnGameThread(OnCompleteFn, bSuccess).Wait()
454 Иначе
456   Вызывает OnCompleteFn(bSuccess)
```

<a id="sym-1498793"></a>

## BuildPatchServices::FChunkDatabaseWriterFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.cpp, строка 460 · function

```
IChunkDatabaseWriter * BuildPatchServices::FChunkDatabaseWriterFactory::Create(FChunkDbWriterConfig Configuration,IChunkSource * ChunkSource,IFileSystem * FileSystem,IInstallerError * InstallerError,IChunkReferenceTracker * ChunkReferenceTracker,IChunkDataSerialization * ChunkDataSerialization,IFileConstructorStat * FileConstructorStat,TFunction<void (float)> OnProgress,TFunction<void (bool)> OnComplete)
```

AST · строки 460–468

```
462 Вызывает check(ChunkSource != nullptr)
463 Вызывает check(FileSystem != nullptr)
464 Вызывает check(InstallerError != nullptr)
465 Вызывает check(ChunkReferenceTracker != nullptr)
466 Вызывает check(FileConstructorStat != nullptr)
467 Возвращает new FChunkDatabaseWriter(MoveTemp(Configuration), *ChunkSource, *FileSystem, *InstallerError, *ChunkReferenceTracker, *ChunkDataSerialization, *FileConstructorStat, MoveTemp(OnProgress), MoveTemp(OnComplete))
```

<a id="sym-1498794"></a>

## BuildPatchServices::IChunkDatabaseWriter::~IChunkDatabaseWriter

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.h, строка 30 · prototype

```
BuildPatchServices::IChunkDatabaseWriter::~IChunkDatabaseWriter()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1498795"></a>

## BuildPatchServices::FChunkDbWriterConfig::FChunkDbWriterConfig

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.h, строка 59 · function

```
BuildPatchServices::FChunkDbWriterConfig::FChunkDbWriterConfig(TArray<FChunkDatabaseFile> InChunkDatabaseList)
```

AST · строки 59–62

```
60 Инициализирует — : ChunkDatabaseList(MoveTemp(InChunkDatabaseList))
61 Пустое тело функции.
```

<a id="sym-1498796"></a>

## BuildPatchServices::FChunkDatabaseWriterFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDatabaseWriter.h, строка 84 · prototype

```
IChunkDatabaseWriter * BuildPatchServices::FChunkDatabaseWriterFactory::Create(FChunkDbWriterConfig Configuration,IChunkSource * ChunkSource,IFileSystem * FileSystem,IInstallerError * InstallerError,IChunkReferenceTracker * ChunkReferenceTracker,IChunkDataSerialization * ChunkDataSerialization,IFileConstructorStat * InFileConstructorStat,TFunction<void (float)> OnProgress,TFunction<void (bool)> OnComplete)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498793)

Комментарий исходника

```
This implementation returns a chunk database writer that immediately kicks off the work and calls a provided callback when complete.
@param Configuration             The configuration struct for this source.
@param ChunkSource               A chunk source for pulling required chunks from.
@param FileSystem                A files system interface for writing out the chunkdb files.
@param InstallerError            The error interface for aborting on other errors or registering our own.
@param ChunkReferenceTracker     Chunk reference tracker to keep up to date.
@param ChunkDataSerialization    Chunk data serialization implementation.
@param InFileConstructorStat     A file constructor stats class to track HDD activity.
@param OnProgress                Function to call with a progress, 0->1. Called on main thread.
@param OnComplete                Function to call when the database files have been created. Called on main thread.
@return the new IChunkDatabaseWriter.
```

<a id="sym-1498797"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 49 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChunkDeltaOptimiser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1498798"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 50 · prototype

```
DEFINE_LOG_CATEGORY(LogChunkDeltaOptimiser)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1498799"></a>

## DeltaOptimiseHelpers::GetShaForDataSet

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 65 · function

```
FSHAHash DeltaOptimiseHelpers::GetShaForDataSet(const uint8 * Data,uint32 Size)
```

AST · строки 65–70

```
67 Объявляет — FSHAHash SHAHash;
68 Вызывает FSHA1::HashBuffer(Data, Size, SHAHash.Hash)
69 Возвращает SHAHash
```

<a id="sym-1498800"></a>

## DeltaOptimiseHelpers::GetShaForDataSet

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 72 · function

```
FSHAHash DeltaOptimiseHelpers::GetShaForDataSet(const TArray<uint8> & Data)
```

AST · строки 72–75

```
74 Возвращает GetShaForDataSet(Data.GetData(), Data.Num())
```

<a id="sym-1498801"></a>

## DeltaOptimiseHelpers::GetMaxScannerBacklogCount

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 77 · function

```
int32 DeltaOptimiseHelpers::GetMaxScannerBacklogCount()
```

AST · строки 77–83

```
79 Объявляет — int32 MaxScannerBacklogCount = 75;
80 Вызывает GConfig->GetInt(TEXT("BuildPatchServices"), TEXT("MaxScannerBacklog"), MaxScannerBacklogCount, GEngineIni)
81 Записывает в MaxScannerBacklogCount значение FMath::Clamp<int32>(MaxScannerBacklogCount, 5, 500)
82 Возвращает MaxScannerBacklogCount
```

<a id="sym-1498802"></a>

## DeltaOptimiseHelpers::HasUnusedCpu

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 85 · function

```
bool DeltaOptimiseHelpers::HasUnusedCpu()
```

AST · строки 85–95

```
87 Объявляет — static const int32 NumThreadsAvailable = GThreadPool->GetNumThreads();
88 Объявляет — const bool bHasUnusedCpu = NumThreadsAvailable > FDataScannerCounter::GetNumRunningScanners();
89 Ветка препроцессора — #if UE_BUILD_DEBUG
90   Объявляет — static const bool bSingleScannerThread = FParse::Param(FCommandLine::Get(), TEXT("singlescanneronly"));
91   Возвращает bSingleScannerThread ? false : bHasUnusedCpu
92   Ветка препроцессора — #else
93     Возвращает bHasUnusedCpu
```

<a id="sym-1498803"></a>

## DeltaOptimiseHelpers::BacklogIsFull

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 98 · function

```
bool DeltaOptimiseHelpers::BacklogIsFull(const TArray<T> & Scanners)
```

AST · строки 98–102

```
100 Объявляет — static int32 MaxScannerBacklogCount = GetMaxScannerBacklogCount();
101 Возвращает Scanners.Num() >= MaxScannerBacklogCount
```

<a id="sym-1498804"></a>

## DeltaOptimiseHelpers::ScannerArrayFull

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 105 · function

```
bool DeltaOptimiseHelpers::ScannerArrayFull(const TArray<T> & Scanners)
```

AST · строки 105–114

```
107 Объявляет — const bool bScannerArrayFull = (FDataScannerCounter::GetNumIncompleteScanners() > FDataScannerCounter::GetNumRunningScanners()) || BacklogIsFull(Scanners);
108 Ветка препроцессора — #if UE_BUILD_DEBUG
109   Объявляет — static const bool bSingleScannerThread = FParse::Param(FCommandLine::Get(), TEXT("singlescanneronly"));
110   Возвращает bSingleScannerThread ? (FDataScannerCounter::GetNumIncompleteScanners() + FDataScannerCounter::GetNumRunningScanners()) > 0 : bScannerArrayFull
111   Ветка препроцессора — #else
112     Возвращает bScannerArrayFull
```

<a id="sym-1498805"></a>

## DeltaOptimiseHelpers::SelectBytes

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 116 · function

```
FChunkPart DeltaOptimiseHelpers::SelectBytes(const FChunkPart & FullPart,uint32 LeftChop,uint32 Size)
```

AST · строки 116–122

```
118 Объявляет — FChunkPart Selected = FullPart;
119 Обновляет Selected.Offset операцией += с LeftChop
120 Записывает в Selected.Size значение Size
121 Возвращает Selected
```

<a id="sym-1498806"></a>

## DeltaOptimiseHelpers::StompChunkPart

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 124 · function

```
void DeltaOptimiseHelpers::StompChunkPart(const FChunkPart & NewMatchPart,const FBlockStructure & NewMatchBlocks,FChunkSearcher & ChunkSearcher,TSet<FChunkSearcher::FFileNode * > & UpdatedFiles)
```

AST · строки 124–182

```
126 Объявляет — uint64 NewMatchPartStart = 0;
127 Вызывает ChunkSearcher.ForEachOverlap(NewMatchBlocks, [&](const FBlockRange& OverlapRange, FChunkSearcher::FFileDListNode* File, FChunkSearcher::FChunkDListNode* Chunk) { FChunkSearcher::FChunkNode& ChunkNode = Chunk->GetValue(); UpdatedFiles.Add(&File->GetValue()); const FChunkPart NewMatchPartBlock = DeltaOptimiseHelpers::SelectBytes(NewMatchPart, NewMatchPartStart, OverlapRange.GetSize()); NewMatchPartStart += OverlapRange.GetSize(); // If we fully replace this part. if (OverlapRange == ChunkNode.BuildRange) { ChunkNode.ChunkPart = NewMatchPartBlock; } // If we insert before this part, left chopping it. else if (OverlapRange.GetFirst() == ChunkNode.BuildRange.GetFirst()) { // Make the new node. const FChunkSearcher::FChunkNode NewMatchChunkNode(NewMatchPartBlock, FBlockRange::FromFirstAndSize(ChunkNode.BuildRange.GetFirst(), OverlapRange.GetSize())); // Left chop current node. ChunkNode.ChunkPart.Offset += OverlapRange.GetSize(); ChunkNode.ChunkPart.Size -= OverlapRange.GetSize(); ChunkNode.BuildRange = FBlockRange::FromFirstAndLast(NewMatchChunkNode.BuildRange.GetLast() + 1, ChunkNode.BuildRange.GetLast()); // Insert new node before current node. ListHelpers::InsertBefore(NewMatchChunkNode, File->GetValue().ChunkParts, Chunk); } // If we insert after this part, right chopping it. else if (OverlapRange.GetLast() == ChunkNode.BuildRange.GetLast()) { // Right chop current node. ChunkNode.ChunkPart.Size -= OverlapRange.GetSize(); ChunkNode.BuildRange = FBlockRange::FromFirstAndSize(ChunkNode.BuildRange.GetFirst(), ChunkNode.ChunkPart.Size); // Make the new node. const FChunkSearcher::FChunkNode NewMatchChunkNode(NewMatchPartBlock, FBlockRange::FromFirstAndSize(ChunkNode.BuildRange.GetLast() + 1, OverlapRange.GetSize())); // Insert chunk part after. ListHelpers::InsertAfter(NewMatchChunkNode, File->GetValue().ChunkParts, Chunk); } // If we insert inside this part. else { // Make the right side. const uint32 LeftChopSize = (OverlapRange.GetLast() - ChunkNode.BuildRange.GetFirst()) + 1; const uint32 RightSideSize = ChunkNode.BuildRange.GetSize() - LeftChopSize; const FChunkPart RightSide = DeltaOptimiseHelpers::SelectBytes(ChunkNode.ChunkPart, LeftChopSize, RightSideSize); const FChunkSearcher::FChunkNode RightSideChunkNode(RightSide, FBlockRange::FromFirstAndSize(OverlapRange.GetLast() + 1, RightSideSize)); // Make the middle piece. const FChunkSearcher::FChunkNode MiddleChunkNode(NewMatchPartBlock, OverlapRange); // Right chop current node. ChunkNode.ChunkPart.Size = OverlapRange.GetFirst() - ChunkNode.BuildRange.GetFirst(); ChunkNode.BuildRange = FBlockRange::FromFirstAndSize(ChunkNode.BuildRange.GetFirst(), ChunkNode.ChunkPart.Size); check(OverlapRange == FBlockRange::FromFirstAndLast(ChunkNode.BuildRange.GetLast() + 1, RightSideChunkNode.BuildRange.GetFirst() - 1)); // Insert right side part after current. ListHelpers::InsertAfter(RightSideChunkNode, File->GetValue().ChunkParts, Chunk); // Insert middle part after current (thus before right side). ListHelpers::InsertAfter(MiddleChunkNode, File->GetValue().ChunkParts, Chunk); } })
```

<a id="sym-1498807"></a>

## DeltaOptimiseHelpers::StompChunkPart::__anon6b86a8540102

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 128 · function

```
DeltaOptimiseHelpers::StompChunkPart::__anon6b86a8540102(const FBlockRange& OverlapRange, FChunkSearcher::FFileDListNode* File, FChunkSearcher::FChunkDListNode* Chunk)
```

Лямбда AST · строки 128–181

```
127 Захват лямбды — [&]
129 Объявляет — FChunkSearcher::FChunkNode& ChunkNode = Chunk->GetValue();
130 Вызывает UpdatedFiles.Add(&File->GetValue())
131 Объявляет — const FChunkPart NewMatchPartBlock = DeltaOptimiseHelpers::SelectBytes(NewMatchPart, NewMatchPartStart, OverlapRange.GetSize());
133 Обновляет NewMatchPartStart операцией += с OverlapRange.GetSize()
135 Если (OverlapRange == ChunkNode.BuildRange)
137   Записывает в ChunkNode.ChunkPart значение NewMatchPartBlock
140 Иначе
140   Если (OverlapRange.GetFirst() == ChunkNode.BuildRange.GetFirst())
143     Объявляет — const FChunkSearcher::FChunkNode NewMatchChunkNode(NewMatchPartBlock, FBlockRange::FromFirstAndSize(ChunkNode.BuildRange.GetFirst(), OverlapRange.GetSize()));
145     Обновляет ChunkNode.ChunkPart.Offset операцией += с OverlapRange.GetSize()
146     Обновляет ChunkNode.ChunkPart.Size операцией -= с OverlapRange.GetSize()
147     Записывает в ChunkNode.BuildRange значение FBlockRange::FromFirstAndLast(NewMatchChunkNode.BuildRange.GetLast() + 1, ChunkNode.BuildRange.GetLast())
149     Вызывает ListHelpers::InsertBefore(NewMatchChunkNode, File->GetValue().ChunkParts, Chunk)
152   Иначе
152     Если (OverlapRange.GetLast() == ChunkNode.BuildRange.GetLast())
155       Обновляет ChunkNode.ChunkPart.Size операцией -= с OverlapRange.GetSize()
156       Записывает в ChunkNode.BuildRange значение FBlockRange::FromFirstAndSize(ChunkNode.BuildRange.GetFirst(), ChunkNode.ChunkPart.Size)
158       Объявляет — const FChunkSearcher::FChunkNode NewMatchChunkNode(NewMatchPartBlock, FBlockRange::FromFirstAndSize(ChunkNode.BuildRange.GetLast() + 1, OverlapRange.GetSize()));
160       Вызывает ListHelpers::InsertAfter(NewMatchChunkNode, File->GetValue().ChunkParts, Chunk)
163     Иначе
166       Объявляет — const uint32 LeftChopSize = (OverlapRange.GetLast() - ChunkNode.BuildRange.GetFirst()) + 1;
167       Объявляет — const uint32 RightSideSize = ChunkNode.BuildRange.GetSize() - LeftChopSize;
168       Объявляет — const FChunkPart RightSide = DeltaOptimiseHelpers::SelectBytes(ChunkNode.ChunkPart, LeftChopSize, RightSideSize);
169       Объявляет — const FChunkSearcher::FChunkNode RightSideChunkNode(RightSide, FBlockRange::FromFirstAndSize(OverlapRange.GetLast() + 1, RightSideSize));
171       Объявляет — const FChunkSearcher::FChunkNode MiddleChunkNode(NewMatchPartBlock, OverlapRange);
173       Записывает в ChunkNode.ChunkPart.Size значение OverlapRange.GetFirst() - ChunkNode.BuildRange.GetFirst()
174       Записывает в ChunkNode.BuildRange значение FBlockRange::FromFirstAndSize(ChunkNode.BuildRange.GetFirst(), ChunkNode.ChunkPart.Size)
175       Вызывает check(OverlapRange == FBlockRange::FromFirstAndLast(ChunkNode.BuildRange.GetLast() + 1, RightSideChunkNode.BuildRange.GetFirst() - 1))
177       Вызывает ListHelpers::InsertAfter(RightSideChunkNode, File->GetValue().ChunkParts, Chunk)
179       Вызывает ListHelpers::InsertAfter(MiddleChunkNode, File->GetValue().ChunkParts, Chunk)
```

<a id="sym-1498808"></a>

## DeltaOptimiseHelpers::MakeScannerLocalList

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 184 · function

```
void DeltaOptimiseHelpers::MakeScannerLocalList(const TMap<FString,FString> & AliasedTags,const TSet<FString> & IgnoredTags,FChunkSearcher & ChunkSearcher,IDeltaChunkEnumeration * Enumeration,const FBlockStructure & BuildStructure,FScannerFilesList & Result)
```

AST · строки 184–211

```
186 Объявляет — uint64 FirstByte = 0;
187 Вызывает ChunkSearcher.ForEachOverlap(BuildStructure, [&](const FBlockRange& OverlapRange, FChunkSearcher::FFileDListNode* File, FChunkSearcher::FChunkDListNode* Chunk) { const FFilenameId FilenameId = Enumeration->MakeFilenameId(File->GetValue().Manifest->Filename); const FBlockRange& FileRange = File->GetValue().BuildRange; const uint64 FileOffset = OverlapRange.GetFirst() - FileRange.GetFirst(); // Replace any aliased tags. TSet<FString> FileTagset; FileTagset.Reserve(File->GetValue().Manifest->InstallTags.Num()); for (const FString& InstallTag : File->GetValue().Manifest->InstallTags) { if (IgnoredTags.Contains(InstallTag)) { continue; } const FString* AliasedTag = AliasedTags.Find(InstallTag); FileTagset.Add(AliasedTag ? *AliasedTag : InstallTag); } Result.AddTail(FScannerFileElement{FBlockRange::FromFirstAndSize(FirstByte, OverlapRange.GetSize()), FilenameId, MoveTemp(FileTagset), FileOffset}); FirstByte += OverlapRange.GetSize(); })
210 Вызывает check(BlockStructureHelpers::CountSize(BuildStructure) == FirstByte)
```

<a id="sym-1498809"></a>

## DeltaOptimiseHelpers::MakeScannerLocalList::__anon6b86a8540202

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 188 · function

```
DeltaOptimiseHelpers::MakeScannerLocalList::__anon6b86a8540202(const FBlockRange& OverlapRange, FChunkSearcher::FFileDListNode* File, FChunkSearcher::FChunkDListNode* Chunk)
```

Лямбда AST · строки 188–209

```
187 Захват лямбды — [&]
189 Объявляет — const FFilenameId FilenameId = Enumeration->MakeFilenameId(File->GetValue().Manifest->Filename);
190 Объявляет — const FBlockRange& FileRange = File->GetValue().BuildRange;
191 Объявляет — const uint64 FileOffset = OverlapRange.GetFirst() - FileRange.GetFirst();
194 Объявляет — TSet<FString> FileTagset;
195 Вызывает FileTagset.Reserve(File->GetValue().Manifest->InstallTags.Num())
196 Перебор — for (const FString& InstallTag : File->GetValue().Manifest->InstallTags)
198   Если (IgnoredTags.Contains(InstallTag))
200     Переходит к следующей итерации — continue;
203   Объявляет — const FString* AliasedTag = AliasedTags.Find(InstallTag);
204   Вызывает FileTagset.Add(AliasedTag ? *AliasedTag : InstallTag)
207 Вызывает Result.AddTail(FScannerFileElement{FBlockRange::FromFirstAndSize(FirstByte, OverlapRange.GetSize()), FilenameId, MoveTemp(FileTagset), FileOffset})
208 Обновляет FirstByte операцией += с OverlapRange.GetSize()
```

<a id="sym-1498810"></a>

## DeltaOptimiseHelpers::AsPercentageOf

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 213 · function

```
uint64 DeltaOptimiseHelpers::AsPercentageOf(const BuildPatchServices::FDiffAbortThreshold & DiffAbortThreshold,uint64 TotalBinarySize)
```

AST · строки 213–217

```
215 Вызывает check(DiffAbortThreshold.Unit == BuildPatchServices::EDiffAbortThresholdUnits::Absolute)
216 Возвращает TotalBinarySize == 0 ? 100 : DiffAbortThreshold.Value * 100 / TotalBinarySize
```

<a id="sym-1498811"></a>

## DeltaOptimiseHelpers::AsAbsoluteOf

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 219 · function

```
uint64 DeltaOptimiseHelpers::AsAbsoluteOf(const BuildPatchServices::FDiffAbortThreshold & DiffAbortThreshold,uint64 TotalBinarySize)
```

AST · строки 219–223

```
221 Вызывает check(DiffAbortThreshold.Unit == EDiffAbortThresholdUnits::Percentage)
222 Возвращает TotalBinarySize * DiffAbortThreshold.Value / 100
```

<a id="sym-1498812"></a>

## DeltaOptimiseHelpers::ClampToSaneMinBasedOnActualBinarySize

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 225 · function

```
BuildPatchServices::FDiffAbortThreshold DeltaOptimiseHelpers::ClampToSaneMinBasedOnActualBinarySize(TArray<FString> & FinalStatLogs,const FDiffAbortThreshold & DiffAbortThreshold,uint64 TotalBinarySize)
```

AST · строки 225–245

```
227 Если (DiffAbortThreshold.Unit == EDiffAbortThresholdUnits::Absolute)
229   Вызывает check(DiffAbortThreshold.Value >= DiffAbortThresholdLimits::MinAbsolute)
230   Возвращает DiffAbortThreshold
233 Вызывает check(DiffAbortThreshold.Unit == EDiffAbortThresholdUnits::Percentage)
235 Объявляет — uint64 MaxPercentageOfTotalSize = AsPercentageOf({ DiffAbortThresholdLimits::MinAbsolute, EDiffAbortThresholdUnits::Absolute }, TotalBinarySize);
236 Записывает в MaxPercentageOfTotalSize значение FMath::Max(MaxPercentageOfTotalSize, DiffAbortThresholdLimits::MinPercentage)
237 Если (DiffAbortThreshold.Value < MaxPercentageOfTotalSize)
240   Вызывает FinalStatLogs.Add(FString::Printf(TEXT("Requested -DiffAbortThreshold=%llu%% is below allowed minimum n >= 1GB. Please update your arg to be above limit. Continuing with DiffAbortThreshold=%llu%%."), DiffAbortThreshold.Value, MaxPercentageOfTotalSize))
242   Возвращает { MaxPercentageOfTotalSize, EDiffAbortThresholdUnits::Percentage }
244 Возвращает DiffAbortThreshold
```

<a id="sym-1498813"></a>

## DeltaOptimiseHelpers::RecalculateAsAbsoluteAndPercentage

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 253 · function

```
FAbsoluteAndPercentage DeltaOptimiseHelpers::RecalculateAsAbsoluteAndPercentage(const FDiffAbortThreshold & DiffAbortThreshold,uint64 TotalBinarySize)
```

AST · строки 253–266

```
255 Выбор ветви — switch (DiffAbortThreshold.Unit)
257   Ветка EDiffAbortThresholdUnits::Absolute
258     Возвращает { DiffAbortThreshold.Value, AsPercentageOf(DiffAbortThreshold, TotalBinarySize) }
259   Ветка EDiffAbortThresholdUnits::Percentage
260     Возвращает { AsAbsoluteOf(DiffAbortThreshold, TotalBinarySize), DiffAbortThreshold.Value}
261   Ветка default
262     Вызывает unimplemented()
263     Выходит из ближайшего цикла или switch — break;
265 Возвращает {}
```

<a id="sym-1498814"></a>

## DeltaStats::FNoMemoryChunkStoreStat::FNoMemoryChunkStoreStat

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 279 · function

```
DeltaStats::FNoMemoryChunkStoreStat::FNoMemoryChunkStoreStat()
```

AST · строки 279–279

```
279 Пустое тело функции.
```

<a id="sym-1498815"></a>

## DeltaStats::FNoMemoryChunkStoreStat::~FNoMemoryChunkStoreStat

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 280 · function

```
DeltaStats::FNoMemoryChunkStoreStat::~FNoMemoryChunkStoreStat()
```

AST · строки 280–280

```
280 Пустое тело функции.
```

<a id="sym-1498816"></a>

## DeltaStats::FNoMemoryChunkStoreStat::OnChunkStored

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 283 · function

```
void DeltaStats::FNoMemoryChunkStoreStat::OnChunkStored(const FGuid & ChunkId)
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-1498817"></a>

## DeltaStats::FNoMemoryChunkStoreStat::OnChunkReleased

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 284 · function

```
void DeltaStats::FNoMemoryChunkStoreStat::OnChunkReleased(const FGuid & ChunkId)
```

AST · строки 284–284

```
284 Пустое тело функции.
```

<a id="sym-1498818"></a>

## DeltaStats::FNoMemoryChunkStoreStat::OnChunkBooted

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 285 · function

```
void DeltaStats::FNoMemoryChunkStoreStat::OnChunkBooted(const FGuid & ChunkId)
```

AST · строки 285–285

```
285 Пустое тело функции.
```

<a id="sym-1498819"></a>

## DeltaStats::FNoMemoryChunkStoreStat::OnStoreUseUpdated

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 286 · function

```
void DeltaStats::FNoMemoryChunkStoreStat::OnStoreUseUpdated(int32 ChunkCount)
```

AST · строки 286–286

```
286 Пустое тело функции.
```

<a id="sym-1498820"></a>

## DeltaStats::FNoMemoryChunkStoreStat::OnStoreSizeUpdated

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 287 · function

```
void DeltaStats::FNoMemoryChunkStoreStat::OnStoreSizeUpdated(int32 Size)
```

AST · строки 287–287

```
287 Пустое тело функции.
```

<a id="sym-1498821"></a>

## DeltaFactories::FChunkReferenceTrackerFactory::FChunkReferenceTrackerFactory

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 299 · function

```
DeltaFactories::FChunkReferenceTrackerFactory::FChunkReferenceTrackerFactory()
```

AST · строки 299–299

```
299 Пустое тело функции.
```

<a id="sym-1498822"></a>

## DeltaFactories::FChunkReferenceTrackerFactory::~FChunkReferenceTrackerFactory

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 300 · function

```
DeltaFactories::FChunkReferenceTrackerFactory::~FChunkReferenceTrackerFactory()
```

AST · строки 300–300

```
300 Пустое тело функции.
```

<a id="sym-1498823"></a>

## DeltaFactories::FChunkReferenceTrackerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 303 · function

```
IChunkReferenceTracker * DeltaFactories::FChunkReferenceTrackerFactory::Create(IManifestBuildStreamer::FCustomChunkReferences CustomChunkReferences)
```

AST · строки 303–306

```
305 Возвращает BuildPatchServices::FChunkReferenceTrackerFactory::Create(MoveTemp(CustomChunkReferences))
```

<a id="sym-1498824"></a>

## DeltaFactories::FCloudChunkSourceFactory::FCloudChunkSourceFactory

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 332 · function

```
DeltaFactories::FCloudChunkSourceFactory::FCloudChunkSourceFactory(TArray<FString> CloudDirs,FCloudChunkSourceFactoryShared InShared)
```

AST · строки 332–349

```
333 Инициализирует — : Shared(MoveTemp(InShared)) , CloudSourceSharedContext(FBuildInstallerSharedContextFactory::Create(TEXT("CloudChunkSourceFactory"))) , CloudSourceConfig(MoveTemp(CloudDirs)) , Platform(FPlatformFactory::Create()) , MemoryChunkStoreStat(new DeltaStats::FNoMemoryChunkStoreStat()) , InstallerError(FInstallerErrorFactory::Create())
340 Вызывает CloudSourceSharedContext->PreallocateThreads(1)
342 Записывает в CloudSourceConfig.bBeginDownloadsOnFirstGet значение false
343 Записывает в CloudSourceConfig.MaxRetryCount значение 30
344 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ChunkRetries"), CloudSourceConfig.MaxRetryCount, GEngineIni)
345 Записывает в CloudSourceConfig.RetriesToEnableVerbose значение CloudSourceConfig.MaxRetryCount - 1
347 Записывает в CloudSourceConfig.PreFetchMaximum значение 100
348 Записывает в CloudSourceConfig.SharedContext значение &CloudSourceSharedContext.Get()
```

<a id="sym-1498825"></a>

## DeltaFactories::FCloudChunkSourceFactory::~FCloudChunkSourceFactory

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 351 · function

```
DeltaFactories::FCloudChunkSourceFactory::~FCloudChunkSourceFactory()
```

AST · строки 351–353

```
352 Пустое тело функции.
```

<a id="sym-1498826"></a>

## DeltaFactories::FCloudChunkSourceFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 356 · function

```
ICloudChunkSource * DeltaFactories::FCloudChunkSourceFactory::Create(IChunkReferenceTracker * ChunkReferenceTracker)
```

AST · строки 356–390

```
358 Вызывает InstanceDependencies.AddDefaulted()
359 Объявляет — FInstanceDependencies& Dependencies = InstanceDependencies.Last();
360 Вызывает Dependencies.MemoryEvictionPolicy.Reset(FChunkEvictionPolicyFactory::Create(ChunkReferenceTracker))
361 Вызывает Dependencies.CloudChunkStore.Reset(FMemoryChunkStoreFactory::Create( // The chunk store should be bigger than the max prefetch to allow for multi-use chunks to stay in memory. CloudSourceConfig.PreFetchMaximum + 50, Dependencies.MemoryEvictionPolicy.Get(), nullptr, MemoryChunkStoreStat.Get(), nullptr))
368 Вызывает Dependencies.ConnectionCount.Reset(BuildPatchServices::FDownloadConnectionCountFactory::Create(ConnectionCountConfig, nullptr))
369 Объявляет — ICloudChunkSource* CloudChunkSource = BuildPatchServices::FCloudChunkSourceFactory::Create( CloudSourceConfig, Platform.Get(), Dependencies.CloudChunkStore.Get(), Shared.DownloadService, ChunkReferenceTracker, Shared.ChunkDataSerialization, Shared.MessagePump, InstallerError.Get(), Dependencies.ConnectionCount.Get(), Shared.CloudChunkSourceStat, Shared.ManifestSet, ChunkReferenceTracker->GetReferencedChunks());
383 Объявляет — TFunction<void(const FGuid&)> LostChunkCallback = [CloudChunkSource](const FGuid& LostChunk) { CloudChunkSource->AddRepeatRequirement(LostChunk); };
387 Вызывает Dependencies.CloudChunkStore->SetLostChunkCallback(LostChunkCallback)
389 Возвращает CloudChunkSource
```

<a id="sym-1498827"></a>

## DeltaFactories::FCloudChunkSourceFactory::Create::__anon6b86a8540302

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 384 · function

```
DeltaFactories::FCloudChunkSourceFactory::Create::__anon6b86a8540302(const FGuid& LostChunk)
```

Лямбда AST · строки 384–386

```
383 Захват лямбды — [CloudChunkSource]
385 Вызывает CloudChunkSource->AddRepeatRequirement(LostChunk)
```

<a id="sym-1498828"></a>

## BuildPatchServices::FChunkMatchStomper::FChunkMatchStomper

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 413 · function

```
BuildPatchServices::FChunkMatchStomper::FChunkMatchStomper(const FBuildPatchAppManifest & InManifestA,const FBuildPatchAppManifest & InManifestB)
```

AST · строки 413–422

```
414 Инициализирует — : ManifestA(InManifestA) , ManifestB(InManifestB) , BuildAFiles(ListHelpers::GetFileList(ManifestA)) , BuildBFiles(ListHelpers::GetFileList(ManifestB)) , bExpectsMoreData(true) , ThreadTrigger(FPlatformProcess::GetSynchEventFromPool(true))
421 Записывает в FileManifestListFuture значение Async(EAsyncExecution::Thread, [this]() { return AsyncRun(); })
```

<a id="sym-1498829"></a>

## BuildPatchServices::FChunkMatchStomper::FChunkMatchStomper::__anon6b86a8540402

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 421 · function

```
BuildPatchServices::FChunkMatchStomper::FChunkMatchStomper::__anon6b86a8540402()
```

Лямбда AST · строки 421–421

```
421 Захват лямбды — [this]
421 Возвращает AsyncRun()
```

<a id="sym-1498830"></a>

## BuildPatchServices::FChunkMatchStomper::~FChunkMatchStomper

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 424 · function

```
BuildPatchServices::FChunkMatchStomper::~FChunkMatchStomper()
```

AST · строки 424–431

```
427 Записывает в bExpectsMoreData значение false
428 Вызывает ThreadTrigger->Trigger()
429 Вызывает FileManifestListFuture.Wait()
430 Вызывает FPlatformProcess::ReturnSynchEventToPool(ThreadTrigger)
```

<a id="sym-1498831"></a>

## BuildPatchServices::FChunkMatchStomper::AsyncRun

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 433 · function

```
FFileManifestList BuildPatchServices::FChunkMatchStomper::AsyncRun()
```

AST с фрагментами · строки 433–490

```
435 Объявляет — FChunkSearcher SearcherB(ManifestB);
436 Объявляет — TSet<FChunkSearcher::FFileNode*> UpdatedFiles;
439 Объявляет — FChunkSearcher::FFileDListNode* FileBNode = SearcherB.GetHead();
440 Цикл с условием — while (FileBNode)
442   Объявляет — FChunkSearcher::FChunkDListNode* ChunkBNode = FileBNode->GetValue().ChunkParts.GetHead();
443   Цикл с условием — while (ChunkBNode)
445     Если (ManifestA.GetChunkInfo(ChunkBNode->GetValue().ChunkPart.Guid) == nullptr)
447       Вызывает ChunkBNode->GetValue().ChunkPart.Guid.Invalidate()
449     Записывает в ChunkBNode значение ChunkBNode->GetNextNode()
451   Записывает в FileBNode значение FileBNode->GetNextNode()
454 Объявляет — bool bHasNewMatch = false;
455 Объявляет — FNewMatch NewMatch;
456 Цикл с условием — while ((bHasNewMatch = NewMatchQueue.Dequeue(NewMatch), bHasNewMatch) || bExpectsMoreData)
458   Если (bHasNewMatch)
460     Объявляет — const TArray<FChunkPart>& NewChunkParts = NewMatch.Get<0>();
461     Объявляет — const FBlockStructure& BuildBStructure = NewMatch.Get<1>();
462     Объявляет — uint64 ByteCount = 0;
463     Перебор — for (const FChunkPart& NewChunkPart : NewChunkParts)
465       Объявляет — FBlockStructure PartStructure;
466       Вызывает BuildBStructure.SelectSerialBytes(ByteCount, NewChunkPart.Size, PartStructure)
467       Вызывает DeltaOptimiseHelpers::StompChunkPart(NewChunkPart, PartStructure, SearcherB, UpdatedFiles)
468       Обновляет ByteCount операцией += с NewChunkPart.Size
471   Иначе
473     Вызывает ThreadTrigger->Wait(1000)
474     Вызывает ThreadTrigger->Reset()
479 Вызывает ClobberAllKnownChunks(SearcherB, UpdatedFiles)
482 Записывает в FileBNode значение SearcherB.GetHead()
483 Цикл с условием — while (FileBNode)
485   Вызывает MergeAdjacentChunkParts(FileBNode->GetValue().ChunkParts)
486   Записывает в FileBNode значение FileBNode->GetNextNode()
489 Возвращает SearcherB.BuildNewFileManifestList()
```

<a id="sym-1498832"></a>

## BuildPatchServices::FChunkMatchStomper::ReplaceChunkReferences

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 492 · function

```
void BuildPatchServices::FChunkMatchStomper::ReplaceChunkReferences(const TArray<FChunkPart> & NewChunkReferences,const FBlockStructure & BuildBStructure)
```

AST · строки 492–497

```
494 Вызывает checkf(bExpectsMoreData, TEXT("You can't provide more data after collecting the result."))
495 Вызывает NewMatchQueue.Enqueue(FNewMatch{NewChunkReferences, BuildBStructure})
496 Вызывает ThreadTrigger->Trigger()
```

<a id="sym-1498833"></a>

## BuildPatchServices::FChunkMatchStomper::GetNewFileManifests

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 499 · function

```
FFileManifestList BuildPatchServices::FChunkMatchStomper::GetNewFileManifests()
```

AST · строки 499–504

```
501 Записывает в bExpectsMoreData значение false
502 Вызывает ThreadTrigger->Trigger()
503 Возвращает FileManifestListFuture.Get()
```

<a id="sym-1498834"></a>

## BuildPatchServices::FChunkMatchStomper::ClobberAllKnownChunks

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 507 · function

```
void BuildPatchServices::FChunkMatchStomper::ClobberAllKnownChunks(FChunkSearcher & ChunkSearcher,TSet<FChunkSearcher::FFileNode * > & UpdatedFiles)
```

AST · строки 507–532

```
509 Объявляет — uint64 BuildFileFirst = 0;
510 Объявляет — uint64 ChunkPartFirst = 0;
511 Перебор — for (const FString& BuildFilename : BuildBFiles)
513   Объявляет — const FFileManifest* FileManifest = ManifestB.GetFileManifest(BuildFilename);
514   Вызывает check(FileManifest != nullptr)
515   Объявляет — const FBlockRange FileRange = FBlockRange::FromFirstAndSize(BuildFileFirst, FileManifest->FileSize);
516   Если (FileRange.GetSize() > 0)
518     Записывает в ChunkPartFirst значение FileRange.GetFirst()
519     Перебор — for (const FChunkPart& ChunkPart : FileManifest->ChunkParts)
521       Объявляет — const FBlockRange ChunkPartRange = FBlockRange::FromFirstAndSize(ChunkPartFirst, ChunkPart.Size);
522       Если (ManifestA.GetChunkInfo(ChunkPart.Guid) != nullptr)
524         Вызывает DeltaOptimiseHelpers::StompChunkPart(ChunkPart, FBlockStructure(ChunkPartRange.GetFirst(), ChunkPartRange.GetSize()), ChunkSearcher, UpdatedFiles)
526       Обновляет ChunkPartFirst операцией += с ChunkPartRange.GetSize()
529   Вызывает check(ChunkPartFirst == (BuildFileFirst + FileRange.GetSize()))
530   Обновляет BuildFileFirst операцией += с FileRange.GetSize()
```

<a id="sym-1498835"></a>

## BuildPatchServices::FChunkMatchStomper::MergeAdjacentChunkParts

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 534 · function

```
void BuildPatchServices::FChunkMatchStomper::MergeAdjacentChunkParts(FChunkSearcher::FChunkDList & ChunkParts)
```

AST · строки 534–594

```
536 Объявляет — FChunkSearcher::FChunkDListNode* ChunkNode = ChunkParts.GetHead();
537 Цикл с условием — while (ChunkNode)
539   Объявляет — FChunkSearcher::FChunkDListNode* NextChunkNode = ChunkNode->GetNextNode();
540   Цикл с условием — while (NextChunkNode)
543     Вызывает check((ChunkNode->GetValue().BuildRange.GetLast() + 1) == NextChunkNode->GetValue().BuildRange.GetFirst())
544     Объявляет — FChunkPart& ThisChunkPart = ChunkNode->GetValue().ChunkPart;
545     Объявляет — FChunkPart& NextChunkPart = NextChunkNode->GetValue().ChunkPart;
546     Объявляет — const FBlockRange LastMatchPartRange = FBlockRange::FromFirstAndSize(ThisChunkPart.Offset, ThisChunkPart.Size);
547     Объявляет — const FBlockRange ThisMatchPartRange = FBlockRange::FromFirstAndSize(NextChunkPart.Offset, NextChunkPart.Size);
548     Объявляет — const bool bBothInvalid = !NextChunkPart.Guid.IsValid() && !ThisChunkPart.Guid.IsValid();
549     Объявляет — const bool bBothSamePadding = ThisChunkPart.IsPadding() && NextChunkPart.IsPadding() && ThisChunkPart.GetPaddingByte() == NextChunkPart.GetPaddingByte();
550     Объявляет — const bool bSameChunk = NextChunkPart.Guid == ThisChunkPart.Guid;
551     Объявляет — const bool bAdjacentData = (LastMatchPartRange.GetLast() + 1) == ThisMatchPartRange.GetFirst();
552     Объявляет — bool bMerged = false;
553     Объявляет — FChunkSearcher::FChunkDListNode* NextNextChunkNode = NextChunkNode->GetNextNode();
554     Если (bBothInvalid)
556       Объявляет — const uint64 TotalSize = NextChunkNode->GetValue().BuildRange.GetSize() + ChunkNode->GetValue().BuildRange.GetSize();
557       Если (TotalSize < TNumericLimits<uint32>::Max())
559         Записывает в ThisChunkPart.Size значение TotalSize
560         Записывает в ChunkNode->GetValue().BuildRange значение FBlockRange::FromFirstAndSize(ChunkNode->GetValue().BuildRange.GetFirst(), TotalSize)
561         Вызывает ChunkParts.RemoveNode(NextChunkNode)
562         Записывает в bMerged значение true
565     Иначе
565       Если (bBothSamePadding)
567         Объявляет — const uint64 TotalSize = NextChunkNode->GetValue().BuildRange.GetSize() + ChunkNode->GetValue().BuildRange.GetSize();
568         Если (TotalSize < PaddingChunk::ChunkSize)
570           Записывает в ThisChunkPart.Offset значение 0
571           Записывает в ThisChunkPart.Size значение TotalSize
572           Записывает в ChunkNode->GetValue().BuildRange значение FBlockRange::FromFirstAndSize(ChunkNode->GetValue().BuildRange.GetFirst(), TotalSize)
573           Вызывает ChunkParts.RemoveNode(NextChunkNode)
574           Записывает в bMerged значение true
577       Иначе
577         Если (bSameChunk && bAdjacentData)
579           Объявляет — const FBlockRange MergedPartRange = FBlockRange::FromMerge(ThisMatchPartRange, LastMatchPartRange);
580           Записывает в ThisChunkPart.Offset значение MergedPartRange.GetFirst()
581           Записывает в ThisChunkPart.Size значение MergedPartRange.GetSize()
582           Записывает в ChunkNode->GetValue().BuildRange значение FBlockRange::FromMerge(ChunkNode->GetValue().BuildRange, NextChunkNode->GetValue().BuildRange)
583           Вызывает ChunkParts.RemoveNode(NextChunkNode)
584           Записывает в bMerged значение true
586     Если (!bMerged)
588       Записывает в ChunkNode значение NextChunkNode
590     Записывает в NextChunkNode значение NextNextChunkNode
592   Записывает в ChunkNode значение NextChunkNode
```

<a id="sym-1498836"></a>

## BuildPatchServices::FDeltaScannerEntry::FDeltaScannerEntry

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 613 · function

```
BuildPatchServices::FDeltaScannerEntry::FDeltaScannerEntry()
```

AST · строки 613–617

```
614 Инициализирует — : bIsFinalScanner(false) , bWasFork(false) , Offset(0)
617 Пустое тело функции.
```

<a id="sym-1498837"></a>

## BuildPatchServices::FChunkDeltaOptimiser::FChunkDeltaOptimiser

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 632 · prototype

```
BuildPatchServices::FChunkDeltaOptimiser::FChunkDeltaOptimiser(FChunkDeltaOptimiserConfiguration InConfiguration)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498850)

<a id="sym-1498838"></a>

## BuildPatchServices::FChunkDeltaOptimiser::~FChunkDeltaOptimiser

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 633 · prototype

```
BuildPatchServices::FChunkDeltaOptimiser::~FChunkDeltaOptimiser()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498851)

<a id="sym-1498839"></a>

## BuildPatchServices::FChunkDeltaOptimiser::Run

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 636 · prototype

```
bool BuildPatchServices::FChunkDeltaOptimiser::Run()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498852)

Комментарий исходника

```
IChunkDeltaOptimiser interface begin.
```

<a id="sym-1498840"></a>

## BuildPatchServices::FChunkDeltaOptimiser::OnChunkFileWritten

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 637 · prototype

```
FOnChunkFileWritten & BuildPatchServices::FChunkDeltaOptimiser::OnChunkFileWritten()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498854)

<a id="sym-1498841"></a>

## BuildPatchServices::FChunkDeltaOptimiser::OnDeltaFileWritten

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 638 · prototype

```
FOnDeltaFileWritten & BuildPatchServices::FChunkDeltaOptimiser::OnDeltaFileWritten()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498855)

<a id="sym-1498842"></a>

## BuildPatchServices::FChunkDeltaOptimiser::AsyncRun

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 651 · prototype

```
TArray<FString> BuildPatchServices::FChunkDeltaOptimiser::AsyncRun()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498858)

<a id="sym-1498843"></a>

## BuildPatchServices::FChunkDeltaOptimiser::BroadcastChunkFile

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 652 · prototype

```
void BuildPatchServices::FChunkDeltaOptimiser::BroadcastChunkFile(const FString & FullFilePath,const FMD5Hash & MD5Hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1498844"></a>

## BuildPatchServices::FChunkDeltaOptimiser::BroadcastDelta

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 653 · prototype

```
void BuildPatchServices::FChunkDeltaOptimiser::BroadcastDelta(const FString & FullFilePath,const FMD5Hash & MD5Hash,const FSHAHash & SHA1Hash)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498865)

<a id="sym-1498845"></a>

## BuildPatchServices::FChunkDeltaOptimiser::FetchManifest

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 654 · prototype

```
TFuture<FFetchResult> BuildPatchServices::FChunkDeltaOptimiser::FetchManifest(const FString & ManifestUri)
```

Реализация для этой записи пока не установлена.

<a id="sym-1498846"></a>

## BuildPatchServices::FChunkDeltaOptimiser::HandleDownloadComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 655 · prototype

```
void BuildPatchServices::FChunkDeltaOptimiser::HandleDownloadComplete(int32 RequestId,const FDownloadRef & Download,TSharedRef<TPromise<FFetchResult>,ESPMode::ThreadSafe> Promise)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498868)

<a id="sym-1498847"></a>

## BuildPatchServices::FChunkDeltaOptimiser::GetDesiredBytes

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 656 · prototype

```
FBlockStructure BuildPatchServices::FChunkDeltaOptimiser::GetDesiredBytes(const FBuildPatchAppManifestPtr & Manifest,const TSet<FGuid> & Chunks)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498870)

<a id="sym-1498848"></a>

## BuildPatchServices::FChunkDeltaOptimiser::BuildOptimisedDeltaConfig

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 657 · prototype

```
FOptimisedDeltaConfiguration BuildPatchServices::FChunkDeltaOptimiser::BuildOptimisedDeltaConfig(FBuildPatchAppManifestPtr SourceManifest,FBuildPatchAppManifestRef DestinationManifest,const TArray<FString> & DownloadCloudDirectories,const FString & FilenameTrailer)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498856)

<a id="sym-1498849"></a>

## BuildPatchServices::FChunkDeltaOptimiser::BuildOptimisedDeltaDependencies

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 658 · prototype

```
FOptimisedDeltaDependencies BuildPatchServices::FChunkDeltaOptimiser::BuildOptimisedDeltaDependencies(TSharedRef<IUriProvider,ESPMode::ThreadSafe> UriProvider)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498857)

<a id="sym-1498850"></a>

## BuildPatchServices::FChunkDeltaOptimiser::FChunkDeltaOptimiser

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 684 · function

```
BuildPatchServices::FChunkDeltaOptimiser::FChunkDeltaOptimiser(FChunkDeltaOptimiserConfiguration InConfiguration)
```

AST · строки 684–703

```
685 Инициализирует — : Configuration(MoveTemp(InConfiguration)) , CoreTicker(FTSTicker::GetCoreTicker()) , DownloadProgressDelegate() , FileSystem(FFileSystemFactory::Create()) , Crypto(FCryptoFactory::Create()) , HttpManager(FHttpManagerFactory::Create()) , ChunkDataSizeProvider(FChunkDataSizeProviderFactory::Create({})) , DownloadSpeedRecorder(FSpeedRecorderFactory::Create()) , InstallerAnalytics(FInstallerAnalyticsFactory::Create(nullptr)) , DownloadServiceStatistics(FDownloadServiceStatisticsFactory::Create(DownloadSpeedRecorder, ChunkDataSizeProvider, InstallerAnalytics)) , DownloadService(FDownloadServiceFactory::Create(HttpManager, FileSystem, DownloadServiceStatistics, InstallerAnalytics)) , MessagePumpA(FMessagePumpFactory::Create()) , MessagePumpB(FMessagePumpFactory::Create()) , StatsCollector(FStatsCollectorFactory::Create()) , MessageHandlersA(Configuration.MessageHandlersA) , MessageHandlersB(Configuration.MessageHandlersB) , bShouldRun(true)
702 Пустое тело функции.
```

<a id="sym-1498851"></a>

## BuildPatchServices::FChunkDeltaOptimiser::~FChunkDeltaOptimiser

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 705 · function

```
BuildPatchServices::FChunkDeltaOptimiser::~FChunkDeltaOptimiser()
```

AST · строки 705–707

```
706 Пустое тело функции.
```

<a id="sym-1498852"></a>

## BuildPatchServices::FChunkDeltaOptimiser::Run

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 709 · function

```
bool BuildPatchServices::FChunkDeltaOptimiser::Run()
```

AST · строки 709–782

```
712 Вызывает FHttpModule::Get()
715 Объявляет — volatile FStatsCollector::FAtomicValue* StatTotalTime = StatsCollector->CreateStat(TEXT("Generation: Total Time"), EStatFormat::Timer);
716 Объявляет — volatile FStatsCollector::FAtomicValue* StatAverageStreamSpeed = StatsCollector->CreateStat(TEXT("Generation: Average stream speed"), EStatFormat::DataSpeed);
717 Объявляет — volatile FStatsCollector::FAtomicValue* StatCurrentStreamSpeed = StatsCollector->CreateStat(TEXT("Generation: Current stream speed"), EStatFormat::DataSpeed);
718 Объявляет — const uint64 StartTime = FStatsCollector::GetCycles();
719 Объявляет — const float SpeedStatOverTimeAverage = TNumericLimits<float>::Max();
720 Объявляет — const float SpeedStatOverTimeCurrent = 10.f;
723 Объявляет — TFuture<TArray<FString>> Thread = Async(EAsyncExecution::Thread, [this](){ return AsyncRun(); });
726 Объявляет — double DeltaTime = 0.0;
727 Объявляет — double LastTime = FPlatformTime::Seconds();
730 Объявляет — float MainsFramerate = 100.0f;
731 Объявляет — const float MainsFrameTime = 1.0f / MainsFramerate;
734 Объявляет — float StatsLoggerTimeSeconds = 10.0f;
735 Вызывает GConfig->GetFloat(TEXT("BuildPatchServices"), TEXT("StatsLoggerTimeSeconds"), StatsLoggerTimeSeconds, GEngineIni)
736 Записывает в StatsLoggerTimeSeconds значение FMath::Clamp<float>(StatsLoggerTimeSeconds, 1.0f, 60.0f)
739 Цикл с условием — while (bShouldRun)
742   Операция — GFrameCounter++
745   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
746   Вызывает FTSTicker::GetCoreTicker().Tick(DeltaTime)
749   Вызывает MessagePumpA->PumpMessages(MessageHandlersA)
750   Вызывает MessagePumpB->PumpMessages(MessageHandlersB)
753   Вызывает GLog->FlushThreadedLogs()
754   Вызывает FStatsCollector::Set(StatTotalTime, FStatsCollector::GetCycles() - StartTime)
755   Вызывает FStatsCollector::Set(StatAverageStreamSpeed, DownloadSpeedRecorder->GetAverageSpeed(SpeedStatOverTimeAverage))
756   Вызывает FStatsCollector::Set(StatCurrentStreamSpeed, DownloadSpeedRecorder->GetAverageSpeed(SpeedStatOverTimeCurrent))
757   Вызывает StatsCollector->LogStats(StatsLoggerTimeSeconds)
760   Вызывает FPlatformProcess::Sleep(FMath::Max<float>(0.0f, MainsFrameTime - (FPlatformTime::Seconds() - LastTime)))
763   Объявляет — const double AppTime = FPlatformTime::Seconds();
764   Записывает в DeltaTime значение AppTime - LastTime
765   Записывает в LastTime значение AppTime
769 Объявляет — TArray<FString> FinalStatLogs = Thread.Get();
770 Вызывает GLog->FlushThreadedLogs()
771 Вызывает FStatsCollector::Set(StatTotalTime, FStatsCollector::GetCycles() - StartTime)
772 Вызывает FStatsCollector::Set(StatAverageStreamSpeed, DownloadSpeedRecorder->GetAverageSpeed(SpeedStatOverTimeAverage))
773 Вызывает FStatsCollector::Set(StatCurrentStreamSpeed, DownloadSpeedRecorder->GetAverageSpeed(SpeedStatOverTimeCurrent))
774 Вызывает StatsCollector->LogStats()
775 Перебор — for (const FString& LogLine : FinalStatLogs)
777   Вызывает UE_LOGF(LogChunkDeltaOptimiser, Display, "%ls", *LogLine)
781 Возвращает bSuccess
```

<a id="sym-1498853"></a>

## BuildPatchServices::FChunkDeltaOptimiser::Run::__anon6b86a8540502

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 723 · function

```
BuildPatchServices::FChunkDeltaOptimiser::Run::__anon6b86a8540502()
```

Лямбда AST · строки 723–723

```
723 Захват лямбды — [this]
723 Возвращает AsyncRun()
```

<a id="sym-1498854"></a>

## BuildPatchServices::FChunkDeltaOptimiser::OnChunkFileWritten

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 784 · function

```
IChunkDeltaOptimiser::FOnChunkFileWritten & BuildPatchServices::FChunkDeltaOptimiser::OnChunkFileWritten()
```

Границы Ctags · строки 784–787

```
786 Возвращает ChunkFileWrittenEvent
```

<a id="sym-1498855"></a>

## BuildPatchServices::FChunkDeltaOptimiser::OnDeltaFileWritten

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 789 · function

```
IChunkDeltaOptimiser::FOnDeltaFileWritten & BuildPatchServices::FChunkDeltaOptimiser::OnDeltaFileWritten()
```

Границы Ctags · строки 789–792

```
791 Возвращает DeltaFileWrittenEvent
```

<a id="sym-1498856"></a>

## BuildPatchServices::FChunkDeltaOptimiser::BuildOptimisedDeltaConfig

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 794 · function

```
FOptimisedDeltaConfiguration BuildPatchServices::FChunkDeltaOptimiser::BuildOptimisedDeltaConfig(FBuildPatchAppManifestPtr SourceManifest,FBuildPatchAppManifestRef DestinationManifest,const TArray<FString> & DownloadCloudDirectories,const FString & FilenameTrailer)
```

AST · строки 794–806

```
797 Объявляет — FOptimisedDeltaConfiguration OptimisedDeltaConfiguration(DestinationManifest);
798 Записывает в OptimisedDeltaConfiguration.SourceManifest значение SourceManifest
799 Записывает в OptimisedDeltaConfiguration.RetriesNumber значение DownloadCloudDirectories.Num()
803 Записывает в OptimisedDeltaConfiguration.DeltaPolicy значение EDeltaPolicy::Expect
804 Записывает в OptimisedDeltaConfiguration.DeltaFilenameTrailer значение FilenameTrailer
805 Возвращает OptimisedDeltaConfiguration
```

<a id="sym-1498857"></a>

## BuildPatchServices::FChunkDeltaOptimiser::BuildOptimisedDeltaDependencies

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 808 · function

```
FOptimisedDeltaDependencies BuildPatchServices::FChunkDeltaOptimiser::BuildOptimisedDeltaDependencies(TSharedRef<IUriProvider,ESPMode::ThreadSafe> UriProvider)
```

AST · строки 808–813

```
810 Объявляет — FOptimisedDeltaDependencies OptimisedDeltaDependencies(MoveTemp(UriProvider));
811 Записывает в OptimisedDeltaDependencies.DownloadService значение DownloadService.Get()
812 Возвращает OptimisedDeltaDependencies
```

<a id="sym-1498858"></a>

## BuildPatchServices::FChunkDeltaOptimiser::AsyncRun

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 815 · function

```
TArray<FString> BuildPatchServices::FChunkDeltaOptimiser::AsyncRun()
```

AST · строки 815–1720

```
817 Объявляет — const FNumberFormattingOptions PercentFormat = FNumberFormattingOptions().SetMaximumFractionalDigits(1).SetMinimumFractionalDigits(1).SetRoundingMode(ERoundingMode::ToZero);
818 Объявляет — TFuture<FFetchResult> FutureManifestResultA = FetchManifest(Configuration.ManifestAUri);
819 Объявляет — TFuture<FFetchResult> FutureManifestResultB = FetchManifest(Configuration.ManifestBUri);
820 Объявляет — FFetchResult ManifestResultA = FutureManifestResultA.Get();
821 Объявляет — FFetchResult ManifestResultB = FutureManifestResultB.Get();
822 Объявляет — TArray<FString> FinalStatLogs;
823 Записывает в bSuccess значение true
824 Если (ManifestResultA.Get<2>() != EFetchResult::Success)
826   Вызывает UE_LOGF(LogChunkDeltaOptimiser, Error, "Could not download ManifestA from %ls.", *Configuration.ManifestAUri)
827   Записывает в bSuccess значение false
829 Если (ManifestResultB.Get<2>() != EFetchResult::Success)
831   Вызывает UE_LOGF(LogChunkDeltaOptimiser, Error, "Could not download ManifestB from %ls.", *Configuration.ManifestBUri)
832   Записывает в bSuccess значение false
834 Объявляет — const FBuildPatchAppManifestPtr& ManifestA = ManifestResultA.Get<0>();
835 Объявляет — const FBuildPatchAppManifestPtr& ManifestB = ManifestResultB.Get<0>();
836 Если (bSuccess)
838   Объявляет — TSet<FGuid> AvailableSecrets;
839   Вызывает Configuration.EncryptionSecrets.GetKeys(AvailableSecrets)
840   Объявляет — TSet<FGuid> NecessaryEncryptionSecrets;
841   Вызывает NecessaryEncryptionSecrets.Append(ManifestA->GetNecessaryEncryptionSecretIds())
842   Вызывает NecessaryEncryptionSecrets.Append(ManifestB->GetNecessaryEncryptionSecretIds())
843   Объявляет — TSet<FGuid> MissingSecrets = NecessaryEncryptionSecrets.Difference(AvailableSecrets);
844   Если (MissingSecrets.Num() > 0)
846     Вызывает UE_LOGF(LogChunkDeltaOptimiser, Error, "Cannot continue without all necessary secret keys.")
847     Перебор — for (const FGuid& SecretId : MissingSecrets)
849       Вызывает UE_LOGF(LogChunkDeltaOptimiser, Error, "    Missing secret with ID: %ls", *SecretId.ToString())
851     Записывает в bSuccess значение false
854 Если (bSuccess)
856   Вызывает UE_LOGF(LogChunkDeltaOptimiser, Display, "Running optimisation for patching %ls -> %ls", *ManifestA->GetVersionString(), *ManifestB->GetVersionString())
857   Объявляет — FProcessTimer ProcessTimer;
858   Объявляет — FProcessTimer ChunkingTimer;
859   Объявляет — FProcessTimer ScanningTimer;
860   Вызывает ProcessTimer.Start()
862   Объявляет — TSet<FGuid> ChunksA;
863   Объявляет — TSet<FGuid> ChunksB;
864   Вызывает ManifestA->GetDataList(ChunksA)
865   Вызывает ManifestB->GetDataList(ChunksB)
868   Объявляет — const TCHAR* ManifestAChunkSubdir = ManifestVersionHelpers::GetChunkSubdir(ManifestA->ManifestMeta.FeatureLevel);
869   Объявляет — const TCHAR* ManifestBChunkSubdir = ManifestVersionHelpers::GetChunkSubdir(ManifestB->ManifestMeta.FeatureLevel);
870   Объявляет — const bool bUsingDifferentChunkSubdir = ManifestAChunkSubdir != ManifestBChunkSubdir;
871   Объявляет — const bool bIsDowngrade = ManifestB->ManifestMeta.FeatureLevel < ManifestA->ManifestMeta.FeatureLevel;
872   Если (bUsingDifferentChunkSubdir && bIsDowngrade)
874     Вызывает UE_LOGF(LogChunkDeltaOptimiser, Error, "Destination manifest does not support source manifest's FeatureLevel (%ls [%d] -> %ls [%d]).", LexToString(ManifestA->ManifestMeta.FeatureLevel), (int32)ManifestA->ManifestMeta.FeatureLevel, LexToString(ManifestB->ManifestMeta.FeatureLevel), (int32)ManifestB->ManifestMeta.FeatureLevel)
875     Записывает в bSuccess значение false
879   Объявляет — const uint32 OutputChunkSize = ManifestB->ManifestMeta.FeatureLevel >= EFeatureLevel::VariableSizeChunks ? Configuration.OutputChunkSize : 1024*1024;
880   Если (Configuration.OutputChunkSize != OutputChunkSize)
882     Вызывает UE_LOGF(LogChunkDeltaOptimiser, Log, "Destination manifest does not support EFeatureLevel::VariableSizeChunks, reverting OutputChunkSize to %u.", OutputChunkSize)
886   Объявляет — TArray<FString> DownloadCloudDirectories(Configuration.DownloadCloudDirectories);
887   Вызывает DownloadCloudDirectories.Add(Configuration.OutputCloudDirectory)
890   Объявляет — TSharedRef<IUriProvider, ESPMode::ThreadSafe> UriProvider = FUriProviderFactory::Create(MessagePumpB.Get(), Configuration.DownloadCloudDirectories);
891   Объявляет — FOptimisedDeltaDependencies OptimisedDeltaDependencies = BuildOptimisedDeltaDependencies(MoveTemp(UriProvider));
892   Объявляет — TSharedRef<IOptimisedDelta> OptimisedDelta = FOptimisedDeltaFactory::Create(BuildOptimisedDeltaConfig(ManifestA, ManifestB.ToSharedRef(), DownloadCloudDirectories, Configuration.DeltaFilenameTrailer), MoveTemp(OptimisedDeltaDependencies));
894   Объявляет — const FString RelativeDeltaFilename = FBuildPatchUtils::GetChunkDeltaFilename(*ManifestA.Get(), *ManifestB.Get(), Configuration.DeltaFilenameTrailer);
895   Объявляет — const FString OutputDeltaFilename = Configuration.OutputCloudDirectory / RelativeDeltaFilename;
897   Объявляет — const IOptimisedDelta::FResultValueOrError& OptimisedDeltaResult = OptimisedDelta->GetResult();
900   Если (OptimisedDeltaResult.HasError() && OptimisedDeltaResult.GetError() == DownloadErrorCodes::UnserialisableDeltaFile)
902     Вызывает UE_LOGF(LogChunkDeltaOptimiser, Error, "Optimised delta completed previously but could not be loaded %ls.", *RelativeDeltaFilename)
903     Вызывает UE_LOGF(LogChunkDeltaOptimiser, Error, "This file should be deleted as it will cause patching errors.")
904     Записывает в bSuccess значение false
907   Объявляет — const bool bDeltaPreviouslyCompleted = OptimisedDeltaResult.IsValid() && OptimisedDeltaResult.GetValue() != ManifestB;
908   Объявляет — FBuildPatchAppManifest DeltaManifest;
909   Объявляет — int32 LoadedDeltaSize = INDEX_NONE;
910   Если (bSuccess && bDeltaPreviouslyCompleted)
912     Вызывает FinalStatLogs.Add(FString::Printf(TEXT("** Chunk delta optimisation already completed for provided manifests. **")))
913     Вызывает FinalStatLogs.Add(FString::Printf(TEXT("Loaded optimised delta file %s"), *RelativeDeltaFilename))
914     Записывает в DeltaManifest значение *OptimisedDelta->GetResult().GetValue()
915     Записывает в LoadedDeltaSize значение OptimisedDelta->GetMetaDownloadSize()
919   Объявляет — TSet<FString> TagsA, TagsB;
920   Вызывает ManifestA->GetFileTagList(TagsA)
921   Вызывает ManifestB->GetFileTagList(TagsB)
922   Объявляет — const uint64 OriginalUnknownCompressedBytes = (uint64)ManifestB->GetDeltaDownloadSize(TagsB, ManifestA.ToSharedRef(), TagsA);
923   Объявляет — bool bOverAbortThreshold = false;
924   Если (Configuration.DiffAbortThreshold)
926     Объявляет — const FDiffAbortThreshold DiffAbortThreshold = DeltaOptimiseHelpers::ClampToSaneMinBasedOnActualBinarySize(FinalStatLogs, *Configuration.DiffAbortThreshold, ManifestB->GetBuildSize());
927     Объявляет — const DeltaOptimiseHelpers::FAbsoluteAndPercentage AbsoluteAndPercentage = DeltaOptimiseHelpers::RecalculateAsAbsoluteAndPercentage(DiffAbortThreshold, ManifestB->GetBuildSize());
928     Записывает в bOverAbortThreshold значение OriginalUnknownCompressedBytes >= AbsoluteAndPercentage.Absolute
929     Если (!bDeltaPreviouslyCompleted && bOverAbortThreshold)
931       Объявляет — const uint64 OriginalUnknownCompressedBytesInPercentage = DeltaOptimiseHelpers::AsPercentageOf({ OriginalUnknownCompressedBytes, EDiffAbortThresholdUnits::Absolute }, ManifestB->GetBuildSize());
932       Вызывает FinalStatLogs.Add(FString::Printf(TEXT("** Aborting delta optimisation due to original delta over the %s threshold. **"), *LexToString(DiffAbortThreshold.Unit)))
933       Вызывает FinalStatLogs.Add(FString::Printf(TEXT("%llu >= %llu Bytes (or in percentage %llu%% >= %llu%%)"), OriginalUnknownCompressedBytes, AbsoluteAndPercentage.Absolute, OriginalUnknownCompressedBytesInPercentage, AbsoluteAndPercentage.Percentage))
939   Объявляет — const bool bIsLessThanWindowSize = OriginalUnknownCompressedBytes < (int32)Configuration.ScanWindowSize;
940   Если (!bDeltaPreviouslyCompleted && bIsLessThanWindowSize)
942     Вызывает FinalStatLogs.Add(FString::Printf(TEXT("** Aborting delta optimisation due to original delta less than scan window size. **")))
943     Вызывает FinalStatLogs.Add(FString::Printf(TEXT("%llu < %u"), OriginalUnknownCompressedBytes, Configuration.ScanWindowSize))
947   Объявляет — FBlockStructure ManifestADesiredBytes = GetDesiredBytes(ManifestA, ChunksA.Difference(ChunksB));
948   Объявляет — FBlockStructure ManifestBDesiredBytes = GetDesiredBytes(ManifestB, ChunksB.Difference(ChunksA));
949   Объявляет — const uint64 ManifestAStreamSize = BlockStructureHelpers::CountSize(ManifestADesiredBytes);
950   Объявляет — const uint64 ManifestBStreamSize = BlockStructureHelpers::CountSize(ManifestBDesiredBytes);
952   Объявляет — const bool bIsManifestASizeLessThanWindowsSize = ManifestAStreamSize < (int32)Configuration.ScanWindowSize;
953   Если (!bDeltaPreviouslyCompleted && bIsManifestASizeLessThanWindowsSize)
955     Вызывает FinalStatLogs.Add(FString::Printf(TEXT("** Aborting delta optimisation due to manifest A size less than scan window size. **")))
956     Вызывает FinalStatLogs.Add(FString::Printf(TEXT("%llu < %u"), ManifestAStreamSize, Configuration.ScanWindowSize))
959   Объявляет — const bool bIsManifestBSizeLessThanWindowsSize = ManifestBStreamSize < (int32)Configuration.ScanWindowSize;
960   Если (!bDeltaPreviouslyCompleted && bIsManifestBSizeLessThanWindowsSize)
962     Вызывает FinalStatLogs.Add(FString::Printf(TEXT("** Aborting delta optimisation due to manifest B size less than scan window size. **")))
963     Вызывает FinalStatLogs.Add(FString::Printf(TEXT("%llu < %u"), ManifestBStreamSize, Configuration.ScanWindowSize))
966   Объявляет — const bool bRunProcess = bSuccess && !bDeltaPreviouslyCompleted && !bOverAbortThreshold && !bIsLessThanWindowSize && !bIsManifestBSizeLessThanWindowsSize && !bIsManifestASizeLessThanWindowsSize;
967   Если (bRunProcess)
970     Объявляет — TUniquePtr<ICloudChunkSourceStat> CloudChunkSourceStat(FCloudChunkSourceStatFactory::Create(StatsCollector.Get()));
971     Объявляет — TUniquePtr<IChunkDataSerialization> ChunkDataSerializationReader(FChunkDataSerializationFactory::Create(FileSystem.Get(), Crypto.Get(), { ManifestB->ManifestMeta.FeatureLevel, Configuration.EncryptionSecrets, ManifestB->GetEncryptionSecretId() /* UE5 MERGE TODO : , CloudChunkSourceStat.Get()*/ }));
972     Объявляет — TUniquePtr<DeltaFactories::FChunkReferenceTrackerFactory> ChunkReferenceTrackerFactory(new DeltaFactories::FChunkReferenceTrackerFactory());
973     Объявляет — TUniquePtr<IBuildManifestSet> SetA(FBuildManifestSetFactory::Create({ FInstallerAction::MakeInstall(ManifestA.ToSharedRef()) }));
974     Объявляет — TUniquePtr<IBuildManifestSet> SetB(FBuildManifestSetFactory::Create({ FInstallerAction::MakeInstall(ManifestB.ToSharedRef()) }));
975     Объявляет — DeltaFactories::FCloudChunkSourceFactoryShared CloudChunkSourceFactorySharedA;
976     Записывает в CloudChunkSourceFactorySharedA.FileSystem значение FileSystem.Get()
977     Записывает в CloudChunkSourceFactorySharedA.DownloadService значение DownloadService.Get()
978     Записывает в CloudChunkSourceFactorySharedA.ChunkDataSerialization значение ChunkDataSerializationReader.Get()
979     Записывает в CloudChunkSourceFactorySharedA.MessagePump значение MessagePumpA.Get()
980     Записывает в CloudChunkSourceFactorySharedA.ManifestSet значение SetA.Get()
981     Записывает в CloudChunkSourceFactorySharedA.CloudChunkSourceStat значение CloudChunkSourceStat.Get()
982     Объявляет — DeltaFactories::FCloudChunkSourceFactoryShared CloudChunkSourceFactorySharedB;
983     Записывает в CloudChunkSourceFactorySharedB.FileSystem значение FileSystem.Get()
984     Записывает в CloudChunkSourceFactorySharedB.DownloadService значение DownloadService.Get()
985     Записывает в CloudChunkSourceFactorySharedB.ChunkDataSerialization значение ChunkDataSerializationReader.Get()
986     Записывает в CloudChunkSourceFactorySharedB.MessagePump значение MessagePumpB.Get()
987     Записывает в CloudChunkSourceFactorySharedB.ManifestSet значение SetB.Get()
988     Записывает в CloudChunkSourceFactorySharedB.CloudChunkSourceStat значение CloudChunkSourceStat.Get()
989     Объявляет — TUniquePtr<DeltaFactories::FCloudChunkSourceFactory> CloudChunkSourceFactoryA(new DeltaFactories::FCloudChunkSourceFactory(Configuration.DownloadCloudDirectories, CloudChunkSourceFactorySharedA));
990     Объявляет — TUniquePtr<DeltaFactories::FCloudChunkSourceFactory> CloudChunkSourceFactoryB(new DeltaFactories::FCloudChunkSourceFactory(Configuration.DownloadCloudDirectories, CloudChunkSourceFactorySharedB));
993     Объявляет — const EAllowShrinking AllowShrinking = EAllowShrinking::No;
994     Объявляет — const uint32 StreamBufferReadSize = Configuration.ScanWindowSize * 32;
995     Объявляет — const uint32 ScannerDataSize = StreamBufferReadSize;
996     Объявляет — TArray<uint8> StreamBuffer;
997     Вызывает StreamBuffer.Reserve(StreamBufferReadSize + Configuration.ScanWindowSize)
1000     Объявляет — FManifestBuildStreamerConfig ManifestAStreamConfig({Configuration.DownloadCloudDirectories, ManifestADesiredBytes});
1001     Объявляет — FManifestBuildStreamerDependencies ManifestAStreamDependencies({ChunkReferenceTrackerFactory.Get(), CloudChunkSourceFactoryA.Get(), StatsCollector.Get(), ManifestA.Get()});
1002     Объявляет — TUniquePtr<IManifestBuildStreamer> ManifestAStream(FBuildStreamerFactory::Create(MoveTemp(ManifestAStreamConfig), MoveTemp(ManifestAStreamDependencies)));
1005     Объявляет — TUniquePtr<IDeltaChunkEnumeration> DeltaChunkEnumeration(FDeltaChunkEnumerationFactory::Create(ManifestAStream.Get(), StatsCollector.Get(), *ManifestA.Get(), Configuration.ScanWindowSize, Configuration.ManifestATagAliases, Configuration.ManifestAIgnoreTags));
1006     Вызывает ChunkingTimer.Start()
1007     Вызывает DeltaChunkEnumeration->Run()
1008     Вызывает ChunkingTimer.Stop()
1010     Если (!DeltaChunkEnumeration->IsSuccess())
1012       Записывает в bShouldRun значение false
1013       Записывает в bSuccess значение false
1014       Вызывает UE_LOGF(LogChunkDeltaOptimiser, Error, "Failed to enumerate chunk data.")
1015       Возвращает FinalStatLogs
1019     Объявляет — volatile int64* StatScannerBacklog = StatsCollector->CreateStat(TEXT("BuildB: Scanner backlog"), EStatFormat::Value);
1020     Объявляет — volatile int64* StatScannerForks = StatsCollector->CreateStat(TEXT("BuildB: Scanner forks"), EStatFormat::Value);
1021     Объявляет — volatile int64* StatScanningTime = StatsCollector->CreateStat(TEXT("BuildB: Scanning time"), EStatFormat::Timer);
1022     Объявляет — volatile int64* StatScanningCompleted = StatsCollector->CreateStat(TEXT("BuildB: Progress"), EStatFormat::Percentage);
1025     Объявляет — TArray<FString> SourceDetailsOutputLines;
1028     Объявляет — FManifestBuildStreamerConfig ManifestBStreamConfig({Configuration.DownloadCloudDirectories, ManifestBDesiredBytes});
1029     Объявляет — FManifestBuildStreamerDependencies ManifestBStreamDependencies({ChunkReferenceTrackerFactory.Get(), CloudChunkSourceFactoryB.Get(), StatsCollector.Get(), ManifestB.Get()});
1030     Объявляет — TUniquePtr<IManifestBuildStreamer> ManifestBStream(FBuildStreamerFactory::Create(MoveTemp(ManifestBStreamConfig), MoveTemp(ManifestBStreamDependencies)));
1033     Вызывает ScanningTimer.Start()
1034     Объявляет — FChunkSearcher FileListSearcher(*ManifestB.Get());
1035     Объявляет — TUniquePtr<FChunkMatchStomper> ChunkMatchStomper(new FChunkMatchStomper(*ManifestA.Get(), *ManifestB.Get()));
1036     Объявляет — const uint32 ScannerOverlapSize = Configuration.ScanWindowSize - 1;
1037     Объявляет — TUniquePtr<IChunkMatchProcessor> ChunkMatchProcessor(FChunkMatchProcessorFactory::Create());
1038     Объявляет — TArray<TUniquePtr<FDeltaScannerEntry>> DataScanners;
1039     Объявляет — int32 NumScannersCreated = 0;
1040     Объявляет — int32 NumScannersRequired = ManifestBStreamSize / (ScannerDataSize - ScannerOverlapSize);
1041     Объявляет — FMeanValue MeanScannerTime(5);
1042     Объявляет — int32 ConsumedBufferData = 0;
1043     Объявляет — uint64 StreamStartPosition = 0;
1044     Вызывает StreamBuffer.SetNumUninitialized(0, AllowShrinking)
1045     Объявляет — const TMap<FDeltaChunkId, FChunkBuildReference>& ChunkBuildReferences = DeltaChunkEnumeration->GetChunkBuildReferences();
1046     Объявляет — uint64 BuildBScanTimer;
1047     Вызывает FStatsCollector::AccumulateTimeBegin(BuildBScanTimer)
1048     Цикл с условием — while (ManifestBStream->IsEndOfData() == false || DataScanners.Num() > 0)
1051       Вызывает check(StreamBuffer.Num() >= ConsumedBufferData)
1052       Объявляет — uint32 BufferDataSize = StreamBuffer.Num() - ConsumedBufferData;
1053       Если (!ManifestBStream->IsEndOfData() && (BufferDataSize < ScannerDataSize))
1056         Если (BufferDataSize > 0)
1058           Объявляет — uint8* const CopyTo = StreamBuffer.GetData();
1059           Объявляет — const uint8* const CopyFrom = &StreamBuffer[ConsumedBufferData];
1060           Вызывает FMemory::Memcpy(CopyTo, CopyFrom, BufferDataSize)
1062         Обновляет StreamStartPosition операцией += с ConsumedBufferData
1063         Записывает в ConsumedBufferData значение 0
1066         Вызывает StreamBuffer.SetNumUninitialized(BufferDataSize + StreamBufferReadSize, AllowShrinking)
1067         Объявляет — const uint32 SizeRead = ManifestBStream->DequeueData(StreamBuffer.GetData() + BufferDataSize, StreamBufferReadSize);
1068         Вызывает StreamBuffer.SetNumUninitialized(BufferDataSize + SizeRead, AllowShrinking)
1069         Записывает в BufferDataSize значение StreamBuffer.Num()
1073       Если (DataScanners.Num() > 0 && DataScanners[0]->Scanner->IsComplete())
1075         Объявляет — FDeltaScannerEntry& ScannerDetails = *DataScanners[0];
1076         Если (!ScannerDetails.bWasFork)
1078           Вызывает MeanScannerTime.AddSample(ScannerDetails.Scanner->GetTimeRunning())
1080         Объявляет — TArray<FChunkMatch> ChunkMatches = ScannerDetails.Scanner->GetResultWhenComplete();
1081         Перебор — for (FChunkMatch& ChunkMatch : ChunkMatches)
1083           Объявляет — FBlockStructure ChunkCBuildBStructure;
1084           Обновляет ChunkMatch.DataOffset операцией += с ScannerDetails.Offset
1085           Вызывает ManifestBDesiredBytes.SelectSerialBytes(ChunkMatch.DataOffset, ChunkMatch.WindowSize, ChunkCBuildBStructure)
1086           Вызывает ChunkMatchProcessor->ProcessMatch(0, ChunkMatch, MoveTemp(ChunkCBuildBStructure))
1088         Объявляет — const FBlockRange ScannerRange = FBlockRange::FromFirstAndSize(ScannerDetails.Offset, ScannerDetails.Data.Num());
1089         Объявляет — const uint64 SafeFlushSize = ScannerDetails.bIsFinalScanner ? ScannerRange.GetLast() + 1 : ScannerRange.GetFirst();
1090         Если (SafeFlushSize > 0)
1092           Вызывает ChunkMatchProcessor->FlushLayer(0, SafeFlushSize)
1094         Вызывает DataScanners.RemoveAt(0)
1098       Объявляет — TArray<FMatchEntry> AcceptedChunkMatches;
1099       Объявляет — const FBlockRange CollectionRange = ChunkMatchProcessor->CollectLayer(0, AcceptedChunkMatches);
1100       Если (CollectionRange.GetSize() > 0)
1102         Перебор — for (FMatchEntry& AcceptedChunkMatch : AcceptedChunkMatches)
1104           Объявляет — const FChunkMatch& ChunkCMatch = AcceptedChunkMatch.ChunkMatch;
1105           Объявляет — const TArray<FChunkPart>& NewChunkReferences = ChunkBuildReferences[ChunkCMatch.ChunkGuid].ChunkParts;
1106           Объявляет — const FBlockStructure& ChunkCBuildBStructure = AcceptedChunkMatch.BlockStructure;
1107           Вызывает ChunkMatchStomper->ReplaceChunkReferences(NewChunkReferences, ChunkCBuildBStructure)
1112       Объявляет — uint32 SizeToScan = FMath::Min(ScannerDataSize, BufferDataSize);
1113       Объявляет — const bool bHasData = SizeToScan == ScannerDataSize || (ManifestBStream->IsEndOfData() && BufferDataSize > 0);
1114       Если (bHasData && !DeltaOptimiseHelpers::ScannerArrayFull(DataScanners))
1116         Объявляет — FDeltaScannerEntry* NewScanner = new FDeltaScannerEntry();
1117         Вызывает NewScanner->Data.Append(StreamBuffer.GetData() + ConsumedBufferData, SizeToScan)
1118         Записывает в NewScanner->Offset значение StreamStartPosition + ConsumedBufferData
1120         Объявляет — FBlockStructure ScannerBuildStructure;
1121         Вызывает ManifestBDesiredBytes.SelectSerialBytes(NewScanner->Offset, SizeToScan, ScannerBuildStructure)
1122         Вызывает DeltaOptimiseHelpers::MakeScannerLocalList(Configuration.ManifestBTagAliases, Configuration.ManifestBIgnoreTags, FileListSearcher, DeltaChunkEnumeration.Get(), ScannerBuildStructure, NewScanner->FilesList)
1124         Вызывает NewScanner->Scanner.Reset(FDeltaScannerFactory::Create(Configuration.ScanWindowSize, NewScanner->Data, NewScanner->FilesList, DeltaChunkEnumeration.Get(), StatsCollector.Get()))
1125         Обновляет ConsumedBufferData операцией += с SizeToScan
1126         Записывает в NewScanner->bIsFinalScanner значение ManifestBStream->IsEndOfData() && ConsumedBufferData >= StreamBuffer.Num()
1127         Если (!NewScanner->bIsFinalScanner)
1129           Обновляет ConsumedBufferData операцией -= с ScannerOverlapSize
1131         Вызывает DataScanners.Emplace(NewScanner)
1132         Операция — ++NumScannersCreated
1136       Если (DataScanners.Num() > 0 && MeanScannerTime.IsReliable() && DeltaOptimiseHelpers::HasUnusedCpu())
1138         Объявляет — FDeltaScannerEntry& DataScannerEntry = *DataScanners[0];
1139         Объявляет — const double TopScannerTime = DataScannerEntry.Scanner->GetTimeRunning();
1140         Объявляет — double DownloadTimeMean;
1141         Объявляет — double DownloadTimeStd;
1142         Вызывает MeanScannerTime.GetValues(DownloadTimeMean, DownloadTimeStd)
1143         Объявляет — const double BreakingPoint = FMath::Max<double>(0.25, DownloadTimeMean + DownloadTimeStd);
1144         Если (TopScannerTime > BreakingPoint && DataScannerEntry.Scanner->SupportsFork())
1146           Записывает в DataScannerEntry.bWasFork значение true
1147           Вызывает FStatsCollector::Accumulate(StatScannerForks, 1)
1148           Объявляет — const FBlockRange UnscannedRange = DataScannerEntry.Scanner->Fork();
1149           Объявляет — const uint64 ForkSize = (UnscannedRange.GetSize() / 2) + 1;
1150           Если (ForkSize < UnscannedRange.GetSize())
1153             Объявляет — const FBlockRange RightFork = FBlockRange::FromFirstAndLast(UnscannedRange.GetLast() - ForkSize, UnscannedRange.GetLast());
1154             Объявляет — FDeltaScannerEntry* NewScanner = new FDeltaScannerEntry();
1155             Вызывает NewScanner->Data.Append(DataScannerEntry.Data.GetData() + RightFork.GetFirst(), RightFork.GetSize())
1156             Записывает в NewScanner->Offset значение DataScannerEntry.Offset + RightFork.GetFirst()
1158             Объявляет — FBlockStructure ScannerBuildStructure;
1159             Вызывает ManifestBDesiredBytes.SelectSerialBytes(NewScanner->Offset, RightFork.GetSize(), ScannerBuildStructure)
1160             Вызывает DeltaOptimiseHelpers::MakeScannerLocalList(Configuration.ManifestBTagAliases, Configuration.ManifestBIgnoreTags, FileListSearcher, DeltaChunkEnumeration.Get(), ScannerBuildStructure, NewScanner->FilesList)
1162             Вызывает NewScanner->Scanner.Reset(FDeltaScannerFactory::Create(Configuration.ScanWindowSize, NewScanner->Data, NewScanner->FilesList, DeltaChunkEnumeration.Get(), StatsCollector.Get()))
1163             Записывает в NewScanner->bIsFinalScanner значение DataScannerEntry.bIsFinalScanner
1164             Записывает в NewScanner->bWasFork значение true
1165             Вызывает DataScanners.EmplaceAt(1, NewScanner)
1168             Объявляет — const FBlockRange LeftFork = FBlockRange::FromFirstAndLast(UnscannedRange.GetFirst(), UnscannedRange.GetFirst() + ForkSize);
1169             Записывает в NewScanner значение new FDeltaScannerEntry()
1170             Вызывает NewScanner->Data.Append(DataScannerEntry.Data.GetData() + LeftFork.GetFirst(), LeftFork.GetSize())
1171             Записывает в NewScanner->Offset значение DataScannerEntry.Offset + LeftFork.GetFirst()
1173             Вызывает ScannerBuildStructure.Empty()
1174             Вызывает ManifestBDesiredBytes.SelectSerialBytes(NewScanner->Offset, LeftFork.GetSize(), ScannerBuildStructure)
1175             Вызывает DeltaOptimiseHelpers::MakeScannerLocalList(Configuration.ManifestBTagAliases, Configuration.ManifestBIgnoreTags, FileListSearcher, DeltaChunkEnumeration.Get(), ScannerBuildStructure, NewScanner->FilesList)
1177             Вызывает NewScanner->Scanner.Reset(FDeltaScannerFactory::Create(Configuration.ScanWindowSize, NewScanner->Data, NewScanner->FilesList, DeltaChunkEnumeration.Get(), StatsCollector.Get()))
1178             Записывает в NewScanner->bIsFinalScanner значение false
1179             Записывает в NewScanner->bWasFork значение true
1180             Вызывает DataScanners.EmplaceAt(1, NewScanner)
1183             Записывает в DataScannerEntry.bIsFinalScanner значение false
1184             Вызывает DataScannerEntry.Data.SetNumUninitialized(UnscannedRange.GetFirst(), EAllowShrinking::No)
1186           Иначе
1189             Вызывает check(ForkSize < UnscannedRange.GetSize())
1194       Объявляет — const double PercentScanned = (double)(NumScannersCreated - DataScanners.Num()) / (double)NumScannersRequired;
1195       Вызывает FStatsCollector::SetAsPercentage(StatScanningCompleted, PercentScanned)
1196       Вызывает FStatsCollector::Set(StatScannerBacklog, DataScanners.Num())
1197       Вызывает FStatsCollector::AccumulateTimeEnd(StatScanningTime, BuildBScanTimer)
1198       Вызывает FStatsCollector::AccumulateTimeBegin(BuildBScanTimer)
1200     Вызывает FStatsCollector::AccumulateTimeEnd(StatScanningTime, BuildBScanTimer)
1201     Вызывает FStatsCollector::SetAsPercentage(StatScanningCompleted, 1.0)
1202     Вызывает ScanningTimer.Stop()
1205     Объявляет — FFileManifestList FileManifestList = ChunkMatchStomper->GetNewFileManifests();
1208     Объявляет — FBlockStructure NewStreamBlocks;
1209     Объявляет — TArray<TTuple<FBlockStructure, FChunkPart>> NewChunks;
1210     Объявляет — uint64 ByteLocation = 0;
1211     Перебор — for (const FFileManifest& FileManifest : FileManifestList.FileList)
1213       Перебор — for (const FChunkPart& ChunkPart : FileManifest.ChunkParts)
1215         Если (ChunkPart.Guid.IsValid() == false)
1217           Объявляет — uint64 PartByteLocation = ByteLocation;
1218           Объявляет — uint64 PartSizeRemaining = ChunkPart.Size;
1219           Цикл с условием — while (PartSizeRemaining > 0)
1222             Если (NewChunks.Num() == 0 || NewChunks.Last().Get<1>().Size >= OutputChunkSize)
1224               Записывает в NewChunks.AddDefaulted_GetRef().Get<1>().Guid значение FGuid::NewGuid()
1227             Объявляет — TTuple<FBlockStructure, FChunkPart>* LastChunkDetail = &NewChunks.Last();
1228             Объявляет — const uint64 NewTotalSize = LastChunkDetail->Get<1>().Size + PartSizeRemaining;
1229             Объявляет — const uint64 ChunkPartConsume = NewTotalSize > OutputChunkSize ? PartSizeRemaining - (NewTotalSize - OutputChunkSize) : PartSizeRemaining;
1230             Вызывает check(PartSizeRemaining >= ChunkPartConsume)
1232             Вызывает NewStreamBlocks.Add(PartByteLocation, ChunkPartConsume, ESearchDir::FromEnd)
1233             Вызывает LastChunkDetail->Get<0>().Add(PartByteLocation, ChunkPartConsume, ESearchDir::FromEnd)
1234             Обновляет LastChunkDetail->Get<1>().Size операцией += с ChunkPartConsume
1235             Обновляет PartByteLocation операцией += с ChunkPartConsume
1236             Обновляет PartSizeRemaining операцией -= с ChunkPartConsume
1239         Обновляет ByteLocation операцией += с ChunkPart.Size
1244     Объявляет — TMap<FGuid, uint32> NewChunkWindowSizes;
1245     Объявляет — TSet<FChunkSearcher::FFileNode*> UpdatedFiles;
1246     Объявляет — FChunkSearcher ManifestSearcher(FileManifestList);
1247     Объявляет — FManifestBuildStreamerConfig UnknownDataStreamConfig({Configuration.DownloadCloudDirectories, NewStreamBlocks});
1248     Объявляет — FManifestBuildStreamerDependencies UnknownDataStreamDependencies({ChunkReferenceTrackerFactory.Get(), CloudChunkSourceFactoryB.Get(), StatsCollector.Get(), ManifestB.Get()});
1249     Объявляет — TUniquePtr<IManifestBuildStreamer> UnknownDataStream(FBuildStreamerFactory::Create(MoveTemp(UnknownDataStreamConfig), MoveTemp(UnknownDataStreamDependencies)));
1250     Объявляет — TUniquePtr<IChunkDataSerialization> ChunkDataSerializationWriter(FChunkDataSerializationFactory::Create(FileSystem.Get(), Crypto.Get(), { ManifestB->ManifestMeta.FeatureLevel, Configuration.EncryptionSecrets, ManifestB->GetEncryptionSecretId() /* UE5 MERGE TODO : , CloudChunkSourceStat.Get()*/ }));
1251     Объявляет — FParallelChunkWriterConfig ChunkWriterConfig = FParallelChunkWriterConfig({5, 5, 50, 8, Configuration.bResaveExistingChunks, Configuration.OutputCloudDirectory, ManifestB->ManifestMeta.FeatureLevel});
1252     Объявляет — TUniquePtr<IParallelChunkWriter> ChunkWriter(FParallelChunkWriterFactory::Create(ChunkWriterConfig, FileSystem.Get(), ChunkDataSerializationWriter.Get(), StatsCollector.Get()));
1254     Объявляет — FTSTicker::FDelegateHandle ChunkWriterPumpHandle;
1255     Вызывает AsyncHelpers::ExecuteOnGameThread<void>([&]() { ChunkWriterPumpHandle = FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([&](float) { ChunkWriter->PumpEvents(); return true; })); }).Wait()
1256     Если (OnChunkFileWritten().IsBound())
1258       Вызывает ChunkWriter->OnChunkFileWritten().AddLambda([this](const FString& FullFilePath, const FMD5Hash& MD5Hash, const FSHAHash& SHA1Hash) { OnChunkFileWritten().Broadcast(FullFilePath, MD5Hash); })
1263     Вызывает ChunkWriter->OnChunkFileWriteFailed().AddLambda([this, ChunkWriterPtr = ChunkWriter.Get()](const FString& FullFilePath) { ChunkWriterPtr->Abort(); })
1266     Объявляет — auto WhenChunkWriterFailed = [&]() { bShouldRun = false; bSuccess = false; UE_LOGF(LogChunkDeltaOptimiser, Error, "Chunk writer aborted"); return FinalStatLogs; };
1273     Вызывает StreamBuffer.SetNumUninitialized(0, AllowShrinking)
1274     Перебор — for (const TTuple<FBlockStructure, FChunkPart>& NewChunk : NewChunks)
1276       Объявляет — const FBlockStructure& NewChunkStructure = NewChunk.Get<0>();
1277       Объявляет — const FChunkPart& NewChunkPart = NewChunk.Get<1>();
1278       Вызывает NewChunkWindowSizes.Add(NewChunkPart.Guid, NewChunkPart.Size)
1280       Вызывает DeltaOptimiseHelpers::StompChunkPart(NewChunkPart, NewChunkStructure, ManifestSearcher, UpdatedFiles)
1283       Объявляет — const FBlockEntry* NewChunkBlock = NewChunkStructure.GetHead();
1284       Вызывает StreamBuffer.SetNumUninitialized(NewChunkPart.Size, AllowShrinking)
1285       Объявляет — uint32 ChunkLocationOffset = 0;
1286       Цикл с условием — while (NewChunkBlock)
1288         Объявляет — const uint32 SizeRead = UnknownDataStream->DequeueData(StreamBuffer.GetData() + ChunkLocationOffset, NewChunkBlock->GetSize());
1289         Вызывает check(SizeRead == NewChunkBlock->GetSize())
1290         Обновляет ChunkLocationOffset операцией += с NewChunkBlock->GetSize()
1291         Записывает в NewChunkBlock значение NewChunkBlock->GetNext()
1293       Вызывает check(ChunkLocationOffset == StreamBuffer.Num())
1296       Вызывает StreamBuffer.SetNumZeroed(OutputChunkSize, AllowShrinking)
1299       Объявляет — const uint64 NewChunkHash = FRollingHash::GetHashForDataSet(StreamBuffer.GetData(), StreamBuffer.Num());
1300       Объявляет — const FSHAHash NewChunkSha = DeltaOptimiseHelpers::GetShaForDataSet(StreamBuffer.GetData(), StreamBuffer.Num());
1303       Если (!ChunkWriter->AddChunkData(StreamBuffer, NewChunkPart.Guid, NewChunkHash, NewChunkSha))
1305         Возвращает WhenChunkWriterFailed()
1311     Операция — struct FGuidSourceInfo { FString File; uint64 FileOffset, Size; uint32 ReadOffset; }
1317     Объявляет — TMap<FGuid, TArray<FGuidSourceInfo>> SourceInfos;
1319     Если (Configuration.SourceDetailsLogFilename.Len())
1321       Объявляет — TArray<FString> SourceFiles;
1322       Вызывает ManifestA->GetFileList(SourceFiles)
1324       Объявляет — TMap<uint64, uint32> ChunkSizes;
1325       Перебор — for (FString& SourceFile : SourceFiles)
1327         Объявляет — const FFileManifest* SourceManifest = ManifestA->GetFileManifest(SourceFile);
1328         Объявляет — uint64 SourceFileOffset = 0;
1329         Объявляет — TSet<FGuid> ChunksInFile;
1331         Перебор — for (const FChunkPart& ChunkPart : SourceManifest->ChunkParts)
1333           Вызывает ChunksInFile.Add(ChunkPart.Guid)
1335           Объявляет — FGuidSourceInfo NewInfo;
1336           Записывает в NewInfo.File значение SourceFile
1337           Записывает в NewInfo.FileOffset значение SourceFileOffset
1338           Записывает в NewInfo.Size значение ChunkPart.Size
1339           Обновляет SourceFileOffset операцией += с ChunkPart.Size
1340           Записывает в NewInfo.ReadOffset значение ChunkPart.Offset
1342           Вызывает SourceInfos.FindOrAdd(ChunkPart.Guid).Add(MoveTemp(NewInfo))
1344           Объявляет — const BuildPatchServices::FChunkInfo* ChunkInfo = ManifestA->GetChunkInfo(ChunkPart.Guid);
1345           Операция — ChunkSizes.FindOrAdd(ChunkInfo->DataSizeUncompressed, 0)++
1348         Вызывает SourceDetailsOutputLines.Add(FString::Printf(TEXT("OldFileChunks: %s"), *SourceFile))
1349         Перебор — for (FGuid& G : ChunksInFile)
1351           Вызывает SourceDetailsOutputLines.Add(FString::Printf(TEXT("    OFC: %s"), *LexToString(G)))
1355       Вызывает SourceDetailsOutputLines.Add(TEXT("Old Build Chunk Size Counts"))
1356       Перебор — for (TPair<uint64, uint32> P : ChunkSizes)
1358         Вызывает SourceDetailsOutputLines.Add(FString::Printf(TEXT("    %s: %s"), *FText::AsNumber(P.Key).ToString(), *FText::AsNumber(P.Value).ToString()))
1364     Если (bUsingDifferentChunkSubdir)
1367       Объявляет — TSet<FGuid> SourceChunkReferences;
1368       Объявляет — FChunkSearcher::FFileDListNode* FileNode = ManifestSearcher.GetHead();
1369       Цикл с условием — while (FileNode)
1371         Объявляет — FChunkSearcher::FChunkDListNode* ChunkNode = FileNode->GetValue().ChunkParts.GetHead();
1372         Цикл с условием — while (ChunkNode)
1374           Если (ManifestA->GetChunkInfo(ChunkNode->GetValue().ChunkPart.Guid) != nullptr)
1376             Вызывает SourceChunkReferences.Add(ChunkNode->GetValue().ChunkPart.Guid)
1378           Записывает в ChunkNode значение ChunkNode->GetNextNode()
1380         Записывает в FileNode значение FileNode->GetNextNode()
1384       Объявляет — TUniquePtr<IChunkReferenceTracker> UpgradeChunkReferenceTracker(ChunkReferenceTrackerFactory->Create(SourceChunkReferences.Array()));
1385       Объявляет — TUniquePtr<ICloudChunkSource> UpgradeCloudChunkSource(CloudChunkSourceFactoryA->Create(UpgradeChunkReferenceTracker.Get()));
1386       Перебор — for (const FGuid& UpgradeChunk : SourceChunkReferences)
1388         Объявляет — const FChunkInfo* UpgradeChunkInfo = ManifestA->GetChunkInfo(UpgradeChunk);
1389         Объявляет — IChunkDataAccess* UpgradeChunkDataAccess = UpgradeCloudChunkSource->Get(UpgradeChunk);
1390         Вызывает checkf(UpgradeChunkDataAccess != nullptr, TEXT("Failed to download chunk from source %s."), *FBuildPatchUtils::GetDataFilename(*ManifestA.Get(), UpgradeChunk))
1391         Объявляет — FScopeLockedChunkData LockedChunkData(UpgradeChunkDataAccess);
1392         Объявляет — TArray<uint8> ChunkDataArray(LockedChunkData.GetData(), LockedChunkData.GetHeader()->DataSizeUncompressed);
1393         Если (!ChunkWriter->AddChunkData(MoveTemp(ChunkDataArray), UpgradeChunk, UpgradeChunkInfo->Hash, UpgradeChunkInfo->ShaHash))
1395           Возвращает WhenChunkWriterFailed()
1397         Вызывает UpgradeChunkReferenceTracker->PopReference(UpgradeChunk)
1402     Объявляет — FSHAHash PaddingChunkSha;
1403     Объявляет — FGuid PaddingChunkId = PaddingChunk::MakePaddingGuid(0);
1404     Вызывает NewChunkWindowSizes.Add(PaddingChunkId, PaddingChunk::ChunkSize)
1405     Вызывает StreamBuffer.SetNumUninitialized(PaddingChunk::ChunkSize)
1406     Вызывает FMemory::Memset(StreamBuffer.GetData(), PaddingChunkId.D, PaddingChunk::ChunkSize)
1407     Вызывает FSHA1::HashBuffer(StreamBuffer.GetData(), PaddingChunk::ChunkSize, PaddingChunkSha.Hash)
1408     Если (!ChunkWriter->AddChunkData(StreamBuffer, PaddingChunkId, FRollingHash::GetHashForDataSet(StreamBuffer.GetData(), PaddingChunk::ChunkSize), PaddingChunkSha))
1410       Возвращает WhenChunkWriterFailed()
1412     Цикл — for (uint32 LoopIdx = 1; LoopIdx <= 255; ++LoopIdx)
1414       Объявляет — const uint8 Byte = LoopIdx & 0xFF;
1415       Записывает в PaddingChunkId.D значение Byte
1416       Вызывает NewChunkWindowSizes.Add(PaddingChunkId, PaddingChunk::ChunkSize)
1417       Вызывает FMemory::Memset(StreamBuffer.GetData(), PaddingChunkId.D, PaddingChunk::ChunkSize)
1418       Вызывает FSHA1::HashBuffer(StreamBuffer.GetData(), PaddingChunk::ChunkSize, PaddingChunkSha.Hash)
1419       Если (!ChunkWriter->AddChunkData(StreamBuffer, PaddingChunkId, FRollingHash::GetHashForDataSet(StreamBuffer.GetData(), PaddingChunk::ChunkSize), PaddingChunkSha))
1421         Возвращает WhenChunkWriterFailed()
1426     Цикл с условием — while (ChunkWriter->GetInFlightChunkCount() > 0 && !ChunkWriter->HasAborted())
1428       Вызывает FPlatformProcess::Sleep(0.01f)
1431     Если (ChunkWriter->HasAborted())
1433       Возвращает WhenChunkWriterFailed()
1437     Если (ChunkWriterPumpHandle.IsValid())
1439       Вызывает AsyncHelpers::ExecuteOnGameThread<void>([&]() { FTSTicker::GetCoreTicker().RemoveTicker(ChunkWriterPumpHandle); }).Wait()
1443     Объявляет — FParallelChunkWriterSummaries ChunkWriterSummaries = ChunkWriter->OnProcessComplete();
1446     Записывает в FileManifestList значение ManifestSearcher.BuildNewFileManifestList()
1447     Цикл — for (auto FileListIterator = FileManifestList.FileList.CreateIterator(); FileListIterator; ++FileListIterator)
1449       Если (ManifestB->IsFileOutdated(ManifestA.ToSharedRef(), (*FileListIterator).Filename) == false)
1451         Вызывает FileListIterator.RemoveCurrent()
1456     Записывает в DeltaManifest.ManifestMeta значение ManifestB->ManifestMeta
1457     Записывает в DeltaManifest.CustomFields значение ManifestB->CustomFields
1458     Записывает в DeltaManifest.FileManifestList значение MoveTemp(FileManifestList)
1459     Объявляет — TSet<FGuid> AddedChunkInfos;
1460     Перебор — for (const FFileManifest& FileManifest : DeltaManifest.FileManifestList.FileList)
1462       Объявляет — TMap<FString, uint64> MatchedBytesFromFile;
1463       Объявляет — TSet<FGuid> GuidsRequiredFromInstall;
1465       Вызывает SourceDetailsOutputLines.Add(FileManifest.Filename)
1467       Объявляет — uint64 CurrentFileOffset = 0;
1468       Перебор — for (const FChunkPart& ChunkPart : FileManifest.ChunkParts)
1470         Если (Configuration.SourceDetailsLogFilename.Len())
1473           Объявляет — const TArray<FGuidSourceInfo>* SourceInfoPtr = SourceInfos.Find(ChunkPart.Guid);
1475           Если (!SourceInfoPtr)
1477             Обновляет MatchedBytesFromFile.FindOrAdd(TEXT("new"), 0) операцией += с ChunkPart.Size
1479           Иначе
1483             Вызывает GuidsRequiredFromInstall.Add(ChunkPart.Guid)
1484             Объявляет — const TArray<FGuidSourceInfo>& SourceInfo = *SourceInfoPtr;
1486             Если (SourceInfo.Num() == 1)
1489               Обновляет MatchedBytesFromFile.FindOrAdd(SourceInfo[0].File, 0) операцией += с ChunkPart.Size
1491               Объявляет — FString LogLine = FString::Printf(TEXT("    %s: [%s size=%d] came from %s at %s+%d read offset %s"), *LexToString(ChunkPart.Guid), *FText::AsNumber(CurrentFileOffset).ToString(), ChunkPart.Size, *SourceInfo[0].File, *FText::AsNumber(SourceInfo[0].FileOffset).ToString(), ChunkPart.Offset, *FText::AsNumber(SourceInfo[0].ReadOffset).ToString());
1493               Вызывает SourceDetailsOutputLines.Add(MoveTemp(LogLine))
1497             Иначе
1500               Обновляет MatchedBytesFromFile.FindOrAdd(TEXT("mul"), 0) операцией += с ChunkPart.Size
1525         Обновляет CurrentFileOffset операцией += с ChunkPart.Size
1527         Объявляет — bool bWasAlreadyInSet = false;
1528         Вызывает AddedChunkInfos.Add(ChunkPart.Guid, &bWasAlreadyInSet)
1529         Если (!bWasAlreadyInSet)
1531           Объявляет — const FChunkInfo* OldChunkInfo = ManifestB->GetChunkInfo(ChunkPart.Guid);
1532           Если (OldChunkInfo != nullptr)
1534             Вызывает DeltaManifest.ChunkDataList.ChunkList.Add(*OldChunkInfo)
1536           Иначе
1538             Записывает в OldChunkInfo значение ManifestA->GetChunkInfo(ChunkPart.Guid)
1539             Если (OldChunkInfo != nullptr)
1541               Вызывает DeltaManifest.ChunkDataList.ChunkList.Add(*OldChunkInfo)
1543             Иначе
1545               Объявляет — FChunkInfo& NewChunkInfo = DeltaManifest.ChunkDataList.ChunkList.AddDefaulted_GetRef();
1546               Записывает в NewChunkInfo.Guid значение ChunkPart.Guid
1547               Записывает в NewChunkInfo.Hash значение ChunkWriterSummaries.ChunkOutputHashes[ChunkPart.Guid]
1548               Записывает в NewChunkInfo.ShaHash значение ChunkWriterSummaries.ChunkOutputShas[ChunkPart.Guid]
1549               Записывает в NewChunkInfo.GroupNumber значение FCrc::MemCrc32(&ChunkPart.Guid, sizeof(FGuid)) % 100
1550               Записывает в NewChunkInfo.DataSizeUncompressed значение NewChunkWindowSizes[ChunkPart.Guid]
1551               Записывает в NewChunkInfo.FileSize значение ChunkWriterSummaries.ChunkOutputFileSizes[ChunkPart.Guid]
1552               Если (const int64* DataSizeCompressed = ChunkWriterSummaries.ChunkOutputCompressedSizes.Find(ChunkPart.Guid))
1554                 Записывает в NewChunkInfo.DataSizeCompressed значение *DataSizeCompressed
1556               Если (const FAESAuthTag* AESAuthTag = ChunkWriterSummaries.ChunkOutputAuthTags.Find(ChunkPart.Guid))
1558                 Записывает в NewChunkInfo.AESAuthTag значение *AESAuthTag
1559                 Записывает в NewChunkInfo.EncryptionSecretId значение ManifestB->GetEncryptionSecretId()
1566       Если (Configuration.SourceDetailsLogFilename.Len())
1568         Вызывает SourceDetailsOutputLines.Add(TEXT("    Matches Bytes From File:"))
1569         Перебор — for (TPair<FString, uint64>& Sizes : MatchedBytesFromFile)
1575           Вызывает SourceDetailsOutputLines.Add(FString::Printf(TEXT("        %s: %s (%.2f)"), *Sizes.Key, *FText::AsNumber(Sizes.Value).ToString(), Sizes.Value * 100.0 / CurrentFileOffset))
1579         Вызывает SourceDetailsOutputLines.Add(TEXT("        Guids Requires From Install Source:"))
1580         Перебор — for (FGuid& Guid : GuidsRequiredFromInstall)
1582           Вызывает SourceDetailsOutputLines.Add(FString::Printf(TEXT("        IC: %s"), *LexToString(Guid)))
1588     Вызывает DeltaManifest.InitLookups()
1589     Если (ManifestB->GetEncryptionSecretId().IsValid())
1591       Вызывает DeltaManifest.EncryptData(ManifestB->GetEncryptionSecretId(), Configuration.EncryptionSecrets[ManifestB->GetEncryptionSecretId()])
1594     Объявляет — EFeatureLevel DeltaOutputFormat = FMath::Max3(EFeatureLevel::FirstOptimisedDelta, ManifestA->GetFeatureLevel(), ManifestB->GetFeatureLevel());
1595     Объявляет — FMD5Hash MD5Hash;
1596     Объявляет — FSHAHash SHAHash;
1597     Объявляет — const FString TmpOutputDeltaFilename = OutputDeltaFilename + TEXT("tmp");
1598     Если (DeltaManifest.SaveToFile(TmpOutputDeltaFilename, DeltaOutputFormat, &SHAHash, &MD5Hash) && FileSystem->MoveFile(*OutputDeltaFilename, *TmpOutputDeltaFilename))
1600       Вызывает FinalStatLogs.Add(FString::Printf(TEXT("Saved new optimised delta file %s"), *OutputDeltaFilename))
1602       Вызывает BroadcastDelta(OutputDeltaFilename, MD5Hash, SHAHash)
1604     Иначе
1606       Вызывает UE_LOGF(LogChunkDeltaOptimiser, Error, "Optimised delta completed successfully but could not be saved %ls.", *OutputDeltaFilename)
1607       Записывает в bSuccess значение false
1610     Если (Configuration.SourceDetailsLogFilename.Len())
1612       Если (FFileHelper::SaveStringArrayToFile(SourceDetailsOutputLines, *Configuration.SourceDetailsLogFilename))
1614         Вызывает FinalStatLogs.Add(FString::Printf(TEXT("Saved source details log %s"), *Configuration.SourceDetailsLogFilename))
1616       Иначе
1618         Вызывает FinalStatLogs.Add(FString::Printf(TEXT("Failed to save source details log %s"), *Configuration.SourceDetailsLogFilename))
1623   Если (bSuccess)
1626     Объявляет — TSet<FGuid> ChunksUnknown = ChunksB.Difference(ChunksA);
1627     Объявляет — uint64 OriginalUnknownBytes = 0;
1628     Перебор — for (const FString& ManifestBFile : ListHelpers::GetFileList(*ManifestB))
1630       Перебор — for (const FChunkPart& ChunkPart : ManifestB->GetFileManifest(ManifestBFile)->ChunkParts)
1632         Если (ChunksUnknown.Contains(ChunkPart.Guid))
1634           Обновляет OriginalUnknownBytes операцией += с ChunkPart.Size
1638     Объявляет — uint64 FinalUnknownBytes = 0;
1639     Перебор — for (const FFileManifest& FileManifest : DeltaManifest.FileManifestList.FileList)
1641       Перебор — for (const FChunkPart& ChunkPart : FileManifest.ChunkParts)
1643         Объявляет — const bool bDeltaUniqueChunk = ManifestA->GetChunkInfo(ChunkPart.Guid) == nullptr && ManifestB->GetChunkInfo(ChunkPart.Guid) == nullptr;
1644         Если (bDeltaUniqueChunk)
1646           Обновляет FinalUnknownBytes операцией += с ChunkPart.Size
1650     Объявляет — uint64 FinalUnknownCompressedBytes = 0;
1651     Объявляет — TSet<FGuid> TempTest;
1652     Перебор — for (const FChunkInfo& DeltaChunkInfo : DeltaManifest.ChunkDataList.ChunkList)
1654       Объявляет — const bool bDeltaUniqueChunk = ManifestA->GetChunkInfo(DeltaChunkInfo.Guid) == nullptr && ManifestB->GetChunkInfo(DeltaChunkInfo.Guid) == nullptr;
1655       Если (bDeltaUniqueChunk)
1657         Обновляет FinalUnknownCompressedBytes операцией += с DeltaChunkInfo.FileSize
1658         Вызывает check(TempTest.Contains(DeltaChunkInfo.Guid) == false)
1659         Вызывает TempTest.Add(DeltaChunkInfo.Guid)
1662     Объявляет — int64 DeltaFileSize = 0;
1663     Если (!bDeltaPreviouslyCompleted)
1665       Если (bRunProcess && !FileSystem->GetFileSize(*OutputDeltaFilename, DeltaFileSize))
1667         Вызывает UE_LOGF(LogChunkDeltaOptimiser, Error, "Could not save output to %ls", *OutputDeltaFilename)
1668         Записывает в bSuccess значение false
1669         Записывает в DeltaFileSize значение 0
1672     Иначе
1674       Записывает в DeltaFileSize значение LoadedDeltaSize
1676     Вызывает ProcessTimer.Stop()
1679     Если (bRunProcess || bDeltaPreviouslyCompleted)
1681       Обновляет FinalUnknownCompressedBytes операцией += с DeltaFileSize
1682       Вызывает FinalStatLogs.Add(FString::Printf(TEXT("Final unknown compressed bytes, plus meta %llu"), FinalUnknownCompressedBytes))
1683       Вызывает FinalStatLogs.Add(FString::Printf(TEXT("Original unknown compressed bytes         %llu"), OriginalUnknownCompressedBytes))
1684       Если (OriginalUnknownCompressedBytes > FinalUnknownCompressedBytes)
1686         Вызывает FinalStatLogs.Add(FString::Printf(TEXT("Improvement: %s"), *FText::AsPercent(1.0 - ((double)FinalUnknownCompressedBytes / (double)OriginalUnknownCompressedBytes), &PercentFormat).ToString()))
1690     Если (bRunProcess)
1692       Объявляет — const FString TempMetaFilename = OutputDeltaFilename.Replace(TEXT("Deltas/"), TEXT("DeltaMetas/")).Replace(TEXT(".delta"), TEXT(".json"));
1693       Объявляет — FString JsonOutput;
1694       Объявляет — TSharedRef<FDeltaJsonWriter> Writer = FDeltaJsonWriterFactory::Create(&JsonOutput);
1695       Вызывает Writer->WriteObjectStart()
1697       Вызывает Writer->WriteValue(TEXT("SourceBuildVersion"), ManifestA->GetVersionString())
1698       Вызывает Writer->WriteValue(TEXT("DestinationBuildVersion"), ManifestB->GetVersionString())
1699       Вызывает Writer->WriteValue(TEXT("OriginalUnknownBuildBytes"), (int64)OriginalUnknownBytes)
1700       Вызывает Writer->WriteValue(TEXT("FinalUnknownBuildBytes"), (int64)FinalUnknownBytes)
1701       Вызывает Writer->WriteValue(TEXT("OriginalUnknownCompressedBytes"), (int64)OriginalUnknownCompressedBytes)
1702       Вызывает Writer->WriteValue(TEXT("FinalUnknownCompressedBytes"), (int64)FinalUnknownCompressedBytes)
1703       Вызывает Writer->WriteValue(TEXT("ChunkBuildATime"), ChunkingTimer.GetSeconds())
1704       Вызывает Writer->WriteValue(TEXT("ScanBuildBTime"), ScanningTimer.GetSeconds())
1705       Вызывает Writer->WriteValue(TEXT("TotalProcessTime"), ProcessTimer.GetSeconds())
1707       Вызывает Writer->WriteObjectEnd()
1708       Вызывает Writer->Close()
1709       Если (!FFileHelper::SaveStringToFile(JsonOutput, *TempMetaFilename))
1711         Вызывает UE_LOGF(LogChunkDeltaOptimiser, Error, "Could not save output to %ls", *TempMetaFilename)
1712         Записывает в bSuccess значение false
1718 Записывает в bShouldRun значение false
1719 Возвращает FinalStatLogs
```

<a id="sym-1498859"></a>

## BuildPatchServices::FChunkDeltaOptimiser::AsyncRun::__anon6b86a8540602

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 1255 · function

```
BuildPatchServices::FChunkDeltaOptimiser::AsyncRun::__anon6b86a8540602()
```

Лямбда AST · строки 1255–1255

```
1255 Захват лямбды — [&]
1255 Записывает в ChunkWriterPumpHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([&](float) { ChunkWriter->PumpEvents(); return true; }))
```

<a id="sym-1498860"></a>

## BuildPatchServices::FChunkDeltaOptimiser::AsyncRun::__anon6b86a8540602::__anon6b86a8540702

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 1255 · function

```
BuildPatchServices::FChunkDeltaOptimiser::AsyncRun::__anon6b86a8540602::__anon6b86a8540702(float)
```

Лямбда AST · строки 1255–1255

```
1255 Захват лямбды — [&]
1255 Вызывает ChunkWriter->PumpEvents()
1255 Возвращает true
```

<a id="sym-1498861"></a>

## BuildPatchServices::FChunkDeltaOptimiser::AsyncRun::__anon6b86a8540802

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 1259 · function

```
BuildPatchServices::FChunkDeltaOptimiser::AsyncRun::__anon6b86a8540802(const FString& FullFilePath, const FMD5Hash& MD5Hash, const FSHAHash& SHA1Hash)
```

Лямбда AST · строки 1259–1261

```
1258 Захват лямбды — [this]
1260 Вызывает OnChunkFileWritten().Broadcast(FullFilePath, MD5Hash)
```

<a id="sym-1498862"></a>

## BuildPatchServices::FChunkDeltaOptimiser::AsyncRun::__anon6b86a8540902

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 1263 · function

```
BuildPatchServices::FChunkDeltaOptimiser::AsyncRun::__anon6b86a8540902(const FString& FullFilePath)
```

Лямбда AST · строки 1263–1265

```
1263 Захват лямбды — [this, ChunkWriterPtr = ChunkWriter.Get()]
1264 Вызывает ChunkWriterPtr->Abort()
```

<a id="sym-1498863"></a>

## BuildPatchServices::FChunkDeltaOptimiser::AsyncRun::__anon6b86a8540a02

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 1266 · function

```
BuildPatchServices::FChunkDeltaOptimiser::AsyncRun::__anon6b86a8540a02()
```

Лямбда AST · строки 1266–1271

```
1266 Захват лямбды — [&]
1267 Записывает в bShouldRun значение false
1268 Записывает в bSuccess значение false
1269 Вызывает UE_LOGF(LogChunkDeltaOptimiser, Error, "Chunk writer aborted")
1270 Возвращает FinalStatLogs
```

<a id="sym-1498864"></a>

## BuildPatchServices::FChunkDeltaOptimiser::AsyncRun::__anon6b86a8540b02

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 1439 · function

```
BuildPatchServices::FChunkDeltaOptimiser::AsyncRun::__anon6b86a8540b02()
```

Лямбда AST · строки 1439–1439

```
1439 Захват лямбды — [&]
1439 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(ChunkWriterPumpHandle)
```

<a id="sym-1498865"></a>

## BuildPatchServices::FChunkDeltaOptimiser::BroadcastDelta

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 1722 · function

```
void BuildPatchServices::FChunkDeltaOptimiser::BroadcastDelta(const FString & FullFilePath,const FMD5Hash & MD5Hash,const FSHAHash & SHA1Hash)
```

AST · строки 1722–1725

```
1724 Вызывает AsyncHelpers::ExecuteOnGameThread<void>([&]() { OnDeltaFileWritten().Broadcast(FullFilePath, MD5Hash, SHA1Hash); }).Wait()
```

<a id="sym-1498866"></a>

## BuildPatchServices::FChunkDeltaOptimiser::BroadcastDelta::__anon6b86a8540c02

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 1724 · function

```
BuildPatchServices::FChunkDeltaOptimiser::BroadcastDelta::__anon6b86a8540c02()
```

Лямбда AST · строки 1724–1724

```
1724 Захват лямбды — [&]
1724 Вызывает OnDeltaFileWritten().Broadcast(FullFilePath, MD5Hash, SHA1Hash)
```

<a id="sym-1498867"></a>

## BuildPatchServices::FChunkDeltaOptimiser::FetchManifest

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 1727 · function

```
TFuture<FChunkDeltaOptimiser::FFetchResult> BuildPatchServices::FChunkDeltaOptimiser::FetchManifest(const FString & ManifestUri)
```

AST · строки 1727–1733

```
1729 Объявляет — TSharedRef<TPromise<FFetchResult>, ESPMode::ThreadSafe> Promise(new TPromise<FFetchResult>());
1730 Объявляет — FDownloadCompleteDelegate CompleteDelegate = FDownloadCompleteDelegate::CreateRaw(this, &FChunkDeltaOptimiser::HandleDownloadComplete, Promise);
1731 Вызывает DownloadService->RequestFile(ManifestUri, CompleteDelegate, DownloadProgressDelegate)
1732 Возвращает Promise->GetFuture()
```

<a id="sym-1498868"></a>

## BuildPatchServices::FChunkDeltaOptimiser::HandleDownloadComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 1735 · function

```
void BuildPatchServices::FChunkDeltaOptimiser::HandleDownloadComplete(int32 RequestId,const FDownloadRef & Download,TSharedRef<TPromise<FFetchResult>,ESPMode::ThreadSafe> Promise)
```

AST · строки 1735–1756

```
1737 Если (Download->ResponseSuccessful())
1739   Вызывает Async(EAsyncExecution::ThreadPool, [Download, Promise]() { FBuildPatchAppManifestPtr Manifest = MakeShareable(new FBuildPatchAppManifest()); if (Manifest->DeserializeFromData(Download->GetData())) { Promise->SetValue(FFetchResult{ Manifest, Download->GetData().Num(), EFetchResult::Success }); } else { Promise->SetValue(FFetchResult{ nullptr, Download->GetData().Num(), EFetchResult::CouldNotDeserialize }); } })
1752 Иначе
1754   Вызывает Promise->SetValue(FFetchResult{ nullptr, INDEX_NONE, EFetchResult::DoesNotExist })
```

<a id="sym-1498869"></a>

## BuildPatchServices::FChunkDeltaOptimiser::HandleDownloadComplete::__anon6b86a8540d02

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 1740 · function

```
BuildPatchServices::FChunkDeltaOptimiser::HandleDownloadComplete::__anon6b86a8540d02()
```

Лямбда AST · строки 1740–1750

```
1739 Захват лямбды — [Download, Promise]
1741 Объявляет — FBuildPatchAppManifestPtr Manifest = MakeShareable(new FBuildPatchAppManifest());
1742 Если (Manifest->DeserializeFromData(Download->GetData()))
1744   Вызывает Promise->SetValue(FFetchResult{ Manifest, Download->GetData().Num(), EFetchResult::Success })
1746 Иначе
1748   Вызывает Promise->SetValue(FFetchResult{ nullptr, Download->GetData().Num(), EFetchResult::CouldNotDeserialize })
```

<a id="sym-1498870"></a>

## BuildPatchServices::FChunkDeltaOptimiser::GetDesiredBytes

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 1758 · function

```
FBlockStructure BuildPatchServices::FChunkDeltaOptimiser::GetDesiredBytes(const FBuildPatchAppManifestPtr & Manifest,const TSet<FGuid> & UnknownChunks)
```

AST · строки 1758–1778

```
1760 Объявляет — uint64 UnknownCount = 0;
1761 Объявляет — FBlockStructure DesiredBytes;
1762 Объявляет — uint64 ChunkPartCount = 0;
1763 Перебор — for (const FString& BuildFile : ListHelpers::GetFileList(*Manifest.Get()))
1765   Объявляет — const FFileManifest* FileManifest = Manifest->GetFileManifest(BuildFile);
1766   Перебор — for (const FChunkPart& ChunkPart : FileManifest->ChunkParts)
1768     Если (UnknownChunks.Contains(ChunkPart.Guid))
1770       Вызывает DesiredBytes.Add(ChunkPartCount, ChunkPart.Size, ESearchDir::FromEnd)
1771       Обновляет UnknownCount операцией += с ChunkPart.Size
1773     Обновляет ChunkPartCount операцией += с ChunkPart.Size
1776 Вызывает check(UnknownCount == BlockStructureHelpers::CountSize(DesiredBytes))
1777 Возвращает DesiredBytes
```

<a id="sym-1498871"></a>

## BuildPatchServices::FChunkDeltaOptimiserFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.cpp, строка 1780 · function

```
IChunkDeltaOptimiser * BuildPatchServices::FChunkDeltaOptimiserFactory::Create(FChunkDeltaOptimiserConfiguration Configuration)
```

AST · строки 1780–1783

```
1782 Возвращает new FChunkDeltaOptimiser(MoveTemp(Configuration))
```

<a id="sym-1498872"></a>

## BuildPatchServices::FChunkDeltaOptimiserFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkDeltaOptimiser.h, строка 14 · prototype

```
IChunkDeltaOptimiser * BuildPatchServices::FChunkDeltaOptimiserFactory::Create(FChunkDeltaOptimiserConfiguration Configuration)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498871)

<a id="sym-1498873"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChunkHarvester,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1498874"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY(LogChunkHarvester)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1498875"></a>

## BuildPatchServices::FNoMemoryChunkStoreStat::FNoMemoryChunkStoreStat

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 34 · function

```
BuildPatchServices::FNoMemoryChunkStoreStat::FNoMemoryChunkStoreStat()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1498876"></a>

## BuildPatchServices::FNoMemoryChunkStoreStat::~FNoMemoryChunkStoreStat

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 35 · function

```
BuildPatchServices::FNoMemoryChunkStoreStat::~FNoMemoryChunkStoreStat()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1498877"></a>

## BuildPatchServices::FNoMemoryChunkStoreStat::OnChunkStored

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 38 · function

```
void BuildPatchServices::FNoMemoryChunkStoreStat::OnChunkStored(const FGuid & ChunkId)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1498878"></a>

## BuildPatchServices::FNoMemoryChunkStoreStat::OnChunkReleased

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 39 · function

```
void BuildPatchServices::FNoMemoryChunkStoreStat::OnChunkReleased(const FGuid & ChunkId)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1498879"></a>

## BuildPatchServices::FNoMemoryChunkStoreStat::OnChunkBooted

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 40 · function

```
void BuildPatchServices::FNoMemoryChunkStoreStat::OnChunkBooted(const FGuid & ChunkId)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1498880"></a>

## BuildPatchServices::FNoMemoryChunkStoreStat::OnStoreUseUpdated

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 41 · function

```
void BuildPatchServices::FNoMemoryChunkStoreStat::OnStoreUseUpdated(int32 ChunkCount)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1498881"></a>

## BuildPatchServices::FNoMemoryChunkStoreStat::OnStoreSizeUpdated

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 42 · function

```
void BuildPatchServices::FNoMemoryChunkStoreStat::OnStoreSizeUpdated(int32 Size)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1498882"></a>

## BuildPatchServices::FNoInstallChunkSourceStat::FNoInstallChunkSourceStat

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 50 · function

```
BuildPatchServices::FNoInstallChunkSourceStat::FNoInstallChunkSourceStat()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1498883"></a>

## BuildPatchServices::FNoInstallChunkSourceStat::~FNoInstallChunkSourceStat

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 51 · function

```
BuildPatchServices::FNoInstallChunkSourceStat::~FNoInstallChunkSourceStat()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1498884"></a>

## BuildPatchServices::FNoInstallChunkSourceStat::OnBatchStarted

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 54 · function

```
void BuildPatchServices::FNoInstallChunkSourceStat::OnBatchStarted(const TArray<FGuid> & ChunkIds)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1498885"></a>

## BuildPatchServices::FNoInstallChunkSourceStat::OnLoadStarted

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 55 · function

```
void BuildPatchServices::FNoInstallChunkSourceStat::OnLoadStarted(const FGuid & ChunkId)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1498886"></a>

## BuildPatchServices::FNoInstallChunkSourceStat::OnLoadComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 56 · function

```
void BuildPatchServices::FNoInstallChunkSourceStat::OnLoadComplete(const FGuid & ChunkId,const ELoadResult & Result,const ISpeedRecorder::FRecord & Record)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1498887"></a>

## BuildPatchServices::FNoInstallChunkSourceStat::OnAcceptedNewRequirements

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 57 · function

```
void BuildPatchServices::FNoInstallChunkSourceStat::OnAcceptedNewRequirements(const TSet<FGuid> & ChunkIds)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1498888"></a>

## BuildPatchServices::FChunkWriterEventsHandler::FChunkWriterEventsHandler

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 63 · function

```
BuildPatchServices::FChunkWriterEventsHandler::FChunkWriterEventsHandler(IParallelChunkWriter & InChunkWriter)
```

AST · строки 63–67

```
64 Инициализирует — : ChunkWriter(InChunkWriter)
66 Вызывает RegisterTicker()
```

<a id="sym-1498889"></a>

## BuildPatchServices::FChunkWriterEventsHandler::~FChunkWriterEventsHandler

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 69 · function

```
BuildPatchServices::FChunkWriterEventsHandler::~FChunkWriterEventsHandler()
```

Передаёт управление RemoveTicker без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает RemoveTicker()
```

<a id="sym-1498890"></a>

## BuildPatchServices::FChunkWriterEventsHandler::RegisterTicker

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 74 · function

```
void BuildPatchServices::FChunkWriterEventsHandler::RegisterTicker()
```

AST · строки 74–84

```
76 Если (!ChunkWriterPumpHandle.IsValid())
78   Вызывает AsyncHelpers::ExecuteOnGameThread<void>([this]() { FTickerDelegate Delegate = FTickerDelegate::CreateLambda([&](float) { ChunkWriter.PumpEvents(); return true; }); ChunkWriterPumpHandle = FTSTicker::GetCoreTicker().AddTicker(MoveTemp(Delegate)); }).Wait()
```

<a id="sym-1498891"></a>

## BuildPatchServices::FChunkWriterEventsHandler::RegisterTicker::__anon0a2675220102

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 79 · function

```
BuildPatchServices::FChunkWriterEventsHandler::RegisterTicker::__anon0a2675220102()
```

Лямбда AST · строки 79–82

```
78 Захват лямбды — [this]
80 Объявляет — FTickerDelegate Delegate = FTickerDelegate::CreateLambda([&](float) { ChunkWriter.PumpEvents(); return true; });
81 Записывает в ChunkWriterPumpHandle значение FTSTicker::GetCoreTicker().AddTicker(MoveTemp(Delegate))
```

<a id="sym-1498892"></a>

## BuildPatchServices::FChunkWriterEventsHandler::RegisterTicker::__anon0a2675220102::__anon0a2675220202

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 80 · function

```
BuildPatchServices::FChunkWriterEventsHandler::RegisterTicker::__anon0a2675220102::__anon0a2675220202(float)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [&]
80 Вызывает ChunkWriter.PumpEvents()
80 Возвращает true
```

<a id="sym-1498893"></a>

## BuildPatchServices::FChunkWriterEventsHandler::RemoveTicker

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 86 · function

```
void BuildPatchServices::FChunkWriterEventsHandler::RemoveTicker()
```

AST · строки 86–97

```
88 Если (ChunkWriterPumpHandle.IsValid())
90   Вызывает AsyncHelpers::ExecuteOnGameThread<void>([this]() { FTSTicker::GetCoreTicker().RemoveTicker(ChunkWriterPumpHandle); ChunkWriter.PumpEvents(); ChunkWriterPumpHandle.Reset(); }).Wait()
```

<a id="sym-1498894"></a>

## BuildPatchServices::FChunkWriterEventsHandler::RemoveTicker::__anon0a2675220302

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 91 · function

```
BuildPatchServices::FChunkWriterEventsHandler::RemoveTicker::__anon0a2675220302()
```

Лямбда AST · строки 91–95

```
90 Захват лямбды — [this]
92 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(ChunkWriterPumpHandle)
93 Вызывает ChunkWriter.PumpEvents()
94 Вызывает ChunkWriterPumpHandle.Reset()
```

<a id="sym-1498895"></a>

## BuildPatchServices::FChunkHarvester::FChunkHarvester

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 109 · prototype

```
BuildPatchServices::FChunkHarvester::FChunkHarvester(FChunkHarvesterConfiguration InConfiguration)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498902)

<a id="sym-1498896"></a>

## BuildPatchServices::FChunkHarvester::~FChunkHarvester

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 110 · prototype

```
BuildPatchServices::FChunkHarvester::~FChunkHarvester()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498903)

<a id="sym-1498897"></a>

## BuildPatchServices::FChunkHarvester::OnChunkFileWritten

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 113 · prototype

```
FOnChunkFileWritten & BuildPatchServices::FChunkHarvester::OnChunkFileWritten()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498904)

Комментарий исходника

```
IChunkHarvester interface begin.
```

<a id="sym-1498898"></a>

## BuildPatchServices::FChunkHarvester::OnManifestLoaded

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 114 · prototype

```
FOnManifestLoaded & BuildPatchServices::FChunkHarvester::OnManifestLoaded()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498905)

<a id="sym-1498899"></a>

## BuildPatchServices::FChunkHarvester::Run

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 115 · prototype

```
bool BuildPatchServices::FChunkHarvester::Run()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498906)

<a id="sym-1498900"></a>

## BuildPatchServices::FChunkHarvester::Abort

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 116 · prototype

```
void BuildPatchServices::FChunkHarvester::Abort()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498908)

<a id="sym-1498901"></a>

## BuildPatchServices::FChunkHarvester::RunAsync

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 120 · prototype

```
bool BuildPatchServices::FChunkHarvester::RunAsync()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498909)

<a id="sym-1498902"></a>

## BuildPatchServices::FChunkHarvester::FChunkHarvester

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 131 · function

```
BuildPatchServices::FChunkHarvester::FChunkHarvester(FChunkHarvesterConfiguration InConfiguration)
```

AST · строки 131–137

```
132 Инициализирует — : Configuration(MoveTemp(InConfiguration)) , FileSystem(FFileSystemFactory::Create()) , Crypto(FCryptoFactory::Create()) , bShouldAbort(false)
136 Пустое тело функции.
```

<a id="sym-1498903"></a>

## BuildPatchServices::FChunkHarvester::~FChunkHarvester

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 139 · function

```
BuildPatchServices::FChunkHarvester::~FChunkHarvester()
```

AST · строки 139–141

```
140 Пустое тело функции.
```

<a id="sym-1498904"></a>

## BuildPatchServices::FChunkHarvester::OnChunkFileWritten

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 143 · function

```
IChunkHarvester::FOnChunkFileWritten & BuildPatchServices::FChunkHarvester::OnChunkFileWritten()
```

Границы Ctags · строки 143–146

```
145 Возвращает ChunkFileWrittenEvent
```

<a id="sym-1498905"></a>

## BuildPatchServices::FChunkHarvester::OnManifestLoaded

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 148 · function

```
IChunkHarvester::FOnManifestLoaded & BuildPatchServices::FChunkHarvester::OnManifestLoaded()
```

Границы Ctags · строки 148–151

```
150 Возвращает ManifestLoadedEvent
```

<a id="sym-1498906"></a>

## BuildPatchServices::FChunkHarvester::Run

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 153 · function

```
bool BuildPatchServices::FChunkHarvester::Run()
```

AST · строки 153–185

```
155 Вызывает check(IsInGameThread())
157 Объявляет — TFuture<bool> Future = Async(EAsyncExecution::Thread, [this]() { return RunAsync(); });
160 Объявляет — float BatteryFramerate = 30.0f;
161 Объявляет — const float FrameTime = 1.0f / 60.0f;
162 Объявляет — double DeltaTime = 0.0;
163 Объявляет — double LastTime = FPlatformTime::Seconds();
164 Цикл с условием — while (!Future.IsReady())
167   Операция — GFrameCounter++
170   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
171   Вызывает FTSTicker::GetCoreTicker().Tick(DeltaTime)
173   Вызывает GLog->FlushThreadedLogs()
176   Вызывает FPlatformProcess::Sleep(FMath::Max<float>(0.0f, FrameTime - (FPlatformTime::Seconds() - LastTime)))
179   Объявляет — const double AppTime = FPlatformTime::Seconds();
180   Записывает в DeltaTime значение AppTime - LastTime
181   Записывает в LastTime значение AppTime
184 Возвращает Future.Get()
```

<a id="sym-1498907"></a>

## BuildPatchServices::FChunkHarvester::Run::__anon0a2675220402

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 157 · function

```
BuildPatchServices::FChunkHarvester::Run::__anon0a2675220402()
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [this]
157 Возвращает RunAsync()
```

<a id="sym-1498908"></a>

## BuildPatchServices::FChunkHarvester::Abort

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 187 · function

```
void BuildPatchServices::FChunkHarvester::Abort()
```

Выполняет присваивание bShouldAbort из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 187–190

```
189 Записывает в bShouldAbort значение true
```

<a id="sym-1498909"></a>

## BuildPatchServices::FChunkHarvester::RunAsync

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 192 · function

```
bool BuildPatchServices::FChunkHarvester::RunAsync()
```

AST · строки 192–357

```
195 Объявляет — TUniquePtr<FArchive> File = FileSystem->CreateFileReader(*Configuration.ManifestFilePath);
196 Если (File.IsValid())
198   Объявляет — FBuildPatchAppManifestRef Manifest = MakeShareable(new FBuildPatchAppManifest());
199   Объявляет — TArray<uint8> FileData;
200   Вызывает File->Seek(0)
201   Вызывает FileData.AddUninitialized(File->TotalSize())
202   Вызывает File->Serialize(FileData.GetData(), File->TotalSize())
203   Если (File->IsError() || !Manifest->DeserializeFromData(FileData))
205     Вызывает UE_LOGF(LogChunkHarvester, Error, "Failed to load manifest file %ls.", *Configuration.ManifestFilePath)
206     Возвращает false
208   Вызывает AsyncHelpers::ExecuteOnGameThread<void>([&]() { OnManifestLoaded().Broadcast(Manifest.Get()); }).Wait()
214   Объявляет — EFeatureLevel FeatureLevel = Configuration.FeatureLevelOverride == EFeatureLevel::Invalid ? Manifest->GetFeatureLevel() : Configuration.FeatureLevelOverride;
215   Объявляет — FParallelChunkWriterConfig ParallelChunkWriterConfig = { 5, 5, 50, 8, Configuration.bResaveExistingChunks, Configuration.CloudDir, FeatureLevel };
217   Объявляет — TMultiMap<FString, FBuildPatchAppManifestRef> InstallationSources;
218   Вызывает InstallationSources.Add(Configuration.BuildRoot, Manifest)
221   Объявляет — TUniquePtr<FStatsCollector> StatsCollector(FStatsCollectorFactory::Create());
222   Объявляет — TUniquePtr<IInstallChunkSourceStat> InstallChunkSourceStat(new FNoInstallChunkSourceStat());
223   Объявляет — FChunkDataSerializationConfig ChunkDataSerializationConfig;
225   Объявляет — TUniquePtr<IChunkDataSerialization> ChunkDataSerialization(FChunkDataSerializationFactory::Create(FileSystem.Get(), Crypto.Get(), ChunkDataSerializationConfig));
227   Объявляет — TUniquePtr<IParallelChunkWriter> ChunkWriter(FParallelChunkWriterFactory::Create(ParallelChunkWriterConfig, FileSystem.Get(), ChunkDataSerialization.Get(), StatsCollector.Get()));
228   Объявляет — FChunkWriterEventsHandler ChunkWriterEventsHandler(*ChunkWriter.Get());
230   Объявляет — TUniquePtr<IChunkReferenceTracker> ChunkReferenceTracker(FChunkReferenceTrackerFactory::Create( CustomChunkReferencesHelpers::OrderedUniqueReferences(Manifest)));
233   Объявляет — TArray<FGuid> OrderedUseList;
234   Вызывает ChunkReferenceTracker->CopyOutOrderedUseList(OrderedUseList)
236   Объявляет — TUniquePtr<IConstructorInstallChunkSource> InstallChunkSource(IConstructorInstallChunkSource::CreateInstallSource( FileSystem.Get(), InstallChunkSourceStat.Get(), InstallationSources, TSet<FGuid>(OrderedUseList), true, {}));
245   Вызывает ChunkWriter->OnChunkFileWritten().AddLambda([this](const FString& FullFilePath, const FMD5Hash& MD5Hash, const FSHAHash&) { OnChunkFileWritten().Broadcast(FullFilePath, MD5Hash); })
250   Вызывает UE_LOGF(LogChunkHarvester, Display, "Harvesting %ls chunks:", *FText::AsNumber(OrderedUseList.Num()).ToString())
253   Объявляет — bool bSuccess = true;
254   Объявляет — uint64 DataProcessed = 0;
255   Объявляет — uint64 DataSkipped = 0;
256   Объявляет — constexpr int32 SecondsBetweenLogs = 10;
257   Объявляет — double StartTime = FPlatformTime::Seconds();
258   Объявляет — double LastLog = StartTime - (SecondsBetweenLogs - 1);
259   Объявляет — int32 ChunkIndex = 0;
260   Перебор — for (const FGuid& ReferencedChunk : OrderedUseList)
262     Объявляет — double CurrentTime = FPlatformTime::Seconds();
263     Если (CurrentTime - LastLog > SecondsBetweenLogs)
265       Записывает в LastLog значение CurrentTime
266       Объявляет — int32 MiBPerSecond = (int32)((DataProcessed) / ((1024 * 1024) * (CurrentTime - StartTime)));
268       Вызывает UE_LOGF(LogChunkHarvester, Display, "%.1f%%: DataProcessed: %ls DataSkipped: %ls Processing Rate: %ls MiB/s", \ 100.0f * ChunkIndex / (float)OrderedUseList.Num(), *FText::AsNumber(DataProcessed).ToString(), *FText::AsNumber(DataSkipped).ToString(), *FText::AsNumber(MiBPerSecond).ToString() )
275     Операция — ChunkIndex++
278     Если (!Configuration.bResaveExistingChunks)
280       Объявляет — const FChunkInfo* ChunkInfo = Manifest->GetChunkInfo(ReferencedChunk);
281       Если (ChunkInfo != nullptr)
283         Объявляет — const FString NewChunkFilename = Configuration.CloudDir / FBuildPatchUtils::GetChunkNewFilename(FeatureLevel, *ChunkInfo);
284         Если (FileSystem->FileExists(*NewChunkFilename))
286           Если (!ChunkReferenceTracker->PopReference(ReferencedChunk))
289             Вызывает UE_LOGF(LogChunkHarvester, Error, "There was an unexpected system error with chunk data tracking.")
290             Записывает в bSuccess значение false
291             Выходит из ближайшего цикла или switch — break;
293           Обновляет DataSkipped операцией += с Manifest->GetChunkInfo(ReferencedChunk)->DataSizeUncompressed
294           Переходит к следующей итерации — continue;
299     Объявляет — TArray<uint8> ChunkBuffer;
300     Вызывает ChunkBuffer.SetNumUninitialized(Manifest->GetChunkInfo(ReferencedChunk)->DataSizeUncompressed)
302     Объявляет — UE::FMutex DoneMutex;
303     Вызывает DoneMutex.Lock()
305     Объявляет — bool bChunkSuccess = false;
307     Объявляет — IConstructorChunkSource::FRequestProcessFn FetchChunkFn = InstallChunkSource->CreateRequest(ReferencedChunk, FMutableMemoryView((void*)ChunkBuffer.GetData(), ChunkBuffer.Num()), nullptr, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda([&DoneMutex, &bChunkSuccess](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bChunkSuccess = !bAborted && !bFailedToRead; DoneMutex.Unlock(); }));
315     Вызывает FetchChunkFn(false)
318     Вызывает DoneMutex.Lock()
320     Если (!bChunkSuccess)
322       Записывает в bSuccess значение false
323       Вызывает UE_LOGF(LogChunkHarvester, Error, "There was an error loading data.")
325     Иначе
329       Объявляет — FSHAHash ShaHash;
330       Объявляет — uint64 RollingHash;
332       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChunkHarvest_Rehash)
334       Вызывает FSHA1::HashBuffer(ChunkBuffer.GetData(), ChunkBuffer.Num(), ShaHash.Hash)
335       Записывает в RollingHash значение FRollingHash::GetHashForDataSet(ChunkBuffer.GetData(), ChunkBuffer.Num())
338       Обновляет DataProcessed операцией += с ChunkBuffer.Num()
340       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChunkHarvest_QueueChunkData)
341       Вызывает ChunkWriter->AddChunkData(MoveTemp(ChunkBuffer), ReferencedChunk, RollingHash, ShaHash)
344       Если (!ChunkReferenceTracker->PopReference(ReferencedChunk))
347         Вызывает UE_LOGF(LogChunkHarvester, Error, "There was an unexpected system error with chunk data tracking.")
348         Записывает в bSuccess значение false
349         Выходит из ближайшего цикла или switch — break;
353   Вызывает ChunkWriter->OnProcessComplete()
354   Возвращает bSuccess
356 Возвращает false
```

<a id="sym-1498910"></a>

## BuildPatchServices::FChunkHarvester::RunAsync::__anon0a2675220502

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 209 · function

```
BuildPatchServices::FChunkHarvester::RunAsync::__anon0a2675220502()
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [&]
210 Вызывает OnManifestLoaded().Broadcast(Manifest.Get())
```

<a id="sym-1498911"></a>

## BuildPatchServices::FChunkHarvester::RunAsync::__anon0a2675220602

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 246 · function

```
BuildPatchServices::FChunkHarvester::RunAsync::__anon0a2675220602(const FString& FullFilePath, const FMD5Hash& MD5Hash, const FSHAHash&)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — [this]
247 Вызывает OnChunkFileWritten().Broadcast(FullFilePath, MD5Hash)
```

<a id="sym-1498912"></a>

## BuildPatchServices::FChunkHarvester::RunAsync::__anon0a2675220702

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 309 · function

```
BuildPatchServices::FChunkHarvester::RunAsync::__anon0a2675220702(const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr)
```

Лямбда AST · строки 309–312

```
308 Захват лямбды — [&DoneMutex, &bChunkSuccess]
310 Записывает в bChunkSuccess значение !bAborted && !bFailedToRead
311 Вызывает DoneMutex.Unlock()
```

<a id="sym-1498913"></a>

## BuildPatchServices::FChunkHarvesterFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.cpp, строка 359 · function

```
IChunkHarvester * BuildPatchServices::FChunkHarvesterFactory::Create(FChunkHarvesterConfiguration Configuration)
```

AST · строки 359–362

```
361 Возвращает new FChunkHarvester(MoveTemp(Configuration))
```

<a id="sym-1498914"></a>

## BuildPatchServices::FChunkHarvesterFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkHarvester.h, строка 14 · prototype

```
IChunkHarvester * BuildPatchServices::FChunkHarvesterFactory::Create(FChunkHarvesterConfiguration Configuration)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498913)

<a id="sym-1498915"></a>

## BuildPatchServices::FChunkMatchProcessor::FChunkMatchProcessor

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkMatchProcessor.cpp, строка 17 · function

```
BuildPatchServices::FChunkMatchProcessor::FChunkMatchProcessor()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1498916"></a>

## BuildPatchServices::FChunkMatchProcessor::~FChunkMatchProcessor

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkMatchProcessor.cpp, строка 21 · function

```
BuildPatchServices::FChunkMatchProcessor::~FChunkMatchProcessor()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1498917"></a>

## BuildPatchServices::FChunkMatchProcessor::ProcessMatch

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkMatchProcessor.cpp, строка 26 · function

```
void BuildPatchServices::FChunkMatchProcessor::ProcessMatch(const int32 Layer,const FChunkMatch & InNewMatch,FBlockStructure InNewBuildSpace)
```

AST · строки 26–122

```
28 Вызывает InitLayer(Layer)
29 Объявляет — FMatchQueue& Matches = LayerMatches[Layer];
30 Объявляет — FMatchQueue& Rejects = LayerRejects[Layer];
33 Объявляет — TArray<FMatchEntry> PiecesToProcess;
34 Вызывает PiecesToProcess.Add(FMatchEntry{InNewMatch, MoveTemp(InNewBuildSpace)})
35 Цикл с условием — while (PiecesToProcess.Num() > 0)
38   Объявляет — const FChunkMatch& NewMatch = PiecesToProcess[0].ChunkMatch;
39   Объявляет — const uint64 NewMatchFirst = NewMatch.DataOffset;
40   Объявляет — const uint64 NewMatchSize = NewMatch.WindowSize;
41   Объявляет — const uint64 NewMatchLast = (NewMatchFirst + NewMatchSize) - 1;
43   Если (Matches.Num() > 0)
46     Объявляет — const int32 SearchIdx = FindSearchStartIdx(Matches, NewMatch);
49     Объявляет — bool bAccepted = false;
50     Объявляет — bool bRejected = false;
51     Цикл — for (int32 MatchesIdx = SearchIdx; MatchesIdx < Matches.Num(); ++MatchesIdx)
53       Объявляет — const FChunkMatch& Match = Matches[MatchesIdx].ChunkMatch;
56       Объявляет — const uint64 ThisMatchFirst = Match.DataOffset;
57       Объявляет — const uint64 ThisMatchSize = Match.WindowSize;
58       Объявляет — const uint64 ThisMatchLast = (ThisMatchFirst + ThisMatchSize) - 1;
61       Если (NewMatchFirst > ThisMatchLast)
63         Переходит к следующей итерации — continue;
66       Если (NewMatchFirst <= ThisMatchLast && NewMatchLast >= ThisMatchFirst)
70         Записывает в bAccepted значение NewMatchSize > ThisMatchSize || (NewMatchSize == ThisMatchSize && NewMatchFirst < ThisMatchFirst)
71         Если (bAccepted)
74           Объявляет — FMatchEntry NewMatchEntry = MoveTemp(PiecesToProcess[0]);
75           Записывает в PiecesToProcess[0] значение MoveTemp(Matches[MatchesIdx])
76           Записывает в Matches[MatchesIdx] значение MoveTemp(NewMatchEntry)
77           Объявляет — const int32 NewMatchesArraySize = MatchesIdx + 1;
78           Цикл — for (int32 MatchIdxToPop = NewMatchesArraySize; MatchIdxToPop < Matches.Num(); ++MatchIdxToPop)
80             Вызывает PiecesToProcess.Add(MoveTemp(Matches[MatchIdxToPop]))
82           Вызывает checkf(NewMatchesArraySize <= Matches.Num(), TEXT("Matches array should never grow uninitialised."))
83           Вызывает Matches.SetNumUninitialized(NewMatchesArraySize, EAllowShrinking::No)
85           Вызывает PiecesToProcess.Append(MoveTemp(Rejects))
87         Иначе
89           Записывает в bRejected значение true
90           Вызывает Rejects.Add(MoveTemp(PiecesToProcess[0]))
91           Вызывает PiecesToProcess.RemoveAt(0)
94         Выходит из ближайшего цикла или switch — break;
96       Иначе
96         Если (NewMatchLast < ThisMatchFirst)
99           Вызывает Matches.Insert(MoveTemp(PiecesToProcess[0]), MatchesIdx)
100           Вызывает PiecesToProcess.RemoveAt(0)
101           Записывает в bAccepted значение true
103           Выходит из ближайшего цикла или switch — break;
106       Вызывает checkf(false, TEXT("NewMatchFirst:%llu NewMatchSize:%llu NewMatchLast:%llu ThisMatchFirst:%llu ThisMatchSize:%llu ThisMatchLast:%llu"), NewMatchFirst, NewMatchSize, NewMatchLast, ThisMatchFirst, ThisMatchSize, ThisMatchLast)
109     Если (!bAccepted && !bRejected)
111       Вызывает Matches.Add(MoveTemp(PiecesToProcess[0]))
112       Вызывает PiecesToProcess.RemoveAt(0)
115   Иначе
117     Вызывает Matches.Add(MoveTemp(PiecesToProcess[0]))
118     Вызывает PiecesToProcess.RemoveAt(0)
120   Вызывает Algo::SortBy(PiecesToProcess, [](const FMatchEntry& MatchEntry) { return MatchEntry.ChunkMatch.DataOffset; })
```

<a id="sym-1498918"></a>

## BuildPatchServices::FChunkMatchProcessor::ProcessMatch::__anon53cbfe5b0102

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkMatchProcessor.cpp, строка 120 · function

```
BuildPatchServices::FChunkMatchProcessor::ProcessMatch::__anon53cbfe5b0102(const FMatchEntry& MatchEntry)
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — []
120 Возвращает MatchEntry.ChunkMatch.DataOffset
```

<a id="sym-1498919"></a>

## BuildPatchServices::FChunkMatchProcessor::FlushLayer

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkMatchProcessor.cpp, строка 124 · function

```
void BuildPatchServices::FChunkMatchProcessor::FlushLayer(const int32 Layer,const uint64 SafeByteSize)
```

AST · строки 124–182

```
126 Вызывает check(SafeByteSize > 0)
127 Вызывает InitLayer(Layer)
128 Объявляет — const FMatchQueue& Matches = LayerMatches[Layer];
129 Объявляет — FMatchQueue& Rejects = LayerRejects[Layer];
130 Объявляет — int32& FlushedMatch = LayerFlushedMatch[Layer];
131 Объявляет — uint64& FlushedSize = LayerFlushedSize[Layer];
132 Объявляет — const uint64 PrevFlushedSize = FlushedSize;
134 Записывает в FlushedSize значение SafeByteSize
135 Вызывает check(FlushedSize >= PrevFlushedSize)
138 Цикл — for (int32 MatchesIdx = FlushedMatch + 1; MatchesIdx < Matches.Num(); ++MatchesIdx)
141   Объявляет — const FChunkMatch& Match = Matches[MatchesIdx].ChunkMatch;
142   Объявляет — const FBlockRange ThisRange = FBlockRange::FromFirstAndSize(Match.DataOffset, Match.WindowSize);
145   Если (ThisRange.GetFirst() >= SafeByteSize)
148     Выходит из ближайшего цикла или switch — break;
152   Если (ThisRange.GetLast() >= SafeByteSize)
155     Записывает в FlushedSize значение ThisRange.GetFirst()
156     Вызывает check(FlushedSize >= PrevFlushedSize)
157     Выходит из ближайшего цикла или switch — break;
161   Записывает в FlushedMatch значение MatchesIdx
165 Вызывает Algo::SortBy(Rejects, [](const FMatchEntry& MatchEntry) { return MatchEntry.ChunkMatch.DataOffset; })
166 Объявляет — int32 RemoveCount = INDEX_NONE;
167 Цикл — for (int32 RejectsIdx = 0; RejectsIdx < Rejects.Num(); ++RejectsIdx)
169   Объявляет — const FChunkMatch& Reject = Rejects[RejectsIdx].ChunkMatch;
170   Объявляет — const FBlockRange ThisRange = FBlockRange::FromFirstAndSize(Reject.DataOffset, Reject.WindowSize);
173   Если (ThisRange.GetFirst() >= FlushedSize)
175     Выходит из ближайшего цикла или switch — break;
179   Записывает в RemoveCount значение RejectsIdx
181 Вызывает Rejects.RemoveAt(0, RemoveCount + 1, EAllowShrinking::No)
```

<a id="sym-1498920"></a>

## BuildPatchServices::FChunkMatchProcessor::FlushLayer::__anon53cbfe5b0202

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkMatchProcessor.cpp, строка 165 · function

```
BuildPatchServices::FChunkMatchProcessor::FlushLayer::__anon53cbfe5b0202(const FMatchEntry& MatchEntry)
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — []
165 Возвращает MatchEntry.ChunkMatch.DataOffset
```

<a id="sym-1498921"></a>

## BuildPatchServices::FChunkMatchProcessor::CollectLayer

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkMatchProcessor.cpp, строка 184 · function

```
FBlockRange BuildPatchServices::FChunkMatchProcessor::CollectLayer(const int32 Layer,TArray<FMatchEntry> & OutData)
```

AST · строки 184–210

```
186 Вызывает InitLayer(Layer)
187 Объявляет — FMatchQueue& Matches = LayerMatches[Layer];
188 Объявляет — int32& FlushedMatch = LayerFlushedMatch[Layer];
189 Объявляет — uint64& CollectedSize = LayerCollectedSize[Layer];
190 Объявляет — const uint64& FlushedSize = LayerFlushedSize[Layer];
191 Вызывает check(FlushedSize >= CollectedSize)
192 Объявляет — const FBlockRange ReturnedRange = FBlockRange::FromFirstAndSize(CollectedSize, FlushedSize - CollectedSize);
195 Вызывает OutData.Reserve(FlushedMatch + 1)
196 Цикл — for (int32 MatchesIdx = 0; MatchesIdx <= FlushedMatch; ++MatchesIdx)
198   Объявляет — FMatchEntry& MatchToMove = Matches[MatchesIdx];
199   Вызывает OutData.Add(FMatchEntry{MatchToMove.ChunkMatch, MoveTemp(MatchToMove.BlockStructure)})
203 Вызывает Matches.RemoveAt(0, FlushedMatch + 1)
204 Записывает в FlushedMatch значение INDEX_NONE
207 Записывает в CollectedSize значение FlushedSize
209 Возвращает ReturnedRange
```

<a id="sym-1498922"></a>

## BuildPatchServices::FChunkMatchProcessor::InitLayer

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkMatchProcessor.cpp, строка 214 · function

```
void BuildPatchServices::FChunkMatchProcessor::InitLayer(const int32 Layer)
```

AST · строки 214–236

```
216 Если (!LayerMatches.Contains(Layer))
218   Вызывает LayerMatches.Add(Layer, FMatchQueue())
220 Если (!LayerRejects.Contains(Layer))
222   Вызывает LayerRejects.Add(Layer, FMatchQueue())
224 Если (!LayerFlushedMatch.Contains(Layer))
226   Вызывает LayerFlushedMatch.Add(Layer, -1)
228 Если (!LayerFlushedSize.Contains(Layer))
230   Вызывает LayerFlushedSize.Add(Layer, 0)
232 Если (!LayerCollectedSize.Contains(Layer))
234   Вызывает LayerCollectedSize.Add(Layer, 0)
```

<a id="sym-1498923"></a>

## BuildPatchServices::FChunkMatchProcessor::FindSearchStartIdx

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkMatchProcessor.cpp, строка 238 · function

```
int32 BuildPatchServices::FChunkMatchProcessor::FindSearchStartIdx(const FMatchQueue & MatchQueue,const FChunkMatch & ChunkMatch)
```

AST · строки 238–256

```
240 Объявляет — const int32 LastMatchIdx = MatchQueue.Num() - 1;
241 Объявляет — int32 SearchIdx = LastMatchIdx;
242 Если (LastMatchIdx >= 0)
245   Цикл с условием — while (MatchQueue[SearchIdx].ChunkMatch.DataOffset > ChunkMatch.DataOffset)
247     Операция — --SearchIdx
248     Если (SearchIdx < 0)
250       Записывает в SearchIdx значение 0
251       Выходит из ближайшего цикла или switch — break;
255 Возвращает SearchIdx
```

<a id="sym-1498924"></a>

## BuildPatchServices::FChunkMatchProcessorFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkMatchProcessor.cpp, строка 266 · function

```
IChunkMatchProcessor * BuildPatchServices::FChunkMatchProcessorFactory::Create()
```

AST · строки 266–269

```
268 Возвращает new FChunkMatchProcessor()
```

<a id="sym-1498925"></a>

## BuildPatchServices::IChunkMatchProcessor::~IChunkMatchProcessor

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkMatchProcessor.h, строка 22 · prototype

```
BuildPatchServices::IChunkMatchProcessor::~IChunkMatchProcessor()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1498926"></a>

## BuildPatchServices::IChunkMatchProcessor::ProcessMatch

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkMatchProcessor.h, строка 23 · prototype

```
void BuildPatchServices::IChunkMatchProcessor::ProcessMatch(const int32 Layer,const FChunkMatch & Match,FBlockStructure BuildSpace)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498927"></a>

## BuildPatchServices::IChunkMatchProcessor::FlushLayer

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkMatchProcessor.h, строка 24 · prototype

```
void BuildPatchServices::IChunkMatchProcessor::FlushLayer(const int32 Layer,const uint64 UpToByteOffset)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498928"></a>

## BuildPatchServices::IChunkMatchProcessor::CollectLayer

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkMatchProcessor.h, строка 25 · prototype

```
FBlockRange BuildPatchServices::IChunkMatchProcessor::CollectLayer(const int32 Layer,TArray<FMatchEntry> & OutData)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498929"></a>

## BuildPatchServices::FChunkMatchProcessorFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkMatchProcessor.h, строка 31 · prototype

```
IChunkMatchProcessor * BuildPatchServices::FChunkMatchProcessorFactory::Create()
```

[Разбор связанной реализации](symbols-1499.md#sym-1498924)

<a id="sym-1498930"></a>

## BuildPatchServices::ListHelpers::Copy

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkSearch.h, строка 17 · function

```
void BuildPatchServices::ListHelpers::Copy(const TDoubleLinkedList<ElementType> & CopyFrom,TDoubleLinkedList<ElementType> & CopyTo)
```

AST · строки 17–23

```
19 Перебор — for (const ElementType& Elem : CopyFrom)
21   Вызывает CopyTo.AddTail(Elem)
```

<a id="sym-1498931"></a>

## BuildPatchServices::ListHelpers::InsertBefore

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkSearch.h, строка 26 · function

```
void BuildPatchServices::ListHelpers::InsertBefore(const ElementType & NewNode,ListType & List,NodeType * Node)
```

Передаёт управление List.InsertNode с аргументами NewNode, Node. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает List.InsertNode(NewNode, Node)
```

<a id="sym-1498932"></a>

## BuildPatchServices::ListHelpers::InsertAfter

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkSearch.h, строка 32 · function

```
void BuildPatchServices::ListHelpers::InsertAfter(const ElementType & NewNode,ListType & List,NodeType * Node)
```

AST · строки 32–43

```
34 Объявляет — NodeType* NextNode = Node->GetNextNode();
35 Если (NextNode)
37   Вызывает List.InsertNode(NewNode, NextNode)
39 Иначе
41   Вызывает List.AddTail(NewNode)
```

<a id="sym-1498933"></a>

## BuildPatchServices::ListHelpers::GetFileList

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkSearch.h, строка 45 · function

```
TArray<FString> BuildPatchServices::ListHelpers::GetFileList(const FBuildPatchAppManifest & Manifest)
```

AST · строки 45–50

```
47 Объявляет — TArray<FString> BuildFiles;
48 Вызывает Manifest.GetFileList(BuildFiles)
49 Возвращает BuildFiles
```

<a id="sym-1498934"></a>

## BuildPatchServices::ListHelpers::ForEach

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkSearch.h, строка 52 · function

```
void BuildPatchServices::ListHelpers::ForEach(const FBuildPatchAppManifest & Manifest,const TFunction<void (const FFileManifest &)> & Func)
```

AST · строки 52–58

```
54 Перебор — for (const FString& ManifestFile : GetFileList(Manifest))
56   Вызывает Func(*Manifest.GetFileManifest(ManifestFile))
```

<a id="sym-1498935"></a>

## BuildPatchServices::ListHelpers::ForEach

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkSearch.h, строка 60 · function

```
void BuildPatchServices::ListHelpers::ForEach(const FFileManifestList & FileManifestList,const TFunction<void (const FFileManifest &)> & Func)
```

AST · строки 60–66

```
62 Перебор — for (const FFileManifest& FileManifest : FileManifestList.FileList)
64   Вызывает Func(FileManifest)
```

<a id="sym-1498936"></a>

## BuildPatchServices::FChunkSearcher::FChunkNode::FChunkNode

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkSearch.h, строка 75 · function

```
BuildPatchServices::FChunkSearcher::FChunkNode::FChunkNode(const FChunkPart & InChunkPart,const FBlockRange & InBuildRange)
```

AST · строки 75–79

```
76 Инициализирует — : BuildRange(InBuildRange) , ChunkPart(InChunkPart)
78 Пустое тело функции.
```

<a id="sym-1498937"></a>

## BuildPatchServices::FChunkSearcher::FChunkNode::FChunkNode

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkSearch.h, строка 80 · function

```
BuildPatchServices::FChunkSearcher::FChunkNode::FChunkNode(const FChunkNode & CopyFrom)
```

AST · строки 80–84

```
81 Инициализирует — : BuildRange(CopyFrom.BuildRange) , ChunkPart(CopyFrom.ChunkPart)
83 Пустое тело функции.
```

<a id="sym-1498938"></a>

## BuildPatchServices::FChunkSearcher::FFileNode::FFileNode

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkSearch.h, строка 96 · function

```
BuildPatchServices::FChunkSearcher::FFileNode::FFileNode(const FFileManifest * const InManifest,const FBlockRange & InBuildRange)
```

AST · строки 96–100

```
97 Инициализирует — : Manifest(InManifest) , BuildRange(InBuildRange)
99 Пустое тело функции.
```

<a id="sym-1498939"></a>

## BuildPatchServices::FChunkSearcher::FFileNode::FFileNode

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkSearch.h, строка 101 · function

```
BuildPatchServices::FChunkSearcher::FFileNode::FFileNode(const FFileNode & CopyFrom)
```

AST · строки 101–106

```
102 Инициализирует — : Manifest(CopyFrom.Manifest) , BuildRange(CopyFrom.BuildRange)
105 Вызывает ListHelpers::Copy(CopyFrom.ChunkParts, ChunkParts)
```

<a id="sym-1498940"></a>

## BuildPatchServices::FChunkSearcher::FChunkSearcher

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkSearch.h, строка 117 · function

```
BuildPatchServices::FChunkSearcher::FChunkSearcher(const InitType & InitClass)
```

AST · строки 117–132

```
119 Объявляет — uint64 LocationCount = 0;
120 Вызывает ListHelpers::ForEach(InitClass, [&](const FFileManifest& FileManifest) { FFileNode FileNode(&FileManifest, FBlockRange::FromFirstAndSize(LocationCount, FileManifest.FileSize)); for (const FChunkPart& ChunkPart : FileNode.Manifest->ChunkParts) { FChunkNode ChunkNode(ChunkPart, FBlockRange::FromFirstAndSize(LocationCount, ChunkPart.Size)); FileNode.ChunkParts.AddTail(ChunkNode); LocationCount += ChunkPart.Size; } FileLinkedList.AddTail(FileNode); })
131 Вызывает SetStart()
```

<a id="sym-1498941"></a>

## BuildPatchServices::FChunkSearcher::FChunkSearcher::__anon2a4dae490102

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkSearch.h, строка 121 · function

```
BuildPatchServices::FChunkSearcher::FChunkSearcher::__anon2a4dae490102(const FFileManifest& FileManifest)
```

Лямбда AST · строки 121–130

```
120 Захват лямбды — [&]
122 Объявляет — FFileNode FileNode(&FileManifest, FBlockRange::FromFirstAndSize(LocationCount, FileManifest.FileSize));
123 Перебор — for (const FChunkPart& ChunkPart : FileNode.Manifest->ChunkParts)
125   Объявляет — FChunkNode ChunkNode(ChunkPart, FBlockRange::FromFirstAndSize(LocationCount, ChunkPart.Size));
126   Вызывает FileNode.ChunkParts.AddTail(ChunkNode)
127   Обновляет LocationCount операцией += с ChunkPart.Size
129 Вызывает FileLinkedList.AddTail(FileNode)
```

<a id="sym-1498942"></a>

## BuildPatchServices::FChunkSearcher::ForEachOverlap

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkSearch.h, строка 134 · function

```
void BuildPatchServices::FChunkSearcher::ForEachOverlap(const FBlockStructure & BlockStructure,const TFunction<void (const FBlockRange &,FFileDListNode *,FChunkDListNode *)> & Handler)
```

AST · строки 134–142

```
136 Объявляет — const FBlockEntry* Block = BlockStructure.GetHead();
137 Цикл с условием — while (Block)
139   Вызывает ForEachOverlap(Block->AsRange(), Handler)
140   Записывает в Block значение Block->GetNext()
```

<a id="sym-1498943"></a>

## BuildPatchServices::FChunkSearcher::ForEachOverlap

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkSearch.h, строка 144 · function

```
void BuildPatchServices::FChunkSearcher::ForEachOverlap(const FBlockRange & BlockRange,const TFunction<void (const FBlockRange &,FFileDListNode *,FChunkDListNode *)> & Handler)
```

AST · строки 144–196

```
146 Если (!CurrFile || !CurrChunk)
148   Вызывает SetStart()
152 Цикл — for (FFileDListNode* StartFile = FindFirst(&FileLinkedList, CurrFile, BlockRange); CurrFile != StartFile;)
154   Записывает в CurrFile значение StartFile
155   Записывает в CurrChunk значение CurrFile->GetValue().ChunkParts.GetHead()
157 Вызывает check(CurrFile->GetValue().BuildRange.Overlaps(BlockRange))
160 Записывает в CurrChunk значение FindFirst(&CurrFile->GetValue().ChunkParts, CurrChunk, BlockRange)
161 Вызывает check(CurrChunk->GetValue().BuildRange.Overlaps(BlockRange))
164 Цикл с условием — while (CurrFile && CurrChunk)
166   Если (CurrFile->GetValue().BuildRange.Overlaps(BlockRange))
168     Если (CurrChunk->GetValue().BuildRange.Overlaps(BlockRange))
170       Объявляет — FChunkDListNode* NextChunk = CurrChunk->GetNextNode();
171       Объявляет — const FBlockRange OverlapRange = FBlockRange::FromIntersection(CurrChunk->GetValue().BuildRange, BlockRange);
172       Вызывает Handler(OverlapRange, CurrFile, CurrChunk)
174       Записывает в CurrChunk значение NextChunk
175       Цикл с условием — while (!CurrChunk && CurrFile)
177         Записывает в CurrFile значение CurrFile->GetNextNode()
178         Если (CurrFile)
180           Записывает в CurrChunk значение CurrFile->GetValue().ChunkParts.GetHead()
185     Иначе
187       Завершает вызов без значения
191   Иначе
193     Завершает вызов без значения
```

<a id="sym-1498944"></a>

## BuildPatchServices::FChunkSearcher::GetHead

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkSearch.h, строка 198 · function

```
FFileDListNode * BuildPatchServices::FChunkSearcher::GetHead()
```

Возвращает результат FileLinkedList.GetHead без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает FileLinkedList.GetHead()
```

<a id="sym-1498945"></a>

## BuildPatchServices::FChunkSearcher::BuildNewFileManifestList

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkSearch.h, строка 203 · function

```
FFileManifestList BuildPatchServices::FChunkSearcher::BuildNewFileManifestList()
```

AST · строки 203–217

```
205 Объявляет — FFileManifestList NewFileManifestList;
206 Вызывает NewFileManifestList.FileList.Reserve(FileLinkedList.Num())
207 Перебор — for (const FFileNode& FileNode : FileLinkedList)
209   Объявляет — FFileManifest& FileManifest = NewFileManifestList.FileList.Add_GetRef(*FileNode.Manifest);
210   Вызывает FileManifest.ChunkParts.Empty(FileNode.ChunkParts.Num())
211   Перебор — for (const FChunkNode& ChunkNode : FileNode.ChunkParts)
213     Вызывает FileManifest.ChunkParts.Add(ChunkNode.ChunkPart)
216 Возвращает NewFileManifestList
```

<a id="sym-1498946"></a>

## BuildPatchServices::FChunkSearcher::SetStart

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkSearch.h, строка 220 · function

```
void BuildPatchServices::FChunkSearcher::SetStart()
```

AST · строки 220–224

```
222 Записывает в CurrFile значение FileLinkedList.GetHead()
223 Записывает в CurrChunk значение CurrFile->GetValue().ChunkParts.GetHead()
```

<a id="sym-1498947"></a>

## BuildPatchServices::FChunkSearcher::FindFirst

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkSearch.h, строка 227 · function

```
ListNodeType * BuildPatchServices::FChunkSearcher::FindFirst(ListType * List,ListNodeType * Current,const FBlockRange & BlockRange)
```

AST · строки 227–264

```
230 Если (BlockRange.GetLast() < Current->GetValue().BuildRange.GetFirst())
232   Цикл с условием — while (Current && !Current->GetValue().BuildRange.Overlaps(BlockRange))
234     Записывает в Current значение Current->GetPrevNode()
238 Иначе
240   Цикл с условием — while (Current && !Current->GetValue().BuildRange.Overlaps(BlockRange))
242     Записывает в Current значение Current->GetNextNode()
246 Цикл с условием — while (Current && (Current->GetValue().BuildRange.Overlaps(BlockRange) || Current->GetValue().BuildRange.GetSize() == 0))
248   Записывает в Current значение Current->GetPrevNode()
251 Если (!Current)
253   Записывает в Current значение List->GetHead()
256 Иначе
258   Цикл с условием — while (Current && !Current->GetValue().BuildRange.Overlaps(BlockRange))
260     Записывает в Current значение Current->GetNextNode()
263 Возвращает Current
```

<a id="sym-1498948"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChunkWriter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1498949"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogChunkWriter)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1498950"></a>

## BuildPatchServices::FWriterChunkDataAccess::FWriterChunkDataAccess

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 40 · function

```
BuildPatchServices::FWriterChunkDataAccess::FWriterChunkDataAccess(TArray<uint8> & InDataRef,FChunkHeader & InHeaderRef)
```

AST · строки 40–44

```
41 Инициализирует — : DataRef(InDataRef) , HeaderRef(InHeaderRef)
43 Пустое тело функции.
```

<a id="sym-1498951"></a>

## BuildPatchServices::FWriterChunkDataAccess::GetDataLock

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 46 · function

```
void BuildPatchServices::FWriterChunkDataAccess::GetDataLock(const uint8 ** OutChunkData,const FChunkHeader ** OutChunkHeader) const
```

AST · строки 46–50

```
48 Записывает в (*OutChunkData) значение DataRef.GetData()
49 Записывает в (*OutChunkHeader) значение &HeaderRef
```

<a id="sym-1498952"></a>

## BuildPatchServices::FWriterChunkDataAccess::GetDataLock

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 51 · function

```
void BuildPatchServices::FWriterChunkDataAccess::GetDataLock(uint8 ** OutChunkData,FChunkHeader ** OutChunkHeader)
```

AST · строки 51–55

```
53 Записывает в (*OutChunkData) значение DataRef.GetData()
54 Записывает в (*OutChunkHeader) значение &HeaderRef
```

<a id="sym-1498953"></a>

## BuildPatchServices::FWriterChunkDataAccess::ReleaseDataLock

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 56 · function

```
void BuildPatchServices::FWriterChunkDataAccess::ReleaseDataLock() const
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-1498954"></a>

## BuildPatchServices::FParallelChunkWriter::FParallelChunkWriter

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 70 · function

```
BuildPatchServices::FParallelChunkWriter::FParallelChunkWriter(FParallelChunkWriterConfig InConfig,IFileSystem * InFileSystem,IChunkDataSerialization * InChunkDataSerialization,FStatsCollector * InStatsCollector)
```

AST · строки 70–117

```
71 Инициализирует — : Config(MoveTemp(InConfig)) , FileSystem(InFileSystem) , ChunkDataSerialization(InChunkDataSerialization) , StatsCollector(InStatsCollector) , bMoreDataIsExpected(true) , bShouldAbort(false) , InFlightChunks(0)
79 Записывает в StatUncompressesData значение 0
80 Записывает в StatSerlialiseTime значение StatsCollector->CreateStat(TEXT("Chunk Writer: Serialize Time"), EStatFormat::Timer)
81 Записывает в StatChunksSaved значение StatsCollector->CreateStat(TEXT("Chunk Writer: Num Saved"), EStatFormat::Value)
82 Записывает в StatDataWritten значение StatsCollector->CreateStat(TEXT("Chunk Writer: Data Size Written"), EStatFormat::DataSize)
83 Записывает в StatCompressionRatio значение StatsCollector->CreateStat(TEXT("Chunk Writer: Compression Ratio"), EStatFormat::Percentage)
84 Записывает в StatDataWriteSpeed значение StatsCollector->CreateStat(TEXT("Chunk Writer: Data Write Speed"), EStatFormat::DataSpeed)
87 Объявляет — bool bMakeDirSuccess = false;
88 Объявляет — int32 RetryCount = Config.OperationRetryCount;
89 Цикл с условием — while (!bMakeDirSuccess && RetryCount-- >= 0)
91   Если (FileSystem->MakeDirectory(*Config.ChunkDirectory))
93     Записывает в bMakeDirSuccess значение true
94     Переходит к следующей итерации — continue;
97   Если (RetryCount >= 0)
99     Вызывает UE_LOGF(LogChunkWriter, Verbose, "Retry to create cloud directory (%ls), attempts left (%d).", *Config.ChunkDirectory, RetryCount + 1)
100     Вызывает FPlatformProcess::Sleep(Config.OperationRetryTime)
104 Если (!bMakeDirSuccess)
106   Вызывает UE_LOGF(LogChunkWriter, Error, "Could not create cloud directory (%ls).", *Config.ChunkDirectory)
107   Вызывает check(bMakeDirSuccess)
110 Цикл — for (int32 ThreadIdx = 0; ThreadIdx < Config.NumberOfThreads; ++ThreadIdx)
112   Вызывает WriterThreads.Add(Async(EAsyncExecution::Thread, [this]() { WriterThread(); }))
```

<a id="sym-1498955"></a>

## BuildPatchServices::FParallelChunkWriter::FParallelChunkWriter::__anonf050c68b0102

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 113 · function

```
BuildPatchServices::FParallelChunkWriter::FParallelChunkWriter::__anonf050c68b0102()
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [this]
114 Вызывает WriterThread()
```

<a id="sym-1498956"></a>

## BuildPatchServices::FParallelChunkWriter::~FParallelChunkWriter

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 119 · function

```
BuildPatchServices::FParallelChunkWriter::~FParallelChunkWriter()
```

AST · строки 119–127

```
121 Вызывает Abort()
122 Перебор — for (const TFuture<void>& Thread : WriterThreads)
124   Вызывает Thread.Wait()
126 Вызывает WriterThreads.Empty()
```

<a id="sym-1498957"></a>

## BuildPatchServices::FParallelChunkWriter::AddChunkData

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 130 · function

```
bool BuildPatchServices::FParallelChunkWriter::AddChunkData(TArray<uint8> ChunkData,const FGuid & ChunkGuid,const uint64 & ChunkHash,const FSHAHash & ChunkSha)
```

AST · строки 130–153

```
132 Если (!bShouldAbort)
134   Вызывает DebugCheckSingleProducer()
136   Вызывает check(Config.FeatureLevel >= EFeatureLevel::VariableSizeChunksWithoutWindowSizeChunkInfo || ChunkData.Num() == LegacyFixedChunkWindow)
137   Вызывает InFlightChunks.Increment()
139   Цикл с условием — while (ChunkDataJobQueueCount.GetValue() >= Config.MaxQueueSize)
141     Если (bShouldAbort)
143       Вызывает InFlightChunks.Decrement()
144       Возвращает false
146     Вызывает FPlatformProcess::Sleep(0)
148   Вызывает ChunkDataJobQueueCount.Increment()
149   Вызывает ChunkDataJobQueue.Enqueue(FChunkDataJob(MoveTemp(ChunkData), ChunkGuid, ChunkHash, ChunkSha))
150   Возвращает true
152 Возвращает false
```

<a id="sym-1498958"></a>

## BuildPatchServices::FParallelChunkWriter::GetInFlightChunkCount

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 155 · function

```
int32 BuildPatchServices::FParallelChunkWriter::GetInFlightChunkCount()
```

Возвращает результат InFlightChunks.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает InFlightChunks.GetValue()
```

<a id="sym-1498959"></a>

## BuildPatchServices::FParallelChunkWriter::Abort

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 160 · function

```
void BuildPatchServices::FParallelChunkWriter::Abort()
```

AST · строки 160–164

```
162 Записывает в bShouldAbort значение true
163 Записывает в bMoreDataIsExpected значение false
```

<a id="sym-1498960"></a>

## BuildPatchServices::FParallelChunkWriter::HasAborted

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 166 · function

```
bool BuildPatchServices::FParallelChunkWriter::HasAborted() const
```

AST · строки 166–169

```
168 Возвращает bShouldAbort
```

<a id="sym-1498961"></a>

## BuildPatchServices::FParallelChunkWriter::OnProcessComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 171 · function

```
FParallelChunkWriterSummaries BuildPatchServices::FParallelChunkWriter::OnProcessComplete()
```

AST · строки 171–210

```
173 Записывает в bMoreDataIsExpected значение false
174 Перебор — for (const TFuture<void>& Thread : WriterThreads)
176   Вызывает Thread.Wait()
178 Вызывает WriterThreads.Empty()
179 Записывает в ParallelChunkWriterSummaries.FeatureLevel значение Config.FeatureLevel
180 Объявляет — FChunkOutputSize ChunkOutputSize;
181 Цикл с условием — while (ChunkOutputCompressedSizeQueue.Dequeue(ChunkOutputSize))
183   Вызывает ParallelChunkWriterSummaries.ChunkOutputCompressedSizes.Add(ChunkOutputSize.Get<0>(), ChunkOutputSize.Get<1>())
185 Цикл с условием — while (ChunkOutputFileSizeQueue.Dequeue(ChunkOutputSize))
187   Вызывает ParallelChunkWriterSummaries.ChunkOutputFileSizes.Add(ChunkOutputSize.Get<0>(), ChunkOutputSize.Get<1>())
189 Объявляет — FChunkOutputHash ChunkOutputHash;
190 Цикл с условием — while (ChunkOutputHashQueue.Dequeue(ChunkOutputHash))
192   Вызывает ParallelChunkWriterSummaries.ChunkOutputHashes.Add(ChunkOutputHash.Get<0>(), ChunkOutputHash.Get<1>())
194 Объявляет — FChunkOutputSha ChunkOutputSha;
195 Цикл с условием — while (ChunkOutputShaQueue.Dequeue(ChunkOutputSha))
197   Вызывает ParallelChunkWriterSummaries.ChunkOutputShas.Add(ChunkOutputSha.Get<0>(), ChunkOutputSha.Get<1>())
199 Объявляет — FChunkOutputSecretId ChunkOutputSecretId;
200 Цикл с условием — while (ChunkOutputSecretIdQueue.Dequeue(ChunkOutputSecretId))
202   Вызывает ParallelChunkWriterSummaries.ChunkOutputSecretIds.Add(ChunkOutputSecretId.Get<0>(), ChunkOutputSecretId.Get<1>())
204 Объявляет — FChunkOutputAuthTag ChunkOutputAuthTag;
205 Цикл с условием — while (ChunkOutputAuthTagQueue.Dequeue(ChunkOutputAuthTag))
207   Вызывает ParallelChunkWriterSummaries.ChunkOutputAuthTags.Add(ChunkOutputAuthTag.Get<0>(), ChunkOutputAuthTag.Get<1>())
209 Возвращает ParallelChunkWriterSummaries
```

<a id="sym-1498962"></a>

## BuildPatchServices::FParallelChunkWriter::OnChunkFileWritten

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 212 · function

```
FOnChunkFileWritten & BuildPatchServices::FParallelChunkWriter::OnChunkFileWritten()
```

Границы Ctags · строки 212–215

```
214 Возвращает ChunkFileWrittenEvent
```

<a id="sym-1498963"></a>

## BuildPatchServices::FParallelChunkWriter::OnChunkFileWriteFailed

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 217 · function

```
FOnChunkFileWriteFailed & BuildPatchServices::FParallelChunkWriter::OnChunkFileWriteFailed()
```

Границы Ctags · строки 217–220

```
219 Возвращает ChunkFileWriteFailedEvent
```

<a id="sym-1498964"></a>

## BuildPatchServices::FParallelChunkWriter::PumpEvents

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 222 · function

```
void BuildPatchServices::FParallelChunkWriter::PumpEvents()
```

AST · строки 222–235

```
224 Объявляет — FChunkFileCompleteInfo CompletionInfo;
225 Цикл с условием — while (ChunkCompleteQueue.Dequeue(CompletionInfo))
227   Вызывает OnChunkFileWritten().Broadcast(CompletionInfo.Get<0>(), CompletionInfo.Get<1>(), CompletionInfo.Get<2>())
228   Вызывает InFlightChunks.Decrement()
230 Объявляет — FString FailedFilename;
231 Цикл с условием — while (ChunkFailedQueue.Dequeue(FailedFilename))
233   Вызывает OnChunkFileWriteFailed().Broadcast(FailedFilename)
```

<a id="sym-1498965"></a>

## BuildPatchServices::FParallelChunkWriter::WriterThread

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 239 · function

```
void BuildPatchServices::FParallelChunkWriter::WriterThread()
```

AST · строки 239–378

```
241 Объявляет — TArray<uint8> ChunkFileBytes;
242 Объявляет — uint64 ChunkWriteTime;
243 Объявляет — bool bReceivedJob;
244 Объявляет — FChunkDataJob ChunkDataJob;
245 Цикл с условием — while (!bShouldAbort && (bMoreDataIsExpected || ChunkDataJobQueueCount.GetValue() > 0))
247   Вызывает ChunkDataJobQueueConsumerCS.Lock()
248   Записывает в bReceivedJob значение ChunkDataJobQueue.Dequeue(ChunkDataJob)
249   Вызывает ChunkDataJobQueueConsumerCS.Unlock()
250   Если (bReceivedJob)
252     Вызывает ChunkDataJobQueueCount.Decrement()
253     Объявляет — TArray<uint8>& ChunkData = ChunkDataJob.Get<0>();
254     Объявляет — FGuid& ChunkGuid = ChunkDataJob.Get<1>();
255     Объявляет — uint64& ChunkHash = ChunkDataJob.Get<2>();
256     Объявляет — FSHAHash& ChunkSha = ChunkDataJob.Get<3>();
257     Объявляет — FChunkHeader ChunkHeader;
258     Записывает в ChunkHeader.Guid значение ChunkGuid
259     Записывает в ChunkHeader.DataSizeCompressed значение ChunkData.Num()
260     Записывает в ChunkHeader.DataSizeUncompressed значение ChunkData.Num()
261     Записывает в ChunkHeader.StoredAs значение EChunkStorageFlags::RawData
262     Записывает в ChunkHeader.HashType значение EChunkHashFlags::RollingPoly64 | EChunkHashFlags::Sha1
263     Записывает в ChunkHeader.RollingHash значение ChunkHash
264     Записывает в ChunkHeader.SHAHash значение ChunkSha
265     Объявляет — const TUniquePtr<FWriterChunkDataAccess> ChunkDataAccess(new FWriterChunkDataAccess(ChunkData, ChunkHeader));
268     Вызывает ChunkFileBytes.Reset()
269     Объявляет — FMemoryWriter ChunkBytesWriter(ChunkFileBytes);
270     Вызывает FStatsCollector::AccumulateTimeBegin(ChunkWriteTime)
271     Объявляет — const EChunkSaveResult ChunkSaveResult = ChunkDataSerialization->SaveToArchive(ChunkBytesWriter, ChunkDataAccess.Get());
272     Вызывает FStatsCollector::AccumulateTimeEnd(StatSerlialiseTime, ChunkWriteTime)
273     Объявляет — const int64 ChunkFileSize = ChunkFileBytes.Num();
274     Объявляет — bool bChunkSuccess = ChunkBytesWriter.Close() && ChunkSaveResult == EChunkSaveResult::Success;
275     Если (!bChunkSuccess)
277       Вызывает UE_LOGF(LogChunkWriter, Log, "Could not serialise chunk to memory [%d %ls].", ChunkBytesWriter.IsError(), ToString(ChunkSaveResult))
279     Объявляет — const FString NewChunkFilename = Config.ChunkDirectory / FBuildPatchUtils::GetChunkNewFilename(Config.FeatureLevel, ChunkHeader);
280     Объявляет — const bool bSaveToFile = bChunkSuccess && (Config.bResaveExistingChunks || !FileSystem->FileExists(*NewChunkFilename));
281     Если (bSaveToFile)
283       Записывает в bChunkSuccess значение false
284       Объявляет — int32 RetryCount = Config.OperationRetryCount;
285       Цикл с условием — while (!bShouldAbort && !bChunkSuccess && RetryCount-- >= 0)
287         Вызывает FStatsCollector::AccumulateTimeBegin(ChunkWriteTime)
288         Вызывает FileSystem->MakeDirectory(*FPaths::GetPath(NewChunkFilename))
289         Записывает в bChunkSuccess значение FileSystem->SaveArrayToFile(*NewChunkFilename, ChunkFileBytes) && FileSystem->FileExists(*NewChunkFilename)
290         Вызывает FStatsCollector::AccumulateTimeEnd(StatSerlialiseTime, ChunkWriteTime)
291         Если (!bChunkSuccess)
293           Вызывает UE_LOGF(LogChunkWriter, Log, "Could not create chunk (%ls). %ls", *NewChunkFilename, RetryCount > 0 ? TEXT("Retrying...") : TEXT("Fatal!"))
294           Вызывает FPlatformProcess::Sleep(Config.OperationRetryTime)
295           Переходит к следующей итерации — continue;
297         Вызывает ChunkOutputCompressedSizeQueue.Enqueue(FChunkOutputSize(ChunkGuid, ChunkHeader.DataSizeCompressed))
298         Вызывает ChunkOutputFileSizeQueue.Enqueue(FChunkOutputSize(ChunkGuid, ChunkFileSize))
299         Если (EnumHasAnyFlags(ChunkHeader.StoredAs, EChunkStorageFlags::Encrypted))
301           Вызывает ChunkOutputSecretIdQueue.Enqueue(FChunkOutputSecretId(ChunkGuid, ChunkHeader.EncryptionSecretId))
302           Вызывает ChunkOutputAuthTagQueue.Enqueue(FChunkOutputAuthTag(ChunkGuid, ChunkHeader.AESAuthTag))
304         Вызывает ChunkOutputHashQueue.Enqueue(FChunkOutputHash(ChunkGuid, ChunkHash))
305         Вызывает ChunkOutputShaQueue.Enqueue(FChunkOutputSha(ChunkGuid, ChunkSha))
306         Если (OnChunkFileWritten().IsBound())
308           Объявляет — FMD5 Md5Gen;
309           Объявляет — FMD5Hash MD5Hash;
310           Объявляет — FSHAHash SHA1Hash;
311           Вызывает Md5Gen.Update(ChunkFileBytes.GetData(), ChunkFileBytes.Num())
312           Вызывает MD5Hash.Set(Md5Gen)
313           Вызывает FSHA1::HashBuffer(ChunkFileBytes.GetData(), ChunkFileBytes.Num(), SHA1Hash.Hash)
314           Вызывает ChunkCompleteQueue.Enqueue(FChunkFileCompleteInfo(NewChunkFilename, MD5Hash, SHA1Hash))
316         Иначе
318           Вызывает InFlightChunks.Decrement()
320         Вызывает FStatsCollector::Accumulate(StatChunksSaved, 1)
321         Вызывает FStatsCollector::Accumulate(StatDataWritten, ChunkFileSize)
322         Вызывает FStatsCollector::Accumulate(&StatUncompressesData, ChunkHeader.HeaderSize + ChunkHeader.DataSizeUncompressed)
323         Объявляет — const double DataWrittenD = *StatDataWritten;
324         Объявляет — const double UncompressesDataD = StatUncompressesData;
325         Если (UncompressesDataD > 0)
327           Вызывает FStatsCollector::SetAsPercentage(StatCompressionRatio, DataWrittenD / UncompressesDataD)
329         Объявляет — const double SerlialiseTime = FStatsCollector::CyclesToSeconds(*StatSerlialiseTime);
330         Если (SerlialiseTime > 0)
332           Вызывает FStatsCollector::Set(StatDataWriteSpeed, *StatDataWritten / SerlialiseTime)
336     Иначе
338       Объявляет — TUniquePtr<FArchive> ChunkFile = FileSystem->CreateFileReader(*NewChunkFilename);
339       Записывает в bChunkSuccess значение ChunkFile.IsValid()
340       Если (bChunkSuccess)
342         Операция — *ChunkFile << ChunkHeader
343         Вызывает ChunkOutputCompressedSizeQueue.Enqueue(FChunkOutputSize(ChunkGuid, ChunkHeader.DataSizeCompressed))
344         Вызывает ChunkOutputFileSizeQueue.Enqueue(FChunkOutputSize(ChunkGuid, ChunkFile->TotalSize()))
345         Вызывает ChunkOutputHashQueue.Enqueue(FChunkOutputHash(ChunkGuid, ChunkHeader.RollingHash))
346         Вызывает ChunkOutputShaQueue.Enqueue(FChunkOutputSha(ChunkGuid, ChunkHeader.SHAHash))
347         Если (EnumHasAnyFlags(ChunkHeader.StoredAs, EChunkStorageFlags::Encrypted))
349           Вызывает ChunkOutputSecretIdQueue.Enqueue(FChunkOutputSecretId(ChunkGuid, ChunkHeader.EncryptionSecretId))
350           Вызывает ChunkOutputAuthTagQueue.Enqueue(FChunkOutputAuthTag(ChunkGuid, ChunkHeader.AESAuthTag))
352         Вызывает InFlightChunks.Decrement()
353         Вызывает UE_LOGF(LogChunkWriter, Log, "Skipped save of existing chunk (%ls).", *NewChunkFilename)
355       Иначе
357         Вызывает UE_LOGF(LogChunkWriter, Log, "Could not read existing chunk (%ls).", *NewChunkFilename)
360     Если (!bChunkSuccess)
362       Вызывает InFlightChunks.Decrement()
363       Если (OnChunkFileWriteFailed().IsBound())
365         Вызывает ChunkFailedQueue.Enqueue(NewChunkFilename)
367       Иначе
369         Вызывает UE_LOGF(LogChunkWriter, Fatal, "Failed to serialise chunk (%ls).", *NewChunkFilename)
373   Иначе
375     Вызывает FPlatformProcess::Sleep(1.0f/10.0f)
```

<a id="sym-1498966"></a>

## BuildPatchServices::FParallelChunkWriter::DebugCheckSingleProducer

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 380 · function

```
void BuildPatchServices::FParallelChunkWriter::DebugCheckSingleProducer()
```

AST · строки 380–393

```
382 Ветка препроцессора — #if !UE_BUILD_SHIPPING
383   Объявляет — const uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
384   Если (ProducerThreadId.IsSet())
386     Вызывает check(CurrentThreadId == ProducerThreadId.GetValue())
388   Иначе
390     Записывает в ProducerThreadId значение CurrentThreadId
```

<a id="sym-1498967"></a>

## BuildPatchServices::FParallelChunkWriterFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.cpp, строка 435 · function

```
IParallelChunkWriter * BuildPatchServices::FParallelChunkWriterFactory::Create(FParallelChunkWriterConfig Config,IFileSystem * FileSystem,IChunkDataSerialization * ChunkDataSerialization,FStatsCollector * StatsCollector)
```

AST · строки 435–438

```
437 Возвращает new FParallelChunkWriter(MoveTemp(Config), FileSystem, ChunkDataSerialization, StatsCollector)
```

<a id="sym-1498968"></a>

## BuildPatchServices::IParallelChunkWriter::~IParallelChunkWriter

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.h, строка 42 · prototype

```
BuildPatchServices::IParallelChunkWriter::~IParallelChunkWriter()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1498969"></a>

## BuildPatchServices::IParallelChunkWriter::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.h, строка 51 · prototype

```
BuildPatchServices::IParallelChunkWriter::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FOnChunkFileWritten,const FString &,const FMD5Hash &,const FSHAHash &)
```

[Одноимённые определения макроса](macros.md#macro-378)

Комментарий исходника

```
Declares an event type exposed on this class for when chunks have been saved to the cloud directory.
The event offers two types of hash of the filedata saved out.
@param FullFilePath   The full file path on disk for the file saved.
@param MD5Hash        The MD5 checksum for the file data.
@param SHA1Hash       The SHA1 checksum for the file data. This is not the ChunkSha, it is the serialized file SHA1.
```

<a id="sym-1498970"></a>

## BuildPatchServices::IParallelChunkWriter::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.h, строка 58 · prototype

```
BuildPatchServices::IParallelChunkWriter::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnChunkFileWriteFailed,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Declares an event type exposed on this class for when chunks have failed to be saved to the cloud directory.
The event offers an error message of happened error.
@param FullFilePath   The full file path on disk for for the file that failed.
```

<a id="sym-1498971"></a>

## BuildPatchServices::IParallelChunkWriter::OnChunkFileWritten

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.h, строка 63 · prototype

```
FOnChunkFileWritten & BuildPatchServices::IParallelChunkWriter::OnChunkFileWritten()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498972"></a>

## BuildPatchServices::IParallelChunkWriter::OnChunkFileWriteFailed

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.h, строка 68 · prototype

```
FOnChunkFileWriteFailed & BuildPatchServices::IParallelChunkWriter::OnChunkFileWriteFailed()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498973"></a>

## BuildPatchServices::IParallelChunkWriter::PumpEvents

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.h, строка 74 · prototype

```
void BuildPatchServices::IParallelChunkWriter::PumpEvents()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498974"></a>

## BuildPatchServices::IParallelChunkWriter::AddChunkData

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.h, строка 84 · prototype

```
bool BuildPatchServices::IParallelChunkWriter::AddChunkData(TArray<uint8> ChunkData,const FGuid & ChunkGuid,const uint64 & ChunkHash,const FSHAHash & ChunkSha)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498975"></a>

## BuildPatchServices::IParallelChunkWriter::GetInFlightChunkCount

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.h, строка 89 · prototype

```
int32 BuildPatchServices::IParallelChunkWriter::GetInFlightChunkCount()
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498976"></a>

## BuildPatchServices::IParallelChunkWriter::OnProcessComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.h, строка 95 · prototype

```
FParallelChunkWriterSummaries BuildPatchServices::IParallelChunkWriter::OnProcessComplete()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498977"></a>

## BuildPatchServices::IParallelChunkWriter::Abort

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.h, строка 100 · prototype

```
void BuildPatchServices::IParallelChunkWriter::Abort()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498978"></a>

## BuildPatchServices::IParallelChunkWriter::HasAborted

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.h, строка 106 · prototype

```
bool BuildPatchServices::IParallelChunkWriter::HasAborted() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1498979"></a>

## BuildPatchServices::FParallelChunkWriterFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/ChunkWriter.h, строка 113 · prototype

```
IParallelChunkWriter * BuildPatchServices::FParallelChunkWriterFactory::Create(FParallelChunkWriterConfig Config,IFileSystem * FileSystem,IChunkDataSerialization * ChunkDataSerialization,FStatsCollector * StatsCollector)
```

[Разбор связанной реализации](symbols-1499.md#sym-1498967)

<a id="sym-1498980"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCloudEnumeration,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1498981"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogCloudEnumeration)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1498982"></a>

## BuildPatchServices::FTriggerExitScope::FTriggerExitScope

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 22 · function

```
BuildPatchServices::FTriggerExitScope::FTriggerExitScope(FEvent * InEvent)
```

AST · строки 22–24

```
23 Инициализирует — : Event(InEvent)
24 Пустое тело функции.
```

<a id="sym-1498983"></a>

## BuildPatchServices::FTriggerExitScope::~FTriggerExitScope

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 25 · function

```
BuildPatchServices::FTriggerExitScope::~FTriggerExitScope()
```

Передаёт управление Event->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Event->Trigger()
```

<a id="sym-1498984"></a>

## BuildPatchServices::FCloudEnumeration::FCloudEnumeration

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 45 · prototype

```
BuildPatchServices::FCloudEnumeration::FCloudEnumeration(const FString & CloudDirectory,const FDateTime & ManifestAgeThreshold,const TFunction<bool (const IBuildManifest &)> & InPredicate,const EFeatureLevel & InOutputFeatureLevel,FStatsCollector * StatsCollector)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499004)

Комментарий исходника

```
Creates an instance of FCloudEnumeration for managing cloud uploaded manifests and chunks.

@param CloudDirectory The cloud root directory.
@param ManifestAgeThreshold The threshold age for manifest files; files older than this will be ignored.
@param Predicate A callable that takes a const reference to an IBuildManifest and returns true to include the manifest, or false to ignore it.
@param OutputFeatureLevel The desired feature level for enumerated output.
@param StatsCollector A pointer to the statistics collector for recording related data.
```

<a id="sym-1498985"></a>

## BuildPatchServices::FCloudEnumeration::~FCloudEnumeration

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 46 · prototype

```
BuildPatchServices::FCloudEnumeration::~FCloudEnumeration()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499006)

<a id="sym-1498986"></a>

## BuildPatchServices::FCloudEnumeration::IsComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 48 · prototype

```
bool BuildPatchServices::FCloudEnumeration::IsComplete() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499007)

<a id="sym-1498987"></a>

## BuildPatchServices::FCloudEnumeration::GetUniqueWindowSizes

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 49 · prototype

```
const TSet<uint32> & BuildPatchServices::FCloudEnumeration::GetUniqueWindowSizes() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499008)

<a id="sym-1498988"></a>

## BuildPatchServices::FCloudEnumeration::GetChunkInventory

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 50 · prototype

```
const TMap<uint64,TSet<FGuid>> & BuildPatchServices::FCloudEnumeration::GetChunkInventory() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499009)

<a id="sym-1498989"></a>

## BuildPatchServices::FCloudEnumeration::GetChunkFileSizes

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 51 · prototype

```
const TMap<FGuid,int64> & BuildPatchServices::FCloudEnumeration::GetChunkFileSizes() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499010)

<a id="sym-1498990"></a>

## BuildPatchServices::FCloudEnumeration::GetChunkCompressedSizes

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 52 · prototype

```
const TMap<FGuid,int64> & BuildPatchServices::FCloudEnumeration::GetChunkCompressedSizes() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499011)

<a id="sym-1498991"></a>

## BuildPatchServices::FCloudEnumeration::GetChunkShaHashes

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 53 · prototype

```
const TMap<FGuid,FSHAHash> & BuildPatchServices::FCloudEnumeration::GetChunkShaHashes() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499012)

<a id="sym-1498992"></a>

## BuildPatchServices::FCloudEnumeration::GetChunkAESAuthTags

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 54 · prototype

```
const TMap<FGuid,FAESAuthTag> & BuildPatchServices::FCloudEnumeration::GetChunkAESAuthTags() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499013)

<a id="sym-1498993"></a>

## BuildPatchServices::FCloudEnumeration::GetChunkWindowSizes

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 55 · prototype

```
const TMap<FGuid,uint32> & BuildPatchServices::FCloudEnumeration::GetChunkWindowSizes() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499014)

<a id="sym-1498994"></a>

## BuildPatchServices::FCloudEnumeration::GetChunkSecretIds

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 56 · prototype

```
const TMap<FGuid,FGuid> & BuildPatchServices::FCloudEnumeration::GetChunkSecretIds() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499015)

<a id="sym-1498995"></a>

## BuildPatchServices::FCloudEnumeration::IsChunkFeatureLevelMatch

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 57 · prototype

```
bool BuildPatchServices::FCloudEnumeration::IsChunkFeatureLevelMatch(const FGuid & ChunkId) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499016)

<a id="sym-1498996"></a>

## BuildPatchServices::FCloudEnumeration::GetChunkHash

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 58 · prototype

```
const uint64 & BuildPatchServices::FCloudEnumeration::GetChunkHash(const FGuid & ChunkId) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499017)

<a id="sym-1498997"></a>

## BuildPatchServices::FCloudEnumeration::GetChunkShaHash

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 59 · prototype

```
const FSHAHash & BuildPatchServices::FCloudEnumeration::GetChunkShaHash(const FGuid & ChunkId) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499018)

<a id="sym-1498998"></a>

## BuildPatchServices::FCloudEnumeration::GetIdenticalChunks

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 60 · prototype

```
const TMap<FSHAHash,TSet<FGuid>> & BuildPatchServices::FCloudEnumeration::GetIdenticalChunks() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499019)

<a id="sym-1498999"></a>

## BuildPatchServices::FCloudEnumeration::GetUnsupportedFeatureLevelBuilds

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 61 · prototype

```
const TArray<FString> & BuildPatchServices::FCloudEnumeration::GetUnsupportedFeatureLevelBuilds() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499020)

<a id="sym-1499000"></a>

## BuildPatchServices::FCloudEnumeration::EnumerateCloud

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 64 · prototype

```
void BuildPatchServices::FCloudEnumeration::EnumerateCloud()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499021)

