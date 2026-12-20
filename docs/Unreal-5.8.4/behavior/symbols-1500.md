# Записи 1499001–1500000

[По модулям](README.md) · [Предыдущий том](symbols-1499.md) · [Следующий том](symbols-1501.md)

<a id="sym-1499001"></a>

## BuildPatchServices::FCloudEnumeration::AsyncLoadManifest

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 65 · prototype

```
TFuture<FBuildPatchAppManifestPtr> BuildPatchServices::FCloudEnumeration::AsyncLoadManifest(const FString & ManifestFilename)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499022)

<a id="sym-1499002"></a>

## BuildPatchServices::FCloudEnumeration::EnumerateManifestData

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 66 · prototype

```
void BuildPatchServices::FCloudEnumeration::EnumerateManifestData(const FBuildPatchAppManifestRef & Manifest)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499024)

<a id="sym-1499003"></a>

## BuildPatchServices::FCloudEnumeration::CalculateChunkWindowSizes

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 67 · prototype

```
TTuple<TSet<uint32>,TMap<FGuid,uint32>> BuildPatchServices::FCloudEnumeration::CalculateChunkWindowSizes(const FBuildPatchAppManifestRef & Manifest)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499026)

<a id="sym-1499004"></a>

## BuildPatchServices::FCloudEnumeration::FCloudEnumeration

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 100 · function

```
BuildPatchServices::FCloudEnumeration::FCloudEnumeration(const FString & InCloudDirectory,const FDateTime & InManifestAgeThreshold,const TFunction<bool (const IBuildManifest &)> & InPredicate,const EFeatureLevel & InOutputFeatureLevel,FStatsCollector * InStatsCollector)
```

AST · строки 100–121

```
101 Инициализирует — : CloudDirectory(InCloudDirectory) , ManifestAgeThreshold(InManifestAgeThreshold) , Predicate(InPredicate) , FeatureLevelChunkSubdir(ManifestVersionHelpers::GetChunkSubdir(InOutputFeatureLevel)) , ManifestLoadedEvent(FPlatformProcess::GetSynchEventFromPool()) , StatsCollector(InStatsCollector)
109 Записывает в StatManifestsFound значение StatsCollector->CreateStat(TEXT("Cloud Enumeration: Manifests Found"), EStatFormat::Value)
110 Записывает в StatManifestsLoading значение StatsCollector->CreateStat(TEXT("Cloud Enumeration: Manifests Loading"), EStatFormat::Value)
111 Записывает в StatManifestsLoaded значение StatsCollector->CreateStat(TEXT("Cloud Enumeration: Manifests Loaded"), EStatFormat::Value)
112 Записывает в StatManifestsRejected значение StatsCollector->CreateStat(TEXT("Cloud Enumeration: Manifests Rejected"), EStatFormat::Value)
113 Записывает в StatChunksEnumerated значение StatsCollector->CreateStat(TEXT("Cloud Enumeration: Chunks Enumerated"), EStatFormat::Value)
114 Записывает в StatChunksRejected значение StatsCollector->CreateStat(TEXT("Cloud Enumeration: Chunks Rejected"), EStatFormat::Value)
115 Записывает в StatTotalTime значение StatsCollector->CreateStat(TEXT("Cloud Enumeration: Enumeration Time"), EStatFormat::Timer)
116 Записывает в StatUniqueWindowSizes значение StatsCollector->CreateStat(TEXT("Cloud Enumeration: Unique Window Sizes"), EStatFormat::Value)
119 Объявляет — TFunction<void()> Task = [this]() { EnumerateCloud(); };
120 Записывает в Future значение Async(EAsyncExecution::Thread, MoveTemp(Task))
```

<a id="sym-1499005"></a>

## BuildPatchServices::FCloudEnumeration::FCloudEnumeration::__anon6b0415f30102

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 119 · function

```
BuildPatchServices::FCloudEnumeration::FCloudEnumeration::__anon6b0415f30102()
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [this]
119 Вызывает EnumerateCloud()
```

<a id="sym-1499006"></a>

## BuildPatchServices::FCloudEnumeration::~FCloudEnumeration

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 123 · function

```
BuildPatchServices::FCloudEnumeration::~FCloudEnumeration()
```

AST · строки 123–127

```
125 Вызывает Future.Wait()
126 Вызывает FPlatformProcess::ReturnSynchEventToPool(ManifestLoadedEvent)
```

<a id="sym-1499007"></a>

## BuildPatchServices::FCloudEnumeration::IsComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 129 · function

```
bool BuildPatchServices::FCloudEnumeration::IsComplete() const
```

Возвращает результат Future.IsReady без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает Future.IsReady()
```

<a id="sym-1499008"></a>

## BuildPatchServices::FCloudEnumeration::GetUniqueWindowSizes

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 134 · function

```
const TSet<uint32> & BuildPatchServices::FCloudEnumeration::GetUniqueWindowSizes() const
```

Границы Ctags · строки 134–138

```
136 Вызывает Future.Wait()
137 Возвращает UniqueWindowSizes
```

<a id="sym-1499009"></a>

## BuildPatchServices::FCloudEnumeration::GetChunkInventory

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 140 · function

```
const TMap<uint64,TSet<FGuid>> & BuildPatchServices::FCloudEnumeration::GetChunkInventory() const
```

Границы Ctags · строки 140–144

```
142 Вызывает Future.Wait()
143 Возвращает ChunkInventory
```

<a id="sym-1499010"></a>

## BuildPatchServices::FCloudEnumeration::GetChunkFileSizes

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 146 · function

```
const TMap<FGuid,int64> & BuildPatchServices::FCloudEnumeration::GetChunkFileSizes() const
```

Границы Ctags · строки 146–150

```
148 Вызывает Future.Wait()
149 Возвращает ChunkFileSizes
```

<a id="sym-1499011"></a>

## BuildPatchServices::FCloudEnumeration::GetChunkCompressedSizes

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 152 · function

```
const TMap<FGuid,int64> & BuildPatchServices::FCloudEnumeration::GetChunkCompressedSizes() const
```

Границы Ctags · строки 152–156

```
154 Вызывает Future.Wait()
155 Возвращает ChunkCompressedSizes
```

<a id="sym-1499012"></a>

## BuildPatchServices::FCloudEnumeration::GetChunkShaHashes

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 158 · function

```
const TMap<FGuid,FSHAHash> & BuildPatchServices::FCloudEnumeration::GetChunkShaHashes() const
```

Границы Ctags · строки 158–162

```
160 Вызывает Future.Wait()
161 Возвращает ChunkShaHashes
```

<a id="sym-1499013"></a>

## BuildPatchServices::FCloudEnumeration::GetChunkAESAuthTags

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 164 · function

```
const TMap<FGuid,FAESAuthTag> & BuildPatchServices::FCloudEnumeration::GetChunkAESAuthTags() const
```

Границы Ctags · строки 164–168

```
166 Вызывает Future.Wait()
167 Возвращает ChunkAESAuthTags
```

<a id="sym-1499014"></a>

## BuildPatchServices::FCloudEnumeration::GetChunkWindowSizes

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 170 · function

```
const TMap<FGuid,uint32> & BuildPatchServices::FCloudEnumeration::GetChunkWindowSizes() const
```

Границы Ctags · строки 170–174

```
172 Вызывает Future.Wait()
173 Возвращает ChunkWindowSizes
```

<a id="sym-1499015"></a>

## BuildPatchServices::FCloudEnumeration::GetChunkSecretIds

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 176 · function

```
const TMap<FGuid,FGuid> & BuildPatchServices::FCloudEnumeration::GetChunkSecretIds() const
```

Границы Ctags · строки 176–180

```
178 Вызывает Future.Wait()
179 Возвращает ChunkSecretIds
```

<a id="sym-1499016"></a>

## BuildPatchServices::FCloudEnumeration::IsChunkFeatureLevelMatch

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 182 · function

```
bool BuildPatchServices::FCloudEnumeration::IsChunkFeatureLevelMatch(const FGuid & ChunkId) const
```

AST · строки 182–186

```
184 Вызывает Future.Wait()
185 Возвращает FeatureLevelMatchedChunks.Contains(ChunkId)
```

<a id="sym-1499017"></a>

## BuildPatchServices::FCloudEnumeration::GetChunkHash

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 188 · function

```
const uint64 & BuildPatchServices::FCloudEnumeration::GetChunkHash(const FGuid & ChunkId) const
```

Границы Ctags · строки 188–192

```
190 Вызывает Future.Wait()
191 Возвращает ChunkHashes[ChunkId]
```

<a id="sym-1499018"></a>

## BuildPatchServices::FCloudEnumeration::GetChunkShaHash

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 194 · function

```
const FSHAHash & BuildPatchServices::FCloudEnumeration::GetChunkShaHash(const FGuid & ChunkId) const
```

Границы Ctags · строки 194–198

```
196 Вызывает Future.Wait()
197 Возвращает ChunkShaHashes[ChunkId]
```

<a id="sym-1499019"></a>

## BuildPatchServices::FCloudEnumeration::GetIdenticalChunks

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 200 · function

```
const TMap<FSHAHash,TSet<FGuid>> & BuildPatchServices::FCloudEnumeration::GetIdenticalChunks() const
```

Границы Ctags · строки 200–204

```
202 Вызывает Future.Wait()
203 Возвращает IdenticalChunks
```

<a id="sym-1499020"></a>

## BuildPatchServices::FCloudEnumeration::GetUnsupportedFeatureLevelBuilds

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 206 · function

```
const TArray<FString> & BuildPatchServices::FCloudEnumeration::GetUnsupportedFeatureLevelBuilds() const
```

Границы Ctags · строки 206–210

```
208 Вызывает Future.Wait()
209 Возвращает UnsupportedBuildVersions
```

<a id="sym-1499021"></a>

## BuildPatchServices::FCloudEnumeration::EnumerateCloud

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 212 · function

```
void BuildPatchServices::FCloudEnumeration::EnumerateCloud()
```

AST · строки 212–271

```
215 Объявляет — int32 NumParallelManifestLoads = 10;
216 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("CloudParallelManifestLoads"), NumParallelManifestLoads, GEngineIni)
217 Записывает в NumParallelManifestLoads значение FMath::Clamp(NumParallelManifestLoads, 1, 100)
218 Вызывает UE_LOGF(LogCloudEnumeration, Log, "Loading manifests %d at a time", NumParallelManifestLoads)
220 Объявляет — uint64 EnumerationTimer;
221 Объявляет — IFileManager& FileManager = IFileManager::Get();
224 Вызывает FStatsCollector::AccumulateTimeBegin(EnumerationTimer)
225 Если (FileManager.DirectoryExists(*CloudDirectory))
227   Объявляет — TArray<FString> AllManifestFilenames;
228   Вызывает FileManager.FindFiles(AllManifestFilenames, *(CloudDirectory / TEXT("*.manifest")), true, false)
229   Вызывает FStatsCollector::Set(StatManifestsFound, AllManifestFilenames.Num())
230   Вызывает FStatsCollector::AccumulateTimeEnd(StatTotalTime, EnumerationTimer)
231   Вызывает FStatsCollector::AccumulateTimeBegin(EnumerationTimer)
234   Объявляет — TArray<TFuture<FBuildPatchAppManifestPtr>> ManifestFutures;
235   Цикл с условием — while (AllManifestFilenames.Num() > 0 || ManifestFutures.Num() > 0)
238     Объявляет — TArray<TFuture<FBuildPatchAppManifestPtr>> TempManifestFutures = MoveTemp(ManifestFutures);
239     Перебор — for (TFuture<FBuildPatchAppManifestPtr>& ManifestFuture : TempManifestFutures)
241       Если (ManifestFuture.IsReady())
244         Объявляет — FBuildPatchAppManifestPtr BuildManifest = ManifestFuture.Get();
245         Если (BuildManifest.IsValid())
247           Вызывает EnumerateManifestData(BuildManifest.ToSharedRef())
249         Вызывает FStatsCollector::AccumulateTimeEnd(StatTotalTime, EnumerationTimer)
250         Вызывает FStatsCollector::AccumulateTimeBegin(EnumerationTimer)
252       Иначе
254         Вызывает ManifestFutures.Add(MoveTemp(ManifestFuture))
258     Цикл с условием — while (ManifestFutures.Num() < NumParallelManifestLoads && AllManifestFilenames.Num() > 0)
260       Вызывает ManifestFutures.Add(AsyncLoadManifest(CloudDirectory / AllManifestFilenames.Pop()))
263     Вызывает ManifestLoadedEvent->Wait(2000)
266 Иначе
268   Вызывает UE_LOGF(LogCloudEnumeration, Log, "Cloud directory does not exist: %ls", *CloudDirectory)
270 Вызывает FStatsCollector::AccumulateTimeEnd(StatTotalTime, EnumerationTimer)
```

<a id="sym-1499022"></a>

## BuildPatchServices::FCloudEnumeration::AsyncLoadManifest

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 273 · function

```
TFuture<FBuildPatchAppManifestPtr> BuildPatchServices::FCloudEnumeration::AsyncLoadManifest(const FString & ManifestFilename)
```

AST · строки 273–318

```
275 Возвращает Async(EAsyncExecution::ThreadPool, [this, ManifestFilename]() -> FBuildPatchAppManifestPtr { FTriggerExitScope TriggerExitScope(ManifestLoadedEvent); FStatsScopedCounter StatsScopedCounter(StatManifestsLoading); const uint64 TimeStampStart = FStatsCollector::GetCycles(); const FDateTime TimeStamp = IFileManager::Get().GetTimeStamp(*ManifestFilename); const uint64 TimeStampEnd = FStatsCollector::GetCycles(); UE_LOGF(LogCloudEnumeration, Log, "Timestamp %ls for manifest %ls (in %.2f sec)", *TimeStamp.ToString(), *ManifestFilename, FStatsCollector::CyclesToSeconds(TimeStampEnd - TimeStampStart)); if (TimeStamp < ManifestAgeThreshold) { FStatsCollector::Accumulate(StatManifestsRejected, 1); return nullptr; } TArray<uint8> FileData; const uint64 LoadStart = FStatsCollector::GetCycles(); const bool bLoadSuccess = FFileHelper::LoadFileToArray(FileData, *ManifestFilename); const uint64 LoadEnd = FStatsCollector::GetCycles(); UE_LOGF(LogCloudEnumeration, Log, "Loaded manifest %ls (%ls in %.2f sec)", *ManifestFilename, *FText::AsMemory(FileData.Num(), EMemoryUnitStandard::SI).ToString(), FStatsCollector::CyclesToSeconds(LoadEnd - LoadStart)); FBuildPatchAppManifestRef BuildManifest = MakeShareable(new FBuildPatchAppManifest()); const uint64 DeserializeStart = FStatsCollector::GetCycles(); if (bLoadSuccess && BuildManifest->DeserializeFromData(FileData)) { const uint64 DeserializeEnd = FStatsCollector::GetCycles(); UE_LOGF(LogCloudEnumeration, Log, "Deserialized manifest %ls (%ls in %.2f sec)", *ManifestFilename, *FText::AsMemory(FileData.Num(), EMemoryUnitStandard::SI).ToString(), FStatsCollector::CyclesToSeconds(DeserializeEnd - DeserializeStart)); UE_LOGF(LogCloudEnumeration, Log, "Manifest %ls details: BuildVersion: %ls, FeatureLevel: %ls", *ManifestFilename, *BuildManifest->GetVersionString(), LexToString(BuildManifest->GetFeatureLevel())); // if predicate specified and returns false if (Predicate && !Predicate(*BuildManifest)) { FStatsCollector::Accumulate(StatManifestsRejected, 1); UE_LOGF(LogCloudEnumeration, Warning, "Manifest '%ls' rejected by custom predicate.", *ManifestFilename); return nullptr; } FStatsCollector::Accumulate(StatManifestsLoaded, 1); return BuildManifest; } else { FStatsCollector::Accumulate(StatManifestsRejected, 1); UE_LOGF(LogCloudEnumeration, Warning, "Could not read Manifest file. Data recognition will suffer (%ls)", *ManifestFilename); } return nullptr; })
```

<a id="sym-1499023"></a>

## BuildPatchServices::FCloudEnumeration::AsyncLoadManifest::__anon6b0415f30202

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 276 · function

```
FBuildPatchAppManifestPtr BuildPatchServices::FCloudEnumeration::AsyncLoadManifest::__anon6b0415f30202()
```

Лямбда AST · строки 276–317

```
275 Захват лямбды — [this, ManifestFilename]
277 Объявляет — FTriggerExitScope TriggerExitScope(ManifestLoadedEvent);
278 Объявляет — FStatsScopedCounter StatsScopedCounter(StatManifestsLoading);
279 Объявляет — const uint64 TimeStampStart = FStatsCollector::GetCycles();
280 Объявляет — const FDateTime TimeStamp = IFileManager::Get().GetTimeStamp(*ManifestFilename);
281 Объявляет — const uint64 TimeStampEnd = FStatsCollector::GetCycles();
282 Вызывает UE_LOGF(LogCloudEnumeration, Log, "Timestamp %ls for manifest %ls (in %.2f sec)", *TimeStamp.ToString(), *ManifestFilename, FStatsCollector::CyclesToSeconds(TimeStampEnd - TimeStampStart))
283 Если (TimeStamp < ManifestAgeThreshold)
285   Вызывает FStatsCollector::Accumulate(StatManifestsRejected, 1)
286   Возвращает nullptr
288 Объявляет — TArray<uint8> FileData;
289 Объявляет — const uint64 LoadStart = FStatsCollector::GetCycles();
290 Объявляет — const bool bLoadSuccess = FFileHelper::LoadFileToArray(FileData, *ManifestFilename);
291 Объявляет — const uint64 LoadEnd = FStatsCollector::GetCycles();
292 Вызывает UE_LOGF(LogCloudEnumeration, Log, "Loaded manifest %ls (%ls in %.2f sec)", *ManifestFilename, *FText::AsMemory(FileData.Num(), EMemoryUnitStandard::SI).ToString(), FStatsCollector::CyclesToSeconds(LoadEnd - LoadStart))
293 Объявляет — FBuildPatchAppManifestRef BuildManifest = MakeShareable(new FBuildPatchAppManifest());
294 Объявляет — const uint64 DeserializeStart = FStatsCollector::GetCycles();
295 Если (bLoadSuccess && BuildManifest->DeserializeFromData(FileData))
297   Объявляет — const uint64 DeserializeEnd = FStatsCollector::GetCycles();
298   Вызывает UE_LOGF(LogCloudEnumeration, Log, "Deserialized manifest %ls (%ls in %.2f sec)", *ManifestFilename, *FText::AsMemory(FileData.Num(), EMemoryUnitStandard::SI).ToString(), FStatsCollector::CyclesToSeconds(DeserializeEnd - DeserializeStart))
299   Вызывает UE_LOGF(LogCloudEnumeration, Log, "Manifest %ls details: BuildVersion: %ls, FeatureLevel: %ls", *ManifestFilename, *BuildManifest->GetVersionString(), LexToString(BuildManifest->GetFeatureLevel()))
301   Если (Predicate && !Predicate(*BuildManifest))
303     Вызывает FStatsCollector::Accumulate(StatManifestsRejected, 1)
304     Вызывает UE_LOGF(LogCloudEnumeration, Warning, "Manifest '%ls' rejected by custom predicate.", *ManifestFilename)
305     Возвращает nullptr
308   Вызывает FStatsCollector::Accumulate(StatManifestsLoaded, 1)
309   Возвращает BuildManifest
311 Иначе
313   Вызывает FStatsCollector::Accumulate(StatManifestsRejected, 1)
314   Вызывает UE_LOGF(LogCloudEnumeration, Warning, "Could not read Manifest file. Data recognition will suffer (%ls)", *ManifestFilename)
316 Возвращает nullptr
```

<a id="sym-1499024"></a>

## BuildPatchServices::FCloudEnumeration::EnumerateManifestData

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 320 · function

```
void BuildPatchServices::FCloudEnumeration::EnumerateManifestData(const FBuildPatchAppManifestRef & Manifest)
```

AST · строки 320–385

```
322 Операция — typedef TTuple<TSet<uint32>, TMap<FGuid, uint32>> FWindowSizes;
324 Объявляет — const bool bMatchingChunkSubdir = FeatureLevelChunkSubdir == ManifestVersionHelpers::GetChunkSubdir(Manifest->GetFeatureLevel());
325 Если (Manifest->GetFeatureLevel() > EFeatureLevel::Latest)
327   Вызывает UnsupportedBuildVersions.Add(Manifest->GetVersionString())
329 Объявляет — TFuture<FWindowSizes> CalculateChunkWindowSizesFuture = Async(EAsyncExecution::TaskGraph, [&](){ return CalculateChunkWindowSizes(Manifest); });
330 Объявляет — TArray<FGuid> DataList;
331 Вызывает Manifest->GetDataList(DataList)
332 Если (!Manifest->IsFileDataManifest())
334   Перебор — for (const FGuid& DataGuid : DataList)
336     Объявляет — const FChunkInfo* ChunkInfo = Manifest->GetChunkInfo(DataGuid);
337     Объявляет — const bool bChunkAccepted = ChunkInfo != nullptr && ChunkInfo->Hash != 0;
338     Если (bChunkAccepted)
340       Объявляет — bool bIsAlreadyInSet = false;
341       Вызывает ChunkInventory.FindOrAdd(ChunkInfo->Hash).Add(DataGuid, &bIsAlreadyInSet)
342       Если (!bIsAlreadyInSet)
345         Вызывает ChunkFileSizes.Add(DataGuid, Manifest->GetDataSize(DataGuid))
346         Если (ChunkInfo->DataSizeCompressed > 0)
348           Вызывает ChunkCompressedSizes.Add(DataGuid, ChunkInfo->DataSizeCompressed)
350         Вызывает ChunkHashes.Add(DataGuid, ChunkInfo->Hash)
351         Вызывает FMemory::Memcpy(ChunkShaHashes.FindOrAdd(DataGuid).Hash, ChunkInfo->ShaHash.Hash, FSHA1::DigestSize)
352         Если (ChunkInfo->EncryptionSecretId.IsValid())
354           Вызывает FMemory::Memcpy(ChunkAESAuthTags.FindOrAdd(DataGuid).AuthTag, ChunkInfo->AESAuthTag.AuthTag, AES256_GCM_AuthTagSizeInBytes)
355           Вызывает ChunkSecretIds.Add(DataGuid, ChunkInfo->EncryptionSecretId)
357         Вызывает UniqueWindowSizes.Add(ChunkInfo->DataSizeUncompressed)
358         Вызывает ChunkWindowSizes.Add(DataGuid, ChunkInfo->DataSizeUncompressed)
359         Вызывает IdenticalChunks.FindOrAdd(ChunkInfo->ShaHash).Add(DataGuid)
360         Вызывает FStatsCollector::Accumulate(StatChunksEnumerated, 1)
362       Если (bMatchingChunkSubdir)
364         Вызывает FeatureLevelMatchedChunks.Add(DataGuid)
367     Иначе
369       Вызывает FStatsCollector::Accumulate(StatChunksRejected, 1)
373 Иначе
375   Вызывает FStatsCollector::Accumulate(StatManifestsRejected, 1)
377 Объявляет — FWindowSizes CalculatedChunkWindowSizes = CalculateChunkWindowSizesFuture.Get();
378 Вызывает UniqueWindowSizes.Append(CalculatedChunkWindowSizes.Get<0>())
379 Вызывает ChunkWindowSizes.Append(CalculatedChunkWindowSizes.Get<1>())
380 Перебор — for (const TPair<FGuid, uint32>& CalculatedChunkWindowSizePair : CalculatedChunkWindowSizes.Get<1>())
382   Вызывает WindowsSizeChunks.FindOrAdd(CalculatedChunkWindowSizePair.Value).Add(CalculatedChunkWindowSizePair.Key)
384 Вызывает FStatsCollector::Set(StatUniqueWindowSizes, UniqueWindowSizes.Num())
```

<a id="sym-1499025"></a>

## BuildPatchServices::FCloudEnumeration::EnumerateManifestData::__anon6b0415f30302

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 329 · function

```
BuildPatchServices::FCloudEnumeration::EnumerateManifestData::__anon6b0415f30302()
```

Лямбда AST · строки 329–329

```
329 Захват лямбды — [&]
329 Возвращает CalculateChunkWindowSizes(Manifest)
```

<a id="sym-1499026"></a>

## BuildPatchServices::FCloudEnumeration::CalculateChunkWindowSizes

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 387 · function

```
TTuple<TSet<uint32>,TMap<FGuid,uint32>> BuildPatchServices::FCloudEnumeration::CalculateChunkWindowSizes(const FBuildPatchAppManifestRef & Manifest)
```

AST · строки 387–451

```
389 Объявляет — using namespace BuildPatchServices;
390 Объявляет — TTuple<TSet<uint32>, TMap<FGuid, uint32>> DiscoveredDetails;
392 Если (Manifest->GetFeatureLevel() == EFeatureLevel::VariableSizeChunksWithoutWindowSizeChunkInfo)
394   Объявляет — TMap<FGuid, FBlockStructure> ChunkBlockStructures;
395   Объявляет — TMap<uint32, TSet<FGuid>> WindowSizeChunks;
396   Объявляет — TArray<FString> Files;
397   Вызывает Manifest->GetFileList(Files)
398   Перебор — for (const FString& File : Files)
400     Объявляет — const FFileManifest* FileManifest = Manifest->GetFileManifest(File);
401     Если (FileManifest != nullptr)
403       Перебор — for (const FChunkPart& ChunkPart : FileManifest->ChunkParts)
405         Объявляет — FBlockStructure& ChunkBlockStructure = ChunkBlockStructures.FindOrAdd(ChunkPart.Guid);
406         Вызывает ChunkBlockStructure.Add(ChunkPart.Offset, ChunkPart.Size)
410   Перебор — for (const TPair<FGuid, FBlockStructure>& ChunkBlockStructurePair : ChunkBlockStructures)
412     Объявляет — const FBlockStructure& ChunkBlockStructure = ChunkBlockStructurePair.Value;
414     Если (ChunkBlockStructure.GetHead() != nullptr && ChunkBlockStructure.GetHead() == ChunkBlockStructure.GetTail() && ChunkBlockStructure.GetHead()->GetOffset() == 0)
416       Объявляет — const uint32 ChunkWindowSize = static_cast<uint32>(ChunkBlockStructure.GetHead()->GetSize());
417       Вызывает DiscoveredDetails.Get<0>().Add(ChunkWindowSize)
418       Вызывает DiscoveredDetails.Get<1>().Add(ChunkBlockStructurePair.Key, ChunkWindowSize)
419       Вызывает WindowSizeChunks.FindOrAdd(ChunkWindowSize).Add(ChunkBlockStructurePair.Key)
423   Объявляет — TSet<FGuid> ChunksToCheck;
424   Перебор — for (const TPair<uint32, TSet<FGuid>>& WindowSizeChunksPair : WindowSizeChunks)
426     Если (WindowSizeChunksPair.Value.Num() <= 1)
428       Вызывает DiscoveredDetails.Get<0>().Remove(WindowSizeChunksPair.Key)
429       Перебор — for (const FGuid& TheChunk : WindowSizeChunksPair.Value)
431         Вызывает DiscoveredDetails.Get<1>().Remove(TheChunk)
432         Вызывает ChunksToCheck.Add(TheChunk)
436   Перебор — for (const FGuid& ChunkToCheck : ChunksToCheck)
438     Объявляет — FString FinalChunkPartFilename = CloudDirectory / FBuildPatchUtils::GetDataFilename(Manifest, ChunkToCheck);
439     Объявляет — IFileManager& FileManager = IFileManager::Get();
440     Объявляет — TUniquePtr<FArchive> FinalChunkPartFile(FileManager.CreateFileReader(*FinalChunkPartFilename));
441     Если (FinalChunkPartFile.IsValid())
443       Объявляет — FChunkHeader ChunkHeader;
444       Операция — *FinalChunkPartFile << ChunkHeader
445       Вызывает DiscoveredDetails.Get<0>().Add(ChunkHeader.DataSizeUncompressed)
446       Вызывает DiscoveredDetails.Get<1>().Add(ChunkToCheck, ChunkHeader.DataSizeUncompressed)
450 Возвращает DiscoveredDetails
```

<a id="sym-1499027"></a>

## BuildPatchServices::FCloudEnumerationFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 453 · function

```
ICloudEnumeration * BuildPatchServices::FCloudEnumerationFactory::Create(const FString & CloudDirectory,const FDateTime & ManifestAgeThreshold,const TFunction<bool (const IBuildManifest &)> & Predicate,const EFeatureLevel & OutputFeatureLevel,FStatsCollector * StatsCollector)
```

AST · строки 453–456

```
455 Возвращает new FCloudEnumeration(CloudDirectory, ManifestAgeThreshold, Predicate ? Predicate : [](const IBuildManifest&) {return true; }, OutputFeatureLevel, StatsCollector)
```

<a id="sym-1499028"></a>

## BuildPatchServices::FCloudEnumerationFactory::Create::__anon6b0415f30402

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.cpp, строка 455 · function

```
BuildPatchServices::FCloudEnumerationFactory::Create::__anon6b0415f30402(const IBuildManifest&)
```

Лямбда AST · строки 455–455

```
455 Захват лямбды — []
455 Возвращает true
```

<a id="sym-1499029"></a>

## BuildPatchServices::ICloudEnumeration::~ICloudEnumeration

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.h, строка 18 · prototype

```
BuildPatchServices::ICloudEnumeration::~ICloudEnumeration()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499030"></a>

## BuildPatchServices::ICloudEnumeration::IsComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.h, строка 19 · prototype

```
bool BuildPatchServices::ICloudEnumeration::IsComplete() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499031"></a>

## BuildPatchServices::ICloudEnumeration::GetUniqueWindowSizes

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.h, строка 20 · prototype

```
const TSet<uint32> & BuildPatchServices::ICloudEnumeration::GetUniqueWindowSizes() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499032"></a>

## BuildPatchServices::ICloudEnumeration::GetChunkInventory

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.h, строка 21 · prototype

```
const TMap<uint64,TSet<FGuid>> & BuildPatchServices::ICloudEnumeration::GetChunkInventory() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499033"></a>

## BuildPatchServices::ICloudEnumeration::GetChunkFileSizes

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.h, строка 22 · prototype

```
const TMap<FGuid,int64> & BuildPatchServices::ICloudEnumeration::GetChunkFileSizes() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499034"></a>

## BuildPatchServices::ICloudEnumeration::GetChunkCompressedSizes

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.h, строка 23 · prototype

```
const TMap<FGuid,int64> & BuildPatchServices::ICloudEnumeration::GetChunkCompressedSizes() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499035"></a>

## BuildPatchServices::ICloudEnumeration::GetChunkShaHashes

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.h, строка 24 · prototype

```
const TMap<FGuid,FSHAHash> & BuildPatchServices::ICloudEnumeration::GetChunkShaHashes() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499036"></a>

## BuildPatchServices::ICloudEnumeration::GetChunkAESAuthTags

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.h, строка 25 · prototype

```
const TMap<FGuid,FAESAuthTag> & BuildPatchServices::ICloudEnumeration::GetChunkAESAuthTags() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499037"></a>

## BuildPatchServices::ICloudEnumeration::GetChunkWindowSizes

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.h, строка 26 · prototype

```
const TMap<FGuid,uint32> & BuildPatchServices::ICloudEnumeration::GetChunkWindowSizes() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499038"></a>

## BuildPatchServices::ICloudEnumeration::GetChunkSecretIds

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.h, строка 27 · prototype

```
const TMap<FGuid,FGuid> & BuildPatchServices::ICloudEnumeration::GetChunkSecretIds() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499039"></a>

## BuildPatchServices::ICloudEnumeration::IsChunkFeatureLevelMatch

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.h, строка 28 · prototype

```
bool BuildPatchServices::ICloudEnumeration::IsChunkFeatureLevelMatch(const FGuid & ChunkId) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499040"></a>

## BuildPatchServices::ICloudEnumeration::GetChunkHash

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.h, строка 29 · prototype

```
const uint64 & BuildPatchServices::ICloudEnumeration::GetChunkHash(const FGuid & ChunkId) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499041"></a>

## BuildPatchServices::ICloudEnumeration::GetChunkShaHash

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.h, строка 30 · prototype

```
const FSHAHash & BuildPatchServices::ICloudEnumeration::GetChunkShaHash(const FGuid & ChunkId) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499042"></a>

## BuildPatchServices::ICloudEnumeration::GetIdenticalChunks

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.h, строка 31 · prototype

```
const TMap<FSHAHash,TSet<FGuid>> & BuildPatchServices::ICloudEnumeration::GetIdenticalChunks() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499043"></a>

## BuildPatchServices::ICloudEnumeration::GetUnsupportedFeatureLevelBuilds

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.h, строка 33 · prototype

```
const TArray<FString> & BuildPatchServices::ICloudEnumeration::GetUnsupportedFeatureLevelBuilds() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499044"></a>

## BuildPatchServices::FCloudEnumerationFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/CloudEnumeration.h, строка 50 · prototype

```
ICloudEnumeration * BuildPatchServices::FCloudEnumerationFactory::Create(const FString & CloudDirectory,const FDateTime & ManifestAgeThreshold,const TFunction<bool (const IBuildManifest &)> & Predicate,const EFeatureLevel & OutputFeatureLevel,FStatsCollector * StatsCollector)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499027)

Комментарий исходника

```
Creates an instance of ICloudEnumeration for managing cloud uploaded chunks.
The predicate allows to filter manifests based on custom logic.
@param CloudDirectory The cloud root directory.
@param ManifestAgeThreshold The threshold age for manifest files; files older than this will be ignored.
@param Predicate A callable that takes a const reference to an IBuildManifest and returns true to include the manifest, or false to ignore it.
@param OutputFeatureLevel The desired feature level for enumerated output.
@param StatsCollector A pointer to the statistics collector for recording related data.

@return A pointer to the created ICloudEnumeration instance.
```

<a id="sym-1499045"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataScanner,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1499046"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogDataScanner)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1499047"></a>

## BuildPatchServices::ReadForceSkipMatches

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 21 · function

```
bool BuildPatchServices::ReadForceSkipMatches()
```

AST · строки 21–29

```
23 Объявляет — FString ForceSkipMatches;
24 Если (!FParse::Value(FCommandLine::Get(), TEXT("ForceSkipMatches="), ForceSkipMatches))
26   Вызывает GConfig->GetString(TEXT("Portal.BuildPatch"), TEXT("ForceSkipMatches"), ForceSkipMatches, GEngineIni)
28 Возвращает ForceSkipMatches == TEXT("true")
```

<a id="sym-1499048"></a>

## BuildPatchServices::GetForceSkipMatches

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 31 · function

```
bool BuildPatchServices::GetForceSkipMatches()
```

AST · строки 31–35

```
33 Объявляет — static bool bForceSkipMatches = ReadForceSkipMatches();
34 Возвращает bForceSkipMatches
```

<a id="sym-1499049"></a>

## BuildPatchServices::ReadMaxCollisionCountPerMB

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 37 · function

```
uint32 BuildPatchServices::ReadMaxCollisionCountPerMB()
```

AST · строки 37–49

```
39 Объявляет — uint32 CommandlineValue = TNumericLimits<uint32>::Max();
40 Если (!FParse::Value(FCommandLine::Get(), TEXT("MaxCollisionCountPerMB="), CommandlineValue))
42   Объявляет — int32 ConfigValue = 0;
43   Если (GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("MaxCollisionCountPerMB"), ConfigValue, GEngineIni))
45     Возвращает static_cast<uint32>(ConfigValue)
48 Возвращает CommandlineValue
```

<a id="sym-1499050"></a>

## BuildPatchServices::GetCollisionCountLimit

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 51 · function

```
uint32 BuildPatchServices::GetCollisionCountLimit(uint64 DataSize)
```

AST · строки 51–57

```
53 Объявляет — static uint64 MaxCollisionCountPerMB = ReadMaxCollisionCountPerMB();
54 Объявляет — const uint64 NumMBsInData = DataSize / 1000000;
55 Объявляет — const uint64 CollisionCountLimit = NumMBsInData * MaxCollisionCountPerMB;
56 Возвращает FMath::Min<uint64>(TNumericLimits<uint32>::Max(), CollisionCountLimit)
```

<a id="sym-1499051"></a>

## BuildPatchServices::FDataScanner::FDataScanner

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 63 · prototype

```
BuildPatchServices::FDataScanner::FDataScanner(const TArray<uint32> & ChunkWindowSizes,const TArray<uint8> & Data,const ICloudEnumeration * CloudEnumeration,FStatsCollector * StatsCollector,uint64 DataOffset)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499062)

<a id="sym-1499052"></a>

## BuildPatchServices::FDataScanner::~FDataScanner

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 64 · prototype

```
BuildPatchServices::FDataScanner::~FDataScanner()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499064)

<a id="sym-1499053"></a>

## BuildPatchServices::FDataScanner::IsComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 66 · prototype

```
bool BuildPatchServices::FDataScanner::IsComplete()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499065)

<a id="sym-1499054"></a>

## BuildPatchServices::FDataScanner::GetResultWhenComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 67 · prototype

```
TArray<FChunkMatch> BuildPatchServices::FDataScanner::GetResultWhenComplete()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499066)

<a id="sym-1499055"></a>

## BuildPatchServices::FDataScanner::GetTimeRunning

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 69 · prototype

```
double BuildPatchServices::FDataScanner::GetTimeRunning()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499067)

<a id="sym-1499056"></a>

## BuildPatchServices::FDataScanner::SupportsFork

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 70 · prototype

```
bool BuildPatchServices::FDataScanner::SupportsFork()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499068)

<a id="sym-1499057"></a>

## BuildPatchServices::FDataScanner::Fork

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 71 · prototype

```
FBlockRange BuildPatchServices::FDataScanner::Fork()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499069)

<a id="sym-1499058"></a>

## BuildPatchServices::FDataScanner::ConsumeData

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 73 · prototype

```
uint32 BuildPatchServices::FDataScanner::ConsumeData(FRollingHash & RollingHash,const uint8 * Data,uint32 DataLen)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499070)

<a id="sym-1499059"></a>

## BuildPatchServices::FDataScanner::FindChunkDataMatch

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 74 · prototype

```
bool BuildPatchServices::FDataScanner::FindChunkDataMatch(const FRollingHash & RollingHash,const uint32 & DataStart,FGuid & OutChunkMatch,FSHAHash & OutChunkSha)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499071)

<a id="sym-1499060"></a>

## BuildPatchServices::FDataScanner::InsertMatch

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 75 · prototype

```
int32 BuildPatchServices::FDataScanner::InsertMatch(TArray<FChunkMatch> & CurrentMatches,int32 SearchIdx,const uint64 & InDataOffset,const FGuid & InChunkGuid,const uint32 & InWindowSize)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499072)

<a id="sym-1499061"></a>

## BuildPatchServices::FDataScanner::ScanData

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 76 · prototype

```
TArray<FChunkMatch> BuildPatchServices::FDataScanner::ScanData()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499073)

<a id="sym-1499062"></a>

## BuildPatchServices::FDataScanner::FDataScanner

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 118 · function

```
BuildPatchServices::FDataScanner::FDataScanner(const TArray<uint32> & InChunkWindowSizes,const TArray<uint8> & InData,const ICloudEnumeration * InCloudEnumeration,FStatsCollector * InStatsCollector,uint64 InDataOffset)
```

AST · строки 118–163

```
119 Инициализирует — : ChunkWindowSizes(InChunkWindowSizes) , Data(InData) , CloudEnumeration(InCloudEnumeration) , StatsCollector(InStatsCollector) , ChunkInventory(CloudEnumeration->GetChunkInventory()) , ChunkShaHashes(CloudEnumeration->GetChunkShaHashes()) , IdenticalChunks(CloudEnumeration->GetIdenticalChunks()) , DataOffset(InDataOffset) , CollisionCountLimit(GetCollisionCountLimit(Data.Num())) , bForceSkipMatches(GetForceSkipMatches()) , bIsComplete(false) , bShouldAbort(false) , CollisionCount(0) , MatchHistorySize(100) , MatchHistoryNextIdx(0) , MatchHistoryNextOffset(0) , CurrentRepeatRunLength(0) , CurrentRepeatIdx(0)
138 Вызывает MatchHistory.Reserve(MatchHistorySize)
139 Вызывает MatchHistory.AddDefaulted(MatchHistorySize)
142 Записывает в StatCreatedScanners значение StatsCollector->CreateStat(TEXT("Scanner: Created Scanners"), EStatFormat::Value)
143 Записывает в StatRunningScanners значение StatsCollector->CreateStat(TEXT("Scanner: Running Scanners"), EStatFormat::Value)
144 Записывает в StatCompleteScanners значение StatsCollector->CreateStat(TEXT("Scanner: Complete Scanners"), EStatFormat::Value)
145 Записывает в StatCpuTime значение StatsCollector->CreateStat(TEXT("Scanner: CPU Time"), EStatFormat::Timer)
146 Записывает в StatRealTime значение StatsCollector->CreateStat(TEXT("Scanner: Real Time"), EStatFormat::Timer)
147 Записывает в StatHashCollisions значение StatsCollector->CreateStat(TEXT("Scanner: Hash Collisions"), EStatFormat::Value)
148 Записывает в StatTotalData значение StatsCollector->CreateStat(TEXT("Scanner: Total Data"), EStatFormat::DataSize)
149 Записывает в StatSkippedData значение StatsCollector->CreateStat(TEXT("Scanner: Skipped Data"), EStatFormat::DataSize)
150 Записывает в StatProcessingSpeed значение StatsCollector->CreateStat(TEXT("Scanner: Processing Speed"), EStatFormat::DataSpeed)
151 Вызывает FStatsCollector::Accumulate(StatCreatedScanners, 1)
154 Вызывает NumIncompleteScanners.Increment()
155 Объявляет — TFunction<TArray<FChunkMatch>()> Task = [this]() { TArray<FChunkMatch> Result = ScanData(); NumIncompleteScanners.Decrement(); FStatsCollector::Accumulate(StatCompleteScanners, 1); return MoveTemp(Result); };
162 Записывает в FutureResult значение Async(EAsyncExecution::ThreadPool, MoveTemp(Task))
```

<a id="sym-1499063"></a>

## BuildPatchServices::FDataScanner::FDataScanner::__anonec11e3b90102

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 156 · function

```
BuildPatchServices::FDataScanner::FDataScanner::__anonec11e3b90102()
```

Лямбда AST · строки 156–161

```
155 Захват лямбды — [this]
157 Объявляет — TArray<FChunkMatch> Result = ScanData();
158 Вызывает NumIncompleteScanners.Decrement()
159 Вызывает FStatsCollector::Accumulate(StatCompleteScanners, 1)
160 Возвращает MoveTemp(Result)
```

<a id="sym-1499064"></a>

## BuildPatchServices::FDataScanner::~FDataScanner

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 165 · function

```
BuildPatchServices::FDataScanner::~FDataScanner()
```

AST · строки 165–170

```
168 Записывает в bShouldAbort значение true
169 Вызывает FutureResult.Wait()
```

<a id="sym-1499065"></a>

## BuildPatchServices::FDataScanner::IsComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 172 · function

```
bool BuildPatchServices::FDataScanner::IsComplete()
```

AST · строки 172–175

```
174 Возвращает bIsComplete
```

<a id="sym-1499066"></a>

## BuildPatchServices::FDataScanner::GetResultWhenComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 177 · function

```
TArray<FChunkMatch> BuildPatchServices::FDataScanner::GetResultWhenComplete()
```

Возвращает результат FutureResult.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает FutureResult.Get()
```

<a id="sym-1499067"></a>

## BuildPatchServices::FDataScanner::GetTimeRunning

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 182 · function

```
double BuildPatchServices::FDataScanner::GetTimeRunning()
```

Возвращает результат ScanTimer.GetSeconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает ScanTimer.GetSeconds()
```

<a id="sym-1499068"></a>

## BuildPatchServices::FDataScanner::SupportsFork

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 187 · function

```
bool BuildPatchServices::FDataScanner::SupportsFork()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 187–193

```
192 Возвращает false
```

<a id="sym-1499069"></a>

## BuildPatchServices::FDataScanner::Fork

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 195 · function

```
FBlockRange BuildPatchServices::FDataScanner::Fork()
```

AST · строки 195–199

```
197 Вызывает check(false)
198 Возвращает FBlockRange::FromFirstAndSize(0, 0)
```

<a id="sym-1499070"></a>

## BuildPatchServices::FDataScanner::ConsumeData

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 201 · function

```
uint32 BuildPatchServices::FDataScanner::ConsumeData(FRollingHash & RollingHash,const uint8 * DataPtr,uint32 DataLen)
```

AST · строки 201–211

```
203 Объявляет — uint32 NumDataNeeded = RollingHash.GetNumDataNeeded();
204 Если (NumDataNeeded > 0 && NumDataNeeded <= DataLen)
206   Вызывает RollingHash.ConsumeBytes(DataPtr, NumDataNeeded)
207   Вызывает checkSlow(RollingHash.GetNumDataNeeded() == 0)
208   Возвращает NumDataNeeded
210 Возвращает 0
```

<a id="sym-1499071"></a>

## BuildPatchServices::FDataScanner::FindChunkDataMatch

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 213 · function

```
bool BuildPatchServices::FDataScanner::FindChunkDataMatch(const FRollingHash & RollingHash,const uint32 & DataStart,FGuid & OutChunkMatch,FSHAHash & OutChunkSha)
```

AST · строки 213–299

```
215 Объявляет — const uint32 LastMatchIdx = MatchHistoryNextIdx > 0 ? MatchHistoryNextIdx - 1 : 0;
217 Если (DataStart == MatchHistoryNextOffset && MatchHistory[0].IsValid() && LastMatchIdx > 0 && MatchHistory[0] == MatchHistory[LastMatchIdx])
220   Если (CurrentRepeatRunLength == 0)
222     Записывает в CurrentRepeatRunLength значение LastMatchIdx
223     Записывает в CurrentRepeatIdx значение 1
225   Объявляет — const uint32 LastByte = DataStart + (RollingHash.GetWindowSize() - 1);
226   Объявляет — const uint8* RepeatStartByte = &Data[LastByte - CurrentRepeatRunLength];
227   Объявляет — const uint8* RepeatEndByte = &Data[LastByte];
228   Объявляет — const bool bCanFastForward = *RepeatStartByte == *RepeatEndByte;
229   Если (bCanFastForward)
232     Записывает в OutChunkMatch значение MatchHistory[CurrentRepeatIdx]
233     Объявляет — const bool bRepeatIsChunk = OutChunkMatch.IsValid();
234     Если (bRepeatIsChunk)
236       Записывает в OutChunkSha значение ChunkShaHashes[OutChunkMatch]
239     Операция — ++MatchHistoryNextOffset
240     Операция — ++CurrentRepeatIdx
241     Если (CurrentRepeatIdx > CurrentRepeatRunLength)
243       Записывает в CurrentRepeatIdx значение 1
245     Возвращает bRepeatIsChunk
247   Иначе
250     Записывает в MatchHistoryNextOffset значение 0
254 Если (DataStart != MatchHistoryNextOffset || MatchHistoryNextIdx >= MatchHistorySize)
256   Вызывает MatchHistory[0].Invalidate()
257   Записывает в MatchHistoryNextIdx значение 0
258   Записывает в MatchHistoryNextOffset значение 0
259   Записывает в CurrentRepeatRunLength значение 0
260   Записывает в CurrentRepeatIdx значение 0
264 Объявляет — const bool bMightHaveMatch = ChunkInventory.Contains(RollingHash.GetWindowHash());
265 Если (bMightHaveMatch)
268   Вызывает RollingHash.GetWindowData().GetShaHash(OutChunkSha)
269   Если (IdenticalChunks.Contains(OutChunkSha))
272     Записывает в OutChunkMatch значение IdenticalChunks[OutChunkSha][FSetElementId::FromInteger(0)]
274     Записывает в MatchHistory[MatchHistoryNextIdx++] значение OutChunkMatch
275     Записывает в MatchHistoryNextOffset значение DataStart + 1
276     Возвращает true
278   Иначе
280     Вызывает UE_LOGF(LogDataScanner, VeryVerbose, "@%llu: Collision at %d with chunkhash %llX SHA %ls", DataOffset, DataStart, RollingHash.GetWindowHash(), *OutChunkSha.ToString())
281     Операция — ++CollisionCount
282     Вызывает FStatsCollector::Accumulate(StatHashCollisions, 1)
285     Если (CollisionCount > CollisionCountLimit)
287       Вызывает UE_LOGF(LogDataScanner, Log, "@%llu: Aborting scanner with %d collisions!", DataOffset, CollisionCount)
288       Записывает в bShouldAbort значение true
293 Если (MatchHistoryNextIdx > 0)
295   Вызывает MatchHistory[MatchHistoryNextIdx++].Invalidate()
296   Операция — MatchHistoryNextOffset++
298 Возвращает false
```

<a id="sym-1499072"></a>

## BuildPatchServices::FDataScanner::InsertMatch

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 301 · function

```
int32 BuildPatchServices::FDataScanner::InsertMatch(TArray<FChunkMatch> & CurrentMatches,int32 SearchIdx,const uint64 & DataFirst,const FGuid & ChunkGuid,const uint32 & DataSize)
```

AST · строки 301–344

```
303 Объявляет — const uint64 DataLast = (DataFirst + DataSize) - 1;
310 Цикл — for(int32 Idx = SearchIdx; Idx < CurrentMatches.Num(); ++Idx)
312   Объявляет — const uint64 ThisMatchFirst = CurrentMatches[Idx].DataOffset;
313   Объявляет — const uint64 ThisMatchLast = (ThisMatchFirst + CurrentMatches[Idx].WindowSize) - 1;
314   Объявляет — const uint64 ThisMatchSize = CurrentMatches[Idx].WindowSize;
317   Если (DataFirst < ThisMatchFirst)
320     Объявляет — const bool bFitsInGap = DataLast < ThisMatchFirst;
321     Если (bFitsInGap)
323       Вызывает check(DataSize < ThisMatchSize)
324       Вызывает CurrentMatches.EmplaceAt(Idx, DataFirst, ChunkGuid, DataSize)
325       Возвращает Idx
327     Возвращает SearchIdx
330   Иначе
330     Если (DataFirst == ThisMatchFirst)
332       Возвращает Idx
335     Иначе
335       Если (DataLast <= ThisMatchLast)
337         Возвращает Idx
343 Возвращает CurrentMatches.Emplace(DataFirst, ChunkGuid, DataSize)
```

<a id="sym-1499073"></a>

## BuildPatchServices::FDataScanner::ScanData

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 346 · function

```
TArray<FChunkMatch> BuildPatchServices::FDataScanner::ScanData()
```

AST · строки 346–433

```
348 Объявляет — static volatile FStatsCollector::FAtomicValue TempTimerValue;
351 Вызывает NumRunningScanners.Increment()
354 Объявляет — TArray<FChunkMatch> DataScanResult;
356 Вызывает ScanTimer.Start()
357 Перебор — for (const uint32 WindowSize : ChunkWindowSizes)
359   Объявляет — FRollingHash RollingHash(WindowSize);
362   Объявляет — int32 TempMatchIdx = 0;
363   Объявляет — FGuid ChunkMatch;
364   Объявляет — FSHAHash ChunkSha;
365   Объявляет — uint64 CpuTimer;
368   Объявляет — uint64 LastMatch = 0;
371   Объявляет — uint32 NextByte = ConsumeData(RollingHash, &Data[0], Data.Num());
372   Объявляет — bool bScanningData = true;
374   Вызывает FStatsCollector::AccumulateTimeBegin(CpuTimer)
375   Объявляет — FStatsParallelScopeTimer ParallelScopeTimer(&TempTimerValue, StatRealTime, StatRunningScanners);
376   Цикл с условием — while (bScanningData && !bShouldAbort)
378     Объявляет — const uint32 DataStart = NextByte - WindowSize;
379     Объявляет — const bool bChunkOverlap = DataStart < (LastMatch + WindowSize);
381     Объявляет — const bool bFoundChunkMatch = FindChunkDataMatch(RollingHash, DataStart, ChunkMatch, ChunkSha);
382     Если (bFoundChunkMatch)
384       Записывает в LastMatch значение DataStart
385       Записывает в TempMatchIdx значение InsertMatch(DataScanResult, TempMatchIdx, DataStart, ChunkMatch, WindowSize)
388     Объявляет — const bool bCanSkipData = bFoundChunkMatch && (!bChunkOverlap || bForceSkipMatches);
389     Если (bCanSkipData)
391       Вызывает RollingHash.Clear()
392       Объявляет — const bool bHasEnoughData = (NextByte + WindowSize - 1) < static_cast<uint32>(Data.Num());
393       Если (bHasEnoughData)
395         Объявляет — const uint32 Consumed = ConsumeData(RollingHash, &Data[NextByte], Data.Num() - NextByte);
396         Вызывает FStatsCollector::Accumulate(StatSkippedData, Consumed)
397         Обновляет NextByte операцией += с Consumed
399       Иначе
401         Записывает в bScanningData значение false
405     Иначе
407       Объявляет — const bool bHasMoreData = NextByte < static_cast<uint32>(Data.Num());
408       Если (bHasMoreData)
411         Вызывает RollingHash.RollForward(Data[NextByte++])
413       Иначе
415         Записывает в bScanningData значение false
419   Вызывает FStatsCollector::AccumulateTimeEnd(StatCpuTime, CpuTimer)
420   Вызывает FStatsCollector::Accumulate(StatTotalData, Data.Num())
421   Вызывает FStatsCollector::Set(StatProcessingSpeed, *StatTotalData / FStatsCollector::CyclesToSeconds(ParallelScopeTimer.GetCurrentTime()))
424 Вызывает ScanTimer.Stop()
427 Вызывает NumRunningScanners.Decrement()
429 Вызывает UE_LOGF(LogDataScanner, Log, "@%llu: Scanner completed in %ls with %d collisions.", DataOffset, *FPlatformTime::PrettyTime(ScanTimer.GetSeconds()), CollisionCount)
431 Записывает в bIsComplete значение true
432 Возвращает DataScanResult
```

<a id="sym-1499074"></a>

## BuildPatchServices::FDataScannerCounter::GetNumIncompleteScanners

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 438 · function

```
int32 BuildPatchServices::FDataScannerCounter::GetNumIncompleteScanners()
```

Возвращает результат FDataScanner::NumIncompleteScanners.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–441

```
440 Возвращает FDataScanner::NumIncompleteScanners.GetValue()
```

<a id="sym-1499075"></a>

## BuildPatchServices::FDataScannerCounter::GetNumRunningScanners

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 443 · function

```
int32 BuildPatchServices::FDataScannerCounter::GetNumRunningScanners()
```

Возвращает результат FDataScanner::NumRunningScanners.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–446

```
445 Возвращает FDataScanner::NumRunningScanners.GetValue()
```

<a id="sym-1499076"></a>

## BuildPatchServices::FDataScannerCounter::IncrementIncomplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 448 · function

```
void BuildPatchServices::FDataScannerCounter::IncrementIncomplete()
```

Передаёт управление FDataScanner::NumIncompleteScanners.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 448–451

```
450 Вызывает FDataScanner::NumIncompleteScanners.Increment()
```

<a id="sym-1499077"></a>

## BuildPatchServices::FDataScannerCounter::DecrementIncomplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 453 · function

```
void BuildPatchServices::FDataScannerCounter::DecrementIncomplete()
```

Передаёт управление FDataScanner::NumIncompleteScanners.Decrement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 453–456

```
455 Вызывает FDataScanner::NumIncompleteScanners.Decrement()
```

<a id="sym-1499078"></a>

## BuildPatchServices::FDataScannerCounter::IncrementRunning

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 458 · function

```
void BuildPatchServices::FDataScannerCounter::IncrementRunning()
```

Передаёт управление FDataScanner::NumRunningScanners.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 458–461

```
460 Вызывает FDataScanner::NumRunningScanners.Increment()
```

<a id="sym-1499079"></a>

## BuildPatchServices::FDataScannerCounter::DecrementRunning

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 463 · function

```
void BuildPatchServices::FDataScannerCounter::DecrementRunning()
```

Передаёт управление FDataScanner::NumRunningScanners.Decrement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 463–466

```
465 Вызывает FDataScanner::NumRunningScanners.Decrement()
```

<a id="sym-1499080"></a>

## BuildPatchServices::FDataScannerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.cpp, строка 468 · function

```
IDataScanner * BuildPatchServices::FDataScannerFactory::Create(const TArray<uint32> & ChunkWindowSizes,const TArray<uint8> & Data,const ICloudEnumeration * CloudEnumeration,FStatsCollector * StatsCollector,uint64 DataOffset)
```

AST · строки 468–471

```
470 Возвращает new FDataScanner(ChunkWindowSizes, Data, CloudEnumeration, StatsCollector, DataOffset)
```

<a id="sym-1499081"></a>

## BuildPatchServices::FChunkMatch::FChunkMatch

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.h, строка 18 · function

```
BuildPatchServices::FChunkMatch::FChunkMatch(const uint64 & InDataOffset,const FGuid & InChunkGuid,const uint32 & InWindowSize)
```

AST · строки 18–22

```
19 Инициализирует — : DataOffset(InDataOffset) , ChunkGuid(InChunkGuid) , WindowSize(InWindowSize)
22 Пустое тело функции.
```

<a id="sym-1499082"></a>

## BuildPatchServices::IDataScanner::~IDataScanner

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.h, строка 46 · prototype

```
BuildPatchServices::IDataScanner::~IDataScanner()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499083"></a>

## BuildPatchServices::IDataScanner::IsComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.h, строка 47 · prototype

```
bool BuildPatchServices::IDataScanner::IsComplete()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499084"></a>

## BuildPatchServices::IDataScanner::GetResultWhenComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.h, строка 48 · prototype

```
TArray<FChunkMatch> BuildPatchServices::IDataScanner::GetResultWhenComplete()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499085"></a>

## BuildPatchServices::IDataScanner::GetTimeRunning

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.h, строка 49 · prototype

```
double BuildPatchServices::IDataScanner::GetTimeRunning()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499086"></a>

## BuildPatchServices::IDataScanner::SupportsFork

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.h, строка 50 · prototype

```
bool BuildPatchServices::IDataScanner::SupportsFork()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499087"></a>

## BuildPatchServices::IDataScanner::Fork

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.h, строка 51 · prototype

```
FBlockRange BuildPatchServices::IDataScanner::Fork()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499088"></a>

## BuildPatchServices::FDataScannerCounter::GetNumIncompleteScanners

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.h, строка 57 · prototype

```
int32 BuildPatchServices::FDataScannerCounter::GetNumIncompleteScanners()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499074)

<a id="sym-1499089"></a>

## BuildPatchServices::FDataScannerCounter::GetNumRunningScanners

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.h, строка 58 · prototype

```
int32 BuildPatchServices::FDataScannerCounter::GetNumRunningScanners()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499075)

<a id="sym-1499090"></a>

## BuildPatchServices::FDataScannerCounter::IncrementIncomplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.h, строка 59 · prototype

```
void BuildPatchServices::FDataScannerCounter::IncrementIncomplete()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499076)

<a id="sym-1499091"></a>

## BuildPatchServices::FDataScannerCounter::DecrementIncomplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.h, строка 60 · prototype

```
void BuildPatchServices::FDataScannerCounter::DecrementIncomplete()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499077)

<a id="sym-1499092"></a>

## BuildPatchServices::FDataScannerCounter::IncrementRunning

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.h, строка 61 · prototype

```
void BuildPatchServices::FDataScannerCounter::IncrementRunning()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499078)

<a id="sym-1499093"></a>

## BuildPatchServices::FDataScannerCounter::DecrementRunning

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.h, строка 62 · prototype

```
void BuildPatchServices::FDataScannerCounter::DecrementRunning()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499079)

<a id="sym-1499094"></a>

## BuildPatchServices::FDataScannerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.h, строка 68 · prototype

```
IDataScanner * BuildPatchServices::FDataScannerFactory::Create(const TArray<uint32> & ChunkWindowSizes,const TArray<uint8> & Data,const ICloudEnumeration * CloudEnumeration,FStatsCollector * StatsCollector,uint64 DataOffset)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499080)

<a id="sym-1499095"></a>

## BuildPatchServices::FDeltaScannerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/DataScanner.h, строка 74 · prototype

```
IDataScanner * BuildPatchServices::FDeltaScannerFactory::Create(const uint32 WindowSize,const TArray<uint8> & Data,const FScannerFilesList & FilesList,const IDeltaChunkEnumeration * CloudEnumeration,FStatsCollector * StatsCollector)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499187)

<a id="sym-1499096"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDeltaEnumeration,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1499097"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogDeltaEnumeration)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1499098"></a>

## DeltaChunkEnumerationHelpers::GetPaddingChunkHash

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 16 · function

```
uint64 DeltaChunkEnumerationHelpers::GetPaddingChunkHash(uint8 Byte,uint32 WindowSize)
```

AST · строки 16–22

```
18 Объявляет — TArray <uint8> TempData;
19 Вызывает TempData.SetNumUninitialized(WindowSize)
20 Вызывает FMemory::Memset(TempData.GetData(), Byte, WindowSize)
21 Возвращает FRollingHash::GetHashForDataSet(TempData.GetData(), WindowSize)
```

<a id="sym-1499099"></a>

## DeltaChunkEnumerationHelpers::GetPaddingChunkSha

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 24 · function

```
FSHAHash DeltaChunkEnumerationHelpers::GetPaddingChunkSha(uint8 Byte,uint32 WindowSize)
```

AST · строки 24–32

```
26 Объявляет — FSHAHash SHAHash;
27 Объявляет — TArray <uint8> TempData;
28 Вызывает TempData.SetNumUninitialized(WindowSize)
29 Вызывает FMemory::Memset(TempData.GetData(), Byte, WindowSize)
30 Вызывает FSHA1::HashBuffer(TempData.GetData(), WindowSize, SHAHash.Hash)
31 Возвращает SHAHash
```

<a id="sym-1499100"></a>

## BuildPatchServices::FDeltaChunkEnumeration::FDeltaChunkEnumeration

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 41 · prototype

```
BuildPatchServices::FDeltaChunkEnumeration::FDeltaChunkEnumeration(IManifestBuildStreamer * Streamer,FStatsCollector * StatsCollector,const FBuildPatchAppManifest & Manifest,const uint32 WindowSize,const TMap<FString,FString> & InAliasedTags,const TSet<FString> & InIgnoredTags)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499119)

<a id="sym-1499101"></a>

## BuildPatchServices::FDeltaChunkEnumeration::~FDeltaChunkEnumeration

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 42 · prototype

```
BuildPatchServices::FDeltaChunkEnumeration::~FDeltaChunkEnumeration()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499120)

<a id="sym-1499102"></a>

## BuildPatchServices::FDeltaChunkEnumeration::Run

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 45 · prototype

```
void BuildPatchServices::FDeltaChunkEnumeration::Run()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499125)

Комментарий исходника

```
FDeltaChunkEnumeration interface begin.
```

<a id="sym-1499103"></a>

## BuildPatchServices::FDeltaChunkEnumeration::IsComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 46 · prototype

```
bool BuildPatchServices::FDeltaChunkEnumeration::IsComplete() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499121)

<a id="sym-1499104"></a>

## BuildPatchServices::FDeltaChunkEnumeration::IsSuccess

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 47 · prototype

```
bool BuildPatchServices::FDeltaChunkEnumeration::IsSuccess() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499122)

<a id="sym-1499105"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetChunkInventory

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 48 · prototype

```
const TMap<uint64,TSet<FDeltaChunkId>> & BuildPatchServices::FDeltaChunkEnumeration::GetChunkInventory() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499123)

<a id="sym-1499106"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetChunkShaHashes

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 49 · prototype

```
const TMap<FDeltaChunkId,FShaId> & BuildPatchServices::FDeltaChunkEnumeration::GetChunkShaHashes() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499124)

<a id="sym-1499107"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetChunkBuildReferences

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 50 · prototype

```
const TMap<FDeltaChunkId,FChunkBuildReference> & BuildPatchServices::FDeltaChunkEnumeration::GetChunkBuildReferences() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499126)

<a id="sym-1499108"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetIdenticalChunks

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 51 · prototype

```
const TMap<FShaId,TSet<FDeltaChunkId>> & BuildPatchServices::FDeltaChunkEnumeration::GetIdenticalChunks() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499127)

<a id="sym-1499109"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetChunkHash

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 52 · prototype

```
const uint64 & BuildPatchServices::FDeltaChunkEnumeration::GetChunkHash(const FDeltaChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499128)

<a id="sym-1499110"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetChunkShaHash

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 53 · prototype

```
const FSHAHash & BuildPatchServices::FDeltaChunkEnumeration::GetChunkShaHash(const FDeltaChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499129)

<a id="sym-1499111"></a>

## BuildPatchServices::FDeltaChunkEnumeration::MakeFilenameId

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 54 · prototype

```
FFilenameId BuildPatchServices::FDeltaChunkEnumeration::MakeFilenameId(const FString & Filename)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499130)

<a id="sym-1499112"></a>

## BuildPatchServices::FDeltaChunkEnumeration::MakeShaId

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 55 · prototype

```
FShaId BuildPatchServices::FDeltaChunkEnumeration::MakeShaId(const FSHAHash & SHAHash)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499131)

<a id="sym-1499113"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetFilenameId

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 56 · prototype

```
FFilenameId BuildPatchServices::FDeltaChunkEnumeration::GetFilenameId(const FString & Filename) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499132)

<a id="sym-1499114"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetShaId

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 57 · prototype

```
FShaId BuildPatchServices::FDeltaChunkEnumeration::GetShaId(const FSHAHash & SHAHash) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499133)

<a id="sym-1499115"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetFilename

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 58 · prototype

```
const FString & BuildPatchServices::FDeltaChunkEnumeration::GetFilename(const FFilenameId & Filename) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499134)

<a id="sym-1499116"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetSha

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 59 · prototype

```
const FSHAHash & BuildPatchServices::FDeltaChunkEnumeration::GetSha(const FShaId & SHAHash) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499135)

<a id="sym-1499117"></a>

## BuildPatchServices::FDeltaChunkEnumeration::MakeChunk

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 63 · prototype

```
void BuildPatchServices::FDeltaChunkEnumeration::MakeChunk(const TArray<uint8> & StreamBuffer,const int32 & StreamBufferPosition,const FBlockStructure & StreamBuildStructure)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499136)

<a id="sym-1499118"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetShaForDataSet

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 64 · prototype

```
FSHAHash BuildPatchServices::FDeltaChunkEnumeration::GetShaForDataSet(const uint8 * Data,uint32 Size)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499138)

<a id="sym-1499119"></a>

## BuildPatchServices::FDeltaChunkEnumeration::FDeltaChunkEnumeration

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 86 · function

```
BuildPatchServices::FDeltaChunkEnumeration::FDeltaChunkEnumeration(IManifestBuildStreamer * InStreamer,FStatsCollector * InStatsCollector,const FBuildPatchAppManifest & InManifest,const uint32 InWindowSize,const TMap<FString,FString> & InAliasedTags,const TSet<FString> & InIgnoredTags)
```

AST · строки 86–126

```
87 Инициализирует — : Streamer(InStreamer) , StatsCollector(InStatsCollector) , ChunkSearcher(InManifest) , PercentFormat(FNumberFormattingOptions().SetMaximumFractionalDigits(1).SetMinimumFractionalDigits(1).SetRoundingMode(ERoundingMode::ToZero)) , WindowSize(InWindowSize) , UniqueWindowSizes({WindowSize}) , bHasRan(false) , bIsSuccess(true) , AliasedTags(InAliasedTags) , IgnoredTags(InIgnoredTags)
99 Объявляет — FDeltaChunkId PaddingChunkId = PaddingChunk::MakePaddingGuid(0);
100 Объявляет — FShaId PaddingShaId = MakeShaId(DeltaChunkEnumerationHelpers::GetPaddingChunkSha(0, WindowSize));
101 Объявляет — uint64 PaddingHash = DeltaChunkEnumerationHelpers::GetPaddingChunkHash(0, WindowSize);
102 Объявляет — FChunkBuildReference PaddingReference;
103 Записывает в PaddingReference.ChunkParts.AddDefaulted_GetRef().Guid значение PaddingChunkId
104 Записывает в PaddingReference.ChunkParts[0].Offset значение 0
105 Записывает в PaddingReference.ChunkParts[0].Size значение WindowSize
106 Записывает в PaddingReference.FileReferences.AddDefaulted_GetRef().Location значение 0
109 Вызывает ChunkInventory.Add(PaddingHash)
110 Вызывает ChunkHashes.Add(PaddingChunkId, PaddingHash)
111 Вызывает ChunkShaHashes.Add(PaddingChunkId, PaddingShaId)
112 Вызывает ChunkBuildReferences.Add(PaddingChunkId, PaddingReference)
114 Цикл — for (uint32 LoopIdx = 1; LoopIdx <= 255; ++LoopIdx)
116   Объявляет — const uint8 Byte = LoopIdx & 0xFF;
117   Записывает в PaddingChunkId.D значение Byte
118   Записывает в PaddingShaId значение MakeShaId(DeltaChunkEnumerationHelpers::GetPaddingChunkSha(Byte, WindowSize))
119   Записывает в PaddingHash значение DeltaChunkEnumerationHelpers::GetPaddingChunkHash(Byte, WindowSize)
120   Записывает в PaddingReference.ChunkParts[0].Guid значение PaddingChunkId
121   Вызывает ChunkInventory.Add(PaddingHash)
122   Вызывает ChunkHashes.Add(PaddingChunkId, PaddingHash)
123   Вызывает ChunkShaHashes.Add(PaddingChunkId, PaddingShaId)
124   Вызывает ChunkBuildReferences.Add(PaddingChunkId, PaddingReference)
```

<a id="sym-1499120"></a>

## BuildPatchServices::FDeltaChunkEnumeration::~FDeltaChunkEnumeration

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 128 · function

```
BuildPatchServices::FDeltaChunkEnumeration::~FDeltaChunkEnumeration()
```

AST · строки 128–130

```
129 Пустое тело функции.
```

<a id="sym-1499121"></a>

## BuildPatchServices::FDeltaChunkEnumeration::IsComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 132 · function

```
bool BuildPatchServices::FDeltaChunkEnumeration::IsComplete() const
```

AST · строки 132–135

```
134 Возвращает bHasRan
```

<a id="sym-1499122"></a>

## BuildPatchServices::FDeltaChunkEnumeration::IsSuccess

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 137 · function

```
bool BuildPatchServices::FDeltaChunkEnumeration::IsSuccess() const
```

AST · строки 137–140

```
139 Возвращает bHasRan && bIsSuccess
```

<a id="sym-1499123"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetChunkInventory

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 142 · function

```
const TMap<uint64,TSet<FDeltaChunkId>> & BuildPatchServices::FDeltaChunkEnumeration::GetChunkInventory() const
```

Границы Ctags · строки 142–145

```
144 Возвращает ChunkInventory
```

<a id="sym-1499124"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetChunkShaHashes

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 147 · function

```
const TMap<FDeltaChunkId,FShaId> & BuildPatchServices::FDeltaChunkEnumeration::GetChunkShaHashes() const
```

Границы Ctags · строки 147–150

```
149 Возвращает ChunkShaHashes
```

<a id="sym-1499125"></a>

## BuildPatchServices::FDeltaChunkEnumeration::Run

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 152 · function

```
void BuildPatchServices::FDeltaChunkEnumeration::Run()
```

AST · строки 152–241

```
155 Объявляет — volatile int64* StatChunkingSize = StatsCollector->CreateStat(TEXT("BuildA: Chunked data size"), EStatFormat::DataSize);
156 Объявляет — volatile int64* StatChunkingTime = StatsCollector->CreateStat(TEXT("BuildA: Chunking time"), EStatFormat::Timer);
157 Объявляет — volatile int64* StatChunkingCompleted = StatsCollector->CreateStat(TEXT("BuildA: Progress"), EStatFormat::Percentage);
159 Объявляет — const EAllowShrinking AllowShrinking = EAllowShrinking::No;
160 Объявляет — const FBlockStructure& StreamerBlocks = Streamer->GetBlockStructure();
161 Объявляет — const uint64 ManifestAStreamSize = BlockStructureHelpers::CountSize(StreamerBlocks);
162 Объявляет — const uint32 StreamBufferReadSize = WindowSize * 32;
163 Объявляет — uint64 StreamStartPosition = 0;
164 Объявляет — TArray<uint8> StreamBuffer;
165 Вызывает StreamBuffer.Reserve(StreamBufferReadSize + WindowSize)
166 Объявляет — uint64 BuildAChunkTimer;
167 Вызывает FStatsCollector::AccumulateTimeBegin(BuildAChunkTimer)
168 Цикл с условием — while (Streamer->IsEndOfData() == false)
171   Объявляет — const uint32 StreamBufferPadding = StreamBuffer.Num();
172   Вызывает StreamBuffer.SetNumUninitialized(StreamBufferPadding + StreamBufferReadSize, AllowShrinking)
173   Объявляет — const uint32 SizeRead = Streamer->DequeueData(StreamBuffer.GetData() + StreamBufferPadding, StreamBufferReadSize);
174   Вызывает StreamBuffer.SetNumUninitialized(StreamBufferPadding + SizeRead, AllowShrinking)
177   Объявляет — FBlockStructure StreamBuildStructure;
178   Объявляет — const uint64 StreamStructureSize = StreamerBlocks.SelectSerialBytes(StreamStartPosition, StreamBuffer.Num(), StreamBuildStructure);
180   Если (!(SizeRead == StreamBufferReadSize || Streamer->IsEndOfData()))
182     Вызывает UE_LOGF(LogDeltaEnumeration, Error, "Failed to read from chunk stream.")
183     Записывает в bIsSuccess значение false
184     Выходит из ближайшего цикла или switch — break;
187   Вызывает check(StreamStructureSize == StreamBuffer.Num())
190   Объявляет — int32 StreamBufferPosition = 0;
191   Объявляет — const int32 LastStreamBufferPosition = StreamBuffer.Num() - WindowSize;
192   Цикл — for (; StreamBufferPosition <= LastStreamBufferPosition; StreamBufferPosition += WindowSize)
194     Вызывает MakeChunk(StreamBuffer, StreamBufferPosition, StreamBuildStructure)
198   Если (Streamer->IsEndOfData())
200     Записывает в StreamBufferPosition значение StreamBuffer.Num()
203     Вызывает checkSlow(WindowSize < (uint32)TNumericLimits<int32>::Max())
204     Если (StreamBuffer.Num() >= (int32)WindowSize)
206       Объявляет — const int32 StreamBufferFinalChunkIdx = StreamBuffer.Num() - WindowSize;
207       Вызывает MakeChunk(StreamBuffer, StreamBufferFinalChunkIdx, StreamBuildStructure)
210   Вызывает check(StreamBufferPosition <= StreamBuffer.Num())
213   Обновляет StreamStartPosition операцией += с StreamBuffer.Num()
214   Объявляет — const int32 CopySize = StreamBuffer.Num() - StreamBufferPosition;
215   Если (CopySize > 0)
217     Объявляет — uint8* const CopyTo = StreamBuffer.GetData();
218     Объявляет — const uint8* const CopyFrom = &StreamBuffer[StreamBufferPosition];
219     Вызывает FMemory::Memcpy(CopyTo, CopyFrom, CopySize)
221   Вызывает StreamBuffer.SetNum(CopySize, AllowShrinking)
222   Обновляет StreamStartPosition операцией -= с StreamBuffer.Num()
224   Объявляет — const double PercentChunked = (double)StreamStartPosition / (double)ManifestAStreamSize;
225   Вызывает FStatsCollector::SetAsPercentage(StatChunkingCompleted, PercentChunked)
226   Вызывает FStatsCollector::Set(StatChunkingSize, StreamStartPosition)
227   Вызывает FStatsCollector::AccumulateTimeEnd(StatChunkingTime, BuildAChunkTimer)
228   Вызывает FStatsCollector::AccumulateTimeBegin(BuildAChunkTimer)
230 Вызывает FStatsCollector::SetAsPercentage(StatChunkingCompleted, 1.0)
231 Вызывает FStatsCollector::Set(StatChunkingSize, ManifestAStreamSize)
234 Перебор — for (const TPair<FDeltaChunkId, FShaId>& ChunkShaHashPair : ChunkShaHashes)
236   Вызывает IdenticalChunks.FindOrAdd(ChunkShaHashPair.Value).Add(ChunkShaHashPair.Key)
239 Вызывает FStatsCollector::AccumulateTimeEnd(StatChunkingTime, BuildAChunkTimer)
240 Записывает в bHasRan значение true
```

<a id="sym-1499126"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetChunkBuildReferences

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 243 · function

```
const TMap<FDeltaChunkId,FChunkBuildReference> & BuildPatchServices::FDeltaChunkEnumeration::GetChunkBuildReferences() const
```

Границы Ctags · строки 243–246

```
245 Возвращает ChunkBuildReferences
```

<a id="sym-1499127"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetIdenticalChunks

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 248 · function

```
const TMap<FShaId,TSet<FDeltaChunkId>> & BuildPatchServices::FDeltaChunkEnumeration::GetIdenticalChunks() const
```

Границы Ctags · строки 248–251

```
250 Возвращает IdenticalChunks
```

<a id="sym-1499128"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetChunkHash

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 253 · function

```
const uint64 & BuildPatchServices::FDeltaChunkEnumeration::GetChunkHash(const FDeltaChunkId & ChunkId) const
```

Возвращает результат индексирования ChunkHashes значением ChunkId. Проверка допустимости индекса внутри оператора [] зависит от типа ChunkHashes.

Границы Ctags · строки 253–256

```
255 Возвращает ChunkHashes[ChunkId]
```

<a id="sym-1499129"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetChunkShaHash

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 258 · function

```
const FSHAHash & BuildPatchServices::FDeltaChunkEnumeration::GetChunkShaHash(const FDeltaChunkId & ChunkId) const
```

Возвращает результат GetSha с аргументами ChunkShaHashes[ChunkId]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 258–261

```
260 Возвращает GetSha(ChunkShaHashes[ChunkId])
```

<a id="sym-1499130"></a>

## BuildPatchServices::FDeltaChunkEnumeration::MakeFilenameId

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 263 · function

```
FFilenameId BuildPatchServices::FDeltaChunkEnumeration::MakeFilenameId(const FString & Filename)
```

Возвращает результат FilenameTable.Add с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает FilenameTable.Add(Filename)
```

<a id="sym-1499131"></a>

## BuildPatchServices::FDeltaChunkEnumeration::MakeShaId

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 268 · function

```
FShaId BuildPatchServices::FDeltaChunkEnumeration::MakeShaId(const FSHAHash & Filename)
```

Возвращает результат ShaTable.Add с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает ShaTable.Add(Filename)
```

<a id="sym-1499132"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetFilenameId

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 273 · function

```
FFilenameId BuildPatchServices::FDeltaChunkEnumeration::GetFilenameId(const FString & Filename) const
```

Возвращает результат FilenameTable.FindId с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает FilenameTable.FindId(Filename)
```

<a id="sym-1499133"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetShaId

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 278 · function

```
FShaId BuildPatchServices::FDeltaChunkEnumeration::GetShaId(const FSHAHash & Filename) const
```

Возвращает результат ShaTable.FindId с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает ShaTable.FindId(Filename)
```

<a id="sym-1499134"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetFilename

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 283 · function

```
const FString & BuildPatchServices::FDeltaChunkEnumeration::GetFilename(const FFilenameId & FilenameId) const
```

Возвращает результат индексирования FilenameTable значением FilenameId. Проверка допустимости индекса внутри оператора [] зависит от типа FilenameTable.

Границы Ctags · строки 283–286

```
285 Возвращает FilenameTable[FilenameId]
```

<a id="sym-1499135"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetSha

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 288 · function

```
const FSHAHash & BuildPatchServices::FDeltaChunkEnumeration::GetSha(const FShaId & ShaId) const
```

Возвращает результат индексирования ShaTable значением ShaId. Проверка допустимости индекса внутри оператора [] зависит от типа ShaTable.

Границы Ctags · строки 288–291

```
290 Возвращает ShaTable[ShaId]
```

<a id="sym-1499136"></a>

## BuildPatchServices::FDeltaChunkEnumeration::MakeChunk

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 293 · function

```
void BuildPatchServices::FDeltaChunkEnumeration::MakeChunk(const TArray<uint8> & StreamBuffer,const int32 & StreamBufferPosition,const FBlockStructure & StreamBuildStructure)
```

AST · строки 293–336

```
295 Объявляет — const uint64 ChunkHash = FRollingHash::GetHashForDataSet(&StreamBuffer[StreamBufferPosition], WindowSize);
299 Если (ChunkHash != 0)
301   Объявляет — FDeltaChunkId ChunkId = FGuid::NewGuid();
302   Вызывает ChunkInventory.Add(ChunkHash)
303   Вызывает ChunkHashes.Add(ChunkId, ChunkHash)
304   Вызывает ChunkShaHashes.Add(ChunkId, MakeShaId(GetShaForDataSet(&StreamBuffer[StreamBufferPosition], WindowSize)))
305   Объявляет — FBlockStructure ChunkBuildStructure;
306   Объявляет — const uint64 ChunkStructureSize = StreamBuildStructure.SelectSerialBytes(StreamBufferPosition, WindowSize, ChunkBuildStructure);
307   Вызывает check(ChunkStructureSize == WindowSize)
308   Вызывает ChunkSearcher.ForEachOverlap(ChunkBuildStructure, [&](const FBlockRange& OverlapRange, FChunkSearcher::FFileDListNode* File, FChunkSearcher::FChunkDListNode* Chunk) { const FChunkSearcher::FChunkNode& ChunkNode = Chunk->GetValue(); FChunkBuildReference& ChunkBuildReference = ChunkBuildReferences.FindOrAdd(ChunkId); const int64 ChunkLeftChop = OverlapRange.GetFirst() - ChunkNode.BuildRange.GetFirst(); const int64 ChunkRightChop = ChunkNode.BuildRange.GetLast() - OverlapRange.GetLast(); const int64 SizeChop = ChunkLeftChop + ChunkRightChop; // Track where we came from. const FChunkSearcher::FFileNode& FileNode = File->GetValue(); FChunkBuildReferenceSourceFile& SourceFile = ChunkBuildReference.FileReferences.AddDefaulted_GetRef(); SourceFile.Filename = MakeFilenameId(FileNode.Manifest->Filename); SourceFile.Location = (ChunkNode.BuildRange.GetFirst() - FileNode.BuildRange.GetFirst()) + ChunkLeftChop; // If we have any tag aliases, swap out the tags so that they all match the same, and remove any tags that shouldn't be matched against in the matcher. SourceFile.Tagset.Reserve(FileNode.Manifest->InstallTags.Num()); for (const FString& InstallTag : FileNode.Manifest->InstallTags) { if (IgnoredTags.Contains(InstallTag)) { continue; } const FString* AliasedTag = AliasedTags.Find(InstallTag); SourceFile.Tagset.Add(AliasedTag ? *AliasedTag : InstallTag); } ChunkBuildReference.ChunkParts.Emplace(ChunkNode.ChunkPart.Guid, ChunkNode.ChunkPart.Offset + ChunkLeftChop, ChunkNode.ChunkPart.Size - SizeChop); })
```

<a id="sym-1499137"></a>

## BuildPatchServices::FDeltaChunkEnumeration::MakeChunk::__anondf76be860102

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 309 · function

```
BuildPatchServices::FDeltaChunkEnumeration::MakeChunk::__anondf76be860102(const FBlockRange& OverlapRange, FChunkSearcher::FFileDListNode* File, FChunkSearcher::FChunkDListNode* Chunk)
```

Лямбда AST · строки 309–334

```
308 Захват лямбды — [&]
310 Объявляет — const FChunkSearcher::FChunkNode& ChunkNode = Chunk->GetValue();
311 Объявляет — FChunkBuildReference& ChunkBuildReference = ChunkBuildReferences.FindOrAdd(ChunkId);
312 Объявляет — const int64 ChunkLeftChop = OverlapRange.GetFirst() - ChunkNode.BuildRange.GetFirst();
313 Объявляет — const int64 ChunkRightChop = ChunkNode.BuildRange.GetLast() - OverlapRange.GetLast();
314 Объявляет — const int64 SizeChop = ChunkLeftChop + ChunkRightChop;
317 Объявляет — const FChunkSearcher::FFileNode& FileNode = File->GetValue();
318 Объявляет — FChunkBuildReferenceSourceFile& SourceFile = ChunkBuildReference.FileReferences.AddDefaulted_GetRef();
319 Записывает в SourceFile.Filename значение MakeFilenameId(FileNode.Manifest->Filename)
320 Записывает в SourceFile.Location значение (ChunkNode.BuildRange.GetFirst() - FileNode.BuildRange.GetFirst()) + ChunkLeftChop
322 Вызывает SourceFile.Tagset.Reserve(FileNode.Manifest->InstallTags.Num())
323 Перебор — for (const FString& InstallTag : FileNode.Manifest->InstallTags)
325   Если (IgnoredTags.Contains(InstallTag))
327     Переходит к следующей итерации — continue;
329   Объявляет — const FString* AliasedTag = AliasedTags.Find(InstallTag);
330   Вызывает SourceFile.Tagset.Add(AliasedTag ? *AliasedTag : InstallTag)
333 Вызывает ChunkBuildReference.ChunkParts.Emplace(ChunkNode.ChunkPart.Guid, ChunkNode.ChunkPart.Offset + ChunkLeftChop, ChunkNode.ChunkPart.Size - SizeChop)
```

<a id="sym-1499138"></a>

## BuildPatchServices::FDeltaChunkEnumeration::GetShaForDataSet

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 338 · function

```
FSHAHash BuildPatchServices::FDeltaChunkEnumeration::GetShaForDataSet(const uint8 * Data,uint32 Size)
```

AST · строки 338–343

```
340 Объявляет — FSHAHash SHAHash;
341 Вызывает FSHA1::HashBuffer(Data, Size, SHAHash.Hash)
342 Возвращает SHAHash
```

<a id="sym-1499139"></a>

## BuildPatchServices::FDeltaChunkEnumerationFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.cpp, строка 345 · function

```
IDeltaChunkEnumeration * BuildPatchServices::FDeltaChunkEnumerationFactory::Create(IManifestBuildStreamer * Streamer,FStatsCollector * StatsCollector,const FBuildPatchAppManifest & Manifest,const uint32 WindowSize,const TMap<FString,FString> & AliasedTags,const TSet<FString> & IgnoredTags)
```

AST · строки 345–348

```
347 Возвращает new FDeltaChunkEnumeration(Streamer, StatsCollector, Manifest, WindowSize, AliasedTags, IgnoredTags)
```

<a id="sym-1499140"></a>

## GetTypeHash

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.h, строка 9 · function

```
uint32 GetTypeHash(const FSetElementId A)
```

Возвращает результат A.AsInteger без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает A.AsInteger()
```

<a id="sym-1499141"></a>

## BuildPatchServices::IDeltaChunkEnumeration::~IDeltaChunkEnumeration

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.h, строка 39 · prototype

```
BuildPatchServices::IDeltaChunkEnumeration::~IDeltaChunkEnumeration()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499142"></a>

## BuildPatchServices::IDeltaChunkEnumeration::Run

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.h, строка 40 · prototype

```
void BuildPatchServices::IDeltaChunkEnumeration::Run()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499143"></a>

## BuildPatchServices::IDeltaChunkEnumeration::IsComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.h, строка 41 · prototype

```
bool BuildPatchServices::IDeltaChunkEnumeration::IsComplete() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499144"></a>

## BuildPatchServices::IDeltaChunkEnumeration::IsSuccess

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.h, строка 42 · prototype

```
bool BuildPatchServices::IDeltaChunkEnumeration::IsSuccess() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499145"></a>

## BuildPatchServices::IDeltaChunkEnumeration::GetChunkInventory

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.h, строка 43 · prototype

```
const TMap<uint64,TSet<FDeltaChunkId>> & BuildPatchServices::IDeltaChunkEnumeration::GetChunkInventory() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499146"></a>

## BuildPatchServices::IDeltaChunkEnumeration::GetChunkShaHashes

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.h, строка 44 · prototype

```
const TMap<FDeltaChunkId,FShaId> & BuildPatchServices::IDeltaChunkEnumeration::GetChunkShaHashes() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499147"></a>

## BuildPatchServices::IDeltaChunkEnumeration::GetChunkBuildReferences

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.h, строка 45 · prototype

```
const TMap<FDeltaChunkId,FChunkBuildReference> & BuildPatchServices::IDeltaChunkEnumeration::GetChunkBuildReferences() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499148"></a>

## BuildPatchServices::IDeltaChunkEnumeration::GetIdenticalChunks

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.h, строка 46 · prototype

```
const TMap<FShaId,TSet<FDeltaChunkId>> & BuildPatchServices::IDeltaChunkEnumeration::GetIdenticalChunks() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499149"></a>

## BuildPatchServices::IDeltaChunkEnumeration::GetChunkHash

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.h, строка 47 · prototype

```
const uint64 & BuildPatchServices::IDeltaChunkEnumeration::GetChunkHash(const FDeltaChunkId & ChunkId) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499150"></a>

## BuildPatchServices::IDeltaChunkEnumeration::GetChunkShaHash

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.h, строка 48 · prototype

```
const FSHAHash & BuildPatchServices::IDeltaChunkEnumeration::GetChunkShaHash(const FDeltaChunkId & ChunkId) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499151"></a>

## BuildPatchServices::IDeltaChunkEnumeration::MakeFilenameId

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.h, строка 49 · prototype

```
FFilenameId BuildPatchServices::IDeltaChunkEnumeration::MakeFilenameId(const FString & Filename)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499152"></a>

## BuildPatchServices::IDeltaChunkEnumeration::MakeShaId

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.h, строка 50 · prototype

```
FShaId BuildPatchServices::IDeltaChunkEnumeration::MakeShaId(const FSHAHash & SHAHash)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499153"></a>

## BuildPatchServices::IDeltaChunkEnumeration::GetFilenameId

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.h, строка 51 · prototype

```
FFilenameId BuildPatchServices::IDeltaChunkEnumeration::GetFilenameId(const FString & Filename) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499154"></a>

## BuildPatchServices::IDeltaChunkEnumeration::GetShaId

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.h, строка 52 · prototype

```
FShaId BuildPatchServices::IDeltaChunkEnumeration::GetShaId(const FSHAHash & SHAHash) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499155"></a>

## BuildPatchServices::IDeltaChunkEnumeration::GetFilename

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.h, строка 53 · prototype

```
const FString & BuildPatchServices::IDeltaChunkEnumeration::GetFilename(const FFilenameId & Filename) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499156"></a>

## BuildPatchServices::IDeltaChunkEnumeration::GetSha

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.h, строка 54 · prototype

```
const FSHAHash & BuildPatchServices::IDeltaChunkEnumeration::GetSha(const FShaId & SHAHash) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499157"></a>

## BuildPatchServices::FDeltaChunkEnumerationFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaEnumeration.h, строка 60 · prototype

```
IDeltaChunkEnumeration * BuildPatchServices::FDeltaChunkEnumerationFactory::Create(IManifestBuildStreamer * Streamer,FStatsCollector * StatsCollector,const FBuildPatchAppManifest & Manifest,const uint32 WindowSize,const TMap<FString,FString> & InAliasedTags,const TSet<FString> & InIgnoredTags)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499139)

<a id="sym-1499158"></a>

## DeltaScannerHelpers::GetZeroChunkSha

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 17 · function

```
FSHAHash DeltaScannerHelpers::GetZeroChunkSha(uint32 WindowSize)
```

AST · строки 17–24

```
19 Объявляет — FSHAHash SHAHash;
20 Объявляет — TArray <uint8> TempData;
21 Вызывает TempData.SetNumZeroed(WindowSize)
22 Вызывает FSHA1::HashBuffer(TempData.GetData(), WindowSize, SHAHash.Hash)
23 Возвращает SHAHash
```

<a id="sym-1499159"></a>

## BuildPatchServices::FChunkMatchMeta::FChunkMatchMeta

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 33 · function

```
BuildPatchServices::FChunkMatchMeta::FChunkMatchMeta(const FChunkMatch & InMatch,const FBlockRange & InRange,const bool & bInSameFile,const uint64 & InFileLocOffset)
```

AST · строки 33–38

```
34 Инициализирует — : Match(InMatch) , Range(InRange) , bSameFile(bInSameFile) , FileLocOffset(InFileLocOffset)
38 Пустое тело функции.
```

<a id="sym-1499160"></a>

## BuildPatchServices::FChunkMatchMeta::FChunkMatchMeta

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 40 · function

```
BuildPatchServices::FChunkMatchMeta::FChunkMatchMeta()
```

AST · строки 40–45

```
41 Инициализирует — : Match(0, FDeltaChunkId(), 0) , Range(FBlockRange::FromFirstAndSize(0,0)) , bSameFile(false) , FileLocOffset(0)
45 Пустое тело функции.
```

<a id="sym-1499161"></a>

## BuildPatchServices::FDeltaMatchProcessor::FDeltaMatchProcessor

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 63 · function

```
BuildPatchServices::FDeltaMatchProcessor::FDeltaMatchProcessor()
```

AST · строки 63–66

```
64 Инициализирует — : LastAcceptedIdx(INDEX_NONE)
65 Пустое тело функции.
```

<a id="sym-1499162"></a>

## BuildPatchServices::FDeltaMatchProcessor::AddMatch

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 68 · function

```
bool BuildPatchServices::FDeltaMatchProcessor::AddMatch(const FChunkMatchMeta & NewMatchMeta,bool & bForceSkip)
```

AST · строки 68–182

```
70 Объявляет — static FChunkMatchMeta Invalidate;
71 Записывает в bForceSkip значение false
72 Объявляет — bool bAddedMatch = false;
73 Если (LastAcceptedIdx == INDEX_NONE)
75   Вызывает Matches.Add(NewMatchMeta)
76   Записывает в bAddedMatch значение true
78   Записывает в LastAcceptedIdx значение Matches.Num() - 1
80 Иначе
84   Цикл с условием — while (LastAcceptedIdx < Matches.Num() && !Matches[LastAcceptedIdx].Range.Overlaps(NewMatchMeta.Range))
86     Операция — ++LastAcceptedIdx
90   Если (PaddingChunk::IsPadding(NewMatchMeta.Match.ChunkGuid))
92     Если (Matches.IsValidIndex(LastAcceptedIdx))
94       Вызывает Matches.RemoveAt(LastAcceptedIdx, Matches.Num() - LastAcceptedIdx, EAllowShrinking::No)
96     Вызывает Matches.Add(NewMatchMeta)
97     Записывает в bAddedMatch значение true
98     Записывает в bForceSkip значение true
99     Возвращает true
103   Если (!Matches.IsValidIndex(LastAcceptedIdx))
105     Вызывает Matches.Add(NewMatchMeta)
106     Записывает в bAddedMatch значение true
108     Записывает в LastAcceptedIdx значение Matches.Num() - 1
109     Если (NewMatchMeta.bSameFile)
111       Объявляет — const FChunkMatchMeta& PrevMatchMeta = Matches[LastAcceptedIdx - 1];
112       Объявляет — const bool bAdjacentRange = (PrevMatchMeta.Range.GetLast() + 1) == NewMatchMeta.Range.GetFirst();
113       Объявляет — const bool bFileContigeous = PrevMatchMeta.FileLocOffset == NewMatchMeta.FileLocOffset;
114       Записывает в bForceSkip значение PrevMatchMeta.bSameFile && bAdjacentRange && bFileContigeous
118   Иначе
118     Если (!NewMatchMeta.bSameFile)
121       Объявляет — bool bCanAddMatch = true;
122       Цикл — for (int32 SearchIdx = LastAcceptedIdx; bCanAddMatch && SearchIdx < Matches.Num(); ++SearchIdx)
124         Если (Matches[SearchIdx].bSameFile)
126           Записывает в bCanAddMatch значение false
127           Выходит из ближайшего цикла или switch — break;
130       Если (bCanAddMatch)
132         Вызывает Matches.Add(NewMatchMeta)
133         Записывает в bAddedMatch значение true
137     Иначе
137       Если (NewMatchMeta.bSameFile)
140         Объявляет — const FChunkMatchMeta& LastMatch = Matches.Last();
141         Если (LastMatch.Range == NewMatchMeta.Range)
143           Если (NewMatchMeta.FileLocOffset < LastMatch.FileLocOffset)
145             Вызывает Move(Matches.Last(), NewMatchMeta)
146             Записывает в bAddedMatch значение true
147             Записывает в LastAcceptedIdx значение Matches.Num() - 1
150         Иначе
154           Записывает в bAddedMatch значение false
155           Цикл — for (int32 SearchIdx = LastAcceptedIdx; SearchIdx < Matches.Num(); ++SearchIdx)
157             Объявляет — FChunkMatchMeta& MetaElement = Matches[SearchIdx];
158             Объявляет — const bool bNewPreferred = !MetaElement.bSameFile || NewMatchMeta.FileLocOffset < MetaElement.FileLocOffset;
159             Если (bNewPreferred)
161               Вызывает Move(MetaElement, Invalidate)
162               Записывает в bAddedMatch значение true
165           Вызывает Matches.RemoveAll([&](const FChunkMatchMeta& MetaElement) { return !MetaElement.Match.ChunkGuid.IsValid(); })
166           Если (bAddedMatch)
168             Вызывает Matches.Add(NewMatchMeta)
169             Записывает в LastAcceptedIdx значение Matches.Num() - 1
170             Если (NewMatchMeta.bSameFile && LastAcceptedIdx > 0)
172               Объявляет — const FChunkMatchMeta& PrevMatchMeta = Matches[LastAcceptedIdx - 1];
173               Объявляет — const bool bAdjacentRange = (PrevMatchMeta.Range.GetLast() + 1) == NewMatchMeta.Range.GetFirst();
174               Объявляет — const bool bFileContigeous = PrevMatchMeta.FileLocOffset == NewMatchMeta.FileLocOffset;
175               Записывает в bForceSkip значение PrevMatchMeta.bSameFile && bAdjacentRange && bFileContigeous
181 Возвращает bAddedMatch
```

<a id="sym-1499163"></a>

## BuildPatchServices::FDeltaMatchProcessor::AddMatch::__anon15e973c90102

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 165 · function

```
BuildPatchServices::FDeltaMatchProcessor::AddMatch::__anon15e973c90102(const FChunkMatchMeta& MetaElement)
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — [&]
165 Возвращает !MetaElement.Match.ChunkGuid.IsValid()
```

<a id="sym-1499164"></a>

## BuildPatchServices::FDeltaScanner::FDeltaScanner

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 192 · prototype

```
BuildPatchServices::FDeltaScanner::FDeltaScanner(const uint32 WindowSize,const TArray<uint8> & Data,const FScannerFilesList & FilesList,const IDeltaChunkEnumeration * CloudEnumeration,FStatsCollector * StatsCollector)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499175)

<a id="sym-1499165"></a>

## BuildPatchServices::FDeltaScanner::~FDeltaScanner

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 193 · prototype

```
BuildPatchServices::FDeltaScanner::~FDeltaScanner()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499177)

<a id="sym-1499166"></a>

## BuildPatchServices::FDeltaScanner::IsComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 195 · prototype

```
bool BuildPatchServices::FDeltaScanner::IsComplete()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499178)

<a id="sym-1499167"></a>

## BuildPatchServices::FDeltaScanner::GetResultWhenComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 196 · prototype

```
TArray<FChunkMatch> BuildPatchServices::FDeltaScanner::GetResultWhenComplete()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499179)

<a id="sym-1499168"></a>

## BuildPatchServices::FDeltaScanner::GetTimeRunning

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 197 · prototype

```
double BuildPatchServices::FDeltaScanner::GetTimeRunning()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499180)

<a id="sym-1499169"></a>

## BuildPatchServices::FDeltaScanner::SupportsFork

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 198 · prototype

```
bool BuildPatchServices::FDeltaScanner::SupportsFork()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499181)

<a id="sym-1499170"></a>

## BuildPatchServices::FDeltaScanner::Fork

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 199 · prototype

```
FBlockRange BuildPatchServices::FDeltaScanner::Fork()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499182)

<a id="sym-1499171"></a>

## BuildPatchServices::FDeltaScanner::ConsumeData

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 201 · prototype

```
uint32 BuildPatchServices::FDeltaScanner::ConsumeData(FRollingHash & RollingHash,const uint8 * Data,uint32 DataLen)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499183)

<a id="sym-1499172"></a>

## BuildPatchServices::FDeltaScanner::FindChunkDataMatches

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 202 · prototype

```
void BuildPatchServices::FDeltaScanner::FindChunkDataMatches(const FRollingHash & RollingHash,const TSet<FDeltaChunkId> * & ChunkMatches,FShaId & ChunkSha)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499184)

<a id="sym-1499173"></a>

## BuildPatchServices::FDeltaScanner::ProcessMatch

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 203 · prototype

```
bool BuildPatchServices::FDeltaScanner::ProcessMatch(const FDeltaChunkId & ChunkMatch,const FBlockRange & ScanLocation,bool & bSameFile,uint64 & LocationOffset)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499185)

<a id="sym-1499174"></a>

## BuildPatchServices::FDeltaScanner::ScanData

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 204 · prototype

```
TArray<FChunkMatch> BuildPatchServices::FDeltaScanner::ScanData()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499186)

<a id="sym-1499175"></a>

## BuildPatchServices::FDeltaScanner::FDeltaScanner

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 233 · function

```
BuildPatchServices::FDeltaScanner::FDeltaScanner(const uint32 InWindowSize,const TArray<uint8> & InData,const FScannerFilesList & InFilesList,const IDeltaChunkEnumeration * InCloudEnumeration,FStatsCollector * InStatsCollector)
```

AST · строки 233–270

```
234 Инициализирует — : WindowSize(InWindowSize) , Data(InData) , FilesList(InFilesList) , CloudEnumeration(InCloudEnumeration) , ChunkInventory(InCloudEnumeration->GetChunkInventory()) , ChunkShaHashes(InCloudEnumeration->GetChunkShaHashes()) , IdenticalChunks(InCloudEnumeration->GetIdenticalChunks()) , ChunkBuildReference(InCloudEnumeration->GetChunkBuildReferences()) , StatsCollector(InStatsCollector) , FilesListNode(FilesList.GetHead()) , bIsComplete(false) , bShouldAbort(false) , BytesProcessed(0)
249 Записывает в StatCreatedScanners значение StatsCollector->CreateStat(TEXT("Scanner: Created Scanners"), EStatFormat::Value)
250 Записывает в StatRunningScanners значение StatsCollector->CreateStat(TEXT("Scanner: Running Scanners"), EStatFormat::Value)
251 Записывает в StatCompleteScanners значение StatsCollector->CreateStat(TEXT("Scanner: Complete Scanners"), EStatFormat::Value)
252 Записывает в StatCpuTime значение StatsCollector->CreateStat(TEXT("Scanner: CPU Time"), EStatFormat::Timer)
253 Записывает в StatRealTime значение StatsCollector->CreateStat(TEXT("Scanner: Real Time"), EStatFormat::Timer)
254 Записывает в StatHashCollisions значение StatsCollector->CreateStat(TEXT("Scanner: Hash Collisions"), EStatFormat::Value)
255 Записывает в StatTotalData значение StatsCollector->CreateStat(TEXT("Scanner: Total Data"), EStatFormat::DataSize)
256 Записывает в StatSkippedData значение StatsCollector->CreateStat(TEXT("Scanner: Skipped Data"), EStatFormat::DataSize)
257 Записывает в StatProcessingSpeed значение StatsCollector->CreateStat(TEXT("Scanner: Processing Speed"), EStatFormat::DataSpeed)
258 Вызывает FStatsCollector::Accumulate(StatCreatedScanners, 1)
261 Вызывает FDataScannerCounter::IncrementIncomplete()
262 Объявляет — TFunction<TArray<FChunkMatch>()> Task = [this]() { TArray<FChunkMatch> Result = ScanData(); FDataScannerCounter::DecrementIncomplete(); FStatsCollector::Accumulate(StatCompleteScanners, 1); return MoveTemp(Result); };
269 Записывает в FutureResult значение Async(EAsyncExecution::ThreadPool, MoveTemp(Task))
```

<a id="sym-1499176"></a>

## BuildPatchServices::FDeltaScanner::FDeltaScanner::__anon15e973c90202

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 263 · function

```
BuildPatchServices::FDeltaScanner::FDeltaScanner::__anon15e973c90202()
```

Лямбда AST · строки 263–268

```
262 Захват лямбды — [this]
264 Объявляет — TArray<FChunkMatch> Result = ScanData();
265 Вызывает FDataScannerCounter::DecrementIncomplete()
266 Вызывает FStatsCollector::Accumulate(StatCompleteScanners, 1)
267 Возвращает MoveTemp(Result)
```

<a id="sym-1499177"></a>

## BuildPatchServices::FDeltaScanner::~FDeltaScanner

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 272 · function

```
BuildPatchServices::FDeltaScanner::~FDeltaScanner()
```

AST · строки 272–277

```
275 Записывает в bShouldAbort значение true
276 Вызывает FutureResult.Wait()
```

<a id="sym-1499178"></a>

## BuildPatchServices::FDeltaScanner::IsComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 279 · function

```
bool BuildPatchServices::FDeltaScanner::IsComplete()
```

AST · строки 279–282

```
281 Возвращает bIsComplete
```

<a id="sym-1499179"></a>

## BuildPatchServices::FDeltaScanner::GetResultWhenComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 284 · function

```
TArray<FChunkMatch> BuildPatchServices::FDeltaScanner::GetResultWhenComplete()
```

Возвращает результат FutureResult.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает FutureResult.Get()
```

<a id="sym-1499180"></a>

## BuildPatchServices::FDeltaScanner::GetTimeRunning

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 289 · function

```
double BuildPatchServices::FDeltaScanner::GetTimeRunning()
```

Возвращает результат ScanTimer.GetSeconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает ScanTimer.GetSeconds()
```

<a id="sym-1499181"></a>

## BuildPatchServices::FDeltaScanner::SupportsFork

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 294 · function

```
bool BuildPatchServices::FDeltaScanner::SupportsFork()
```

AST · строки 294–299

```
296 Объявляет — const uint32 BytesComplete = BytesProcessed.GetValue();
297 Объявляет — const uint32 BytesLeft = Data.Num() - BytesComplete;
298 Возвращает !bIsComplete && BytesComplete > 0 && BytesLeft > (WindowSize * 3)
```

<a id="sym-1499182"></a>

## BuildPatchServices::FDeltaScanner::Fork

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 301 · function

```
FBlockRange BuildPatchServices::FDeltaScanner::Fork()
```

AST · строки 301–308

```
304 Записывает в bShouldAbort значение true
305 Вызывает FutureResult.Wait()
307 Возвращает FBlockRange::FromFirstAndLast(BytesProcessed.GetValue(), Data.Num() - 1)
```

<a id="sym-1499183"></a>

## BuildPatchServices::FDeltaScanner::ConsumeData

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 310 · function

```
uint32 BuildPatchServices::FDeltaScanner::ConsumeData(FRollingHash & RollingHash,const uint8 * DataPtr,uint32 DataLen)
```

AST · строки 310–320

```
312 Объявляет — uint32 NumDataNeeded = RollingHash.GetNumDataNeeded();
313 Если (NumDataNeeded > 0 && NumDataNeeded <= DataLen)
315   Вызывает RollingHash.ConsumeBytes(DataPtr, NumDataNeeded)
316   Вызывает checkSlow(RollingHash.GetNumDataNeeded() == 0)
317   Возвращает NumDataNeeded
319 Возвращает 0
```

<a id="sym-1499184"></a>

## BuildPatchServices::FDeltaScanner::FindChunkDataMatches

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 322 · function

```
void BuildPatchServices::FDeltaScanner::FindChunkDataMatches(const FRollingHash & RollingHash,const TSet<FDeltaChunkId> * & ChunkMatches,FShaId & ChunkShaId)
```

AST · строки 322–342

```
324 Записывает в ChunkMatches значение nullptr
325 Объявляет — const bool bMightHaveMatch = ChunkInventory.Contains(RollingHash.GetWindowHash());
326 Если (bMightHaveMatch)
328   Объявляет — FSHAHash ChunkSha;
329   Вызывает RollingHash.GetWindowData().GetShaHash(ChunkSha)
330   Записывает в ChunkShaId значение CloudEnumeration->GetShaId(ChunkSha)
331   Если (ChunkShaId.IsValidId())
334     Записывает в ChunkMatches значение &IdenticalChunks[ChunkShaId]
335     Завершает вызов без значения
337   Иначе
339     Вызывает FStatsCollector::Accumulate(StatHashCollisions, 1)
```

<a id="sym-1499185"></a>

## BuildPatchServices::FDeltaScanner::ProcessMatch

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 344 · function

```
bool BuildPatchServices::FDeltaScanner::ProcessMatch(const FDeltaChunkId & ChunkMatch,const FBlockRange & ScanLocation,bool & bSameFile,uint64 & LocationOffset)
```

AST · строки 344–390

```
350 Если (PaddingChunk::IsPadding(ChunkMatch))
352   Записывает в bSameFile значение true
353   Записывает в LocationOffset значение 0
354   Возвращает true
359 Цикл с условием — while (!FilesListNode->GetValue().FileScannerRange.Overlaps(ScanLocation))
361   Записывает в FilesListNode значение FilesListNode->GetNextNode()
364 Объявляет — const FChunkBuildReference& MatchBuildReference = ChunkBuildReference[ChunkMatch];
365 Объявляет — const FScannerFileElement& ScanFileInfo = FilesListNode->GetValue();
367 Вызывает check(ScanLocation.GetFirst() >= ScanFileInfo.FileScannerRange.GetFirst())
368 Объявляет — const uint64 ScanFileLocation = ScanFileInfo.ScannerFileLocation + (ScanLocation.GetFirst() - ScanFileInfo.FileScannerRange.GetFirst());
369 Записывает в bSameFile значение false
374 Если (MatchBuildReference.FileReferences[0].Tagset.Num() == 0 || MatchBuildReference.FileReferences[0].Tagset.Includes(ScanFileInfo.ScanTagSet))
376   Записывает в bSameFile значение MatchBuildReference.FileReferences[0].Filename == ScanFileInfo.ScanFilename
377   Если (bSameFile)
379     Записывает в LocationOffset значение FMath::Max<uint64>(MatchBuildReference.FileReferences[0].Location, ScanFileLocation) - FMath::Min<uint64>(MatchBuildReference.FileReferences[0].Location, ScanFileLocation)
381   Иначе
384     Записывает в LocationOffset значение TNumericLimits<uint64>::Max()
386   Возвращает true
389 Возвращает false
```

<a id="sym-1499186"></a>

## BuildPatchServices::FDeltaScanner::ScanData

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 392 · function

```
TArray<FChunkMatch> BuildPatchServices::FDeltaScanner::ScanData()
```

AST · строки 392–619

```
394 Объявляет — static volatile FStatsCollector::FAtomicValue TempTimerValue;
397 Вызывает FDataScannerCounter::IncrementRunning()
400 Объявляет — const FShaId ZeroChunkSha = CloudEnumeration->GetShaId(DeltaScannerHelpers::GetZeroChunkSha(WindowSize));
401 Объявляет — const TSet<FDeltaChunkId>* ChunkMatches = nullptr;
402 Объявляет — FShaId ChunkSha;
403 Объявляет — bool bSameFile = false;
404 Объявляет — bool bForceSkip = false;
405 Объявляет — uint64 FileLocOffset = TNumericLimits<uint64>::Max();
406 Объявляет — uint64 CpuTimer = 0;
409 Объявляет — const int32 MatchHistorySize = 100;
410 Объявляет — TArray<const TSet<FDeltaChunkId>*> MatchHistory;
411 Вызывает MatchHistory.Reserve(MatchHistorySize)
412 Вызывает MatchHistory.AddDefaulted(MatchHistorySize)
413 Объявляет — int32 MatchHistoryNextIdx = 0;
414 Объявляет — uint32 MatchHistoryNextOffset = 0;
416 Вызывает ScanTimer.Start()
418 Объявляет — FDeltaMatchProcessor MatchProcessor;
419 Объявляет — FRollingHash RollingHash(WindowSize);
420 Объявляет — uint32 NextByte = ConsumeData(RollingHash, &Data[0], Data.Num());
421 Объявляет — bool bScanningData = true;
423 Вызывает FStatsCollector::AccumulateTimeBegin(CpuTimer)
424 Объявляет — FStatsParallelScopeTimer ParallelScopeTimer(&TempTimerValue, StatRealTime, StatRunningScanners);
425 Цикл с условием — while (bScanningData && !bShouldAbort)
427   Объявляет — uint32 FastForwardCount = 0;
428   Объявляет — const uint32 DataStart = NextByte - WindowSize;
429   Объявляет — const FBlockRange CurrentRange(FBlockRange::FromFirstAndSize(DataStart, WindowSize));
431   Вызывает FindChunkDataMatches(RollingHash, ChunkMatches, ChunkSha)
432   Объявляет — const bool bFoundChunkMatch = ChunkMatches != nullptr;
433   Записывает в bSameFile значение false
434   Если (bFoundChunkMatch)
437     Объявляет — bool bAccepted = false;
441     Перебор — for (const FDeltaChunkId& ChunkMatch : *ChunkMatches)
443       Если (ProcessMatch(ChunkMatch, CurrentRange, bSameFile, FileLocOffset))
445         Записывает в bAccepted значение MatchProcessor.AddMatch(FChunkMatchMeta(FChunkMatch(DataStart, ChunkMatch, WindowSize), CurrentRange, bSameFile, FileLocOffset), bForceSkip) || bAccepted
447       Если (bForceSkip)
449         Выходит из ближайшего цикла или switch — break;
454   Если (bForceSkip)
456     Записывает в bForceSkip значение false
457     Вызывает RollingHash.Clear()
458     Записывает в MatchHistoryNextIdx значение 0
459     Объявляет — const bool bHasEnoughData = (NextByte + WindowSize - 1) < static_cast<uint32>(Data.Num());
460     Если (bHasEnoughData)
462       Объявляет — const uint32 Consumed = ConsumeData(RollingHash, &Data[NextByte], Data.Num() - NextByte);
463       Вызывает FStatsCollector::Accumulate(StatSkippedData, Consumed)
464       Обновляет NextByte операцией += с Consumed
466     Иначе
468       Записывает в bScanningData значение false
472   Иначе
474     Объявляет — const bool bHasMoreData = NextByte < static_cast<uint32>(Data.Num());
475     Если (bHasMoreData)
478       Объявляет — bool bDidFastForward = false;
479       Если (bFoundChunkMatch)
481         Если (MatchHistoryNextIdx == 0)
483           Записывает в MatchHistory[0] значение ChunkMatches
484           Записывает в MatchHistoryNextIdx значение 1
485           Записывает в MatchHistoryNextOffset значение DataStart + 1
487         Иначе
490           Если (MatchHistoryNextOffset != DataStart || MatchHistoryNextIdx >= MatchHistorySize)
492             Записывает в MatchHistory[0] значение ChunkMatches
493             Записывает в MatchHistoryNextIdx значение 1
494             Записывает в MatchHistoryNextOffset значение DataStart + 1
496           Иначе
499             Если (MatchHistory[0] != nullptr && MatchHistory[0] == ChunkMatches)
503               Объявляет — const uint32 RepeatRunLength = MatchHistoryNextIdx;
504               Объявляет — const uint8* RepeatStartByte = &Data[NextByte - RepeatRunLength];
505               Объявляет — const uint8* RepeatEndByte = &Data[NextByte];
506               Объявляет — const uint8* DataLast = &Data.Last();
507               Объявляет — uint32 ForceSkipCount = 0;
508               Записывает в bDidFastForward значение *RepeatStartByte == *RepeatEndByte
511               Цикл с условием — while (!bShouldAbort && RepeatEndByte <= DataLast && *(RepeatStartByte++) == *(RepeatEndByte++))
513                 Объявляет — const int32 RepeatMatchIdx = ++MatchHistoryNextIdx % RepeatRunLength;
514                 Объявляет — const uint32 RepeatMatchOffset = ++MatchHistoryNextOffset;
515                 Объявляет — const TSet<FDeltaChunkId>* RepeatChunkMatches = MatchHistory[RepeatMatchIdx];
516                 Если (ForceSkipCount == 0)
518                   Если (RepeatChunkMatches != nullptr)
520                     Объявляет — const FBlockRange RepeatBlockRange = FBlockRange::FromFirstAndSize(RepeatMatchOffset, WindowSize);
522                     Объявляет — FDeltaChunkId BestMatch;
523                     Объявляет — bool bBestIsSameFile = false;
524                     Объявляет — uint64 BestFileLocOffset = TNumericLimits<uint64>::Max();
525                     Перебор — for (const FDeltaChunkId& RepeatChunkMatch : *RepeatChunkMatches)
527                       Если (ProcessMatch(RepeatChunkMatch, RepeatBlockRange, bSameFile, FileLocOffset))
529                         Объявляет — const bool bAcceptableFirstMatch = !BestMatch.IsValid();
530                         Объявляет — const bool bSameFileImprovement = !bBestIsSameFile && bSameFile;
531                         Объявляет — const bool bFileOffsetImprovement = FileLocOffset < BestFileLocOffset;
532                         Если (bAcceptableFirstMatch || bSameFileImprovement || bFileOffsetImprovement)
534                           Записывает в BestMatch значение RepeatChunkMatch
535                           Записывает в bBestIsSameFile значение bSameFile
536                           Записывает в BestFileLocOffset значение FileLocOffset
541                     Объявляет — bool bAccepted = false;
542                     Если (BestMatch.IsValid())
544                       Записывает в bAccepted значение MatchProcessor.AddMatch(FChunkMatchMeta(FChunkMatch(RepeatMatchOffset, BestMatch, WindowSize), RepeatBlockRange, bBestIsSameFile, BestFileLocOffset), bForceSkip)
546                       Если (bForceSkip)
548                         Записывает в ForceSkipCount значение WindowSize
549                         Записывает в bForceSkip значение false
554                 Иначе
556                   Операция — --ForceSkipCount
558                 Вызывает RollingHash.RollForward(Data[NextByte++])
559                 Операция — ++FastForwardCount
560                 Вызывает BytesProcessed.Set(DataStart + FastForwardCount)
562               Цикл с условием — while (ForceSkipCount > 0 && NextByte < static_cast<uint32>(Data.Num()))
564                 Операция — --ForceSkipCount
565                 Вызывает RollingHash.RollForward(Data[NextByte++])
566                 Операция — ++FastForwardCount
567                 Вызывает BytesProcessed.Set(DataStart + FastForwardCount)
570               Записывает в MatchHistoryNextIdx значение 0
572             Иначе
574               Записывает в MatchHistory[MatchHistoryNextIdx++] значение ChunkMatches
575               Операция — ++MatchHistoryNextOffset
580       Иначе
580         Если (MatchHistoryNextIdx > 0 && MatchHistoryNextIdx < MatchHistorySize && MatchHistory[0] != nullptr)
582           Записывает в MatchHistory[MatchHistoryNextIdx++] значение nullptr
583           Операция — ++MatchHistoryNextOffset
585         Иначе
587           Записывает в MatchHistoryNextIdx значение 0
591       Если (!bDidFastForward)
593         Вызывает RollingHash.RollForward(Data[NextByte++])
596     Иначе
598       Записывает в bScanningData значение false
601   Вызывает BytesProcessed.Set(DataStart + FastForwardCount)
603 Вызывает FStatsCollector::AccumulateTimeEnd(StatCpuTime, CpuTimer)
604 Вызывает FStatsCollector::Accumulate(StatTotalData, Data.Num())
605 Вызывает FStatsCollector::Set(StatProcessingSpeed, *StatTotalData / FStatsCollector::CyclesToSeconds(ParallelScopeTimer.GetCurrentTime()))
609 Объявляет — TArray<FChunkMatch> DataScanResult;
610 Вызывает Algo::Transform(MatchProcessor.Matches, DataScanResult, &FChunkMatchMeta::Match)
612 Вызывает ScanTimer.Stop()
615 Вызывает FDataScannerCounter::DecrementRunning()
617 Записывает в bIsComplete значение true
618 Возвращает DataScanResult
```

<a id="sym-1499187"></a>

## BuildPatchServices::FDeltaScannerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/DeltaScanner.cpp, строка 621 · function

```
IDataScanner * BuildPatchServices::FDeltaScannerFactory::Create(const uint32 WindowSize,const TArray<uint8> & Data,const FScannerFilesList & FilesList,const IDeltaChunkEnumeration * CloudEnumeration,FStatsCollector * StatsCollector)
```

AST · строки 621–627

```
623 Вызывает check(Data.Num() >= (int32)WindowSize)
624 Вызывает check(CloudEnumeration != nullptr)
625 Вызывает check(StatsCollector != nullptr)
626 Возвращает new FDeltaScanner(WindowSize, Data, FilesList, CloudEnumeration, StatsCollector)
```

<a id="sym-1499188"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBuildStreamer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1499189"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY(LogBuildStreamer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1499190"></a>

## BuildPatchServices::IsUnixExecutable

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 34 · function

```
bool BuildPatchServices::IsUnixExecutable(const TCHAR * Filename)
```

AST · строки 34–44

```
36 Ветка препроцессора — #if PLATFORM_MAC || PLATFORM_LINUX
37   Объявляет — struct stat FileInfo;
38   Если (stat(TCHAR_TO_UTF8(Filename), &FileInfo) == 0)
40     Возвращает (FileInfo.st_mode & S_IXUSR) != 0
43 Возвращает false
```

<a id="sym-1499191"></a>

## BuildPatchServices::GetSymlinkTarget

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 46 · function

```
FString BuildPatchServices::GetSymlinkTarget(const TCHAR * Filename)
```

AST · строки 46–56

```
48 Ветка препроцессора — #if PLATFORM_MAC || PLATFORM_LINUX
49   Объявляет — ANSICHAR SymlinkTarget[PLATFORM_MAX_FILEPATH_LENGTH_DEPRECATED] = { 0 };
50   Если (readlink(TCHAR_TO_UTF8(Filename), SymlinkTarget, PLATFORM_MAX_FILEPATH_LENGTH_DEPRECATED) != -1)
52     Возвращает UTF8_TO_TCHAR(SymlinkTarget)
55 Возвращает TEXT("")
```

<a id="sym-1499192"></a>

## BuildPatchServices::FSHA256::FSHA256

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 62 · function

```
BuildPatchServices::FSHA256::FSHA256()
```

Передаёт управление SHA256_Init с аргументами &ShaContext. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает SHA256_Init(&ShaContext)
```

<a id="sym-1499193"></a>

## BuildPatchServices::FSHA256::Update

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 67 · function

```
void BuildPatchServices::FSHA256::Update(const uint8 * Data,uint64 ByteSize)
```

Передаёт управление SHA256_Update с аргументами &ShaContext, Data, ByteSize. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает SHA256_Update(&ShaContext, Data, ByteSize)
```

<a id="sym-1499194"></a>

## BuildPatchServices::FSHA256::Final

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 72 · function

```
void BuildPatchServices::FSHA256::Final()
```

AST · строки 72–75

```
74 Вызывает SHA256_Final(Digest.GetData(), &ShaContext)
```

<a id="sym-1499195"></a>

## BuildPatchServices::FSHA256::GetHash

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 77 · function

```
void BuildPatchServices::FSHA256::GetHash(uint8 * OutHash)
```

AST · строки 77–80

```
79 Вызывает FMemory::Memcpy(OutHash, Digest.GetData(), DigestSize)
```

<a id="sym-1499196"></a>

## BuildPatchServices::FSHA256::SHA256_Init

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 86 · function

```
void BuildPatchServices::FSHA256::SHA256_Init(SHA256_CTX *)
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1499197"></a>

## BuildPatchServices::FSHA256::SHA256_Update

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 87 · function

```
void BuildPatchServices::FSHA256::SHA256_Update(SHA256_CTX *,const uint8 *,uint64)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1499198"></a>

## BuildPatchServices::FSHA256::SHA256_Final

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 88 · function

```
void BuildPatchServices::FSHA256::SHA256_Final(const uint8 *,SHA256_CTX *)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1499199"></a>

## BuildPatchServices::FMIMETypeLookup::FMIMETypeLookup

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 100 · function

```
BuildPatchServices::FMIMETypeLookup::FMIMETypeLookup()
```

AST · строки 100–139

```
102 Объявляет — int32 i = 0;
103 Объявляет — const char* NoWild = "nnnnnnnnnnnn";
105 Объявляет — const TCHAR* GifName = TEXT("image/gif");
106 Объявляет — const uint8* GifSig1 = (const uint8*)"\x47\x49\x46\x38\x37\x61";
107 Объявляет — const uint8* GifSig2 = (const uint8*)"\x47\x49\x46\x38\x39\x61";
108 Записывает в Names[i] значение GifName
108 Записывает в Signatures[i] значение GifSig1
108 Записывает в Wildcards[i] значение NoWild
108 Записывает в SignatureSizes[i] значение 6
108 Записывает в SignatureOffsets[i++] значение 0
109 Записывает в Names[i] значение GifName
109 Записывает в Signatures[i] значение GifSig2
109 Записывает в Wildcards[i] значение NoWild
109 Записывает в SignatureSizes[i] значение 6
109 Записывает в SignatureOffsets[i++] значение 0
111 Объявляет — const TCHAR* PngName = TEXT("image/png");
112 Объявляет — const uint8* PngSig = (const uint8*)"\x89\x50\x4E\x47\x0D\x0A\x1A\x0A";
113 Записывает в Names[i] значение PngName
113 Записывает в Signatures[i] значение PngSig
113 Записывает в Wildcards[i] значение NoWild
113 Записывает в SignatureSizes[i] значение 8
113 Записывает в SignatureOffsets[i++] значение 0
115 Объявляет — const TCHAR* TifName = TEXT("image/tiff");
116 Объявляет — const uint8* TifSig1 = (const uint8*)"\x49\x49\x2A\x00";
117 Объявляет — const uint8* TifSig2 = (const uint8*)"\x4D\x4D\x00\x2A";
118 Записывает в Names[i] значение TifName
118 Записывает в Signatures[i] значение TifSig1
118 Записывает в Wildcards[i] значение NoWild
118 Записывает в SignatureSizes[i] значение 4
118 Записывает в SignatureOffsets[i++] значение 0
119 Записывает в Names[i] значение TifName
119 Записывает в Signatures[i] значение TifSig2
119 Записывает в Wildcards[i] значение NoWild
119 Записывает в SignatureSizes[i] значение 4
119 Записывает в SignatureOffsets[i++] значение 0
121 Объявляет — const TCHAR* BmpName = TEXT("image/bmp");
122 Объявляет — const uint8* BmpSig = (const uint8*)"\x42\x4D";
123 Записывает в Names[i] значение BmpName
123 Записывает в Signatures[i] значение BmpSig
123 Записывает в Wildcards[i] значение NoWild
123 Записывает в SignatureSizes[i] значение 2
123 Записывает в SignatureOffsets[i++] значение 0
125 Объявляет — const TCHAR* JpgName = TEXT("image/jpeg");
126 Объявляет — const uint8* JpgSig1 = (const uint8*)"\xFF\xD8\xFF\xDB";
127 Объявляет — const uint8* JpgSig2 = (const uint8*)"\xFF\xD8\xFF\xE0\x00\x10\x4A\x46\x49\x46\x00\x01";
128 Объявляет — const uint8* JpgSig3 = (const uint8*)"\xFF\xD8\xFF\xEE";
129 Объявляет — const uint8* JpgSig4 = (const uint8*)"\xFF\xD8\xFF\xE1??\x45\x78\x69\x66\x00\x00";
130 Объявляет — const char* JpgWild4 = "nnnnyynnnnnn";
131 Записывает в Names[i] значение JpgName
131 Записывает в Signatures[i] значение JpgSig1
131 Записывает в Wildcards[i] значение NoWild
131 Записывает в SignatureSizes[i] значение 4
131 Записывает в SignatureOffsets[i++] значение 0
132 Записывает в Names[i] значение JpgName
132 Записывает в Signatures[i] значение JpgSig2
132 Записывает в Wildcards[i] значение NoWild
132 Записывает в SignatureSizes[i] значение 12
132 Записывает в SignatureOffsets[i++] значение 0
133 Записывает в Names[i] значение JpgName
133 Записывает в Signatures[i] значение JpgSig3
133 Записывает в Wildcards[i] значение NoWild
133 Записывает в SignatureSizes[i] значение 4
133 Записывает в SignatureOffsets[i++] значение 0
134 Записывает в Names[i] значение JpgName
134 Записывает в Signatures[i] значение JpgSig4
134 Записывает в Wildcards[i] значение JpgWild4
134 Записывает в SignatureSizes[i] значение 12
134 Записывает в SignatureOffsets[i++] значение 0
136 Объявляет — const TCHAR* ExeName = TEXT("application/vnd.microsoft.portable-executable");
137 Объявляет — const uint8* ExeSig = (const uint8*)"\x4D\x5A";
138 Записывает в Names[i] значение ExeName
138 Записывает в Signatures[i] значение ExeSig
138 Записывает в Wildcards[i] значение NoWild
138 Записывает в SignatureSizes[i] значение 2
138 Записывает в SignatureOffsets[i++] значение 0
```

<a id="sym-1499200"></a>

## BuildPatchServices::FMIMEType::FMIMEType

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 151 · function

```
BuildPatchServices::FMIMEType::FMIMEType()
```

AST · строки 151–154

```
152 Инициализирует — : bCalculated(false)
153 Пустое тело функции.
```

<a id="sym-1499201"></a>

## BuildPatchServices::FMIMEType::Update

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 156 · function

```
void BuildPatchServices::FMIMEType::Update(const uint8 * Data,uint64 ByteSize)
```

AST · строки 156–186

```
158 Если (!bCalculated)
160   Записывает в bCalculated значение true
161   Цикл — for (int32 MIMEIdx = 0; MIMEIdx < FMIMETypeLookup::NumTypes; ++MIMEIdx)
163     Объявляет — const int32 SigSize = MIMETypeLookup.SignatureSizes[MIMEIdx];
164     Объявляет — const int32 SigOffset = MIMETypeLookup.SignatureOffsets[MIMEIdx];
165     Объявляет — const int32 SizeNeeded = SigOffset + SigSize;
166     Вызывает check(SigSize >= 0)
167     Если (SizeNeeded <= ByteSize)
169       Объявляет — bool bMatched = true;
170       Цикл — for (int32 ByteIdx = 0; ByteIdx < SigSize; ByteIdx++)
172         Если (MIMETypeLookup.Wildcards[MIMEIdx][ByteIdx] == 'n' && MIMETypeLookup.Signatures[MIMEIdx][ByteIdx] != Data[SigOffset + ByteIdx])
174           Записывает в bMatched значение false
175           Выходит из ближайшего цикла или switch — break;
178       Если (bMatched)
180         Записывает в MIMEType значение MIMETypeLookup.Names[MIMEIdx]
181         Завершает вызов без значения
```

<a id="sym-1499202"></a>

## BuildPatchServices::FMIMEType::GetMIMEType

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 188 · function

```
const FString & BuildPatchServices::FMIMEType::GetMIMEType()
```

Границы Ctags · строки 188–191

```
190 Возвращает MIMEType
```

<a id="sym-1499203"></a>

## BuildPatchServices::FAsyncFileHahser::FAsyncFileHahser

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 203 · function

```
BuildPatchServices::FAsyncFileHahser::FAsyncFileHahser(const FDirectoryBuildStreamerConfig & InConfig)
```

AST · строки 203–207

```
204 Инициализирует — : Config(InConfig)
206 Вызывает DataCopy.SetNumUninitialized(BuildPatchServices::FileBufferSize)
```

<a id="sym-1499204"></a>

## BuildPatchServices::FAsyncFileHahser::AsyncUpdate

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 209 · function

```
void BuildPatchServices::FAsyncFileHahser::AsyncUpdate(const uint8 * Data,uint64 ByteSize)
```

AST · строки 209–227

```
211 Вызывает check(ByteSize <= BuildPatchServices::FileBufferSize)
212 Вызывает Wait()
213 Вызывает FMemory::Memcpy(DataCopy.GetData(), Data, ByteSize)
214 Записывает в HashFutures[0] значение Async(EAsyncExecution::ThreadPool, [this, ByteSize]() { FileSHA1Hasher.Update(DataCopy.GetData(), ByteSize); })
215 Если (Config.bDetectMimeType)
217   Записывает в HashFutures[1] значение Async(EAsyncExecution::ThreadPool, [this, ByteSize]() { MIMETypeCalc.Update(DataCopy.GetData(), ByteSize); })
219 Если (Config.bCalculateMD5)
221   Записывает в HashFutures[2] значение Async(EAsyncExecution::ThreadPool, [this, ByteSize]() { FileMD5Hasher.Update(DataCopy.GetData(), ByteSize); })
223 Если (Config.bCalculateSHA256)
225   Записывает в HashFutures[3] значение Async(EAsyncExecution::ThreadPool, [this, ByteSize]() { FileSHA256Hasher.Update(DataCopy.GetData(), ByteSize); })
```

<a id="sym-1499205"></a>

## BuildPatchServices::FAsyncFileHahser::AsyncUpdate::__anon569d1ebd0402

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 214 · function

```
BuildPatchServices::FAsyncFileHahser::AsyncUpdate::__anon569d1ebd0402()
```

Лямбда AST · строки 214–214

```
214 Захват лямбды — [this, ByteSize]
214 Вызывает FileSHA1Hasher.Update(DataCopy.GetData(), ByteSize)
```

<a id="sym-1499206"></a>

## BuildPatchServices::FAsyncFileHahser::AsyncUpdate::__anon569d1ebd0502

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 217 · function

```
BuildPatchServices::FAsyncFileHahser::AsyncUpdate::__anon569d1ebd0502()
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — [this, ByteSize]
217 Вызывает MIMETypeCalc.Update(DataCopy.GetData(), ByteSize)
```

<a id="sym-1499207"></a>

## BuildPatchServices::FAsyncFileHahser::AsyncUpdate::__anon569d1ebd0602

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 221 · function

```
BuildPatchServices::FAsyncFileHahser::AsyncUpdate::__anon569d1ebd0602()
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — [this, ByteSize]
221 Вызывает FileMD5Hasher.Update(DataCopy.GetData(), ByteSize)
```

<a id="sym-1499208"></a>

## BuildPatchServices::FAsyncFileHahser::AsyncUpdate::__anon569d1ebd0702

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 225 · function

```
BuildPatchServices::FAsyncFileHahser::AsyncUpdate::__anon569d1ebd0702()
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — [this, ByteSize]
225 Вызывает FileSHA256Hasher.Update(DataCopy.GetData(), ByteSize)
```

<a id="sym-1499209"></a>

## BuildPatchServices::FAsyncFileHahser::Final

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 229 · function

```
void BuildPatchServices::FAsyncFileHahser::Final()
```

AST · строки 229–238

```
231 Вызывает Wait()
232 Вызывает FileSHA1Hasher.Final()
233 Если (Config.bCalculateSHA256)
235   Вызывает FileSHA256Hasher.Final()
```

<a id="sym-1499210"></a>

## BuildPatchServices::FAsyncFileHahser::GetHash

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 240 · function

```
void BuildPatchServices::FAsyncFileHahser::GetHash(FMD5Hash & MD5Hash)
```

AST · строки 240–250

```
242 Если (Config.bCalculateMD5)
244   Вызывает MD5Hash.Set(FileMD5Hasher)
246 Иначе
248   Вызывает FMemory::Memzero(MD5Hash)
```

<a id="sym-1499211"></a>

## BuildPatchServices::FAsyncFileHahser::GetHash

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 252 · function

```
void BuildPatchServices::FAsyncFileHahser::GetHash(FSHAHash & SHA1Hash)
```

Передаёт управление FileSHA1Hasher.GetHash с аргументами SHA1Hash.Hash. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает FileSHA1Hasher.GetHash(SHA1Hash.Hash)
```

<a id="sym-1499212"></a>

## BuildPatchServices::FAsyncFileHahser::GetHash

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 257 · function

```
void BuildPatchServices::FAsyncFileHahser::GetHash(FSHA256Signature & SHA256Hash)
```

AST · строки 257–267

```
259 Если (Config.bCalculateSHA256)
261   Вызывает FileSHA256Hasher.GetHash(SHA256Hash.Signature)
263 Иначе
265   Вызывает FMemory::Memzero(SHA256Hash)
```

<a id="sym-1499213"></a>

## BuildPatchServices::FAsyncFileHahser::GetMime

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 269 · function

```
void BuildPatchServices::FAsyncFileHahser::GetMime(FString & MIMEType)
```

AST · строки 269–279

```
271 Если (Config.bDetectMimeType)
273   Записывает в MIMEType значение MIMETypeCalc.GetMIMEType()
275 Иначе
277   Вызывает MIMEType.Empty()
```

<a id="sym-1499214"></a>

## BuildPatchServices::FAsyncFileHahser::Wait

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 282 · function

```
void BuildPatchServices::FAsyncFileHahser::Wait()
```

AST · строки 282–288

```
284 Перебор — for (TFuture<void>& HashFuture : HashFutures)
286   Вызывает HashFuture.Wait()
```

<a id="sym-1499215"></a>

## BuildPatchServices::FDataStream::FDataStream

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 303 · prototype

```
BuildPatchServices::FDataStream::FDataStream()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499233)

<a id="sym-1499216"></a>

## BuildPatchServices::FDataStream::~FDataStream

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 304 · prototype

```
BuildPatchServices::FDataStream::~FDataStream()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499234)

<a id="sym-1499217"></a>

## BuildPatchServices::FDataStream::Clear

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 305 · prototype

```
void BuildPatchServices::FDataStream::Clear()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499235)

<a id="sym-1499218"></a>

## BuildPatchServices::FDataStream::FreeSpace

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 306 · prototype

```
uint32 BuildPatchServices::FDataStream::FreeSpace() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499236)

<a id="sym-1499219"></a>

## BuildPatchServices::FDataStream::UsedSpace

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 307 · prototype

```
uint32 BuildPatchServices::FDataStream::UsedSpace() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499237)

<a id="sym-1499220"></a>

## BuildPatchServices::FDataStream::TotalDataPushed

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 308 · prototype

```
uint64 BuildPatchServices::FDataStream::TotalDataPushed() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499238)

<a id="sym-1499221"></a>

## BuildPatchServices::FDataStream::EnqueueData

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 309 · prototype

```
void BuildPatchServices::FDataStream::EnqueueData(const uint8 * Buffer,const uint32 & Len)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499239)

<a id="sym-1499222"></a>

## BuildPatchServices::FDataStream::DequeueData

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 310 · prototype

```
uint32 BuildPatchServices::FDataStream::DequeueData(uint8 * Buffer,const uint32 & ReqSize,bool WaitForData)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499240)

<a id="sym-1499223"></a>

## BuildPatchServices::FDataStream::IsEndOfStream

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 311 · prototype

```
bool BuildPatchServices::FDataStream::IsEndOfStream() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499241)

<a id="sym-1499224"></a>

## BuildPatchServices::FDataStream::SetEndOfStream

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 312 · prototype

```
void BuildPatchServices::FDataStream::SetEndOfStream()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499242)

<a id="sym-1499225"></a>

## BuildPatchServices::FDirectoryBuildStreamer::FDirectoryBuildStreamer

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 325 · prototype

```
BuildPatchServices::FDirectoryBuildStreamer::FDirectoryBuildStreamer(FDirectoryBuildStreamerConfig Config,FDirectoryBuildStreamerDependencies Dependencies)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499243)

<a id="sym-1499226"></a>

## BuildPatchServices::FDirectoryBuildStreamer::~FDirectoryBuildStreamer

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 326 · prototype

```
BuildPatchServices::FDirectoryBuildStreamer::~FDirectoryBuildStreamer()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499245)

<a id="sym-1499227"></a>

## BuildPatchServices::FDirectoryBuildStreamer::DequeueData

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 329 · prototype

```
uint32 BuildPatchServices::FDirectoryBuildStreamer::DequeueData(uint8 * Buffer,uint32 ReqSize,bool WaitForData=true)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499246)

Комментарий исходника

```
IBuildStreamer interface begin.
```

<a id="sym-1499228"></a>

## BuildPatchServices::FDirectoryBuildStreamer::IsEndOfData

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 330 · prototype

```
bool BuildPatchServices::FDirectoryBuildStreamer::IsEndOfData() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499247)

<a id="sym-1499229"></a>

## BuildPatchServices::FDirectoryBuildStreamer::GetBuildSize

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 334 · prototype

```
uint64 BuildPatchServices::FDirectoryBuildStreamer::GetBuildSize() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499248)

Комментарий исходника

```
IDirectoryBuildStreamer interface begin.
```

<a id="sym-1499230"></a>

## BuildPatchServices::FDirectoryBuildStreamer::GetAllFiles

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 335 · prototype

```
TArray<FFileSpan> BuildPatchServices::FDirectoryBuildStreamer::GetAllFiles() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499249)

<a id="sym-1499231"></a>

## BuildPatchServices::FDirectoryBuildStreamer::HasAborted

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 336 · prototype

```
bool BuildPatchServices::FDirectoryBuildStreamer::HasAborted() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499250)

<a id="sym-1499232"></a>

## BuildPatchServices::FDirectoryBuildStreamer::ReadData

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 340 · prototype

```
void BuildPatchServices::FDirectoryBuildStreamer::ReadData()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499251)

<a id="sym-1499233"></a>

## BuildPatchServices::FDataStream::FDataStream

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 352 · function

```
BuildPatchServices::FDataStream::FDataStream()
```

AST · строки 352–356

```
353 Инициализирует — : BuildDataStream(BuildPatchServices::StreamBufferSize) , EndOfStream(false)
355 Пустое тело функции.
```

<a id="sym-1499234"></a>

## BuildPatchServices::FDataStream::~FDataStream

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 358 · function

```
BuildPatchServices::FDataStream::~FDataStream()
```

AST · строки 358–360

```
359 Пустое тело функции.
```

<a id="sym-1499235"></a>

## BuildPatchServices::FDataStream::Clear

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 362 · function

```
void BuildPatchServices::FDataStream::Clear()
```

AST · строки 362–367

```
364 Вызывает BuildDataStreamCS.Lock()
365 Вызывает BuildDataStream.Empty()
366 Вызывает BuildDataStreamCS.Unlock()
```

<a id="sym-1499236"></a>

## BuildPatchServices::FDataStream::FreeSpace

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 369 · function

```
uint32 BuildPatchServices::FDataStream::FreeSpace() const
```

AST · строки 369–376

```
371 Объявляет — uint32 rtn;
372 Вызывает BuildDataStreamCS.Lock()
373 Записывает в rtn значение BuildDataStream.RingDataSize() - BuildDataStream.RingDataUsage()
374 Вызывает BuildDataStreamCS.Unlock()
375 Возвращает rtn
```

<a id="sym-1499237"></a>

## BuildPatchServices::FDataStream::UsedSpace

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 378 · function

```
uint32 BuildPatchServices::FDataStream::UsedSpace() const
```

AST · строки 378–385

```
380 Объявляет — uint32 rtn;
381 Вызывает BuildDataStreamCS.Lock()
382 Записывает в rtn значение BuildDataStream.RingDataUsage()
383 Вызывает BuildDataStreamCS.Unlock()
384 Возвращает rtn
```

<a id="sym-1499238"></a>

## BuildPatchServices::FDataStream::TotalDataPushed

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 387 · function

```
uint64 BuildPatchServices::FDataStream::TotalDataPushed() const
```

AST · строки 387–394

```
389 Объявляет — uint64 rtn;
390 Вызывает BuildDataStreamCS.Lock()
391 Записывает в rtn значение BuildDataStream.TotalDataPushed()
392 Вызывает BuildDataStreamCS.Unlock()
393 Возвращает rtn
```

<a id="sym-1499239"></a>

## BuildPatchServices::FDataStream::EnqueueData

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 396 · function

```
void BuildPatchServices::FDataStream::EnqueueData(const uint8 * Buffer,const uint32 & Len)
```

AST · строки 396–408

```
398 Вызывает checkf(!EndOfStream, TEXT("More data was added after specifying the end of stream"))
399 Вызывает BuildDataStreamCS.Lock()
400 Цикл с условием — while (FreeSpace() < Len)
402   Вызывает BuildDataStreamCS.Unlock()
403   Вызывает FPlatformProcess::Sleep(0.01f)
404   Вызывает BuildDataStreamCS.Lock()
406 Вызывает BuildDataStream.Enqueue(Buffer, Len)
407 Вызывает BuildDataStreamCS.Unlock()
```

<a id="sym-1499240"></a>

## BuildPatchServices::FDataStream::DequeueData

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 410 · function

```
uint32 BuildPatchServices::FDataStream::DequeueData(uint8 * Buffer,const uint32 & ReqSize,bool WaitForData)
```

AST · строки 410–426

```
412 Вызывает BuildDataStreamCS.Lock()
413 Объявляет — uint32 ReadLen = BuildDataStream.Dequeue(Buffer, ReqSize);
414 Если (WaitForData && ReadLen < ReqSize)
416   Цикл с условием — while (ReadLen < ReqSize && !EndOfStream)
418     Вызывает BuildDataStreamCS.Unlock()
419     Вызывает FPlatformProcess::Sleep(0.01f)
420     Вызывает BuildDataStreamCS.Lock()
421     Обновляет ReadLen операцией += с BuildDataStream.Dequeue(&Buffer[ReadLen], ReqSize - ReadLen)
424 Вызывает BuildDataStreamCS.Unlock()
425 Возвращает ReadLen
```

<a id="sym-1499241"></a>

## BuildPatchServices::FDataStream::IsEndOfStream

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 428 · function

```
bool BuildPatchServices::FDataStream::IsEndOfStream() const
```

AST · строки 428–431

```
430 Возвращает EndOfStream
```

<a id="sym-1499242"></a>

## BuildPatchServices::FDataStream::SetEndOfStream

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 433 · function

```
void BuildPatchServices::FDataStream::SetEndOfStream()
```

Выполняет присваивание EndOfStream из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 433–436

```
435 Записывает в EndOfStream значение true
```

<a id="sym-1499243"></a>

## BuildPatchServices::FDirectoryBuildStreamer::FDirectoryBuildStreamer

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 438 · function

```
BuildPatchServices::FDirectoryBuildStreamer::FDirectoryBuildStreamer(FDirectoryBuildStreamerConfig InConfig,FDirectoryBuildStreamerDependencies InDependencies)
```

AST · строки 438–445

```
439 Инициализирует — : Config(MoveTemp(InConfig)) , Dependencies(MoveTemp(InDependencies)) , bShouldAbort(false)
443 Объявляет — TFunction<void()> Task = [this]() { ReadData(); };
444 Записывает в Future значение Async(EAsyncExecution::Thread, MoveTemp(Task))
```

<a id="sym-1499244"></a>

## BuildPatchServices::FDirectoryBuildStreamer::FDirectoryBuildStreamer::__anon569d1ebd0802

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 443 · function

```
BuildPatchServices::FDirectoryBuildStreamer::FDirectoryBuildStreamer::__anon569d1ebd0802()
```

Лямбда AST · строки 443–443

```
443 Захват лямбды — [this]
443 Вызывает ReadData()
```

<a id="sym-1499245"></a>

## BuildPatchServices::FDirectoryBuildStreamer::~FDirectoryBuildStreamer

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 447 · function

```
BuildPatchServices::FDirectoryBuildStreamer::~FDirectoryBuildStreamer()
```

AST · строки 447–452

```
449 Записывает в bShouldAbort значение true
450 Вызывает DataStream.Clear()
451 Вызывает Future.Wait()
```

<a id="sym-1499246"></a>

## BuildPatchServices::FDirectoryBuildStreamer::DequeueData

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 454 · function

```
uint32 BuildPatchServices::FDirectoryBuildStreamer::DequeueData(uint8 * Buffer,uint32 ReqSize,bool WaitForData)
```

Возвращает результат DataStream.DequeueData с аргументами Buffer, ReqSize, WaitForData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает DataStream.DequeueData(Buffer, ReqSize, WaitForData)
```

<a id="sym-1499247"></a>

## BuildPatchServices::FDirectoryBuildStreamer::IsEndOfData

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 459 · function

```
bool BuildPatchServices::FDirectoryBuildStreamer::IsEndOfData() const
```

AST · строки 459–462

```
461 Возвращает DataStream.IsEndOfStream() && DataStream.UsedSpace() == 0
```

<a id="sym-1499248"></a>

## BuildPatchServices::FDirectoryBuildStreamer::GetBuildSize

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 464 · function

```
uint64 BuildPatchServices::FDirectoryBuildStreamer::GetBuildSize() const
```

AST · строки 464–468

```
466 Вызывает check(DataStream.IsEndOfStream())
467 Возвращает DataStream.TotalDataPushed()
```

<a id="sym-1499249"></a>

## BuildPatchServices::FDirectoryBuildStreamer::GetAllFiles

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 470 · function

```
TArray<FFileSpan> BuildPatchServices::FDirectoryBuildStreamer::GetAllFiles() const
```

AST · строки 470–475

```
472 Вызывает check(DataStream.IsEndOfStream())
473 Объявляет — FScopeLock ScopeLock(&FilesCS);
474 Возвращает Files
```

<a id="sym-1499250"></a>

## BuildPatchServices::FDirectoryBuildStreamer::HasAborted

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 477 · function

```
bool BuildPatchServices::FDirectoryBuildStreamer::HasAborted() const
```

AST · строки 477–480

```
479 Возвращает bShouldAbort
```

<a id="sym-1499251"></a>

## BuildPatchServices::FDirectoryBuildStreamer::ReadData

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 482 · function

```
void BuildPatchServices::FDirectoryBuildStreamer::ReadData()
```

AST · строки 482–575

```
485 Объявляет — volatile int64* StatFileOpenTime = Dependencies.StatsCollector->CreateStat(TEXT("Build Stream: Open Time"), EStatFormat::Timer);
486 Объявляет — volatile int64* StatFileReadTime = Dependencies.StatsCollector->CreateStat(TEXT("Build Stream: Read Time"), EStatFormat::Timer);
487 Объявляет — volatile int64* StatFileHashTime = Dependencies.StatsCollector->CreateStat(TEXT("Build Stream: Hash Time"), EStatFormat::Timer);
488 Объявляет — volatile int64* StatDataEnqueueTime = Dependencies.StatsCollector->CreateStat(TEXT("Build Stream: Enqueue Time"), EStatFormat::Timer);
489 Объявляет — volatile int64* StatDataAccessSpeed = Dependencies.StatsCollector->CreateStat(TEXT("Build Stream: Data Access Speed"), EStatFormat::DataSpeed);
490 Объявляет — volatile int64* StatPotentialThroughput = Dependencies.StatsCollector->CreateStat(TEXT("Build Stream: Potential Throughput"), EStatFormat::DataSpeed);
491 Объявляет — volatile int64* StatTotalDataRead = Dependencies.StatsCollector->CreateStat(TEXT("Build Stream: Total Data Read"), EStatFormat::DataSize);
492 Объявляет — uint64 TempValue;
495 Вызывает DataStream.Clear()
498 Объявляет — uint8* FileReadBuffer = new uint8[BuildPatchServices::FileBufferSize];
500 Перебор — for (const FString& BuildFile : Config.BuildFiles)
502   Объявляет — FAsyncFileHahser Hasher(Config);
504   Если (bShouldAbort)
506     Выходит из ближайшего цикла или switch — break;
510   Объявляет — const FString SourceFile = Config.BuildRoot / BuildFile;
511   Вызывает FStatsCollector::AccumulateTimeBegin(TempValue)
512   Объявляет — TUniquePtr<FArchive> FileReader = Dependencies.FileSystem->CreateFileReader(*SourceFile);
513   Объявляет — uint32 LastError = FileReader.IsValid() ? 0 : FPlatformMisc::GetLastError();
514   Объявляет — bool bIsUnixExe = IsUnixExecutable(*SourceFile);
515   Объявляет — FString SymlinkTarget = Config.bFollowSymlinks ? TEXT("") : GetSymlinkTarget(*SourceFile);
516   Вызывает FStatsCollector::AccumulateTimeEnd(StatFileOpenTime, TempValue)
518   Если (SymlinkTarget.IsEmpty() && !FileReader.IsValid())
520     Вызывает UE_LOGF(LogBuildStreamer, Error, "Failed to open file reader for %ls (%u)", *SourceFile, LastError)
521     Записывает в bShouldAbort значение true
522     Выходит из ближайшего цикла или switch — break;
526   Объявляет — uint64 FileStartIdx = DataStream.TotalDataPushed();
527   Объявляет — int64 FileSize = SymlinkTarget.IsEmpty() ? FileReader->TotalSize() : 0;
528   Если (FileSize > 0)
530     Цикл с условием — while (!FileReader->AtEnd() && !bShouldAbort)
533       Объявляет — const int64 SizeLeft = FileSize - FileReader->Tell();
534       Объявляет — const uint32 ReadLen = FMath::Min< int64 >(BuildPatchServices::FileBufferSize, SizeLeft);
535       Вызывает FStatsCollector::AccumulateTimeBegin(TempValue)
536       Вызывает FileReader->Serialize(FileReadBuffer, ReadLen)
537       Вызывает FStatsCollector::AccumulateTimeEnd(StatFileReadTime, TempValue)
538       Вызывает FStatsCollector::Accumulate(StatTotalDataRead, ReadLen)
541       Вызывает FStatsCollector::AccumulateTimeBegin(TempValue)
542       Вызывает Hasher.AsyncUpdate(FileReadBuffer, ReadLen)
543       Вызывает FStatsCollector::AccumulateTimeEnd(StatFileHashTime, TempValue)
546       Вызывает FStatsCollector::AccumulateTimeBegin(TempValue)
547       Вызывает DataStream.EnqueueData(FileReadBuffer, ReadLen)
548       Вызывает FStatsCollector::AccumulateTimeEnd(StatDataEnqueueTime, TempValue)
551       Вызывает FStatsCollector::Set(StatDataAccessSpeed, *StatTotalDataRead / FStatsCollector::CyclesToSeconds(*StatFileOpenTime + *StatFileReadTime))
552       Вызывает FStatsCollector::Set(StatPotentialThroughput, *StatTotalDataRead / FStatsCollector::CyclesToSeconds(*StatFileOpenTime + *StatFileReadTime + *StatFileHashTime))
556   Вызывает FStatsCollector::AccumulateTimeBegin(TempValue)
557   Вызывает Hasher.Final()
558   Вызывает FStatsCollector::AccumulateTimeEnd(StatFileHashTime, TempValue)
560   Объявляет — FFileSpan FileSpan(BuildFile, FileSize, FileStartIdx, bIsUnixExe, SymlinkTarget);
561   Вызывает Hasher.GetHash(FileSpan.MD5Hash)
562   Вызывает Hasher.GetHash(FileSpan.SHA1Hash)
563   Вызывает Hasher.GetHash(FileSpan.SHA256Hash)
564   Вызывает Hasher.GetMime(FileSpan.MIMEType)
565   Объявляет — FScopeLock ScopeLock(&FilesCS);
566   Вызывает Files.Add(FileSpan)
567   Вызывает FileReader->Close()
571 Вызывает DataStream.SetEndOfStream()
574 Операция — delete[] FileReadBuffer
```

<a id="sym-1499252"></a>

## BuildPatchServices::FBuildStreamerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/DirectoryBuildStreamer.cpp, строка 577 · function

```
IDirectoryBuildStreamer * BuildPatchServices::FBuildStreamerFactory::Create(FDirectoryBuildStreamerConfig Config,FDirectoryBuildStreamerDependencies Dependencies)
```

AST · строки 577–582

```
579 Вызывает check(Dependencies.StatsCollector != nullptr)
580 Вызывает check(Dependencies.FileSystem != nullptr)
581 Возвращает new FDirectoryBuildStreamer(MoveTemp(Config), MoveTemp(Dependencies))
```

<a id="sym-1499253"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.cpp, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFileAttributesParser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1499254"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogFileAttributesParser)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1499255"></a>

## BuildPatchServices::FFileAttributesParserImpl::FFileAttributesParserImpl

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.cpp, строка 17 · prototype

```
BuildPatchServices::FFileAttributesParserImpl::FFileAttributesParserImpl(IPlatformFile & PlatformFile)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499259)

<a id="sym-1499256"></a>

## BuildPatchServices::FFileAttributesParserImpl::~FFileAttributesParserImpl

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.cpp, строка 18 · prototype

```
BuildPatchServices::FFileAttributesParserImpl::~FFileAttributesParserImpl()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499264)

<a id="sym-1499257"></a>

## BuildPatchServices::FFileAttributesParserImpl::ParseFileAttributes

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.cpp, строка 20 · prototype

```
bool BuildPatchServices::FFileAttributesParserImpl::ParseFileAttributes(const FString & MetaFilename,TMap<FString,FFileAttributes> & FileAttributes)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499265)

<a id="sym-1499258"></a>

## BuildPatchServices::FFileAttributesParserImpl::FileAttributesMetaToMap

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.cpp, строка 23 · prototype

```
bool BuildPatchServices::FFileAttributesParserImpl::FileAttributesMetaToMap(const FString & AttributesList,TMap<FString,FFileAttributes> & FileAttributesMap)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499266)

<a id="sym-1499259"></a>

## BuildPatchServices::FFileAttributesParserImpl::FFileAttributesParserImpl

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.cpp, строка 30 · function

```
BuildPatchServices::FFileAttributesParserImpl::FFileAttributesParserImpl(IPlatformFile & InPlatformFile)
```

AST · строки 30–37

```
31 Инициализирует — : PlatformFile(InPlatformFile)
33 Вызывает AttributeSetters.Add(TEXT("readonly"), [](FFileAttributes& Attributes, FString Value){ Attributes.bReadOnly = true; })
34 Вызывает AttributeSetters.Add(TEXT("compressed"), [](FFileAttributes& Attributes, FString Value){ Attributes.bCompressed = true; })
35 Вызывает AttributeSetters.Add(TEXT("executable"), [](FFileAttributes& Attributes, FString Value){ Attributes.bUnixExecutable = true; })
36 Вызывает AttributeSetters.Add(TEXT("tag"), [](FFileAttributes& Attributes, FString Value){ Attributes.InstallTags.Add(MoveTemp(Value)); })
```

<a id="sym-1499260"></a>

## BuildPatchServices::FFileAttributesParserImpl::FFileAttributesParserImpl::__anond2ccf1290102

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.cpp, строка 33 · function

```
BuildPatchServices::FFileAttributesParserImpl::FFileAttributesParserImpl::__anond2ccf1290102(FFileAttributes& Attributes, FString Value)
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — []
33 Записывает в Attributes.bReadOnly значение true
```

<a id="sym-1499261"></a>

## BuildPatchServices::FFileAttributesParserImpl::FFileAttributesParserImpl::__anond2ccf1290202

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.cpp, строка 34 · function

```
BuildPatchServices::FFileAttributesParserImpl::FFileAttributesParserImpl::__anond2ccf1290202(FFileAttributes& Attributes, FString Value)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — []
34 Записывает в Attributes.bCompressed значение true
```

<a id="sym-1499262"></a>

## BuildPatchServices::FFileAttributesParserImpl::FFileAttributesParserImpl::__anond2ccf1290302

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.cpp, строка 35 · function

```
BuildPatchServices::FFileAttributesParserImpl::FFileAttributesParserImpl::__anond2ccf1290302(FFileAttributes& Attributes, FString Value)
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — []
35 Записывает в Attributes.bUnixExecutable значение true
```

<a id="sym-1499263"></a>

## BuildPatchServices::FFileAttributesParserImpl::FFileAttributesParserImpl::__anond2ccf1290402

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.cpp, строка 36 · function

```
BuildPatchServices::FFileAttributesParserImpl::FFileAttributesParserImpl::__anond2ccf1290402(FFileAttributes& Attributes, FString Value)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — []
36 Вызывает Attributes.InstallTags.Add(MoveTemp(Value))
```

<a id="sym-1499264"></a>

## BuildPatchServices::FFileAttributesParserImpl::~FFileAttributesParserImpl

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.cpp, строка 39 · function

```
BuildPatchServices::FFileAttributesParserImpl::~FFileAttributesParserImpl()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1499265"></a>

## BuildPatchServices::FFileAttributesParserImpl::ParseFileAttributes

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.cpp, строка 43 · function

```
bool BuildPatchServices::FFileAttributesParserImpl::ParseFileAttributes(const FString & MetaFilename,TMap<FString,FFileAttributes> & FileAttributes)
```

AST · строки 43–67

```
45 Объявляет — TUniquePtr<IFileHandle> Handle(PlatformFile.OpenRead(*MetaFilename));
46 Если (Handle)
48   Объявляет — TArray<uint8> FileData;
49   Вызывает FileData.AddUninitialized(Handle->Size())
50   Если (Handle->Read(FileData.GetData(), FileData.Num()))
52     Объявляет — FString FileDataString;
53     Вызывает FFileHelper::BufferToString(FileDataString, FileData.GetData(), FileData.Num())
54     Возвращает FileAttributesMetaToMap(FileDataString, FileAttributes)
56   Иначе
58     Вызывает UE_LOGF(LogFileAttributesParser, Error, "Could not read meta file %ls", *MetaFilename)
61 Иначе
63   Вызывает UE_LOGF(LogFileAttributesParser, Error, "Could not open meta file %ls", *MetaFilename)
66 Возвращает false
```

<a id="sym-1499266"></a>

## BuildPatchServices::FFileAttributesParserImpl::FileAttributesMetaToMap

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.cpp, строка 69 · function

```
bool BuildPatchServices::FFileAttributesParserImpl::FileAttributesMetaToMap(const FString & AttributesList,TMap<FString,FFileAttributes> & FileAttributesMap)
```

AST с фрагментами · строки 69–188

```
71 Объявляет — const TCHAR RegexId = TEXT('R');
72 Объявляет — const TCHAR WildcardId = TEXT('W');
73 Объявляет — const TCHAR Quote = TEXT('\"');
74 Объявляет — const TCHAR EOFile = TEXT('\0');
75 Объявляет — const TCHAR EOLine = TEXT('\n');
77 Объявляет — bool Successful = true;
78 Объявляет — bool FoundFilename = false;
80 Объявляет — const TCHAR* CharPtr = *AttributesList;
81 Цикл с условием — while (*CharPtr != EOFile)
84   Цикл с условием — while (FChar::IsWhitespace(*CharPtr) && *CharPtr != EOFile)
84     Операция — ++CharPtr
85   Если (*CharPtr == EOFile)
87     Если (!FoundFilename)
89       Вызывает UE_LOGF(LogFileAttributesParser, Error, "Did not find opening quote for filename!")
90       Возвращает false
92     Выходит из ближайшего цикла или switch — break;
95   Объявляет — bool bUsualName = *CharPtr == Quote;
97   Объявляет — bool bRegexName = *CharPtr == RegexId && *(CharPtr + 1) == Quote;
98   Объявляет — bool bWildcardName = *CharPtr == WildcardId && *(CharPtr + 1) == Quote;
99   Объявляет — const TCHAR* FilenameStart = nullptr;
100   Если (bUsualName)
103     Записывает в FilenameStart значение ++CharPtr
105   Иначе
105     Если (bRegexName || bWildcardName)
108       Записывает в FilenameStart значение CharPtr
110       Обновляет CharPtr операцией += с 2
112     Иначе
114       Вызывает UE_LOGF(LogFileAttributesParser, Error, "Did not find opening quote for filename. Pos:%lld", CharPtr - *AttributesList)
115       Возвращает false
117   Цикл с условием — while (*CharPtr != Quote && *CharPtr != EOFile && *CharPtr != EOLine)
117     Операция — ++CharPtr
119   Если (*CharPtr == EOFile)
121     Вызывает UE_LOG(LogFileAttributesParser, Error, TEXT("Unexpected end of file before next quote! File names must be quoted. Pos:%" SIZE_T_FMT), CharPtr - *AttributesList)
122     Возвращает false
125   Если (*CharPtr == EOLine)
127     Вызывает UE_LOG(LogFileAttributesParser, Error, TEXT("Unexpected end of line before next quote! File names must be quoted. Pos:%" SIZE_T_FMT), CharPtr - *AttributesList)
128     Возвращает false
131   Объявляет — const TCHAR* FilenameEnd = CharPtr++;
132   Если (bRegexName || bWildcardName)
135     Операция — FilenameEnd++
136     Операция — CharPtr++
138   Объявляет — const TCHAR* AttributesStart = CharPtr;
140   Цикл с условием — while (*CharPtr != Quote && *CharPtr != EOFile && *CharPtr != EOLine)
140     Операция — ++CharPtr
142   Если (*CharPtr == Quote)
144     Вызывает UE_LOG(LogFileAttributesParser, Error, TEXT("Unexpected Quote before end of keywords! Pos:%" SIZE_T_FMT), CharPtr - *AttributesList)
145     Возвращает false
147   Записывает в FoundFilename значение true
149   Объявляет — const TCHAR* EndOfLine = CharPtr;
151   Объявляет — FString Filename = FString(FilenameEnd - FilenameStart, FilenameStart);
152   Объявляет — FFileAttributes& FileAttributes = FileAttributesMap.FindOrAdd(Filename);
153   Объявляет — TArray<FString> AttributeParamsArray;
154   Объявляет — FString AttributeParams = FString::ConstructFromPtrSize(AttributesStart, EndOfLine - AttributesStart);
155   Вызывает AttributeParams.ParseIntoArrayWS(AttributeParamsArray)
156   Если (AttributeParamsArray.Num() == 0)
158     Вызывает UE_LOGF(LogFileAttributesParser, Error, "No attributes have been set for %ls", *Filename)
159     Записывает в Successful значение false
162   Перебор — for (const FString& AttributeParam : AttributeParamsArray)
164     Объявляет — FString Key, Value;
165     Если (!AttributeParam.Split(TEXT(":"), &Key, &Value))
167       Записывает в Key значение AttributeParam
169     Если (AttributeSetters.Contains(Key))
171       Объявляет — AttributeSetters[Key](FileAttributes, MoveTemp(Value));
173     Иначе
175       Вызывает UE_LOGF(LogFileAttributesParser, Error, "Unrecognised attribute %ls for %ls", *AttributeParam, *Filename)
176       Записывает в Successful значение false
179   Вызывает FileAttributes.InstallTags.Sort(TLess<FString>())
182 Если (!Successful)
184   Вызывает UE_LOGF(LogFileAttributesParser, Error, "Please provide the correct attribute. If no attribute is needed, remove the file from the input.")
187 Возвращает Successful
```

<a id="sym-1499267"></a>

## BuildPatchServices::FFileAttributesParserFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.cpp, строка 190 · function

```
FFileAttributesParserRef BuildPatchServices::FFileAttributesParserFactory::Create(IPlatformFile & PlatformFile)
```

AST · строки 190–193

```
192 Возвращает MakeShareable(new FFileAttributesParserImpl(PlatformFile))
```

<a id="sym-1499268"></a>

## BuildPatchServices::FFileAttributesMap::FFileAttributesMap

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.h, строка 22 · prototype

```
BuildPatchServices::FFileAttributesMap::FFileAttributesMap()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499269"></a>

## BuildPatchServices::FFileAttributesMap::FFileAttributesMap

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.h, строка 24 · function

```
BuildPatchServices::FFileAttributesMap::FFileAttributesMap(TMap<FString,FFileAttributes> ExtMap)
```

AST · строки 24–27

```
26 Вызывает Emplace(MoveTemp(ExtMap))
```

<a id="sym-1499270"></a>

## BuildPatchServices::FFileAttributesMap::Emplace

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.h, строка 29 · function

```
void BuildPatchServices::FFileAttributesMap::Emplace(TMap<FString,FFileAttributes> ExtMap)
```

AST · строки 29–33

```
31 Записывает в Map значение MoveTemp(ExtMap)
32 Вызывает SortPatterns()
```

<a id="sym-1499271"></a>

## BuildPatchServices::FFileAttributesMap::Raw

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.h, строка 35 · function

```
const TMap<FString,FFileAttributes> & BuildPatchServices::FFileAttributesMap::Raw() const
```

Границы Ctags · строки 35–38

```
37 Возвращает Map
```

<a id="sym-1499272"></a>

## BuildPatchServices::FFileAttributesMap::RawPatterns

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.h, строка 40 · function

```
const TMap<FString,FFileAttributes> & BuildPatchServices::FFileAttributesMap::RawPatterns() const
```

Границы Ctags · строки 40–43

```
42 Возвращает PatternMap
```

<a id="sym-1499273"></a>

## BuildPatchServices::FFileAttributesMap::FindExactOrAdd

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.h, строка 45 · function

```
FFileAttributes & BuildPatchServices::FFileAttributesMap::FindExactOrAdd(const FString & Name)
```

Возвращает результат Map.FindOrAdd с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 45–48

```
47 Возвращает Map.FindOrAdd(Name)
```

<a id="sym-1499274"></a>

## BuildPatchServices::FFileAttributesMap::Find

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.h, строка 50 · function

```
FFileAttributes BuildPatchServices::FFileAttributesMap::Find(const FString & Name) const
```

AST · строки 50–66

```
52 Объявляет — FFileAttributes Out;
53 Объявляет — TArray<const FFileAttributes*> AllAttributes = RegexFind(Name, PatternMap);
54 Если (const FFileAttributes* Attributes = Map.Find(Name))
56   Вызывает AllAttributes.Add(Attributes)
58 Перебор — for (const FFileAttributes* Attributes : AllAttributes)
60   Обновляет Out.bReadOnly операцией |= с Attributes->bReadOnly
61   Обновляет Out.bCompressed операцией |= с Attributes->bCompressed
62   Обновляет Out.bUnixExecutable операцией |= с Attributes->bUnixExecutable
63   Вызывает Out.InstallTags.Append(Attributes->InstallTags)
65 Возвращает Out
```

<a id="sym-1499275"></a>

## BuildPatchServices::FFileAttributesMap::SortPatterns

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.h, строка 69 · function

```
void BuildPatchServices::FFileAttributesMap::SortPatterns()
```

AST · строки 69–84

```
71 Объявляет — TMap<FString, FFileAttributes> TmpMap = MoveTemp(Map);
72 Перебор — for (TPair<FString, FFileAttributes>& Item : TmpMap)
74   Если (FRegexFinder::IsPattern(Item.Key))
76     Вызывает PatternMap.Add(MoveTemp(Item))
78   Иначе
80     Вызывает FPaths::NormalizeFilename(Item.Key)
81     Вызывает Map.Add(MoveTemp(Item))
```

<a id="sym-1499276"></a>

## BuildPatchServices::FFileAttributesParser::ParseFileAttributes

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.h, строка 100 · prototype

```
bool BuildPatchServices::FFileAttributesParser::ParseFileAttributes(const FString & MetaFilename,TMap<FString,FFileAttributes> & FileAttributes)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499277"></a>

## BuildPatchServices::FFileAttributesParserFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/FileAttributesParser.h, строка 109 · prototype

```
FFileAttributesParserRef BuildPatchServices::FFileAttributesParserFactory::Create(IPlatformFile & PlatformFile=FPlatformFileManager::Get ().GetPlatformFile ())
```

[Разбор связанной реализации](symbols-1500.md#sym-1499267)

<a id="sym-1499278"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuildStreamer.cpp, строка 30 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogManifestBuildStreamer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1499279"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuildStreamer.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY(LogManifestBuildStreamer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1499280"></a>

## BuildPatchServices::FManifestBuildStreamer::FManifestBuildStreamer

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuildStreamer.cpp, строка 39 · prototype

```
BuildPatchServices::FManifestBuildStreamer::FManifestBuildStreamer(FManifestBuildStreamerConfig Config,FManifestBuildStreamerDependencies Dependencies)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499286)

<a id="sym-1499281"></a>

## BuildPatchServices::FManifestBuildStreamer::~FManifestBuildStreamer

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuildStreamer.cpp, строка 40 · prototype

```
BuildPatchServices::FManifestBuildStreamer::~FManifestBuildStreamer()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499287)

<a id="sym-1499282"></a>

## BuildPatchServices::FManifestBuildStreamer::DequeueData

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuildStreamer.cpp, строка 43 · prototype

```
uint32 BuildPatchServices::FManifestBuildStreamer::DequeueData(uint8 * Buffer,uint32 ReqSize,bool WaitForData=true)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499288)

Комментарий исходника

```
IBuildStreamer interface begin.
```

<a id="sym-1499283"></a>

## BuildPatchServices::FManifestBuildStreamer::IsEndOfData

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuildStreamer.cpp, строка 44 · prototype

```
bool BuildPatchServices::FManifestBuildStreamer::IsEndOfData() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499289)

<a id="sym-1499284"></a>

## BuildPatchServices::FManifestBuildStreamer::GetBlockStructure

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuildStreamer.cpp, строка 48 · prototype

```
const FBlockStructure & BuildPatchServices::FManifestBuildStreamer::GetBlockStructure() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499290)

Комментарий исходника

```
IManifestBuildStreamer interface begin.
```

<a id="sym-1499285"></a>

## BuildPatchServices::FManifestBuildStreamer::Initialise

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuildStreamer.cpp, строка 51 · prototype

```
void BuildPatchServices::FManifestBuildStreamer::Initialise()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499291)

<a id="sym-1499286"></a>

## BuildPatchServices::FManifestBuildStreamer::FManifestBuildStreamer

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuildStreamer.cpp, строка 62 · function

```
BuildPatchServices::FManifestBuildStreamer::FManifestBuildStreamer(FManifestBuildStreamerConfig InConfig,FManifestBuildStreamerDependencies InDependencies)
```

AST · строки 62–67

```
63 Инициализирует — : Config(MoveTemp(InConfig)) , Dependencies(MoveTemp(InDependencies)) , TopStackOffset(0)
66 Пустое тело функции.
```

<a id="sym-1499287"></a>

## BuildPatchServices::FManifestBuildStreamer::~FManifestBuildStreamer

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuildStreamer.cpp, строка 69 · function

```
BuildPatchServices::FManifestBuildStreamer::~FManifestBuildStreamer()
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-1499288"></a>

## BuildPatchServices::FManifestBuildStreamer::DequeueData

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuildStreamer.cpp, строка 73 · function

```
uint32 BuildPatchServices::FManifestBuildStreamer::DequeueData(uint8 * Buffer,uint32 ReqSize,bool WaitForData)
```

AST · строки 73–110

```
75 Объявляет — uint32 GrabbedBytes = 0;
76 Если (DataStack.Num() > 0)
78   Цикл с условием — while (DataStack.Num() && GrabbedBytes < ReqSize)
80     Объявляет — const FChunkPart& NextData = DataStack.Top();
81     Объявляет — const uint32 DataOffset = NextData.Offset + TopStackOffset;
82     Объявляет — const uint32 DataSize = FMath::Min(NextData.Size - TopStackOffset, ReqSize - GrabbedBytes);
83     Объявляет — IChunkDataAccess* ChunkDataAccess = CloudChunkSource->Get(NextData.Guid);
84     Если (ChunkDataAccess != nullptr)
86       Объявляет — uint8* Data;
87       Вызывает ChunkDataAccess->GetDataLock(&Data, nullptr)
88       Вызывает FMemory::Memcpy(&Buffer[GrabbedBytes], &Data[DataOffset], DataSize)
89       Вызывает ChunkDataAccess->ReleaseDataLock()
90       Обновляет GrabbedBytes операцией += с DataSize
91       Обновляет TopStackOffset операцией += с DataSize
92       Если (TopStackOffset >= NextData.Size)
94         Если (!ChunkReferenceTracker->PopReference(NextData.Guid))
96           Вызывает UE_LOGF(LogManifestBuildStreamer, Fatal, "Ordering failure, lost track of references.")
98         Записывает в TopStackOffset значение 0
99         Вызывает DataStack.Pop()
102     Иначе
104       Вызывает UE_LOGF(LogManifestBuildStreamer, Error, "Could not get chunk data (%ls).", *NextData.Guid.ToString())
105       Выходит из ближайшего цикла или switch — break;
109 Возвращает GrabbedBytes
```

<a id="sym-1499289"></a>

## BuildPatchServices::FManifestBuildStreamer::IsEndOfData

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuildStreamer.cpp, строка 112 · function

```
bool BuildPatchServices::FManifestBuildStreamer::IsEndOfData() const
```

AST · строки 112–115

```
114 Возвращает DataStack.Num() == 0
```

<a id="sym-1499290"></a>

## BuildPatchServices::FManifestBuildStreamer::GetBlockStructure

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuildStreamer.cpp, строка 117 · function

```
const FBlockStructure & BuildPatchServices::FManifestBuildStreamer::GetBlockStructure() const
```

Границы Ctags · строки 117–120

```
119 Возвращает Config.DesiredBytes
```

<a id="sym-1499291"></a>

## BuildPatchServices::FManifestBuildStreamer::Initialise

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuildStreamer.cpp, строка 122 · function

```
void BuildPatchServices::FManifestBuildStreamer::Initialise()
```

AST · строки 122–202

```
124 Объявляет — TArray<FGuid> CustomChunkReferences;
125 Объявляет — TArray<FString> BuildFiles;
126 Вызывает Dependencies.Manifest->GetFileList(BuildFiles)
129 Объявляет — uint64 ChunkPartStart = 0;
130 Объявляет — const FBlockEntry* BlockEntry = Config.DesiredBytes.GetHead();
131 Перебор — for (const FString& BuildFile : BuildFiles)
133   Если (BlockEntry == nullptr)
135     Выходит из ближайшего цикла или switch — break;
137   Объявляет — const FFileManifest* FileManifest = Dependencies.Manifest->GetFileManifest(BuildFile);
138   Если (FileManifest == nullptr)
140     Вызывает UE_LOGF(LogManifestBuildStreamer, Fatal, "Could not get file manifest (%ls).", *BuildFile)
142   Перебор — for (const FChunkPart& ChunkPart : FileManifest->ChunkParts)
144     Объявляет — const FBlockRange ChunkPartRange = FBlockRange::FromFirstAndSize(ChunkPartStart, ChunkPart.Size);
145     Если (BlockEntry == nullptr)
147       Выходит из ближайшего цикла или switch — break;
149     Цикл с условием — while (BlockEntry != nullptr)
151       Объявляет — const FBlockRange& BlockEntryRange = BlockEntry->AsRange();
154       Если (BlockEntryRange.GetLast() < ChunkPartRange.GetFirst())
156         Записывает в BlockEntry значение BlockEntry->GetNext()
157         Переходит к следующей итерации — continue;
160       Иначе
160         Если (ChunkPartRange.GetLast() < BlockEntryRange.GetFirst())
162           Выходит из ближайшего цикла или switch — break;
164       Вызывает check(BlockEntryRange.Overlaps(ChunkPartRange))
165       Вызывает DataStack.Add(ChunkPart)
166       Объявляет — FChunkPart& NewChunkPart = DataStack.Last();
168       Объявляет — bool bUsedChunkPartEnd = true;
169       Если (ChunkPartRange.GetFirst() < BlockEntryRange.GetFirst())
171         Объявляет — const int64 ChopSize = BlockEntryRange.GetFirst() - ChunkPartRange.GetFirst();
172         Обновляет NewChunkPart.Offset операцией += с ChopSize
173         Обновляет NewChunkPart.Size операцией -= с ChopSize
176       Если (ChunkPartRange.GetLast() > BlockEntryRange.GetLast())
178         Объявляет — const int64 ChopSize = ChunkPartRange.GetLast() - BlockEntryRange.GetLast();
179         Обновляет NewChunkPart.Size операцией -= с ChopSize
180         Записывает в bUsedChunkPartEnd значение false
183       Если (bUsedChunkPartEnd)
185         Выходит из ближайшего цикла или switch — break;
188       Иначе
190         Записывает в BlockEntry значение BlockEntry->GetNext()
191         Переходит к следующей итерации — continue;
194     Обновляет ChunkPartStart операцией += с ChunkPart.Size
197 Вызывает Algo::Transform(DataStack, CustomChunkReferences, &FChunkPart::Guid)
198 Вызывает Algo::Reverse(DataStack)
200 Вызывает ChunkReferenceTracker.Reset(Dependencies.ChunkReferenceTrackerFactory->Create(MoveTemp(CustomChunkReferences)))
201 Вызывает CloudChunkSource.Reset(Dependencies.CloudChunkSourceFactory->Create(ChunkReferenceTracker.Get()))
```

<a id="sym-1499292"></a>

## BuildPatchServices::FBuildStreamerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuildStreamer.cpp, строка 204 · function

```
IManifestBuildStreamer * BuildPatchServices::FBuildStreamerFactory::Create(FManifestBuildStreamerConfig Config,FManifestBuildStreamerDependencies Dependencies)
```

AST · строки 204–213

```
206 Вызывает check(Dependencies.ChunkReferenceTrackerFactory != nullptr)
207 Вызывает check(Dependencies.CloudChunkSourceFactory != nullptr)
208 Вызывает check(Dependencies.StatsCollector != nullptr)
209 Вызывает check(Dependencies.Manifest != nullptr)
210 Объявляет — FManifestBuildStreamer* ManifestBuildStreamer = new FManifestBuildStreamer(MoveTemp(Config), MoveTemp(Dependencies));
211 Вызывает ManifestBuildStreamer->Initialise()
212 Возвращает ManifestBuildStreamer
```

<a id="sym-1499293"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogManifestBuilder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1499294"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogManifestBuilder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1499295"></a>

## BuildPatchServices::FManifestBuilderConfig::FManifestBuilderConfig

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 17 · function

```
BuildPatchServices::FManifestBuilderConfig::FManifestBuilderConfig()
```

AST · строки 17–20

```
18 Инициализирует — : bAllowEmptyBuilds(false)
19 Пустое тело функции.
```

<a id="sym-1499296"></a>

## BuildPatchServices::FFileBlock::FFileBlock

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 25 · function

```
BuildPatchServices::FFileBlock::FFileBlock(FGuid InChunkGuid,uint64 InFileOffset,uint64 InChunkOffset,uint64 InSize)
```

AST · строки 25–30

```
26 Инициализирует — : ChunkGuid(InChunkGuid) , FileOffset(InFileOffset) , ChunkOffset(InChunkOffset) , Size(InSize)
30 Пустое тело функции.
```

<a id="sym-1499297"></a>

## BuildPatchServices::FManifestBuilder::FManifestBuilder

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 43 · prototype

```
BuildPatchServices::FManifestBuilder::FManifestBuilder(IFileSystem * FileSystem,const FManifestBuilderConfig & Config,const FManifestDetails & Details)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499304)

<a id="sym-1499298"></a>

## BuildPatchServices::FManifestBuilder::~FManifestBuilder

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 44 · prototype

```
BuildPatchServices::FManifestBuilder::~FManifestBuilder()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499305)

<a id="sym-1499299"></a>

## BuildPatchServices::FManifestBuilder::AddChunkMatch

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 46 · prototype

```
void BuildPatchServices::FManifestBuilder::AddChunkMatch(const FGuid & ChunkGuid,const FBlockStructure & Structure)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499306)

<a id="sym-1499300"></a>

## BuildPatchServices::FManifestBuilder::FinalizeData

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 47 · prototype

```
bool BuildPatchServices::FManifestBuilder::FinalizeData(const TArray<FFileSpan> & FileSpans,TArray<FChunkInfo> ChunkInfo)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499307)

<a id="sym-1499301"></a>

## BuildPatchServices::FManifestBuilder::SaveToFile

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 48 · prototype

```
bool BuildPatchServices::FManifestBuilder::SaveToFile(const FString & Filename,FSHAHash * OutSHA1Hash,FMD5Hash * OutMD5Hash)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499309)

<a id="sym-1499302"></a>

## BuildPatchServices::FManifestBuilder::GetManifest

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 49 · prototype

```
FBuildPatchAppManifest & BuildPatchServices::FManifestBuilder::GetManifest() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499310)

<a id="sym-1499303"></a>

## BuildPatchServices::FManifestBuilder::GetChunkPartsForFile

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 52 · prototype

```
TArray<FChunkPart> BuildPatchServices::FManifestBuilder::GetChunkPartsForFile(uint64 StartIdx,uint64 Size,TSet<FGuid> & ReferencedChunks)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499311)

<a id="sym-1499304"></a>

## BuildPatchServices::FManifestBuilder::FManifestBuilder

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 69 · function

```
BuildPatchServices::FManifestBuilder::FManifestBuilder(IFileSystem * InFileSystem,const FManifestBuilderConfig & InConfig,const FManifestDetails & InDetails)
```

AST · строки 69–109

```
70 Инициализирует — : FileSystem(InFileSystem) , Config(InConfig) , Manifest(MakeShareable(new FBuildPatchAppManifest())) , FileAttributesMap(InDetails.FileAttributesMap) , bFinalizationSucceeded(false)
76 Записывает в Manifest->ManifestMeta.FeatureLevel значение InDetails.FeatureLevel
77 Записывает в Manifest->ManifestMeta.bIsFileData значение false
78 Записывает в Manifest->ManifestMeta.AppID значение InDetails.AppId
79 Записывает в Manifest->ManifestMeta.AppName значение InDetails.AppName
80 Записывает в Manifest->ManifestMeta.BuildVersion значение InDetails.BuildVersion
81 Записывает в Manifest->ManifestMeta.LaunchExe значение InDetails.LaunchExe
82 Записывает в Manifest->ManifestMeta.LaunchCommand значение InDetails.LaunchCommand
83 Записывает в Manifest->ManifestMeta.PrereqIds значение InDetails.PrereqIds
84 Записывает в Manifest->ManifestMeta.PrereqName значение InDetails.PrereqName
85 Записывает в Manifest->ManifestMeta.PrereqPath значение InDetails.PrereqPath
86 Записывает в Manifest->ManifestMeta.PrereqArgs значение InDetails.PrereqArgs
87 Записывает в Manifest->ManifestMeta.UninstallActionPath значение InDetails.UninstallActionPath
88 Записывает в Manifest->ManifestMeta.UninstallActionArgs значение InDetails.UninstallActionArgs
89 Записывает в ManifestEncryptionSecretId значение InDetails.EncryptionSecretId
90 Записывает в ManifestEncryptionSecretKey значение InDetails.EncryptionSecretKey
92 Перебор — for (const auto& CustomField : InDetails.CustomFields)
94   Объявляет — EVariantTypes VarType = CustomField.Value.GetType();
95   Если (VarType == EVariantTypes::Float || VarType == EVariantTypes::Double)
97     Вызывает Manifest->SetCustomField(CustomField.Key, (double)CustomField.Value)
99   Иначе
99     Если (VarType == EVariantTypes::Int8 || VarType == EVariantTypes::Int16 || VarType == EVariantTypes::Int32 || VarType == EVariantTypes::Int64 || VarType == EVariantTypes::UInt8 || VarType == EVariantTypes::UInt16 || VarType == EVariantTypes::UInt32 || VarType == EVariantTypes::UInt64)
102       Вызывает Manifest->SetCustomField(CustomField.Key, (int64)CustomField.Value)
104     Иначе
104       Если (VarType == EVariantTypes::String)
106         Вызывает Manifest->SetCustomField(CustomField.Key, CustomField.Value.GetValue<FString>())
```

<a id="sym-1499305"></a>

## BuildPatchServices::FManifestBuilder::~FManifestBuilder

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 111 · function

```
BuildPatchServices::FManifestBuilder::~FManifestBuilder()
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-1499306"></a>

## BuildPatchServices::FManifestBuilder::AddChunkMatch

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 115 · function

```
void BuildPatchServices::FManifestBuilder::AddChunkMatch(const FGuid & ChunkGuid,const FBlockStructure & Structure)
```

AST · строки 115–124

```
118 Вызывает check(BuildStructureAdded.Intersect(Structure).GetHead() == nullptr)
120 Вызывает BuildStructureAdded.Add(Structure)
122 Вызывает AllMatches.FindOrAdd(ChunkGuid).Add(Structure)
123 Вызывает UE_LOGF(LogManifestBuilder, Verbose, "Match added for chunk %ls.", *ChunkGuid.ToString())
```

<a id="sym-1499307"></a>

## BuildPatchServices::FManifestBuilder::FinalizeData

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 126 · function

```
bool BuildPatchServices::FManifestBuilder::FinalizeData(const TArray<FFileSpan> & FileSpans,TArray<FChunkInfo> ChunkInfo)
```

AST · строки 126–239

```
129 Объявляет — TSet<FGuid> ReferencedChunks;
131 Перебор — for (const FFileSpan& FileSpan : FileSpans)
133   Объявляет — FFileAttributes FileAttributes = FileAttributesMap.Find(FileSpan.Filename);
134   Вызывает Manifest->FileManifestList.FileList.AddDefaulted()
135   Объявляет — FFileManifest& FileManifest = Manifest->FileManifestList.FileList.Last();
136   Записывает в FileManifest.Filename значение FileSpan.Filename
137   Записывает в FileManifest.MD5Hash значение FileSpan.MD5Hash
138   Записывает в FileManifest.SHA1Hash значение FileSpan.SHA1Hash
139   Записывает в FileManifest.SHA256Hash значение FileSpan.SHA256Hash
140   Записывает в FileManifest.MIMEType значение FileSpan.MIMEType
141   Записывает в FileManifest.InstallTags значение FileAttributes.InstallTags.Array()
142   Записывает в FileManifest.SymlinkTarget значение FileSpan.SymlinkTarget
143   Если (FileAttributes.bReadOnly)
145     Обновляет FileManifest.FileMetaFlags операцией |= с EFileMetaFlags::ReadOnly
147   Если (FileAttributes.bCompressed)
149     Обновляет FileManifest.FileMetaFlags операцией |= с EFileMetaFlags::Compressed
151   Если (FileAttributes.bUnixExecutable || FileSpan.IsUnixExecutable)
153     Обновляет FileManifest.FileMetaFlags операцией |= с EFileMetaFlags::UnixExecutable
155   Записывает в FileManifest.ChunkParts значение GetChunkPartsForFile(FileSpan.StartIdx, FileSpan.Size, ReferencedChunks)
157 Вызывает UE_LOGF(LogManifestBuilder, Verbose, "Manifest references %d chunks.", ReferencedChunks.Num())
160 Записывает в Manifest->ChunkDataList.ChunkList значение MoveTemp(ChunkInfo)
161 Объявляет — int32 TotalChunkListNum = Manifest->ChunkDataList.ChunkList.Num();
162 Вызывает Manifest->ChunkDataList.ChunkList.RemoveAll([&](FChunkInfo& Candidate){ return ReferencedChunks.Contains(Candidate.Guid) == false; })
163 Вызывает UE_LOGF(LogManifestBuilder, Verbose, "Chunk info list trimmed from %d to %d.", TotalChunkListNum, Manifest->ChunkDataList.ChunkList.Num())
166 Вызывает Manifest->FileManifestList.OnPostLoad()
168 Вызывает Manifest->InitLookups()
171 Перебор — for (const FFileSpan& FileSpan : FileSpans)
173   Вызывает check(Manifest->FileManifestLookup[FileSpan.Filename]->FileSize == FileSpan.Size)
177 Объявляет — bool bHasAllInfo = true;
178 Перебор — for (const FGuid& ReferencedChunk : ReferencedChunks)
180   Объявляет — uint64 ChunkHash;
181   Если (Manifest->GetChunkHash(ReferencedChunk, ChunkHash) == false)
183     Вызывает UE_LOGF(LogManifestBuilder, Error, "Generated manifest is missing ChunkInfo for chunk %ls.", *ReferencedChunk.ToString())
184     Записывает в bHasAllInfo значение false
187 Если (bHasAllInfo == false)
189   Возвращает false
193 Если (Manifest->ManifestMeta.PrereqIds.Num() == 0 && !Manifest->ManifestMeta.PrereqPath.IsEmpty())
195   Вызывает UE_LOGF(LogManifestBuilder, Log, "Setting PrereqIds to be the SHA hash of the PrereqPath.")
196   Объявляет — FSHAHash PrereqHash;
197   Вызывает Manifest->GetFileHash(Manifest->ManifestMeta.PrereqPath, PrereqHash)
198   Вызывает Manifest->ManifestMeta.PrereqIds.Add(PrereqHash.ToString())
203 Объявляет — const int64 BuildStructureSize = BuildStructureAdded.GetHead() == nullptr ? 0 : BuildStructureAdded.GetHead()->GetSize();
205 Объявляет — const bool bBuildStructureIsWhole = BuildStructureAdded.GetHead() == nullptr ? true : BuildStructureAdded.GetHead()->GetNext() == nullptr;
206 Если (BuildStructureSize == 0 && !Config.bAllowEmptyBuilds)
208   Вызывает UE_LOGF(LogManifestBuilder, Error, "Build structure is empty and was not explicitly allowed.")
209   Возвращает false
211 Если (!bBuildStructureIsWhole)
213   Вызывает UE_LOGF(LogManifestBuilder, Error, "Build structure added was not whole or complete.")
214   Возвращает false
216 Если (BuildStructureSize != Manifest->GetBuildSize())
218   Вызывает UE_LOGF(LogManifestBuilder, Error, "Generated manifest build size did not equal build structure added.")
219   Возвращает false
222 Если (Manifest->ManifestMeta.FeatureLevel <= EFeatureLevel::UsesRuntimeGeneratedBuildId)
224   Записывает в Manifest->ManifestMeta.BuildId значение FBuildPatchUtils::GetBackwardsCompatibleBuildId(Manifest->ManifestMeta)
227 Если (ManifestEncryptionSecretId.IsValid())
229   Если (!Manifest->EncryptData(ManifestEncryptionSecretId, ManifestEncryptionSecretKey))
231     Вызывает UE_LOGF(LogManifestBuilder, Error, "Generated manifest failed to encrypt properly.")
232     Возвращает false
237 Записывает в bFinalizationSucceeded значение true
238 Возвращает true
```

<a id="sym-1499308"></a>

## BuildPatchServices::FManifestBuilder::FinalizeData::__anonc4a724130102

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 162 · function

```
BuildPatchServices::FManifestBuilder::FinalizeData::__anonc4a724130102(FChunkInfo& Candidate)
```

Лямбда AST · строки 162–162

```
162 Захват лямбды — [&]
162 Возвращает ReferencedChunks.Contains(Candidate.Guid) == false
```

<a id="sym-1499309"></a>

## BuildPatchServices::FManifestBuilder::SaveToFile

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 241 · function

```
bool BuildPatchServices::FManifestBuilder::SaveToFile(const FString & Filename,FSHAHash * OutSHA1Hash,FMD5Hash * OutMD5Hash)
```

AST · строки 241–265

```
244 Объявляет — bool bSuccess = false;
245 Если (bFinalizationSucceeded)
247   Объявляет — const FString TmpFilename = Filename + TEXT("tmp");
248   Записывает в bSuccess значение Manifest->SaveToFile(TmpFilename, Manifest->ManifestMeta.FeatureLevel, OutSHA1Hash, OutMD5Hash)
249   Если (!bSuccess)
251     Вызывает UE_LOGF(LogManifestBuilder, Error, "Could not export manifest to %ls.", *TmpFilename)
252     Возвращает bSuccess
254   Записывает в bSuccess значение FileSystem->MoveFile(*Filename, *TmpFilename)
255   Если (!bSuccess)
257     Вызывает UE_LOGF(LogManifestBuilder, Error, "Could not move manifest from %ls to %ls.", *TmpFilename, *Filename)
260 Иначе
262   Вызывает UE_LOGF(LogManifestBuilder, Error, "Cannot save manifest when build integrity check did not succeed.")
264 Возвращает bSuccess
```

<a id="sym-1499310"></a>

## BuildPatchServices::FManifestBuilder::GetManifest

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 267 · function

```
FBuildPatchAppManifest & BuildPatchServices::FManifestBuilder::GetManifest() const
```

Границы Ctags · строки 267–271

```
269 Вызывает check(bFinalizationSucceeded)
270 Возвращает *Manifest
```

<a id="sym-1499311"></a>

## BuildPatchServices::FManifestBuilder::GetChunkPartsForFile

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 273 · function

```
TArray<FChunkPart> BuildPatchServices::FManifestBuilder::GetChunkPartsForFile(uint64 FileStart,uint64 FileSize,TSet<FGuid> & ReferencedChunks)
```

AST с фрагментами · строки 273–336

```
275 Объявляет — TArray<FChunkPart> FileChunkParts;
277 Если (FileSize == 0)
279   Возвращает FileChunkParts
282 Объявляет — TArray<FFileBlock> MatchingBlocks;
283 Объявляет — uint64 FileEnd = FileStart + FileSize;
284 Объявляет — uint64 SizeCountCheck = 0;
285 Перебор — for (const TPair<FGuid, TArray<FBlockStructure>>& Match : AllMatches)
287   Перебор — for (const FBlockStructure& BlockStructure : Match.Value)
289     Объявляет — const FBlockEntry* BlockEntry = BlockStructure.GetHead();
290     Объявляет — uint64 ChunkOffset = 0;
291     Цикл с условием — while (BlockEntry != nullptr)
293       Объявляет — uint64 BlockEnd = BlockEntry->GetOffset() + BlockEntry->GetSize();
294       Если (BlockEntry->GetOffset() < FileEnd && BlockEnd > FileStart)
296         Объявляет — uint64 IntersectStart = FMath::Max<uint64>(BlockEntry->GetOffset(), FileStart);
297         Объявляет — uint64 IntersectEnd = FMath::Min<uint64>(BlockEnd, FileEnd);
298         Объявляет — uint64 IntersectSize = IntersectEnd - IntersectStart;
299         Обновляет ChunkOffset операцией += с IntersectStart - BlockEntry->GetOffset()
300         Вызывает check(IntersectSize > 0)
301         Обновляет SizeCountCheck операцией += с IntersectSize
302         Вызывает MatchingBlocks.Emplace(Match.Key, IntersectStart, ChunkOffset, IntersectSize)
303         Вызывает ReferencedChunks.Add(Match.Key)
304         Обновляет ChunkOffset операцией += с BlockEntry->GetSize() - (IntersectStart - BlockEntry->GetOffset())
306       Иначе
308         Обновляет ChunkOffset операцией += с BlockEntry->GetSize()
310       Записывает в BlockEntry значение BlockEntry->GetNext()
314 Вызывает check(SizeCountCheck == FileSize)
317 Операция — struct FFileBlockSort { FORCEINLINE bool operator()(const FFileBlock& A, const FFileBlock& B) const { return A.FileOffset < B.FileOffset; } }
324 Вызывает MatchingBlocks.Sort(FFileBlockSort())
327 Перебор — for (const FFileBlock& MatchingBlock : MatchingBlocks)
329   Вызывает FileChunkParts.AddDefaulted()
330   Объявляет — FChunkPart& ChunkPart = FileChunkParts.Last();
331   Записывает в ChunkPart.Guid значение MatchingBlock.ChunkGuid
332   Записывает в ChunkPart.Offset значение MatchingBlock.ChunkOffset
333   Записывает в ChunkPart.Size значение MatchingBlock.Size
335 Возвращает FileChunkParts
```

<a id="sym-1499312"></a>

## BuildPatchServices::FManifestBuilder::GetChunkPartsForFile::FFileBlockSort::operator ()

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 319 · function

```
bool BuildPatchServices::FManifestBuilder::GetChunkPartsForFile::FFileBlockSort::operator ()(const FFileBlock & A,const FFileBlock & B) const
```

Результат определяет оператор < для левого операнда A.FileOffset и правого операнда B.FileOffset.

AST · строки 319–322

```
321 Возвращает A.FileOffset < B.FileOffset
```

<a id="sym-1499313"></a>

## BuildPatchServices::FManifestBuilderFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.cpp, строка 338 · function

```
IManifestBuilderRef BuildPatchServices::FManifestBuilderFactory::Create(IFileSystem * FileSystem,const FManifestBuilderConfig & Config,const FManifestDetails & Details)
```

AST · строки 338–341

```
340 Возвращает MakeShareable(new FManifestBuilder(FileSystem, Config, Details))
```

<a id="sym-1499314"></a>

## BuildPatchServices::FManifestBuilderConfig::FManifestBuilderConfig

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.h, строка 56 · prototype

```
BuildPatchServices::FManifestBuilderConfig::FManifestBuilderConfig()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499295)

Комментарий исходника

```
Default constructor. Initializes all members with default behavior values.
```

<a id="sym-1499315"></a>

## BuildPatchServices::IManifestBuilder::~IManifestBuilder

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.h, строка 66 · prototype

```
BuildPatchServices::IManifestBuilder::~IManifestBuilder()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499316"></a>

## BuildPatchServices::IManifestBuilder::AddChunkMatch

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.h, строка 67 · prototype

```
void BuildPatchServices::IManifestBuilder::AddChunkMatch(const FGuid & ChunkGuid,const FBlockStructure & Structure)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499317"></a>

## BuildPatchServices::IManifestBuilder::FinalizeData

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.h, строка 68 · prototype

```
bool BuildPatchServices::IManifestBuilder::FinalizeData(const TArray<FFileSpan> & FileSpans,TArray<FChunkInfo> ChunkInfo)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499318"></a>

## BuildPatchServices::IManifestBuilder::SaveToFile

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.h, строка 69 · prototype

```
bool BuildPatchServices::IManifestBuilder::SaveToFile(const FString & Filename,FSHAHash * OutSHA1Hash,FMD5Hash * OutMD5Hash)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499319"></a>

## BuildPatchServices::IManifestBuilder::GetManifest

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.h, строка 70 · prototype

```
FBuildPatchAppManifest & BuildPatchServices::IManifestBuilder::GetManifest() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499320"></a>

## BuildPatchServices::FManifestBuilderFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/ManifestBuilder.h, строка 79 · prototype

```
IManifestBuilderRef BuildPatchServices::FManifestBuilderFactory::Create(IFileSystem * FileSystem,const FManifestBuilderConfig & Config,const FManifestDetails & Details)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499313)

<a id="sym-1499321"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 47 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPackageChunkData,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1499322"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 48 · prototype

```
DEFINE_LOG_CATEGORY(LogPackageChunkData)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1499323"></a>

## PackageChunksHelpers::GetNumDigitsRequiredForInteger

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 61 · function

```
int32 PackageChunksHelpers::GetNumDigitsRequiredForInteger(int32 Integer)
```

AST · строки 61–66

```
65 Возвращает FString::Printf(TEXT("%d"), Integer).Len()
```

<a id="sym-1499324"></a>

## PackageChunksHelpers::GetCustomChunkReferences

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 68 · function

```
TArray<FGuid> PackageChunksHelpers::GetCustomChunkReferences(const TArray<TSet<FString>> & TagSetArray,const FBuildPatchAppManifestRef & NewManifest,const TSet<FString> & PrevTagSet,const FBuildPatchAppManifestRef & PrevManifest)
```

AST · строки 68–86

```
70 Объявляет — using namespace BuildPatchServices;
71 Объявляет — TSet<FGuid> VisitedChunks;
72 Объявляет — TArray<FGuid> UniqueChunkReferences;
73 Перебор — for (const TSet<FString>& TagSet : TagSetArray)
75   Перебор — for (const FGuid& ChunkReference : CustomChunkReferencesHelpers::OrderedUniquePatchReferencesTagged(NewManifest, TagSet, PrevManifest, PrevTagSet))
77     Объявляет — bool bIsAlreadyInSet = false;
78     Вызывает VisitedChunks.Add(ChunkReference, &bIsAlreadyInSet)
79     Если (!bIsAlreadyInSet)
81       Вызывает UniqueChunkReferences.Add(ChunkReference)
85 Возвращает UniqueChunkReferences
```

<a id="sym-1499325"></a>

## PackageChunksHelpers::GetCustomChunkReferences

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 88 · function

```
TArray<FGuid> PackageChunksHelpers::GetCustomChunkReferences(const TArray<TSet<FString>> & TagSetArray,const FBuildPatchAppManifestRef & NewManifest)
```

AST · строки 88–106

```
90 Объявляет — using namespace BuildPatchServices;
91 Объявляет — TSet<FGuid> VisitedChunks;
92 Объявляет — TArray<FGuid> UniqueChunkReferences;
93 Перебор — for (const TSet<FString>& TagSet : TagSetArray)
95   Перебор — for (const FGuid& ChunkReference : CustomChunkReferencesHelpers::OrderedUniqueReferencesTagged(NewManifest, TagSet))
97     Объявляет — bool bIsAlreadyInSet = false;
98     Вызывает VisitedChunks.Add(ChunkReference, &bIsAlreadyInSet)
99     Если (!bIsAlreadyInSet)
101       Вызывает UniqueChunkReferences.Add(ChunkReference)
105 Возвращает UniqueChunkReferences
```

<a id="sym-1499326"></a>

## BuildPatchServices::ChunkDbHelpers::GetChunkDbHeaderSize

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 113 · function

```
uint32 BuildPatchServices::ChunkDbHelpers::GetChunkDbHeaderSize()
```

AST · строки 113–124

```
115 Объявляет — static const uint32 ChunkDbHeaderSize = []() { TArray<uint8> HeaderData; FMemoryWriter HeaderWriter(HeaderData); FChunkDatabaseHeader ChunkDbHeader; HeaderWriter << ChunkDbHeader; return HeaderData.Num(); }();
123 Возвращает ChunkDbHeaderSize
```

<a id="sym-1499327"></a>

## BuildPatchServices::ChunkDbHelpers::GetChunkDbHeaderSize::__anon736f41b40102

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 116 · function

```
BuildPatchServices::ChunkDbHelpers::GetChunkDbHeaderSize::__anon736f41b40102()
```

Лямбда AST · строки 116–122

```
115 Захват лямбды — []
117 Объявляет — TArray<uint8> HeaderData;
118 Объявляет — FMemoryWriter HeaderWriter(HeaderData);
119 Объявляет — FChunkDatabaseHeader ChunkDbHeader;
120 Операция — HeaderWriter << ChunkDbHeader
121 Возвращает HeaderData.Num()
```

<a id="sym-1499328"></a>

## BuildPatchServices::ChunkDbHelpers::GetPerChunkEntryHeaderSize

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 126 · function

```
uint32 BuildPatchServices::ChunkDbHelpers::GetPerChunkEntryHeaderSize()
```

AST · строки 126–138

```
128 Объявляет — static const uint32 PerEntryHeaderSize = []() { TArray<uint8> HeaderData; FMemoryWriter HeaderWriter(HeaderData); FChunkDatabaseHeader ChunkDbHeader; ChunkDbHeader.Contents.Add({ FGuid::NewGuid(), 0, 0 }); HeaderWriter << ChunkDbHeader; return HeaderData.Num() - GetChunkDbHeaderSize(); }();
137 Возвращает PerEntryHeaderSize
```

<a id="sym-1499329"></a>

## BuildPatchServices::ChunkDbHelpers::GetPerChunkEntryHeaderSize::__anon736f41b40202

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 129 · function

```
BuildPatchServices::ChunkDbHelpers::GetPerChunkEntryHeaderSize::__anon736f41b40202()
```

Лямбда AST · строки 129–136

```
128 Захват лямбды — []
130 Объявляет — TArray<uint8> HeaderData;
131 Объявляет — FMemoryWriter HeaderWriter(HeaderData);
132 Объявляет — FChunkDatabaseHeader ChunkDbHeader;
133 Вызывает ChunkDbHeader.Contents.Add({ FGuid::NewGuid(), 0, 0 })
134 Операция — HeaderWriter << ChunkDbHeader
135 Возвращает HeaderData.Num() - GetChunkDbHeaderSize()
```

<a id="sym-1499330"></a>

## BuildPatchServices::FPackageChunks::FPackageChunks

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 145 · prototype

```
BuildPatchServices::FPackageChunks::FPackageChunks(const FPackageChunksConfiguration & InConfiguration)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499342)

<a id="sym-1499331"></a>

## BuildPatchServices::FPackageChunks::~FPackageChunks

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 146 · prototype

```
BuildPatchServices::FPackageChunks::~FPackageChunks()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499345)

<a id="sym-1499332"></a>

## BuildPatchServices::FPackageChunks::Run

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 149 · prototype

```
bool BuildPatchServices::FPackageChunks::Run()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499346)

Комментарий исходника

```
IPackageChunks interface begin.
```

<a id="sym-1499333"></a>

## BuildPatchServices::FPackageChunks::HandleDownloadComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 153 · prototype

```
void BuildPatchServices::FPackageChunks::HandleDownloadComplete(int32 RequestId,const FDownloadRef & Download)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499347)

<a id="sym-1499334"></a>

## BuildPatchServices::FPackageChunks::HandleManifestComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 154 · prototype

```
void BuildPatchServices::FPackageChunks::HandleManifestComplete()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499349)

<a id="sym-1499335"></a>

## BuildPatchServices::FPackageChunks::HandleManifestSelection

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 155 · prototype

```
void BuildPatchServices::FPackageChunks::HandleManifestSelection(const IOptimisedDelta::FResultValueOrError & ResultValueOrError)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499352)

<a id="sym-1499336"></a>

## BuildPatchServices::FPackageChunks::TagsAreValid

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 156 · prototype

```
bool BuildPatchServices::FPackageChunks::TagsAreValid(const FBuildPatchAppManifestPtr & ManifestPtr,const TArray<TSet<FString>> & ProvidedTagSetArray,const FString & BuildType)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499350)

<a id="sym-1499337"></a>

## BuildPatchServices::FPackageChunks::TagsAreValid

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 157 · prototype

```
bool BuildPatchServices::FPackageChunks::TagsAreValid(const FBuildPatchAppManifestPtr & ManifestPtr,const TSet<FString> & ProvidedTagSetArray,const FString & BuildType)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499351)

<a id="sym-1499338"></a>

## BuildPatchServices::FPackageChunks::BeginPackageProcess

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 158 · prototype

```
void BuildPatchServices::FPackageChunks::BeginPackageProcess()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499353)

<a id="sym-1499339"></a>

## BuildPatchServices::FPackageChunks::OnPackageComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 159 · prototype

```
void BuildPatchServices::FPackageChunks::OnPackageComplete(bool bInSuccess)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499356)

<a id="sym-1499340"></a>

## BuildPatchServices::FPackageChunks::MakePromiseCompleteDelegate

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 162 · prototype

```
TFunction<void ()> BuildPatchServices::FPackageChunks::MakePromiseCompleteDelegate(PromiseCompleteFunc OnComplete)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499357)

<a id="sym-1499341"></a>

## BuildPatchServices::FPackageChunks::MakeOptimiseCompleteDelegate

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 165 · prototype

```
TFunction<void (const IOptimisedDelta::FResultValueOrError &)> BuildPatchServices::FPackageChunks::MakeOptimiseCompleteDelegate(OptimiseCompleteFunc OnComplete)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499360)

<a id="sym-1499342"></a>

## BuildPatchServices::FPackageChunks::FPackageChunks

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 227 · function

```
BuildPatchServices::FPackageChunks::FPackageChunks(const FPackageChunksConfiguration & InConfiguration)
```

AST · строки 227–268

```
228 Инициализирует — : Configuration(InConfiguration) , CoreTicker(FTSTicker::GetCoreTicker()) , DownloadCompleteDelegate(FDownloadCompleteDelegate::CreateRaw(this, &FPackageChunks::HandleDownloadComplete)) , DownloadProgressDelegate() , bManifestsProcessed(false) , bShouldRun(true) , bSuccess(true) , RequestIdManifestFile(INDEX_NONE) , RequestIdPrevManifestFile(INDEX_NONE) , PromiseManifestFile(MakePromiseCompleteDelegate(&FPackageChunks::HandleManifestComplete)) , PromisePrevManifestFile(MakePromiseCompleteDelegate(&FPackageChunks::HandleManifestComplete)) , FutureManifestFile(PromiseManifestFile.GetFuture()) , FuturePrevManifestFile(PromisePrevManifestFile.GetFuture()) , bUsingOptimisedDelta(false) , Platform(FPlatformFactory::Create()) , HttpManager(FHttpManagerFactory::Create()) , FileSystem(FFileSystemFactory::Create()) , Crypto(FCryptoFactory::Create()) , MessagePump(FMessagePumpFactory::Create()) , InstallerError(FInstallerErrorFactory::Create()) , DownloadSpeedRecorder(FSpeedRecorderFactory::Create()) , DiskReadSpeedRecorder(FSpeedRecorderFactory::Create()) , DiskWriteSpeedRecorder(FSpeedRecorderFactory::Create()) , ChunkDataSizeProvider(FChunkDataSizeProviderFactory::Create({})) , InstallerAnalytics(FInstallerAnalyticsFactory::Create(nullptr)) , DownloadServiceStatistics(FDownloadServiceStatisticsFactory::Create(DownloadSpeedRecorder, ChunkDataSizeProvider, InstallerAnalytics)) , DownloadService(FDownloadServiceFactory::Create(HttpManager, FileSystem, DownloadServiceStatistics, InstallerAnalytics)) , FileOperationTracker(FFileOperationTrackerFactory::Create(CoreTicker))
258 Вызывает InstallerError->RegisterForErrors([this]() { AsyncHelpers::ExecuteOnGameThread<void>([this]() { if (CloudChunkSource.IsValid()) { CloudChunkSource->Abort(); } }).Wait(); })
```

<a id="sym-1499343"></a>

## BuildPatchServices::FPackageChunks::FPackageChunks::__anon736f41b40302

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 259 · function

```
BuildPatchServices::FPackageChunks::FPackageChunks::__anon736f41b40302()
```

Лямбда AST · строки 259–267

```
258 Захват лямбды — [this]
260 Вызывает AsyncHelpers::ExecuteOnGameThread<void>([this]() { if (CloudChunkSource.IsValid()) { CloudChunkSource->Abort(); } }).Wait()
```

<a id="sym-1499344"></a>

## BuildPatchServices::FPackageChunks::FPackageChunks::__anon736f41b40302::__anon736f41b40402

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 261 · function

```
BuildPatchServices::FPackageChunks::FPackageChunks::__anon736f41b40302::__anon736f41b40402()
```

Лямбда AST · строки 261–266

```
260 Захват лямбды — [this]
262 Если (CloudChunkSource.IsValid())
264   Вызывает CloudChunkSource->Abort()
```

<a id="sym-1499345"></a>

## BuildPatchServices::FPackageChunks::~FPackageChunks

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 270 · function

```
BuildPatchServices::FPackageChunks::~FPackageChunks()
```

AST · строки 270–272

```
271 Пустое тело функции.
```

<a id="sym-1499346"></a>

## BuildPatchServices::FPackageChunks::Run

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 274 · function

```
bool BuildPatchServices::FPackageChunks::Run()
```

AST · строки 274–323

```
277 Вызывает FHttpModule::Get()
280 Записывает в bShouldRun значение bShouldRun && DownloadService->RequestFile(Configuration.ManifestFilePath, DownloadCompleteDelegate, DownloadProgressDelegate, &RequestIdManifestFile)
281 Записывает в bShouldRun значение bShouldRun && DownloadService->RequestFile(Configuration.PrevManifestFilePath, DownloadCompleteDelegate, DownloadProgressDelegate, &RequestIdPrevManifestFile)
282 Если (!bShouldRun)
284   Записывает в bSuccess значение false
288 Объявляет — double DeltaTime = 0.0;
289 Объявляет — double LastTime = FPlatformTime::Seconds();
292 Объявляет — float MainsFramerate = 100.0f;
293 Объявляет — const float MainsFrameTime = 1.0f / MainsFramerate;
296 Цикл с условием — while (bShouldRun)
299   Операция — GFrameCounter++
302   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
303   Вызывает FTSTicker::GetCoreTicker().Tick(DeltaTime)
306   Вызывает MessagePump->PumpMessages()
309   Вызывает GLog->FlushThreadedLogs()
312   Вызывает FPlatformProcess::Sleep(FMath::Max<float>(0.0f, MainsFrameTime - (FPlatformTime::Seconds() - LastTime)))
315   Объявляет — const double AppTime = FPlatformTime::Seconds();
316   Записывает в DeltaTime значение AppTime - LastTime
317   Записывает в LastTime значение AppTime
319 Вызывает GLog->FlushThreadedLogs()
322 Возвращает bSuccess
```

<a id="sym-1499347"></a>

## BuildPatchServices::FPackageChunks::HandleDownloadComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 325 · function

```
void BuildPatchServices::FPackageChunks::HandleDownloadComplete(int32 RequestId,const FDownloadRef & Download)
```

AST · строки 325–347

```
327 Объявляет — TPromise<FBuildPatchAppManifestPtr>* RelevantPromisePtr = RequestId == RequestIdManifestFile ? &PromiseManifestFile : RequestId == RequestIdPrevManifestFile ? &PromisePrevManifestFile : nullptr;
328 Если (RelevantPromisePtr != nullptr)
330   Если (Download->ResponseSuccessful())
332     Вызывает Async(EAsyncExecution::ThreadPool, [Download, RelevantPromisePtr]() { FBuildPatchAppManifestPtr DownloadedManifest = MakeShareable(new FBuildPatchAppManifest()); if (!DownloadedManifest->DeserializeFromData(Download->GetData())) { DownloadedManifest.Reset(); } RelevantPromisePtr->SetValue(DownloadedManifest); })
342   Иначе
344     Вызывает RelevantPromisePtr->SetValue(FBuildPatchAppManifestPtr())
```

<a id="sym-1499348"></a>

## BuildPatchServices::FPackageChunks::HandleDownloadComplete::__anon736f41b40502

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 333 · function

```
BuildPatchServices::FPackageChunks::HandleDownloadComplete::__anon736f41b40502()
```

Лямбда AST · строки 333–340

```
332 Захват лямбды — [Download, RelevantPromisePtr]
334 Объявляет — FBuildPatchAppManifestPtr DownloadedManifest = MakeShareable(new FBuildPatchAppManifest());
335 Если (!DownloadedManifest->DeserializeFromData(Download->GetData()))
337   Вызывает DownloadedManifest.Reset()
339 Вызывает RelevantPromisePtr->SetValue(DownloadedManifest)
```

<a id="sym-1499349"></a>

## BuildPatchServices::FPackageChunks::HandleManifestComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 349 · function

```
void BuildPatchServices::FPackageChunks::HandleManifestComplete()
```

AST · строки 349–393

```
351 Объявляет — const bool bBothManifestsReady = FutureManifestFile.IsReady() && FuturePrevManifestFile.IsReady();
352 Если (bBothManifestsReady && !bManifestsProcessed)
354   Записывает в bManifestsProcessed значение true
355   Записывает в Manifest значение FutureManifestFile.Get()
356   Записывает в PrevManifest значение FuturePrevManifestFile.Get()
358   Если (Manifest.IsValid() == false)
360     Вызывает UE_LOGF(LogPackageChunkData, Error, "Could not download ManifestFilePath from %ls.", *Configuration.ManifestFilePath)
361     Записывает в bSuccess значение false
362     Записывает в bShouldRun значение false
365   Если (Configuration.PrevManifestFilePath.IsEmpty() == false && PrevManifest.IsValid() == false)
367     Вызывает UE_LOGF(LogPackageChunkData, Error, "Could not download PrevManifestFilePath from %ls.", *Configuration.PrevManifestFilePath)
368     Записывает в bSuccess значение false
369     Записывает в bShouldRun значение false
372   Если ((Manifest.IsValid() && !Configuration.bIgnoreManifestFileInvalidTags && !TagsAreValid(Manifest, Configuration.TagSetArray, TEXT("build"))) || (PrevManifest.IsValid() && !Configuration.bIgnorePrevManifestFileInvalidTags && !TagsAreValid(PrevManifest, Configuration.PrevTagSet, TEXT("previous build"))))
375     Записывает в bSuccess значение false
376     Записывает в bShouldRun значение false
379   Если (bSuccess)
382     Объявляет — FOptimisedDeltaConfiguration OptimisedDeltaConfiguration(Manifest.ToSharedRef());
383     Записывает в OptimisedDeltaConfiguration.SourceManifest значение PrevManifest
384     Записывает в OptimisedDeltaConfiguration.DeltaPolicy значение Configuration.FeatureLevel >= EFeatureLevel::FirstOptimisedDelta ? EDeltaPolicy::TryFetchContinueWithout : EDeltaPolicy::Skip
385     Записывает в OptimisedDeltaConfiguration.DeltaFilenameTrailer значение Configuration.DeltaFilenameTrailer
386     Объявляет — TSharedRef<IUriProvider, ESPMode::ThreadSafe> UriProvider = FUriProviderFactory::Create(MessagePump.Get(), { FPaths::GetPath(Configuration.ManifestFilePath) });
387     Объявляет — FOptimisedDeltaDependencies OptimisedDeltaDependencies(MoveTemp(UriProvider));
388     Записывает в OptimisedDeltaDependencies.DownloadService значение DownloadService.Get()
389     Записывает в OptimisedDeltaDependencies.OnComplete значение MakeOptimiseCompleteDelegate(&FPackageChunks::HandleManifestSelection)
390     Записывает в OptimisedDelta значение FOptimisedDeltaFactory::Create(OptimisedDeltaConfiguration, MoveTemp(OptimisedDeltaDependencies))
```

<a id="sym-1499350"></a>

## BuildPatchServices::FPackageChunks::TagsAreValid

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 395 · function

```
bool BuildPatchServices::FPackageChunks::TagsAreValid(const FBuildPatchAppManifestPtr & ManifestPtr,const TArray<TSet<FString>> & ProvidedTagSetArray,const FString & BuildType)
```

AST · строки 395–403

```
397 Объявляет — TSet<FString> ProvidedTags;
398 Перебор — for (const TSet<FString>& ProvidedTagSet : ProvidedTagSetArray)
400   Вызывает ProvidedTags.Append(ProvidedTagSet)
402 Возвращает TagsAreValid(ManifestPtr, ProvidedTags, BuildType)
```

<a id="sym-1499351"></a>

## BuildPatchServices::FPackageChunks::TagsAreValid

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 405 · function

```
bool BuildPatchServices::FPackageChunks::TagsAreValid(const FBuildPatchAppManifestPtr & ManifestPtr,const TSet<FString> & ProvidedTagSet,const FString & BuildType)
```

AST · строки 405–428

```
407 Объявляет — bool bTagsAreValid = true;
408 Объявляет — TArray<FString> UnknownManifestTags;
410 Объявляет — TSet<FString> ValidTagSet;
411 Вызывает ManifestPtr->GetFileTagList(ValidTagSet)
412 Перебор — for (const FString& ProvidedTag : ProvidedTagSet)
414   Если (!ValidTagSet.Contains(ProvidedTag))
416     Вызывает UnknownManifestTags.Add(ProvidedTag)
417     Записывает в bTagsAreValid значение false
421 Если (!bTagsAreValid)
423   Вызывает UE_LOGF(LogPackageChunkData, Error, "The provided tags were invalid for the %ls: %ls", *BuildType, *FString::Join(UnknownManifestTags, TEXT(",")))
424   Вызывает UE_LOGF(LogPackageChunkData, Error, "Valid tags for the %ls are: %ls", *BuildType, *FString::Join(ValidTagSet.Array(), TEXT(",")))
427 Возвращает bTagsAreValid
```

<a id="sym-1499352"></a>

## BuildPatchServices::FPackageChunks::HandleManifestSelection

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 430 · function

```
void BuildPatchServices::FPackageChunks::HandleManifestSelection(const IOptimisedDelta::FResultValueOrError & ResultValueOrError)
```

AST · строки 430–442

```
432 Объявляет — FBuildPatchAppManifestPtr DeltaManifest = ResultValueOrError.IsValid() ? ResultValueOrError.GetValue() : nullptr;
433 Записывает в bUsingOptimisedDelta значение Manifest.Get() != DeltaManifest.Get()
434 Если (DeltaManifest.IsValid())
436   Записывает в Manifest значение DeltaManifest
438 Вызывает ManifestSet.Reset(FBuildManifestSetFactory::Create({ FInstallerAction::MakeInstall(Manifest.ToSharedRef()) }))
439 Вызывает FileOperationTracker->OnManifestSelection(ManifestSet.Get())
440 Вызывает ChunkDataSizeProvider->AddManifestData(Manifest)
441 Вызывает BeginPackageProcess()
```

<a id="sym-1499353"></a>

## BuildPatchServices::FPackageChunks::BeginPackageProcess

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 444 · function

```
void BuildPatchServices::FPackageChunks::BeginPackageProcess()
```

AST · строки 444–662

```
446 Объявляет — const TCHAR* StandardExtension = TEXT(".chunkdb");
447 Объявляет — const TCHAR* DeltaExtension = TEXT(".delta.chunkdb");
448 Объявляет — const TCHAR* ChunkDbExtension = bUsingOptimisedDelta ? DeltaExtension : StandardExtension;
450 Объявляет — TArray<TSet<FString>> TagSetArray;
451 Объявляет — TSet<FString> PrevTagSet;
454 Если (Configuration.TagSetArray.Num() == 0)
456   Вызывает TagSetArray.AddDefaulted()
457   Вызывает Manifest->GetFileTagList(TagSetArray.Last())
459 Иначе
461   Записывает в TagSetArray значение Configuration.TagSetArray
463 Вызывает TagSetLookupTable.AddDefaulted(TagSetArray.Num())
466 Если (PrevManifest.IsValid())
469   Если (Configuration.PrevTagSet.Num() == 0)
471     Вызывает PrevManifest->GetFileTagList(PrevTagSet)
473   Иначе
475     Записывает в PrevTagSet значение Configuration.PrevTagSet
477   Вызывает ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(PackageChunksHelpers::GetCustomChunkReferences(TagSetArray, Manifest.ToSharedRef(), PrevTagSet, PrevManifest.ToSharedRef())))
479 Иначе
481   Вызывает ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(PackageChunksHelpers::GetCustomChunkReferences(TagSetArray, Manifest.ToSharedRef())))
485 Объявляет — const uint64 ChunkDbHeaderSize = ChunkDbHelpers::GetChunkDbHeaderSize();
486 Объявляет — const uint64 PerEntryHeaderSize = ChunkDbHelpers::GetPerChunkEntryHeaderSize();
487 Объявляет — TArray<FGuid> FullDataSetArray;
488 Вызывает ChunkReferenceTracker->CopyOutOrderedUseList(FullDataSetArray)
489 Объявляет — TSet<FGuid> FullDataSet(MoveTemp(FullDataSetArray));
490 Если (FullDataSet.Num() > 0)
493   Объявляет — int32 NumSetsWithData = 0;
494   Объявляет — TArray<TSet<FGuid>> TaggedDataSets;
495   Объявляет — TSet<FGuid> VisitedChunks;
496   Перебор — for (const TSet<FString>& TagSet : TagSetArray)
498     Объявляет — TSet<FGuid> TaggedChunks;
499     Объявляет — TSet<FString> TaggedFiles;
500     Вызывает Manifest->GetTaggedFileList(TagSet, TaggedFiles)
501     Вызывает Manifest->GetChunksRequiredForFiles(TaggedFiles, TaggedChunks)
502     Записывает в TaggedChunks значение TaggedChunks.Intersect(FullDataSet).Difference(VisitedChunks)
503     Если (TaggedChunks.Num() > 0)
505       Операция — ++NumSetsWithData
506       Вызывает VisitedChunks.Append(TaggedChunks)
508     Вызывает TaggedDataSets.Add(MoveTemp(TaggedChunks))
510   Объявляет — const int32 NumDigitsForTagSets = NumSetsWithData > 1 ? PackageChunksHelpers::GetNumDigitsRequiredForInteger(TaggedDataSets.Num()) : 0;
512   Цикл — for (int32 ChunkDbTagSetIdx = 0; ChunkDbTagSetIdx < TaggedDataSets.Num(); ++ChunkDbTagSetIdx)
514     Если (TaggedDataSets[ChunkDbTagSetIdx].Num() > 0)
516       Объявляет — const int32 FirstChunkDbFileIdx = ChunkDbFiles.Num();
517       Объявляет — int32 ChunkDbPartCount = 0;
518       Объявляет — int32 CurrentChunkDbFileIdx = FirstChunkDbFileIdx - 1;
521       Объявляет — uint64 AvailableFileSize = 0;
522       Перебор — for (const FGuid& DataId : TaggedDataSets[ChunkDbTagSetIdx])
524         Объявляет — const uint64 DataSize = Manifest->GetDataSize(DataId) + PerEntryHeaderSize;
525         Если (AvailableFileSize < DataSize && ((CurrentChunkDbFileIdx < FirstChunkDbFileIdx) || (ChunkDbFiles[CurrentChunkDbFileIdx].DataList.Num() > 0)))
528           Вызывает ChunkDbFiles.AddDefaulted()
529           Операция — ++ChunkDbPartCount
530           Операция — ++CurrentChunkDbFileIdx
531           Записывает в AvailableFileSize значение Configuration.MaxOutputFileSize - ChunkDbHeaderSize
532           Вызывает TagSetLookupTable[ChunkDbTagSetIdx].Add(CurrentChunkDbFileIdx)
535         Вызывает ChunkDbFiles[CurrentChunkDbFileIdx].DataList.Add(DataId)
536         Если (AvailableFileSize > DataSize)
538           Обновляет AvailableFileSize операцией -= с DataSize
540         Иначе
542           Записывает в AvailableFileSize значение 0
547       Если (ChunkDbPartCount > 1)
550         Объявляет — FString FilenameFmt = Configuration.OutputFile;
551         Вызывает FilenameFmt.RemoveFromEnd(DeltaExtension)
552         Вызывает FilenameFmt.RemoveFromEnd(StandardExtension)
553         Если (NumDigitsForTagSets > 0)
555           Обновляет FilenameFmt операцией += с FString::Printf(TEXT(".tagset%0*d"), NumDigitsForTagSets, ChunkDbTagSetIdx + 1)
559         Объявляет — const int32 NumDigitsForParts = PackageChunksHelpers::GetNumDigitsRequiredForInteger(ChunkDbPartCount);
560         Цикл — for (int32 ChunkDbFileIdx = FirstChunkDbFileIdx; ChunkDbFileIdx < ChunkDbFiles.Num(); ++ChunkDbFileIdx)
562           Записывает в ChunkDbFiles[ChunkDbFileIdx].DatabaseFilename значение FString::Printf(TEXT("%s.part%0*d%s"), *FilenameFmt, NumDigitsForParts, (ChunkDbFileIdx - FirstChunkDbFileIdx) + 1, ChunkDbExtension)
565       Иначе
565         Если (ChunkDbPartCount == 1)
568           Объявляет — FString FilenameFmt = Configuration.OutputFile;
569           Вызывает FilenameFmt.RemoveFromEnd(DeltaExtension)
570           Вызывает FilenameFmt.RemoveFromEnd(StandardExtension)
572           Вызывает FilenameFmt.ReplaceInline(TEXT("%"), TEXT("%%"))
573           Если (NumDigitsForTagSets > 0)
575             Обновляет FilenameFmt операцией += с FString::Printf(TEXT(".tagset%0*d"), NumDigitsForTagSets, ChunkDbTagSetIdx + 1)
577           Обновляет FilenameFmt операцией += с ChunkDbExtension
578           Записывает в ChunkDbFiles[CurrentChunkDbFileIdx].DatabaseFilename значение FilenameFmt
583   Записывает в CloudSourceSharedContext значение FBuildInstallerSharedContextFactory::Create(TEXT("PackageChunks"))
584   Вызывает CloudSourceSharedContext->PreallocateThreads(1)
587   Объявляет — FCloudSourceConfig CloudSourceConfig({ Configuration.CloudDir });
588   Записывает в CloudSourceConfig.bBeginDownloadsOnFirstGet значение false
589   Записывает в CloudSourceConfig.MaxRetryCount значение 30
592   Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ChunkRetries"), CloudSourceConfig.MaxRetryCount, GEngineIni)
593   Записывает в CloudSourceConfig.MaxRetryCount значение FMath::Clamp<int32>(CloudSourceConfig.MaxRetryCount, -1, 1000)
596   Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("RetriesToEnableVerbose"), CloudSourceConfig.RetriesToEnableVerbose, GEngineIni)
597   Записывает в CloudSourceConfig.RetriesToEnableVerbose значение FMath::Clamp<int32>(CloudSourceConfig.RetriesToEnableVerbose, 0, 1000)
598   Записывает в CloudSourceConfig.SharedContext значение CloudSourceSharedContext.Get()
600   Объявляет — TUniquePtr<FStatsCollector> StatsCollector(FStatsCollectorFactory::Create());
601   Объявляет — TUniquePtr<ICloudChunkSourceStat> CloudChunkSourceStat(FCloudChunkSourceStatFactory::Create(StatsCollector.Get()));
602   Объявляет — FChunkDataSerializationConfig ChunkDataSerializationConfig;
606   Объявляет — const int32 CloudStoreId = 0;
607   Вызывает MemoryChunkStoreStatistics.Reset(FMemoryChunkStoreStatisticsFactory::Create( FileOperationTracker.Get()))
609   Вызывает CloudChunkSourceStatistics.Reset(FCloudChunkSourceStatisticsFactory::Create( InstallerAnalytics.Get(), &BuildProgress, FileOperationTracker.Get()))
613   Вызывает FileConstructorStatistics.Reset(FFileConstructorStatisticsFactory::Create( DiskReadSpeedRecorder.Get(), DiskWriteSpeedRecorder.Get(), &BuildProgress, FileOperationTracker.Get()))
618   Вызывает ChunkDataSerialization.Reset(FChunkDataSerializationFactory::Create( FileSystem.Get(), Crypto.Get(), ChunkDataSerializationConfig))
620   Вызывает MemoryEvictionPolicy.Reset(FChunkEvictionPolicyFactory::Create( ChunkReferenceTracker.Get()))
622   Вызывает CloudChunkStore.Reset(FMemoryChunkStoreFactory::Create( 512, MemoryEvictionPolicy.Get(), nullptr, MemoryChunkStoreStatistics.Get(), nullptr))
628   Вызывает DownloadConnectionCount.Reset(FDownloadConnectionCountFactory::Create(FDownloadConnectionCountConfig(), DownloadServiceStatistics.Get()))
629   Вызывает CloudChunkSource.Reset(FCloudChunkSourceFactory::Create( CloudSourceConfig, Platform.Get(), CloudChunkStore.Get(), DownloadService.Get(), ChunkReferenceTracker.Get(), ChunkDataSerialization.Get(), MessagePump.Get(), InstallerError.Get(), DownloadConnectionCount.Get(), CloudChunkSourceStatistics.Get(), ManifestSet.Get(), FullDataSet))
644   Объявляет — FChunkDbWriterConfig ChunkDbWriterConfig(ChunkDbFiles);
645   Вызывает ChunkDatabaseWriter.Reset(FChunkDatabaseWriterFactory::Create( ChunkDbWriterConfig, CloudChunkSource.Get(), FileSystem.Get(), InstallerError.Get(), ChunkReferenceTracker.Get(), ChunkDataSerialization.Get(), FileConstructorStatistics.Get(), [](float) {}, [this](bool bInSuccess) { OnPackageComplete(bInSuccess); }))
657 Иначе
659   Вызывает UE_LOGF(LogPackageChunkData, Log, "No chunks were necessary for the provided manifest(s) and tagset(s). No chunkdb files were created.")
660   Вызывает OnPackageComplete(true)
```

<a id="sym-1499354"></a>

## BuildPatchServices::FPackageChunks::BeginPackageProcess::__anon736f41b40602

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 653 · function

```
BuildPatchServices::FPackageChunks::BeginPackageProcess::__anon736f41b40602(float)
```

Лямбда AST · строки 653–653

```
653 Захват лямбды — []
653 Пустое тело функции.
```

<a id="sym-1499355"></a>

## BuildPatchServices::FPackageChunks::BeginPackageProcess::__anon736f41b40702

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 654 · function

```
BuildPatchServices::FPackageChunks::BeginPackageProcess::__anon736f41b40702(bool bInSuccess)
```

Лямбда AST · строки 654–654

```
654 Захват лямбды — [this]
654 Вызывает OnPackageComplete(bInSuccess)
```

<a id="sym-1499356"></a>

## BuildPatchServices::FPackageChunks::OnPackageComplete

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 664 · function

```
void BuildPatchServices::FPackageChunks::OnPackageComplete(bool bInSuccess)
```

AST · строки 664–718

```
666 Записывает в bSuccess значение bSuccess && bInSuccess
669 Если (InstallerError->HasError())
671   Вызывает UE_LOGF(LogPackageChunkData, Error, "%ls: %ls", *InstallerError->GetErrorCode(), *InstallerError->GetErrorText().BuildSourceString())
672   Записывает в bSuccess значение false
674 Иначе
676   Вызывает UE_LOGF(LogPackageChunkData, Log, "Downloaded %ls at %ls/sec.", *FText::AsMemory(DownloadServiceStatistics->GetBytesDownloaded(), EMemoryUnitStandard::IEC).ToString(), *FText::AsMemory(DownloadSpeedRecorder->GetAverageSpeed(TNumericLimits<float>::Max()), EMemoryUnitStandard::IEC).ToString())
680 Если (bSuccess && Configuration.ResultDataFilePath.IsEmpty() == false)
682   Объявляет — FString JsonOutput;
683   Объявляет — TSharedRef<FPackageChunksJsonWriter> Writer = FPackageChunksJsonWriterFactory::Create(&JsonOutput);
684   Вызывает Writer->WriteObjectStart()
686   Вызывает Writer->WriteArrayStart(TEXT("ChunkDbFilePaths"))
687   Перебор — for (const FChunkDatabaseFile& ChunkDbFile : ChunkDbFiles)
689     Вызывает Writer->WriteValue(ChunkDbFile.DatabaseFilename)
691   Вызывает Writer->WriteArrayEnd()
692   Если (Configuration.TagSetArray.Num() > 0)
694     Вызывает Writer->WriteArrayStart(TEXT("TagSetLookupTable"))
695     Перебор — for (const TArray<int32>& TagSetLookup : TagSetLookupTable)
697       Вызывает Writer->WriteArrayStart()
698       Перебор — for (const int32& ChunkDbFileIdx : TagSetLookup)
700         Вызывает Writer->WriteValue(ChunkDbFileIdx)
702       Вызывает Writer->WriteArrayEnd()
704     Вызывает Writer->WriteArrayEnd()
707   Вызывает Writer->WriteObjectEnd()
708   Вызывает Writer->Close()
709   Записывает в bSuccess значение FFileHelper::SaveStringToFile(JsonOutput, *Configuration.ResultDataFilePath)
710   Если (!bSuccess)
712     Вызывает UE_LOGF(LogPackageChunkData, Error, "Could not save output to %ls", *Configuration.ResultDataFilePath)
717 Записывает в bShouldRun значение false
```

<a id="sym-1499357"></a>

## BuildPatchServices::FPackageChunks::MakePromiseCompleteDelegate

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 720 · function

```
TFunction<void ()> BuildPatchServices::FPackageChunks::MakePromiseCompleteDelegate(PromiseCompleteFunc OnComplete)
```

AST с фрагментами · строки 720–725

```
722 Объявляет — TFunction<void()> OnCompleteDelegate = [this, OnComplete]() { (this->*OnComplete)(); };
723 Объявляет — TFunction<void()> GameThreadWrapper = [OnCompleteDelegate]() { AsyncHelpers::ExecuteOnGameThread<void>(OnCompleteDelegate); };
724 Возвращает GameThreadWrapper
```

<a id="sym-1499358"></a>

## BuildPatchServices::FPackageChunks::MakePromiseCompleteDelegate::__anon736f41b40802

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 722 · function

```
BuildPatchServices::FPackageChunks::MakePromiseCompleteDelegate::__anon736f41b40802()
```

Лямбда AST с фрагментами · строки 722–722

```
722 Захват лямбды — [this, OnComplete]
722 Вызывает (this->*OnComplete)()
```

<a id="sym-1499359"></a>

## BuildPatchServices::FPackageChunks::MakePromiseCompleteDelegate::__anon736f41b40902

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 723 · function

```
BuildPatchServices::FPackageChunks::MakePromiseCompleteDelegate::__anon736f41b40902()
```

Лямбда AST · строки 723–723

```
723 Захват лямбды — [OnCompleteDelegate]
723 Вызывает AsyncHelpers::ExecuteOnGameThread<void>(OnCompleteDelegate)
```

<a id="sym-1499360"></a>

## BuildPatchServices::FPackageChunks::MakeOptimiseCompleteDelegate

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 727 · function

```
TFunction<void (const IOptimisedDelta::FResultValueOrError &)> BuildPatchServices::FPackageChunks::MakeOptimiseCompleteDelegate(OptimiseCompleteFunc OnComplete)
```

AST с фрагментами · строки 727–737

```
729 Объявляет — TFunction<void(const IOptimisedDelta::FResultValueOrError&)> GameThreadWrapper = [this, OnComplete](const IOptimisedDelta::FResultValueOrError& Result) { // This is boiler plate overcoming IOptimisedDelta::FResultValueOrError being non-copyable, and interface between async thread and main game thread. TSharedPtr<IOptimisedDelta::FResultValueOrError> NewResult = Result.IsValid() ? MakeShared<IOptimisedDelta::FResultValueOrError>(MakeValue(Result.GetValue())) : MakeShared<IOptimisedDelta::FResultValueOrError>(MakeError(Result.GetError())); TFunction<void()> OnCompleteDelegate = [this, OnComplete, NewResult = MoveTemp(NewResult)]() { (this->*OnComplete)(*NewResult); }; AsyncHelpers::ExecuteOnGameThread<void>(OnCompleteDelegate); };
736 Возвращает GameThreadWrapper
```

<a id="sym-1499361"></a>

## BuildPatchServices::FPackageChunks::MakeOptimiseCompleteDelegate::__anon736f41b40a02

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 730 · function

```
BuildPatchServices::FPackageChunks::MakeOptimiseCompleteDelegate::__anon736f41b40a02(const IOptimisedDelta::FResultValueOrError& Result)
```

Лямбда AST с фрагментами · строки 730–735

```
729 Захват лямбды — [this, OnComplete]
732 Объявляет — TSharedPtr<IOptimisedDelta::FResultValueOrError> NewResult = Result.IsValid() ? MakeShared<IOptimisedDelta::FResultValueOrError>(MakeValue(Result.GetValue())) : MakeShared<IOptimisedDelta::FResultValueOrError>(MakeError(Result.GetError()));
733 Объявляет — TFunction<void()> OnCompleteDelegate = [this, OnComplete, NewResult = MoveTemp(NewResult)]() { (this->*OnComplete)(*NewResult); };
734 Вызывает AsyncHelpers::ExecuteOnGameThread<void>(OnCompleteDelegate)
```

<a id="sym-1499362"></a>

## BuildPatchServices::FPackageChunks::MakeOptimiseCompleteDelegate::__anon736f41b40a02::__anon736f41b40b02

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 733 · function

```
BuildPatchServices::FPackageChunks::MakeOptimiseCompleteDelegate::__anon736f41b40a02::__anon736f41b40b02()
```

Лямбда AST с фрагментами · строки 733–733

```
733 Захват лямбды — [this, OnComplete, NewResult = MoveTemp(NewResult)]
733 Вызывает (this->*OnComplete)(*NewResult)
```

<a id="sym-1499363"></a>

## BuildPatchServices::FPackageChunksFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.cpp, строка 739 · function

```
IPackageChunks * BuildPatchServices::FPackageChunksFactory::Create(const FPackageChunksConfiguration & Configuration)
```

AST · строки 739–742

```
741 Возвращает new FPackageChunks(Configuration)
```

<a id="sym-1499364"></a>

## BuildPatchServices::ChunkDbHelpers::GetChunkDbHeaderSize

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.h, строка 12 · prototype

```
uint32 BuildPatchServices::ChunkDbHelpers::GetChunkDbHeaderSize()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499326)

<a id="sym-1499365"></a>

## BuildPatchServices::ChunkDbHelpers::GetPerChunkEntryHeaderSize

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.h, строка 13 · prototype

```
uint32 BuildPatchServices::ChunkDbHelpers::GetPerChunkEntryHeaderSize()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499328)

<a id="sym-1499366"></a>

## BuildPatchServices::IPackageChunks::~IPackageChunks

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.h, строка 19 · prototype

```
BuildPatchServices::IPackageChunks::~IPackageChunks()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499367"></a>

## BuildPatchServices::IPackageChunks::Run

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.h, строка 20 · prototype

```
bool BuildPatchServices::IPackageChunks::Run()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499368"></a>

## BuildPatchServices::FPackageChunksFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Generation/PackageChunkData.h, строка 26 · prototype

```
IPackageChunks * BuildPatchServices::FPackageChunksFactory::Create(const FPackageChunksConfiguration & Configuration)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499363)

<a id="sym-1499369"></a>

## BuildPatchServices::TMatchingType::GetIdentification

Source/Runtime/Online/BuildPatchServices/Private/Generation/RegexFind.h, строка 17 · function

```
const FString & BuildPatchServices::TMatchingType::GetIdentification()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static const FString Identification{ T::CharIdentification };
20 Возвращает Identification
```

<a id="sym-1499370"></a>

## BuildPatchServices::TMatchingType::StartsWithIdentification

Source/Runtime/Online/BuildPatchServices/Private/Generation/RegexFind.h, строка 23 · function

```
bool BuildPatchServices::TMatchingType::StartsWithIdentification(const FString & String)
```

AST · строки 23–26

```
25 Возвращает String.StartsWith(GetIdentification())
```

<a id="sym-1499371"></a>

## BuildPatchServices::TMatchingType::EndsWithQuote

Source/Runtime/Online/BuildPatchServices/Private/Generation/RegexFind.h, строка 28 · function

```
bool BuildPatchServices::TMatchingType::EndsWithQuote(const FString & String)
```

AST · строки 28–31

```
30 Возвращает String.EndsWith(TEXT("\""))
```

<a id="sym-1499372"></a>

## BuildPatchServices::TMatchingType::IsPattern

Source/Runtime/Online/BuildPatchServices/Private/Generation/RegexFind.h, строка 33 · function

```
bool BuildPatchServices::TMatchingType::IsPattern(const FString & String)
```

AST · строки 33–36

```
35 Возвращает StartsWithIdentification(String) && EndsWithQuote(String)
```

<a id="sym-1499373"></a>

## BuildPatchServices::TMatchingType::ExtractPattern

Source/Runtime/Online/BuildPatchServices/Private/Generation/RegexFind.h, строка 38 · function

```
FString BuildPatchServices::TMatchingType::ExtractPattern(const FString & String)
```

AST · строки 38–41

```
40 Возвращает String.Mid(GetIdentification().Len(), String.Len() - GetIdentification().Len() - 1)
```

<a id="sym-1499374"></a>

## BuildPatchServices::TMatchingType::Match

Source/Runtime/Online/BuildPatchServices/Private/Generation/RegexFind.h, строка 43 · function

```
bool BuildPatchServices::TMatchingType::Match(const FString & Pattern,const FString & Value)
```

AST · строки 43–47

```
45 Объявляет — FString ActualPattern = ExtractPattern(Pattern);
46 Возвращает T::PatternMatch(ActualPattern, Value)
```

<a id="sym-1499375"></a>

## BuildPatchServices::FRegexPatternType::PatternMatch

Source/Runtime/Online/BuildPatchServices/Private/Generation/RegexFind.h, строка 54 · function

```
bool BuildPatchServices::FRegexPatternType::PatternMatch(const FString & Pattern,const FString & Value)
```

AST · строки 54–59

```
56 Объявляет — const FRegexPattern KeyPattern(Pattern);
57 Объявляет — FRegexMatcher NameRegexMatcher(KeyPattern, *Value);
58 Возвращает NameRegexMatcher.FindNext()
```

<a id="sym-1499376"></a>

## BuildPatchServices::FWildcardPatternType::PatternMatch

Source/Runtime/Online/BuildPatchServices/Private/Generation/RegexFind.h, строка 66 · function

```
bool BuildPatchServices::FWildcardPatternType::PatternMatch(const FString & Pattern,const FString & Value)
```

AST · строки 66–70

```
68 Объявляет — const FWildcardString WildcardString(Pattern);
69 Возвращает WildcardString.IsMatch(*Value)
```

<a id="sym-1499377"></a>

## BuildPatchServices::FRegexFinder::StartsLikePattern

Source/Runtime/Online/BuildPatchServices/Private/Generation/RegexFind.h, строка 75 · function

```
bool BuildPatchServices::FRegexFinder::StartsLikePattern(const FString & Pattern)
```

AST · строки 75–78

```
77 Возвращает FRegexPatternType::StartsWithIdentification(Pattern) || FWildcardPatternType::StartsWithIdentification(Pattern)
```

<a id="sym-1499378"></a>

## BuildPatchServices::FRegexFinder::EndsWithQuote

Source/Runtime/Online/BuildPatchServices/Private/Generation/RegexFind.h, строка 80 · function

```
bool BuildPatchServices::FRegexFinder::EndsWithQuote(const FString & Pattern)
```

AST · строки 80–83

```
82 Возвращает FRegexPatternType::EndsWithQuote(Pattern) || FWildcardPatternType::EndsWithQuote(Pattern)
```

<a id="sym-1499379"></a>

## BuildPatchServices::FRegexFinder::IsPattern

Source/Runtime/Online/BuildPatchServices/Private/Generation/RegexFind.h, строка 85 · function

```
bool BuildPatchServices::FRegexFinder::IsPattern(const FString & Pattern)
```

AST · строки 85–88

```
87 Возвращает FRegexPatternType::IsPattern(Pattern) || FWildcardPatternType::IsPattern(Pattern)
```

<a id="sym-1499380"></a>

## BuildPatchServices::FRegexFinder::Match

Source/Runtime/Online/BuildPatchServices/Private/Generation/RegexFind.h, строка 90 · function

```
bool BuildPatchServices::FRegexFinder::Match(const FString & Pattern,const FString & Value)
```

AST · строки 90–103

```
92 Если (FRegexPatternType::IsPattern(Pattern))
94   Возвращает FRegexPatternType::Match(Pattern, Value)
97 Если (FWildcardPatternType::IsPattern(Pattern))
99   Возвращает FWildcardPatternType::Match(Pattern, Value)
102 Возвращает false
```

<a id="sym-1499381"></a>

## BuildPatchServices::FRegexFinder::Match

Source/Runtime/Online/BuildPatchServices/Private/Generation/RegexFind.h, строка 105 · function

```
bool BuildPatchServices::FRegexFinder::Match(const FString & Pattern,const TSet<FString> & Set)
```

AST · строки 105–108

```
107 Возвращает Algo::AnyOf(Set, [&Pattern](const FString& Item) { return Match(Item, Pattern); })
```

<a id="sym-1499382"></a>

## BuildPatchServices::FRegexFinder::Match::__anon24ae96d60102

Source/Runtime/Online/BuildPatchServices/Private/Generation/RegexFind.h, строка 107 · function

```
BuildPatchServices::FRegexFinder::Match::__anon24ae96d60102(const FString& Item)
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [&Pattern]
107 Возвращает Match(Item, Pattern)
```

<a id="sym-1499383"></a>

## BuildPatchServices::RegexFind

Source/Runtime/Online/BuildPatchServices/Private/Generation/RegexFind.h, строка 112 · function

```
TArray<const T * > BuildPatchServices::RegexFind(const FString & Name,const TMap<FString,T> & Map)
```

AST · строки 112–123

```
114 Объявляет — TArray<const T*> AllItems;
115 Перебор — for (const TPair<FString, T>& Item : Map)
117   Если (FRegexFinder::Match(Item.Key, Name))
119     Вызывает AllItems.Add(&Item.Value)
122 Возвращает AllItems
```

<a id="sym-1499384"></a>

## BuildPatchServices::FBuildPatchInstallerAction::FBuildPatchInstallerAction

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 37 · function

```
BuildPatchServices::FBuildPatchInstallerAction::FBuildPatchInstallerAction(const FInstallerAction & InInstallerAction)
```

AST · строки 37–56

```
38 Инициализирует — : InstallerAction(InInstallerAction) , CurrentManifest(StaticCastSharedPtr<FBuildPatchAppManifest>(InstallerAction.TryGetCurrentManifest())) , InstallManifest(StaticCastSharedPtr<FBuildPatchAppManifest>(InstallerAction.TryGetInstallManifest()))
44 Записывает в InstallTags значение InstallerAction.GetInstallTags()
45 Если (InstallTags.Num() == 0)
47   Вызывает GetInstallOrCurrentManifest().GetFileTagList(InstallTags)
50 Вызывает InstallTags.Add(TEXT(""))
52 Если (InstallManifest.IsValid())
54   Вызывает InstallManifest->GetTaggedFileList(InstallTags, TaggedFiles)
```

<a id="sym-1499385"></a>

## BuildPatchServices::FBuildPatchInstallerAction::IsInstall

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 58 · function

```
bool BuildPatchServices::FBuildPatchInstallerAction::IsInstall() const
```

Возвращает результат InstallerAction.IsInstall без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает InstallerAction.IsInstall()
```

<a id="sym-1499386"></a>

## BuildPatchServices::FBuildPatchInstallerAction::IsUpdate

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 59 · function

```
bool BuildPatchServices::FBuildPatchInstallerAction::IsUpdate() const
```

Возвращает результат InstallerAction.IsUpdate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает InstallerAction.IsUpdate()
```

<a id="sym-1499387"></a>

## BuildPatchServices::FBuildPatchInstallerAction::IsRepair

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 60 · function

```
bool BuildPatchServices::FBuildPatchInstallerAction::IsRepair() const
```

Возвращает результат InstallerAction.IsRepair без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает InstallerAction.IsRepair()
```

<a id="sym-1499388"></a>

## BuildPatchServices::FBuildPatchInstallerAction::IsVerifyOnly

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 61 · function

```
bool BuildPatchServices::FBuildPatchInstallerAction::IsVerifyOnly() const
```

Возвращает результат InstallerAction.IsVerifyOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает InstallerAction.IsVerifyOnly()
```

<a id="sym-1499389"></a>

## BuildPatchServices::FBuildPatchInstallerAction::IsUninstall

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 62 · function

```
bool BuildPatchServices::FBuildPatchInstallerAction::IsUninstall() const
```

Возвращает результат InstallerAction.IsUninstall без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает InstallerAction.IsUninstall()
```

<a id="sym-1499390"></a>

## BuildPatchServices::FBuildPatchInstallerAction::GetInstallTags

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 63 · function

```
const TSet<FString> & BuildPatchServices::FBuildPatchInstallerAction::GetInstallTags() const
```

Границы Ctags · строки 63–63

```
63 Возвращает InstallTags
```

<a id="sym-1499391"></a>

## BuildPatchServices::FBuildPatchInstallerAction::GetInstallSubdirectory

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 64 · function

```
const FString & BuildPatchServices::FBuildPatchInstallerAction::GetInstallSubdirectory() const
```

Возвращает результат InstallerAction.GetInstallSubdirectory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64–64

```
64 Возвращает InstallerAction.GetInstallSubdirectory()
```

<a id="sym-1499392"></a>

## BuildPatchServices::FBuildPatchInstallerAction::GetCloudSubdirectory

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 65 · function

```
const FString & BuildPatchServices::FBuildPatchInstallerAction::GetCloudSubdirectory() const
```

Возвращает результат InstallerAction.GetCloudSubdirectory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 65–65

```
65 Возвращает InstallerAction.GetCloudSubdirectory()
```

<a id="sym-1499393"></a>

## BuildPatchServices::FBuildPatchInstallerAction::GetUniqueBuildId

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 66 · function

```
FString BuildPatchServices::FBuildPatchInstallerAction::GetUniqueBuildId() const
```

AST · строки 66–66

```
66 Возвращает InstallManifest.IsValid() ? InstallManifest->GetUniqueBuildId() : FString()
```

<a id="sym-1499394"></a>

## BuildPatchServices::FBuildPatchInstallerAction::GetCurrentManifest

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 67 · function

```
const FBuildPatchAppManifest & BuildPatchServices::FBuildPatchInstallerAction::GetCurrentManifest() const
```

Границы Ctags · строки 67–67

```
67 Возвращает *CurrentManifest
```

<a id="sym-1499395"></a>

## BuildPatchServices::FBuildPatchInstallerAction::GetInstallManifest

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 68 · function

```
const FBuildPatchAppManifest & BuildPatchServices::FBuildPatchInstallerAction::GetInstallManifest() const
```

Границы Ctags · строки 68–68

```
68 Возвращает *InstallManifest
```

<a id="sym-1499396"></a>

## BuildPatchServices::FBuildPatchInstallerAction::TryGetCurrentManifest

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 69 · function

```
const FBuildPatchAppManifest * BuildPatchServices::FBuildPatchInstallerAction::TryGetCurrentManifest() const
```

Возвращает результат CurrentManifest.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает CurrentManifest.Get()
```

<a id="sym-1499397"></a>

## BuildPatchServices::FBuildPatchInstallerAction::TryGetInstallManifest

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 70 · function

```
const FBuildPatchAppManifest * BuildPatchServices::FBuildPatchInstallerAction::TryGetInstallManifest() const
```

Возвращает результат InstallManifest.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает InstallManifest.Get()
```

<a id="sym-1499398"></a>

## BuildPatchServices::FBuildPatchInstallerAction::GetCurrentOrInstallManifest

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 71 · function

```
const FBuildPatchAppManifest & BuildPatchServices::FBuildPatchInstallerAction::GetCurrentOrInstallManifest() const
```

Границы Ctags · строки 71–71

```
71 Возвращает *(CurrentManifest.IsValid() ? CurrentManifest : InstallManifest)
```

<a id="sym-1499399"></a>

## BuildPatchServices::FBuildPatchInstallerAction::GetInstallOrCurrentManifest

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 72 · function

```
const FBuildPatchAppManifest & BuildPatchServices::FBuildPatchInstallerAction::GetInstallOrCurrentManifest() const
```

Границы Ctags · строки 72–72

```
72 Возвращает *(InstallManifest.IsValid() ? InstallManifest : CurrentManifest)
```

<a id="sym-1499400"></a>

## BuildPatchServices::FBuildPatchInstallerAction::GetSharedCurrentManifest

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 73 · function

```
const FBuildPatchAppManifestRef BuildPatchServices::FBuildPatchInstallerAction::GetSharedCurrentManifest() const
```

Возвращает результат CurrentManifest.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает CurrentManifest.ToSharedRef()
```

<a id="sym-1499401"></a>

## BuildPatchServices::FBuildPatchInstallerAction::GetSharedInstallManifest

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 74 · function

```
const FBuildPatchAppManifestRef BuildPatchServices::FBuildPatchInstallerAction::GetSharedInstallManifest() const
```

Возвращает результат InstallManifest.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает InstallManifest.ToSharedRef()
```

<a id="sym-1499402"></a>

## BuildPatchServices::FBuildPatchInstallerAction::TryGetSharedCurrentManifest

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 75 · function

```
const FBuildPatchAppManifestPtr BuildPatchServices::FBuildPatchInstallerAction::TryGetSharedCurrentManifest() const
```

AST · строки 75–75

```
75 Возвращает CurrentManifest
```

<a id="sym-1499403"></a>

## BuildPatchServices::FBuildPatchInstallerAction::TryGetSharedInstallManifest

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 76 · function

```
const FBuildPatchAppManifestPtr BuildPatchServices::FBuildPatchInstallerAction::TryGetSharedInstallManifest() const
```

AST · строки 76–76

```
76 Возвращает InstallManifest
```

<a id="sym-1499404"></a>

## BuildPatchServices::FBuildPatchInstallerAction::GetSharedCurrentOrInstallManifest

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 77 · function

```
const FBuildPatchAppManifestRef BuildPatchServices::FBuildPatchInstallerAction::GetSharedCurrentOrInstallManifest() const
```

AST · строки 77–77

```
77 Возвращает (CurrentManifest.IsValid() ? CurrentManifest : InstallManifest).ToSharedRef()
```

<a id="sym-1499405"></a>

## BuildPatchServices::FBuildPatchInstallerAction::GetSharedInstallOrCurrentManifest

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 78 · function

```
const FBuildPatchAppManifestRef BuildPatchServices::FBuildPatchInstallerAction::GetSharedInstallOrCurrentManifest() const
```

AST · строки 78–78

```
78 Возвращает (InstallManifest.IsValid() ? InstallManifest : CurrentManifest).ToSharedRef()
```

<a id="sym-1499406"></a>

## BuildPatchServices::FBuildPatchInstallerAction::SetDeltaManifest

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 80 · function

```
void BuildPatchServices::FBuildPatchInstallerAction::SetDeltaManifest(const FBuildPatchAppManifestRef & DeltaManifest)
```

AST · строки 80–80

```
80 Если (IsUpdate())
80   Записывает в InstallManifest значение DeltaManifest
```

<a id="sym-1499407"></a>

## BuildPatchServices::FBuildPatchInstallerAction::GetTaggedFiles

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 86 · function

```
const TSet<FString> & BuildPatchServices::FBuildPatchInstallerAction::GetTaggedFiles() const
```

Границы Ctags · строки 86–86

```
86 Возвращает TaggedFiles
```

<a id="sym-1499408"></a>

## BuildPatchServices::FBuildPatchInstallerAction::SetTaggedFiles

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 87 · function

```
void BuildPatchServices::FBuildPatchInstallerAction::SetTaggedFiles(TSet<FString> OverrideTaggedFiles)
```

AST · строки 87–87

```
87 Записывает в TaggedFiles значение MoveTemp(OverrideTaggedFiles)
```

<a id="sym-1499409"></a>

## BuildPatchServices::IBuildManifestSet::~IBuildManifestSet

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 100 · prototype

```
BuildPatchServices::IBuildManifestSet::~IBuildManifestSet()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499410"></a>

## BuildPatchServices::IBuildManifestSet::GetInstallResumeIds

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 103 · prototype

```
void BuildPatchServices::IBuildManifestSet::GetInstallResumeIds(TSet<FString> & ResumeIds,bool bIncludeLegacy) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499411"></a>

## BuildPatchServices::IBuildManifestSet::GetInstallResumeIdsForFile

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 104 · prototype

```
void BuildPatchServices::IBuildManifestSet::GetInstallResumeIdsForFile(const FString & BuildFile,TSet<FString> & ResumeIds,bool bIncludeLegacy) const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499412"></a>

## BuildPatchServices::IBuildManifestSet::GetReferencedChunks

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 107 · prototype

```
void BuildPatchServices::IBuildManifestSet::GetReferencedChunks(TSet<FGuid> & DataGuids) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499413"></a>

## BuildPatchServices::IBuildManifestSet::GetReferencedChunks

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 108 · prototype

```
void BuildPatchServices::IBuildManifestSet::GetReferencedChunks(TArray<FGuid> & DataGuids) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499414"></a>

## BuildPatchServices::IBuildManifestSet::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 109 · prototype

```
uint64 BuildPatchServices::IBuildManifestSet::GetDownloadSize(const FGuid & DataGuid) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499415"></a>

## BuildPatchServices::IBuildManifestSet::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 110 · prototype

```
uint64 BuildPatchServices::IBuildManifestSet::GetDownloadSize(const TSet<FGuid> & DataGuids) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499416"></a>

## BuildPatchServices::IBuildManifestSet::GetChunkInfo

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 111 · prototype

```
FChunkInfo const * BuildPatchServices::IBuildManifestSet::GetChunkInfo(const FGuid & DataGuid) const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499417"></a>

## BuildPatchServices::IBuildManifestSet::GetChunkShaHash

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 112 · prototype

```
bool BuildPatchServices::IBuildManifestSet::GetChunkShaHash(const FGuid & ChunkGuid,FSHAHash & OutHash) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499418"></a>

## BuildPatchServices::IBuildManifestSet::GetDataSecretId

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 113 · prototype

```
FGuid BuildPatchServices::IBuildManifestSet::GetDataSecretId(const FGuid & DataGuid) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499419"></a>

## BuildPatchServices::IBuildManifestSet::GetChunkCloudSubdirectory

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 114 · prototype

```
FString BuildPatchServices::IBuildManifestSet::GetChunkCloudSubdirectory(const FGuid & DataGuid) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499420"></a>

## BuildPatchServices::IBuildManifestSet::GetChunkFilename

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 115 · prototype

```
FString BuildPatchServices::IBuildManifestSet::GetChunkFilename(const FGuid & DataGuid) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499421"></a>

## BuildPatchServices::IBuildManifestSet::GetChunkFilenameWithCloudSubdirectory

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 116 · prototype

```
FString BuildPatchServices::IBuildManifestSet::GetChunkFilenameWithCloudSubdirectory(const FGuid & DataGuid) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499422"></a>

## BuildPatchServices::IBuildManifestSet::GetChunkUniqueBuildId

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 117 · prototype

```
FString BuildPatchServices::IBuildManifestSet::GetChunkUniqueBuildId(const FGuid & DataGuid) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499423"></a>

## BuildPatchServices::IBuildManifestSet::GetChunkFromDeltaStatus

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 118 · prototype

```
bool BuildPatchServices::IBuildManifestSet::GetChunkFromDeltaStatus(const FGuid & DataGuid) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499424"></a>

## BuildPatchServices::IBuildManifestSet::GetNumExpectedFiles

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 121 · prototype

```
int32 BuildPatchServices::IBuildManifestSet::GetNumExpectedFiles() const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499425"></a>

## BuildPatchServices::IBuildManifestSet::GetExpectedFiles

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 122 · prototype

```
void BuildPatchServices::IBuildManifestSet::GetExpectedFiles(TSet<FString> & Filenames) const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499426"></a>

## BuildPatchServices::IBuildManifestSet::GetOutdatedFiles

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 123 · prototype

```
void BuildPatchServices::IBuildManifestSet::GetOutdatedFiles(const FString & InstallDirectory,TSet<FString> & OutdatedFiles) const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499427"></a>

## BuildPatchServices::IBuildManifestSet::GetMissedFiles

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 125 · prototype

```
void BuildPatchServices::IBuildManifestSet::GetMissedFiles(const FString & InstallDirectory,TSet<FString> & OutMissedFiles) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499428"></a>

## BuildPatchServices::IBuildManifestSet::GetRemovableFiles

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 126 · prototype

```
void BuildPatchServices::IBuildManifestSet::GetRemovableFiles(TSet<FString> & FilesToRemove) const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499429"></a>

## BuildPatchServices::IBuildManifestSet::GetCurrentFileManifest

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 127 · prototype

```
const FFileManifest * BuildPatchServices::IBuildManifestSet::GetCurrentFileManifest(const FString & BuildFile) const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499430"></a>

## BuildPatchServices::IBuildManifestSet::GetNewFileManifest

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 128 · prototype

```
const FFileManifest * BuildPatchServices::IBuildManifestSet::GetNewFileManifest(const FString & BuildFile) const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499431"></a>

## BuildPatchServices::IBuildManifestSet::GetTotalNewFileSize

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 129 · prototype

```
uint64 BuildPatchServices::IBuildManifestSet::GetTotalNewFileSize(const TArray<FString> & Filenames) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499432"></a>

## BuildPatchServices::IBuildManifestSet::GetTotalNewFileSize

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 130 · prototype

```
uint64 BuildPatchServices::IBuildManifestSet::GetTotalNewFileSize(const TSet<FString> & Filenames) const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499433"></a>

## BuildPatchServices::IBuildManifestSet::GetFilesTaggedForRepair

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 131 · prototype

```
void BuildPatchServices::IBuildManifestSet::GetFilesTaggedForRepair(TSet<FString> & Filenames) const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499434"></a>

## BuildPatchServices::IBuildManifestSet::IsFileRepairAction

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 132 · prototype

```
bool BuildPatchServices::IBuildManifestSet::IsFileRepairAction(const FString & Filename) const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499435"></a>

## BuildPatchServices::IBuildManifestSet::ContainsUpdate

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 135 · prototype

```
bool BuildPatchServices::IBuildManifestSet::ContainsUpdate() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499436"></a>

## BuildPatchServices::IBuildManifestSet::IsExclusivelyRepairing

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 136 · prototype

```
bool BuildPatchServices::IBuildManifestSet::IsExclusivelyRepairing() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499437"></a>

## BuildPatchServices::IBuildManifestSet::HasFileAttributes

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 137 · prototype

```
bool BuildPatchServices::IBuildManifestSet::HasFileAttributes() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499438"></a>

## BuildPatchServices::IBuildManifestSet::IsExclusivelyVerifying

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 138 · prototype

```
bool BuildPatchServices::IBuildManifestSet::IsExclusivelyVerifying() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499439"></a>

## BuildPatchServices::IBuildManifestSet::GetPreReqInfo

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 141 · prototype

```
void BuildPatchServices::IBuildManifestSet::GetPreReqInfo(TArray<FPreReqInfo> & PreReqInfo) const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499440"></a>

## BuildPatchServices::IBuildManifestSet::GetUninstallActionInfo

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 142 · prototype

```
void BuildPatchServices::IBuildManifestSet::GetUninstallActionInfo(TArray<FUninstallActionInfo> & UninstallActionsInfo) const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499441"></a>

## BuildPatchServices::FBuildManifestSetFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/IBuildManifestSet.h, строка 148 · prototype

```
IBuildManifestSet * BuildPatchServices::FBuildManifestSetFactory::Create(TArray<FBuildPatchInstallerAction> InstallerActions)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497823)

<a id="sym-1499442"></a>

## BuildPatchServices::FFileOperation::FFileOperation

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 15 · function

```
BuildPatchServices::FFileOperation::FFileOperation(FString InFilename,const FGuid & InDataId,uint64 InOffest,uint64 InSize,EFileOperationState InCurrentState)
```

AST · строки 15–22

```
16 Инициализирует — : Filename(MoveTemp(InFilename)) , DataId(InDataId) , Offest(InOffest) , Size(InSize) , CurrentState(InCurrentState)
21 Пустое тело функции.
```

<a id="sym-1499443"></a>

## BuildPatchServices::FFileOperation::~FFileOperation

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 24 · function

```
BuildPatchServices::FFileOperation::~FFileOperation()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1499444"></a>

## BuildPatchServices::FBuildStatistics::FBuildStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 32 · prototype

```
BuildPatchServices::FBuildStatistics::FBuildStatistics(FBuildPatchInstallerRef Installer)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499466)

<a id="sym-1499445"></a>

## BuildPatchServices::FBuildStatistics::~FBuildStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 33 · function

```
BuildPatchServices::FBuildStatistics::~FBuildStatistics()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1499446"></a>

## BuildPatchServices::FBuildStatistics::GetConfiguration

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 37 · prototype

```
const FBuildInstallerConfiguration & BuildPatchServices::FBuildStatistics::GetConfiguration() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499467)

Комментарий исходника

```
IBuildStatistics interface begin.
```

<a id="sym-1499447"></a>

## BuildPatchServices::FBuildStatistics::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 38 · prototype

```
int64 BuildPatchServices::FBuildStatistics::GetDownloadSize() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499468)

<a id="sym-1499448"></a>

## BuildPatchServices::FBuildStatistics::GetBuildSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 39 · prototype

```
int64 BuildPatchServices::FBuildStatistics::GetBuildSize() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499469)

<a id="sym-1499449"></a>

## BuildPatchServices::FBuildStatistics::GetCurrentWorkingFileName

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 40 · prototype

```
FString BuildPatchServices::FBuildStatistics::GetCurrentWorkingFileName() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499470)

<a id="sym-1499450"></a>

## BuildPatchServices::FBuildStatistics::GetCurrentWorkingFileProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 41 · prototype

```
float BuildPatchServices::FBuildStatistics::GetCurrentWorkingFileProgress() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499471)

<a id="sym-1499451"></a>

## BuildPatchServices::FBuildStatistics::GetCurrentWorkingData

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 42 · prototype

```
FGuid BuildPatchServices::FBuildStatistics::GetCurrentWorkingData() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499472)

<a id="sym-1499452"></a>

## BuildPatchServices::FBuildStatistics::GetCurrentDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 43 · prototype

```
TArray<FDownload> BuildPatchServices::FBuildStatistics::GetCurrentDownloads() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499473)

<a id="sym-1499453"></a>

## BuildPatchServices::FBuildStatistics::IsDownloadActive

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 44 · prototype

```
bool BuildPatchServices::FBuildStatistics::IsDownloadActive() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499474)

<a id="sym-1499454"></a>

## BuildPatchServices::FBuildStatistics::IsHardDiskActiveAdministering

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 45 · prototype

```
bool BuildPatchServices::FBuildStatistics::IsHardDiskActiveAdministering() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499475)

<a id="sym-1499455"></a>

## BuildPatchServices::FBuildStatistics::IsHardDiskActiveWrite

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 46 · prototype

```
bool BuildPatchServices::FBuildStatistics::IsHardDiskActiveWrite() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499476)

<a id="sym-1499456"></a>

## BuildPatchServices::FBuildStatistics::IsHardDiskActiveRead

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 47 · prototype

```
bool BuildPatchServices::FBuildStatistics::IsHardDiskActiveRead() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499477)

<a id="sym-1499457"></a>

## BuildPatchServices::FBuildStatistics::GetFileOperationStates

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 48 · prototype

```
const TArray<FFileOperation> & BuildPatchServices::FBuildStatistics::GetFileOperationStates() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499478)

<a id="sym-1499458"></a>

## BuildPatchServices::FBuildStatistics::GetDownloadByteSpeed

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 49 · prototype

```
double BuildPatchServices::FBuildStatistics::GetDownloadByteSpeed() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499479)

<a id="sym-1499459"></a>

## BuildPatchServices::FBuildStatistics::GetDiskReadByteSpeed

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 50 · prototype

```
double BuildPatchServices::FBuildStatistics::GetDiskReadByteSpeed() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499480)

<a id="sym-1499460"></a>

## BuildPatchServices::FBuildStatistics::GetDiskWriteByteSpeed

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 51 · prototype

```
double BuildPatchServices::FBuildStatistics::GetDiskWriteByteSpeed() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499481)

<a id="sym-1499461"></a>

## BuildPatchServices::FBuildStatistics::GetDownloadedBytes

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 52 · prototype

```
int64 BuildPatchServices::FBuildStatistics::GetDownloadedBytes() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499482)

<a id="sym-1499462"></a>

## BuildPatchServices::FBuildStatistics::GetDiskReadBytes

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 53 · prototype

```
int64 BuildPatchServices::FBuildStatistics::GetDiskReadBytes() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499483)

<a id="sym-1499463"></a>

## BuildPatchServices::FBuildStatistics::GetDiskWrittenBytes

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 54 · prototype

```
int64 BuildPatchServices::FBuildStatistics::GetDiskWrittenBytes() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499484)

<a id="sym-1499464"></a>

## BuildPatchServices::FBuildStatistics::GetNumVerifyErrors

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 55 · prototype

```
int32 BuildPatchServices::FBuildStatistics::GetNumVerifyErrors() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499485)

<a id="sym-1499465"></a>

## BuildPatchServices::FBuildStatistics::GetVerifyErrorCounts

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 56 · prototype

```
TMap<EVerifyError,int32> BuildPatchServices::FBuildStatistics::GetVerifyErrorCounts() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499486)

<a id="sym-1499466"></a>

## BuildPatchServices::FBuildStatistics::FBuildStatistics

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 63 · function

```
BuildPatchServices::FBuildStatistics::FBuildStatistics(FBuildPatchInstallerRef InInstaller)
```

AST · строки 63–66

```
64 Инициализирует — : Installer(MoveTemp(InInstaller))
65 Пустое тело функции.
```

<a id="sym-1499467"></a>

## BuildPatchServices::FBuildStatistics::GetConfiguration

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 68 · function

```
const FBuildInstallerConfiguration & BuildPatchServices::FBuildStatistics::GetConfiguration() const
```

Возвращает результат Installer->GetConfiguration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 68–71

```
70 Возвращает Installer->GetConfiguration()
```

<a id="sym-1499468"></a>

## BuildPatchServices::FBuildStatistics::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 73 · function

```
int64 BuildPatchServices::FBuildStatistics::GetDownloadSize() const
```

Возвращает результат Installer->GetTotalDownloadRequired без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает Installer->GetTotalDownloadRequired()
```

<a id="sym-1499469"></a>

## BuildPatchServices::FBuildStatistics::GetBuildSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 78 · function

```
int64 BuildPatchServices::FBuildStatistics::GetBuildSize() const
```

AST · строки 78–81

```
80 Возвращает Installer->GetFileConstructorStatistics()->GetRequiredConstructSize()
```

<a id="sym-1499470"></a>

## BuildPatchServices::FBuildStatistics::GetCurrentWorkingFileName

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 83 · function

```
FString BuildPatchServices::FBuildStatistics::GetCurrentWorkingFileName() const
```

AST · строки 83–86

```
85 Возвращает Installer->GetFileConstructorStatistics()->GetCurrentFile()
```

<a id="sym-1499471"></a>

## BuildPatchServices::FBuildStatistics::GetCurrentWorkingFileProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 88 · function

```
float BuildPatchServices::FBuildStatistics::GetCurrentWorkingFileProgress() const
```

AST · строки 88–91

```
90 Возвращает Installer->GetFileConstructorStatistics()->GetCurrentFileProgress()
```

<a id="sym-1499472"></a>

## BuildPatchServices::FBuildStatistics::GetCurrentWorkingData

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 93 · function

```
FGuid BuildPatchServices::FBuildStatistics::GetCurrentWorkingData() const
```

AST · строки 93–96

```
95 Возвращает Installer->GetFileConstructorStatistics()->GetCurrentChunk()
```

<a id="sym-1499473"></a>

## BuildPatchServices::FBuildStatistics::GetCurrentDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 98 · function

```
TArray<FDownload> BuildPatchServices::FBuildStatistics::GetCurrentDownloads() const
```

AST · строки 98–101

```
100 Возвращает Installer->GetDownloadServiceStatistics()->GetCurrentDownloads()
```

<a id="sym-1499474"></a>

## BuildPatchServices::FBuildStatistics::IsDownloadActive

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 103 · function

```
bool BuildPatchServices::FBuildStatistics::IsDownloadActive() const
```

AST · строки 103–106

```
105 Возвращает Installer->GetDownloadServiceStatistics()->GetNumCurrentDownloads() > 0
```

<a id="sym-1499475"></a>

## BuildPatchServices::FBuildStatistics::IsHardDiskActiveAdministering

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 108 · function

```
bool BuildPatchServices::FBuildStatistics::IsHardDiskActiveAdministering() const
```

AST · строки 108–111

```
110 Возвращает Installer->GetFileConstructorStatistics()->IsCurrentlyAdministering()
```

<a id="sym-1499476"></a>

## BuildPatchServices::FBuildStatistics::IsHardDiskActiveWrite

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 113 · function

```
bool BuildPatchServices::FBuildStatistics::IsHardDiskActiveWrite() const
```

AST · строки 113–116

```
115 Возвращает Installer->GetFileConstructorStatistics()->IsCurrentlyWriting()
```

<a id="sym-1499477"></a>

## BuildPatchServices::FBuildStatistics::IsHardDiskActiveRead

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 118 · function

```
bool BuildPatchServices::FBuildStatistics::IsHardDiskActiveRead() const
```

AST · строки 118–124

```
120 Возвращает Installer->GetFileConstructorStatistics()->IsCurrentlyReading() || Installer->GetInstallChunkSourceStatistics()->IsCurrentlyReading() || Installer->GetVerifierStatistics()->IsCurrentlyReading() || Installer->GetChunkDbChunkSourceStatistics()->IsCurrentlyReading()
```

<a id="sym-1499478"></a>

## BuildPatchServices::FBuildStatistics::GetFileOperationStates

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 126 · function

```
const TArray<FFileOperation> & BuildPatchServices::FBuildStatistics::GetFileOperationStates() const
```

Границы Ctags · строки 126–129

```
128 Возвращает Installer->GetFileOperationTracker()->GetStates()
```

<a id="sym-1499479"></a>

## BuildPatchServices::FBuildStatistics::GetDownloadByteSpeed

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 131 · function

```
double BuildPatchServices::FBuildStatistics::GetDownloadByteSpeed() const
```

Возвращает результат Installer->GetDownloadSpeed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает Installer->GetDownloadSpeed()
```

<a id="sym-1499480"></a>

## BuildPatchServices::FBuildStatistics::GetDiskReadByteSpeed

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 136 · function

```
double BuildPatchServices::FBuildStatistics::GetDiskReadByteSpeed() const
```

AST · строки 136–139

```
138 Возвращает Installer->GetDiskReadSpeedRecorder()->GetAverageSpeed(10.0f, true)
```

<a id="sym-1499481"></a>

## BuildPatchServices::FBuildStatistics::GetDiskWriteByteSpeed

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 141 · function

```
double BuildPatchServices::FBuildStatistics::GetDiskWriteByteSpeed() const
```

AST · строки 141–144

```
143 Возвращает Installer->GetDiskWriteSpeedRecorder()->GetAverageSpeed(10.0f, true)
```

<a id="sym-1499482"></a>

## BuildPatchServices::FBuildStatistics::GetDownloadedBytes

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 146 · function

```
int64 BuildPatchServices::FBuildStatistics::GetDownloadedBytes() const
```

AST · строки 146–149

```
148 Возвращает Installer->GetCloudChunkSourceStatistics()->GetDownloadedBytes()
```

<a id="sym-1499483"></a>

## BuildPatchServices::FBuildStatistics::GetDiskReadBytes

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 151 · function

```
int64 BuildPatchServices::FBuildStatistics::GetDiskReadBytes() const
```

AST · строки 151–155

```
153 Возвращает Installer->GetInstallChunkSourceStatistics()->GetBytesRead() + Installer->GetVerifierStatistics()->GetBytesVerified()
```

<a id="sym-1499484"></a>

## BuildPatchServices::FBuildStatistics::GetDiskWrittenBytes

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 157 · function

```
int64 BuildPatchServices::FBuildStatistics::GetDiskWrittenBytes() const
```

AST · строки 157–160

```
159 Возвращает Installer->GetFileConstructorStatistics()->GetBytesConstructed()
```

<a id="sym-1499485"></a>

## BuildPatchServices::FBuildStatistics::GetNumVerifyErrors

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 162 · function

```
int32 BuildPatchServices::FBuildStatistics::GetNumVerifyErrors() const
```

AST · строки 162–165

```
164 Возвращает Installer->GetVerifierStatistics()->GetNumFailedFilesVerified()
```

<a id="sym-1499486"></a>

## BuildPatchServices::FBuildStatistics::GetVerifyErrorCounts

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 167 · function

```
TMap<EVerifyError,int32> BuildPatchServices::FBuildStatistics::GetVerifyErrorCounts() const
```

AST · строки 167–170

```
169 Возвращает Installer->GetVerifierStatistics()->GetVerifyErrorCounts()
```

<a id="sym-1499487"></a>

## BuildPatchServices::FBuildStatisticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.cpp, строка 172 · function

```
IBuildStatistics * BuildPatchServices::FBuildStatisticsFactory::Create(FBuildPatchInstallerRef Installer)
```

AST · строки 172–175

```
174 Возвращает new FBuildStatistics(MoveTemp(Installer))
```

<a id="sym-1499488"></a>

## BuildPatchServices::FBuildStatisticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/BuildStatistics.h, строка 15 · prototype

```
IBuildStatistics * BuildPatchServices::FBuildStatisticsFactory::Create(FBuildPatchInstallerRef Installer)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499487)

<a id="sym-1499489"></a>

## ChunkDbSourceHelpers::DisableOsIntervention

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 31 · function

```
bool ChunkDbSourceHelpers::DisableOsIntervention(uint32 & OutPreviousOsIntervention)
```

AST · строки 31–39

```
38 Возвращает ::SetThreadErrorMode(SEM_FAILCRITICALERRORS, (DWORD*)&OutPreviousOsIntervention)
```

<a id="sym-1499490"></a>

## ChunkDbSourceHelpers::ResetOsIntervention

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 41 · function

```
void ChunkDbSourceHelpers::ResetOsIntervention(uint32 Previous)
```

AST · строки 41–44

```
43 Вызывает ::SetThreadErrorMode((DWORD)Previous, NULL)
```

<a id="sym-1499491"></a>

## ChunkDbSourceHelpers::DisableOsIntervention

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 49 · function

```
bool ChunkDbSourceHelpers::DisableOsIntervention(uint32 & OutPreviousOsIntervention)
```

AST · строки 49–53

```
51 Записывает в OutPreviousOsIntervention значение 0
52 Возвращает false
```

<a id="sym-1499492"></a>

## ChunkDbSourceHelpers::ResetOsIntervention

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 55 · function

```
void ChunkDbSourceHelpers::ResetOsIntervention(uint32 Previous)
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-1499493"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 61 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogChunkDbChunkSource,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1499494"></a>

## BuildPatchServices::FChunkDbDataAccess::FChunkDbDataAccess

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 71 · function

```
BuildPatchServices::FChunkDbDataAccess::FChunkDbDataAccess(FChunkDatabaseHeader InHeader,FString InChunkDbFileName,TUniquePtr<FArchive> InArchive,IFileHandle * InFileHandler)
```

AST · строки 71–78

```
73 Инициализирует — : Header(MoveTemp(InHeader)) , ChunkDbFileName(MoveTemp(InChunkDbFileName)) , Archive(MoveTemp(InArchive)) , FileHandler(InFileHandler)
77 Пустое тело функции.
```

<a id="sym-1499495"></a>

## BuildPatchServices::FChunkDbDataAccess::TotalSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 94 · function

```
int64 BuildPatchServices::FChunkDbDataAccess::TotalSize() const
```

AST · строки 94–98

```
97 Возвращает FileHandler ? FileHandler->Size() : 0L
```

<a id="sym-1499496"></a>

## BuildPatchServices::FChunkDbDataAccess::LockArchive

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 100 · function

```
TUniquePtr<UE::TScopeLock<UE::FMutex>> BuildPatchServices::FChunkDbDataAccess::LockArchive(FArchive ** OutArchive) const
```

AST с фрагментами · строки 100–107

```
102 Вызывает check(OutArchive != nullptr)
104 Объявляет — TUniquePtr<UE::TScopeLock<UE::FMutex>> Lock{};
105 Записывает в *OutArchive значение Archive.Get()
106 Возвращает Lock
```

<a id="sym-1499497"></a>

## BuildPatchServices::FChunkDbDataAccess::Retire

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 109 · function

```
void BuildPatchServices::FChunkDbDataAccess::Retire(IFileSystem * FileSystem,bool bDelete)
```

AST · строки 109–128

```
111 Записывает в bIsRetired значение true
114 Вызывает Archive.Reset()
115 Записывает в FileHandler значение nullptr
117 Если (bDelete && FileSystem)
119   Если (FileSystem->DeleteFile(*ChunkDbFileName))
121     Вызывает UE_LOGF(LogChunkDbChunkSource, Display, "Chunkdb deleted upon retirement: %ls", *FPaths::GetCleanFilename(ChunkDbFileName))
123   Иначе
125     Вызывает UE_LOGF(LogChunkDbChunkSource, Error, "Failed to delete chunkdb upon retirement: %ls", *ChunkDbFileName)
```

<a id="sym-1499498"></a>

## BuildPatchServices::FChunkDbDataAccess::TruncateIfNecessary

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 130 · function

```
void BuildPatchServices::FChunkDbDataAccess::TruncateIfNecessary(IFileSystem * FileSystem,int64 RequiredChunkDbFileSize)
```

AST · строки 130–136

```
132 Если (FileHandler && FileHandler->Size() > RequiredChunkDbFileSize)
134   Вызывает FileHandler->Truncate(RequiredChunkDbFileSize)
```

<a id="sym-1499499"></a>

## BuildPatchServices::FChunkDbChunkSource::FChunkDbChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 152 · prototype

```
BuildPatchServices::FChunkDbChunkSource::FChunkDbChunkSource(FChunkDbSourceConfig Configuration,IFileSystem * FileSystem,const TArray<FGuid> & ChunkAccessOrderList,IChunkDataSerialization * ChunkDataSerialization,IChunkDbChunkSourceStat * ChunkDbChunkSourceStat)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499513)

<a id="sym-1499500"></a>

## BuildPatchServices::FChunkDbChunkSource::~FChunkDbChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 153 · function

```
BuildPatchServices::FChunkDbChunkSource::~FChunkDbChunkSource()
```

AST · строки 153–155

```
154 Пустое тело функции.
```

<a id="sym-1499501"></a>

## BuildPatchServices::FChunkDbChunkSource::ReportFileCompletion

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 157 · function

```
void BuildPatchServices::FChunkDbChunkSource::ReportFileCompletion(int32 RemainingChunkCount)
```

AST · строки 157–171

```
163 Перебор — for (FChunkDbDataAccess& ChunkDbDataAccess : ChunkDbDataAccesses)
165   Если (!ChunkDbDataAccess.bIsRetired && ChunkDbDataAccess.RetireAt >= RemainingChunkCount)
168     Вызывает ChunkDbDataAccess.Retire(FileSystem, Configuration.bDeleteChunkDBAfterUse)
```

<a id="sym-1499502"></a>

## BuildPatchServices::FChunkDbChunkSource::TryTruncateFiles

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 172 · function

```
void BuildPatchServices::FChunkDbChunkSource::TryTruncateFiles(int32 RemainingChunkCount)
```

AST · строки 172–209

```
174 Если (!Configuration.bTruncateChunkDbs || LastRemainingChunkCount == RemainingChunkCount)
176   Завершает вызов без значения
178 Записывает в LastRemainingChunkCount значение RemainingChunkCount
182 Перебор — for (FChunkDbDataAccess& ChunkDbDataAccess : ChunkDbDataAccesses)
184   Если (ChunkDbDataAccess.ChunkRetiresAt.Num() == 0)
186     Переходит к следующей итерации — continue;
189   Объявляет — const int32 LastChunkPartRequired = ChunkDbDataAccess.ChunkRetiresAt.FindLastByPredicate([RemainingChunkCount](int32 Value) { return Value <= RemainingChunkCount; });
190   Если (LastChunkPartRequired == (ChunkDbDataAccess.ChunkRetiresAt.Num() - 1))
192     Переходит к следующей итерации — continue;
195   Вызывает ChunkDbDataAccess.ChunkRetiresAt.SetNum(LastChunkPartRequired + 1, EAllowShrinking::No)
196   Объявляет — int64 RequiredChunkDbFileSize = 0;
197   Если (LastChunkPartRequired != INDEX_NONE)
199     Объявляет — const FChunkLocation& LastChunkLocation = ChunkDbDataAccess.Header.Contents[LastChunkPartRequired];
200     Записывает в RequiredChunkDbFileSize значение LastChunkLocation.ByteStart + LastChunkLocation.ByteSize
201     Вызывает UE_LOGF(LogChunkDbChunkSource, Log, "Truncating file %ls up to chunk part %d (tracker index: %d), file size: %lld. Remaining chunk parts in tracker: %d", *ChunkDbDataAccess.ChunkDbFileName, LastChunkPartRequired, ChunkDbDataAccess.ChunkRetiresAt[LastChunkPartRequired], RequiredChunkDbFileSize, RemainingChunkCount)
203   Иначе
205     Вызывает UE_LOGF(LogChunkDbChunkSource, Log, "Truncating file %ls up to chunk part %d (tracker index: <unknown>), file size: %lld. Remaining chunk parts in tracker: %d", *ChunkDbDataAccess.ChunkDbFileName, LastChunkPartRequired, RequiredChunkDbFileSize, RemainingChunkCount)
207   Вызывает ChunkDbDataAccess.TruncateIfNecessary(FileSystem, RequiredChunkDbFileSize)
```

<a id="sym-1499503"></a>

## BuildPatchServices::FChunkDbChunkSource::TryTruncateFiles::__anone35fc7600102

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 189 · function

```
BuildPatchServices::FChunkDbChunkSource::TryTruncateFiles::__anone35fc7600102(int32 Value)
```

Лямбда AST · строки 189–189

```
189 Захват лямбды — [RemainingChunkCount]
189 Возвращает Value <= RemainingChunkCount
```

<a id="sym-1499504"></a>

## BuildPatchServices::FChunkDbChunkSource::GetChunkUnavailableAt

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 211 · function

```
int32 BuildPatchServices::FChunkDbChunkSource::GetChunkUnavailableAt(const FGuid & DataId) const
```

AST · строки 211–216

```
215 Возвращает TNumericLimits<int32>::Max()
```

<a id="sym-1499505"></a>

## BuildPatchServices::FChunkDbChunkSource::CreateRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 218 · prototype

```
FRequestProcessFn BuildPatchServices::FChunkDbChunkSource::CreateRequest(const FGuid & DataId,FMutableMemoryView DestinationBuffer,void * UserPtr,FChunkRequestCompleteDelegate CompleteFn)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499514)

<a id="sym-1499506"></a>

## BuildPatchServices::FChunkDbChunkSource::GetAvailableChunks

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 219 · function

```
const TSet<FGuid> & BuildPatchServices::FChunkDbChunkSource::GetAvailableChunks() const
```

Границы Ctags · строки 219–222

```
221 Возвращает AvailableChunks
```

<a id="sym-1499507"></a>

## BuildPatchServices::FChunkDbChunkSource::GetChunkDbSizesAtIndexes

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 224 · prototype

```
uint64 BuildPatchServices::FChunkDbChunkSource::GetChunkDbSizesAtIndexes(const TArray<int32> & FileCompletionIndexes,TArray<uint64> & OutChunkDbSizesAtCompletion) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499511)

<a id="sym-1499508"></a>

## BuildPatchServices::FChunkDbChunkSource::LoadChunkDbFiles

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 226 · prototype

```
void BuildPatchServices::FChunkDbChunkSource::LoadChunkDbFiles(const TArray<FString> & ChunkDbFiles,IFileSystem * FileSystem,const TArray<FGuid> & ChunkAccessOrderedList,TArray<FChunkDbDataAccess> & OutChunkDbDataAccesses,TMap<FGuid,FChunkAccessLookup> & OutChunkDbDataAccessLookup,TSet<FGuid> * OutOptionalAvailableStore,bool bTruncateChunkDbs)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499509)

<a id="sym-1499509"></a>

## BuildPatchServices::FChunkDbChunkSource::LoadChunkDbFiles

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 250 · function

```
void BuildPatchServices::FChunkDbChunkSource::LoadChunkDbFiles(const TArray<FString> & ChunkDbFiles,IFileSystem * FileSystem,const TArray<FGuid> & ChunkAccessOrderedList,TArray<FChunkDbDataAccess> & OutChunkDbDataAccesses,TMap<FGuid,FChunkAccessLookup> & OutChunkDbDataAccessLookup,TSet<FGuid> * OutOptionalAvailableStore,bool bTruncateChunkDbs)
```

AST · строки 250–363

```
256 Объявляет — bool bResetOsIntervention = false;
257 Объявляет — bool bHasPreviousOsIntervention = false;
258 Объявляет — uint32 PreviousOsIntervention = 0;
260 Перебор — for (const FString& ChunkDbFilename : ChunkDbFiles)
262   Объявляет — IFileHandle* FileHandler = nullptr;
263   Объявляет — TUniquePtr<FArchive> ChunkDbArchive(FileSystem->CreateFileReaderEx(*ChunkDbFilename, BuildPatchServices::EReadFlags::None, &FileHandler));
264   Если (ChunkDbArchive.IsValid())
267     Объявляет — FChunkDatabaseHeader Header;
268     Операция — *ChunkDbArchive << Header
269     Если (ChunkDbArchive->IsError())
271       Вызывает GLog->Logf(TEXT("Failed to load chunkdb header for %s"), *ChunkDbFilename)
273     Иначе
273       Если (Header.Contents.Num() == 0)
275         Вызывает GLog->Logf(TEXT("Loaded empty chunkdb %s"), *ChunkDbFilename)
277       Иначе
280         Объявляет — FChunkDbDataAccess DataSource(MoveTemp(Header), ChunkDbFilename, MoveTemp(ChunkDbArchive), FileHandler);
281         Если (bTruncateChunkDbs)
284           Вызывает DataSource.ChunkRetiresAt.AddUninitialized(DataSource.Header.Contents.Num())
285           Перебор — for (int32& i : DataSource.ChunkRetiresAt)
287             Записывает в i значение TNumericLimits<int32>::Max()
290         Вызывает OutChunkDbDataAccesses.Add(MoveTemp(DataSource))
293   Иначе
293     Если (!bResetOsIntervention)
295       Записывает в bResetOsIntervention значение true
296       Записывает в bHasPreviousOsIntervention значение ChunkDbSourceHelpers::DisableOsIntervention(PreviousOsIntervention)
300 Если (bResetOsIntervention && bHasPreviousOsIntervention)
302   Вызывает ChunkDbSourceHelpers::ResetOsIntervention(PreviousOsIntervention)
306 Перебор — for (FChunkDbDataAccess& ChunkDbDataAccess : OutChunkDbDataAccesses)
308   Объявляет — const int64 ChunkDbFileSize = ChunkDbDataAccess.TotalSize();
310   Перебор — for (FChunkLocation& ChunkLocation : ChunkDbDataAccess.Header.Contents)
313     Объявляет — const int64 ChunkLastByte = int64(ChunkLocation.ByteStart + ChunkLocation.ByteSize) - 1;
314     Объявляет — const bool bChunkExists = ChunkLocation.ByteSize > 0 && ChunkLastByte <= ChunkDbFileSize;
315     Если (bChunkExists && !OutChunkDbDataAccessLookup.Contains(ChunkLocation.ChunkId))
317       Вызывает OutChunkDbDataAccessLookup.Add(ChunkLocation.ChunkId, { &ChunkLocation, &ChunkDbDataAccess })
319       Если (OutOptionalAvailableStore)
321         Вызывает OutOptionalAvailableStore->Add(ChunkLocation.ChunkId)
327 Объявляет — TMap<FString, int32> FileLastSeenAt;
329 Цикл — for (int32 GuidIndex = 0; GuidIndex < ChunkAccessOrderedList.Num(); GuidIndex++)
331   Объявляет — const FGuid& Guid = ChunkAccessOrderedList[GuidIndex];
333   Объявляет — FChunkAccessLookup* SourceForGuid = OutChunkDbDataAccessLookup.Find(Guid);
334   Если (!SourceForGuid)
336     Переходит к следующей итерации — continue;
339   Записывает в FileLastSeenAt.FindOrAdd(SourceForGuid->DbFile->ChunkDbFileName) значение GuidIndex
341   Если (bTruncateChunkDbs)
343     Объявляет — const TArray<FChunkLocation>& ChunkDBContents = SourceForGuid->DbFile->Header.Contents;
344     Объявляет — const int32 IndexOfChunkPart = SourceForGuid->Location - ChunkDBContents.GetData();
345     Вызывает check(ChunkDBContents.IsValidIndex(IndexOfChunkPart))
346     Записывает в SourceForGuid->DbFile->ChunkRetiresAt[IndexOfChunkPart] значение ChunkAccessOrderedList.Num() - (GuidIndex + 1)
350 Перебор — for (FChunkDbDataAccess& ChunkDbDataAccess : OutChunkDbDataAccesses)
353   Записывает в ChunkDbDataAccess.RetireAt значение ChunkAccessOrderedList.Num()
354   Объявляет — int32* LastAt = FileLastSeenAt.Find(ChunkDbDataAccess.ChunkDbFileName);
355   Если (LastAt)
360     Записывает в ChunkDbDataAccess.RetireAt значение ChunkAccessOrderedList.Num() - (*LastAt + 1)
```

<a id="sym-1499510"></a>

## BuildPatchServices::GetChunkDbSizesAtIndexesInternal

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 367 · function

```
uint64 BuildPatchServices::GetChunkDbSizesAtIndexesInternal(const TArray<FChunkDbDataAccess> & InOpenedChunkDbs,int32 InOriginalChunkCount,const TArray<int32> & InFileCompletionIndexes,TArray<uint64> & OutChunkDbSizesAtCompletion)
```

AST · строки 367–397

```
369 Объявляет — uint64 AllChunkDbSize = 0;
370 Перебор — for (const FChunkDbDataAccess& ChunkFile : InOpenedChunkDbs)
372   Если (!ChunkFile.bIsRetired)
374     Обновляет AllChunkDbSize операцией += с ChunkFile.TotalSize()
379 Перебор — for (int32 FileCompletionIndex : InFileCompletionIndexes)
382   Объявляет — int32 RetireAtEquivalent = InOriginalChunkCount - FileCompletionIndex;
384   Объявляет — uint64 TotalSizeAtIndex = 0;
385   Перебор — for (const FChunkDbDataAccess& ChunkFile : InOpenedChunkDbs)
387     Если (!ChunkFile.bIsRetired && ChunkFile.RetireAt < RetireAtEquivalent)
390       Обновляет TotalSizeAtIndex операцией += с ChunkFile.TotalSize()
394   Вызывает OutChunkDbSizesAtCompletion.Add(TotalSizeAtIndex)
396 Возвращает AllChunkDbSize
```

<a id="sym-1499511"></a>

## BuildPatchServices::FChunkDbChunkSource::GetChunkDbSizesAtIndexes

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 400 · function

```
uint64 BuildPatchServices::FChunkDbChunkSource::GetChunkDbSizesAtIndexes(const TArray<int32> & FileCompletionIndexes,TArray<uint64> & OutChunkDbSizesAtCompletion) const
```

Возвращает результат GetChunkDbSizesAtIndexesInternal с аргументами ChunkDbDataAccesses, OriginalChunkCount, FileCompletionIndexes, OutChunkDbSizesAtCompletion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает GetChunkDbSizesAtIndexesInternal(ChunkDbDataAccesses, OriginalChunkCount, FileCompletionIndexes, OutChunkDbSizesAtCompletion)
```

<a id="sym-1499512"></a>

## BuildPatchServices::IConstructorChunkDbChunkSource::GetChunkDbSizesAtIndexes

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 405 · function

```
uint64 BuildPatchServices::IConstructorChunkDbChunkSource::GetChunkDbSizesAtIndexes(const TArray<FString> & ChunkDbFiles,IFileSystem * FileSystem,const TArray<FGuid> & ChunkAccessOrderedList,const TArray<int32> & FileCompletionIndexes,TArray<uint64> & OutChunkDbSizesAtCompletion)
```

AST · строки 405–413

```
407 Объявляет — TArray<FChunkDbDataAccess> ChunkFiles;
408 Объявляет — TMap<FGuid, FChunkAccessLookup> ChunkGuidLookup;
410 Вызывает FChunkDbChunkSource::LoadChunkDbFiles(ChunkDbFiles, FileSystem, ChunkAccessOrderedList, ChunkFiles, ChunkGuidLookup, nullptr, false)
412 Возвращает GetChunkDbSizesAtIndexesInternal(ChunkFiles, ChunkAccessOrderedList.Num(), FileCompletionIndexes, OutChunkDbSizesAtCompletion)
```

<a id="sym-1499513"></a>

## BuildPatchServices::FChunkDbChunkSource::FChunkDbChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 415 · function

```
BuildPatchServices::FChunkDbChunkSource::FChunkDbChunkSource(FChunkDbSourceConfig InConfiguration,IFileSystem * InFileSystem,const TArray<FGuid> & InChunkAccessOrderList,IChunkDataSerialization * InChunkDataSerialization,IChunkDbChunkSourceStat * InChunkDbChunkSourceStat)
```

AST · строки 415–430

```
417 Инициализирует — : Configuration(MoveTemp(InConfiguration)) , FileSystem(InFileSystem) , ChunkDataSerialization(InChunkDataSerialization) , ChunkDbChunkSourceStat(InChunkDbChunkSourceStat)
422 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FChunkDbChunkSource_ctor)
424 Записывает в OriginalChunkCount значение InChunkAccessOrderList.Num()
426 Вызывает LoadChunkDbFiles(Configuration.ChunkDbFiles, FileSystem, InChunkAccessOrderList, ChunkDbDataAccesses, ChunkDbDataAccessLookup, &AvailableChunks, Configuration.bTruncateChunkDbs)
429 Вызывает FChunkDbChunkSource::ReportFileCompletion(OriginalChunkCount)
```

<a id="sym-1499514"></a>

## BuildPatchServices::FChunkDbChunkSource::CreateRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 433 · function

```
IConstructorChunkSource::FRequestProcessFn BuildPatchServices::FChunkDbChunkSource::CreateRequest(const FGuid & DataId,FMutableMemoryView DestinationBuffer,void * UserPtr,FChunkRequestCompleteDelegate CompleteFn)
```

AST · строки 433–515

```
435 Объявляет — FChunkAccessLookup* ChunkInfo = ChunkDbDataAccessLookup.Find(DataId);
436 Если (!ChunkInfo)
438   Вызывает CompleteFn.Execute(DataId, false, true, UserPtr)
439   Возвращает [](bool) {return;}
442 Возвращает [ChunkInfo, DataId, DestinationBuffer, UserPtr, CompleteFn, ChunkDataSerialization = ChunkDataSerialization, ChunkDbChunkSourceStat = ChunkDbChunkSourceStat, bTruncateChunkDbs = Configuration.bTruncateChunkDbs](bool bIsAborted) { TRACE_CPUPROFILER_EVENT_SCOPE(ChunkDbRead); if (bIsAborted) { CompleteFn.Execute(DataId, true, false, UserPtr); return; } FChunkLocation& ChunkLocation = *ChunkInfo->Location; ISpeedRecorder::FRecord ActivityRecord; bool Result = false; FUniqueBuffer CompressedBuffer; IChunkDbChunkSourceStat::ELoadResult LoadResult = IChunkDbChunkSourceStat::ELoadResult::Success; FChunkHeader Header; FChunkDbDataAccess& ChunkDbDataAccess = *ChunkInfo->DbFile; { FArchive* ChunkDbFile; TUniquePtr<UE::TScopeLock<UE::FMutex>> LockGuard = ChunkDbDataAccess.LockArchive(&ChunkDbFile); if (!ChunkDbFile || ChunkDbFile->IsError()) { CompleteFn.Execute(DataId, false, true, UserPtr); return; } ActivityRecord.CyclesStart = FStatsCollector::GetCycles(); ChunkDbChunkSourceStat->OnLoadStarted(DataId); if (static_cast<uint64>(ChunkDbFile->TotalSize()) < ChunkLocation.ByteStart) { GLog->Logf(ELogVerbosity::Type::Error, TEXT("Total file size (%lld) < Chunk start position (%lld). The file may have been truncated before resuming unlock: %s"), ChunkDbFile->TotalSize(), ChunkLocation.ByteStart, *ChunkDbDataAccess.ChunkDbFileName); CompleteFn.Execute(DataId, false, true, UserPtr); return; } // We'd love to read direct in to the destination if we don't have // any compression. However we don't know if it's compressed until we read the header which // is tiny and dependent - we don't know how big it is until we read part of it.
				ChunkDbFile->Seek(ChunkLocation.ByteStart);

				// If it's uncompressed, we can read direct to the destination. Result = ChunkDataSerialization->ValidateAndRead(*ChunkDbFile, DestinationBuffer, Header, CompressedBuffer); // Save this here so we only include the IO time and not the hash/decompress time. ActivityRecord.Size = ChunkDbFile->Tell() - ChunkLocation.ByteStart; } ActivityRecord.CyclesEnd = FStatsCollector::GetCycles(); ChunkDbChunkSourceStat->OnReadComplete(ActivityRecord); if (!Result) { LoadResult = IChunkDbChunkSourceStat::ELoadResult::SerializationError; ActivityRecord.CyclesEnd = FStatsCollector::GetCycles(); ChunkDbChunkSourceStat->OnLoadComplete(DataId, LoadResult); // The header or chunk data was bad. CompleteFn.Execute(DataId, false, true, UserPtr); return; } // We either need to hash the chunk for validation or decompress it into the destination buffer - don't // block IO for this. UE::Tasks::Launch(TEXT("ChunkDbDecompressionAndHash"), [DataId, CompleteFn, UserPtr, Header, DestinationBuffer, ChunkDataSerialization = ChunkDataSerialization, CompressedBuffer = MoveTemp(CompressedBuffer), ChunkDbChunkSourceStat = ChunkDbChunkSourceStat]() { bool bDecompressSucceeded = ChunkDataSerialization->DecompressAndDecryptValidatedRead(Header, DestinationBuffer, CompressedBuffer); ChunkDbChunkSourceStat->OnLoadComplete(DataId, bDecompressSucceeded ? IChunkDbChunkSourceStat::ELoadResult::Success : IChunkDbChunkSourceStat::ELoadResult::CorruptedData); CompleteFn.Execute(DataId, false, !bDecompressSucceeded, UserPtr); } ); }
```

<a id="sym-1499515"></a>

## BuildPatchServices::FChunkDbChunkSource::CreateRequest::__anone35fc7600202

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 439 · function

```
BuildPatchServices::FChunkDbChunkSource::CreateRequest::__anone35fc7600202(bool)
```

Лямбда AST · строки 439–439

```
439 Захват лямбды — []
439 Завершает вызов без значения
```

<a id="sym-1499516"></a>

## BuildPatchServices::FChunkDbChunkSource::CreateRequest::__anone35fc7600302

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 443 · function

```
BuildPatchServices::FChunkDbChunkSource::CreateRequest::__anone35fc7600302(bool bIsAborted)
```

Лямбда AST · строки 443–514

```
442 Захват лямбды — [ChunkInfo, DataId, DestinationBuffer, UserPtr, CompleteFn, ChunkDataSerialization = ChunkDataSerialization, ChunkDbChunkSourceStat = ChunkDbChunkSourceStat, bTruncateChunkDbs = Configuration.bTruncateChunkDbs]
444 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChunkDbRead)
445 Если (bIsAborted)
447   Вызывает CompleteFn.Execute(DataId, true, false, UserPtr)
448   Завершает вызов без значения
450 Объявляет — FChunkLocation& ChunkLocation = *ChunkInfo->Location;
451 Объявляет — ISpeedRecorder::FRecord ActivityRecord;
452 Объявляет — bool Result = false;
453 Объявляет — FUniqueBuffer CompressedBuffer;
454 Объявляет — IChunkDbChunkSourceStat::ELoadResult LoadResult = IChunkDbChunkSourceStat::ELoadResult::Success;
455 Объявляет — FChunkHeader Header;
456 Объявляет — FChunkDbDataAccess& ChunkDbDataAccess = *ChunkInfo->DbFile;
458 Объявляет — FArchive* ChunkDbFile;
459 Объявляет — TUniquePtr<UE::TScopeLock<UE::FMutex>> LockGuard = ChunkDbDataAccess.LockArchive(&ChunkDbFile);
460 Если (!ChunkDbFile || ChunkDbFile->IsError())
462   Вызывает CompleteFn.Execute(DataId, false, true, UserPtr)
463   Завершает вызов без значения
466 Записывает в ActivityRecord.CyclesStart значение FStatsCollector::GetCycles()
467 Вызывает ChunkDbChunkSourceStat->OnLoadStarted(DataId)
469 Если (static_cast<uint64>(ChunkDbFile->TotalSize()) < ChunkLocation.ByteStart)
471   Вызывает GLog->Logf(ELogVerbosity::Type::Error, TEXT("Total file size (%lld) < Chunk start position (%lld). The file may have been truncated before resuming unlock: %s"), ChunkDbFile->TotalSize(), ChunkLocation.ByteStart, *ChunkDbDataAccess.ChunkDbFileName)
472   Вызывает CompleteFn.Execute(DataId, false, true, UserPtr)
473   Завершает вызов без значения
478 Вызывает ChunkDbFile->Seek(ChunkLocation.ByteStart)
481 Записывает в Result значение ChunkDataSerialization->ValidateAndRead(*ChunkDbFile, DestinationBuffer, Header, CompressedBuffer)
484 Записывает в ActivityRecord.Size значение ChunkDbFile->Tell() - ChunkLocation.ByteStart
486 Записывает в ActivityRecord.CyclesEnd значение FStatsCollector::GetCycles()
487 Вызывает ChunkDbChunkSourceStat->OnReadComplete(ActivityRecord)
489 Если (!Result)
491   Записывает в LoadResult значение IChunkDbChunkSourceStat::ELoadResult::SerializationError
492   Записывает в ActivityRecord.CyclesEnd значение FStatsCollector::GetCycles()
493   Вызывает ChunkDbChunkSourceStat->OnLoadComplete(DataId, LoadResult)
496   Вызывает CompleteFn.Execute(DataId, false, true, UserPtr)
497   Завершает вызов без значения
502 Вызывает UE::Tasks::Launch(TEXT("ChunkDbDecompressionAndHash"), [DataId, CompleteFn, UserPtr, Header, DestinationBuffer, ChunkDataSerialization = ChunkDataSerialization, CompressedBuffer = MoveTemp(CompressedBuffer), ChunkDbChunkSourceStat = ChunkDbChunkSourceStat]() { bool bDecompressSucceeded = ChunkDataSerialization->DecompressAndDecryptValidatedRead(Header, DestinationBuffer, CompressedBuffer); ChunkDbChunkSourceStat->OnLoadComplete(DataId, bDecompressSucceeded ? IChunkDbChunkSourceStat::ELoadResult::Success : IChunkDbChunkSourceStat::ELoadResult::CorruptedData); CompleteFn.Execute(DataId, false, !bDecompressSucceeded, UserPtr); } )
```

<a id="sym-1499517"></a>

## BuildPatchServices::FChunkDbChunkSource::CreateRequest::__anone35fc7600302::__anone35fc7600402

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 505 · function

```
BuildPatchServices::FChunkDbChunkSource::CreateRequest::__anone35fc7600302::__anone35fc7600402()
```

Лямбда AST · строки 505–512

```
503 Захват лямбды — [DataId, CompleteFn, UserPtr, Header, DestinationBuffer, ChunkDataSerialization = ChunkDataSerialization, CompressedBuffer = MoveTemp(CompressedBuffer), ChunkDbChunkSourceStat = ChunkDbChunkSourceStat]
506 Объявляет — bool bDecompressSucceeded = ChunkDataSerialization->DecompressAndDecryptValidatedRead(Header, DestinationBuffer, CompressedBuffer);
508 Вызывает ChunkDbChunkSourceStat->OnLoadComplete(DataId, bDecompressSucceeded ? IChunkDbChunkSourceStat::ELoadResult::Success : IChunkDbChunkSourceStat::ELoadResult::CorruptedData)
511 Вызывает CompleteFn.Execute(DataId, false, !bDecompressSucceeded, UserPtr)
```

<a id="sym-1499518"></a>

## BuildPatchServices::IConstructorChunkDbChunkSource::CreateChunkDbSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 517 · function

```
IConstructorChunkDbChunkSource * BuildPatchServices::IConstructorChunkDbChunkSource::CreateChunkDbSource(FChunkDbSourceConfig && Configuration,IFileSystem * FileSystem,const TArray<FGuid> & ChunkAccessOrderList,IChunkDataSerialization * ChunkDataSerialization,IChunkDbChunkSourceStat * ChunkDbChunkSourceStat)
```

AST · строки 517–521

```
520 Возвращает new FChunkDbChunkSource(MoveTemp(Configuration), FileSystem, ChunkAccessOrderList, ChunkDataSerialization, ChunkDbChunkSourceStat)
```

<a id="sym-1499519"></a>

## BuildPatchServices::ToString

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.cpp, строка 523 · function

```
const TCHAR * BuildPatchServices::ToString(const IChunkDbChunkSourceStat::ELoadResult & LoadResult)
```

AST · строки 523–536

```
525 Выбор ветви — switch(LoadResult)
527   Ветка IChunkDbChunkSourceStat::ELoadResult::Success
528     Возвращает TEXT("Success")
529   Ветка IChunkDbChunkSourceStat::ELoadResult::CorruptedData
530     Возвращает TEXT("CorruptedData")
531   Ветка IChunkDbChunkSourceStat::ELoadResult::SerializationError
532     Возвращает TEXT("SerializationError")
533   Ветка default
534     Возвращает TEXT("Unknown")
```

<a id="sym-1499520"></a>

## BuildPatchServices::FChunkDbSourceConfig::FChunkDbSourceConfig

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.h, строка 39 · function

```
BuildPatchServices::FChunkDbSourceConfig::FChunkDbSourceConfig(TArray<FString> InChunkDbFiles)
```

AST · строки 39–41

```
40 Инициализирует — : ChunkDbFiles(MoveTemp(InChunkDbFiles))
41 Пустое тело функции.
```

<a id="sym-1499521"></a>

## BuildPatchServices::IConstructorChunkDbChunkSource::~IConstructorChunkDbChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.h, строка 50 · prototype

```
BuildPatchServices::IConstructorChunkDbChunkSource::~IConstructorChunkDbChunkSource()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499522"></a>

## BuildPatchServices::IConstructorChunkDbChunkSource::GetAvailableChunks

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.h, строка 56 · prototype

```
const TSet<FGuid> & BuildPatchServices::IConstructorChunkDbChunkSource::GetAvailableChunks() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499523"></a>

## BuildPatchServices::IConstructorChunkDbChunkSource::GetChunkDbSizesAtIndexes

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.h, строка 60 · prototype

```
uint64 BuildPatchServices::IConstructorChunkDbChunkSource::GetChunkDbSizesAtIndexes(const TArray<FString> & ChunkDbFiles,IFileSystem * FileSystem,const TArray<FGuid> & ChunkAccessOrderedList,const TArray<int32> & FileCompletionIndexes,TArray<uint64> & OutChunkDbSizesAtCompletion)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499512)

Комментарий исходника

```
Fill out how many bytes of chunkdbs are left if we delete all the ones that
are no longer necessary at the given FileCompletionIndexes in to ChunkAccessOrderedList
```

<a id="sym-1499524"></a>

## BuildPatchServices::IConstructorChunkDbChunkSource::GetChunkDbSizesAtIndexes

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.h, строка 63 · prototype

```
uint64 BuildPatchServices::IConstructorChunkDbChunkSource::GetChunkDbSizesAtIndexes(const TArray<int32> & FileCompletionIndexes,TArray<uint64> & OutChunkDbSizesAtCompletion) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499525"></a>

## BuildPatchServices::IConstructorChunkDbChunkSource::ReportFileCompletion

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.h, строка 65 · prototype

```
void BuildPatchServices::IConstructorChunkDbChunkSource::ReportFileCompletion(int32 RemainingChunkCount)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499526"></a>

## BuildPatchServices::IConstructorChunkDbChunkSource::TryTruncateFiles

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.h, строка 66 · prototype

```
void BuildPatchServices::IConstructorChunkDbChunkSource::TryTruncateFiles(int32 RemainingChunkCount)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499527"></a>

## BuildPatchServices::IConstructorChunkDbChunkSource::CreateChunkDbSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.h, строка 68 · prototype

```
IConstructorChunkDbChunkSource * BuildPatchServices::IConstructorChunkDbChunkSource::CreateChunkDbSource(FChunkDbSourceConfig && Configuration,IFileSystem * FileSystem,const TArray<FGuid> & ChunkAccessOrderList,IChunkDataSerialization * ChunkDataSerialization,IChunkDbChunkSourceStat * ChunkDbChunkSourceStat)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499518)

<a id="sym-1499528"></a>

## BuildPatchServices::IChunkDbChunkSourceStat::~IChunkDbChunkSourceStat

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.h, строка 104 · prototype

```
BuildPatchServices::IChunkDbChunkSourceStat::~IChunkDbChunkSourceStat()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499529"></a>

## BuildPatchServices::IChunkDbChunkSourceStat::OnBatchStarted

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.h, строка 111 · function

```
void BuildPatchServices::IChunkDbChunkSourceStat::OnBatchStarted(const TArray<FGuid> & ChunkIds)
```

Границы Ctags · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1499530"></a>

## BuildPatchServices::IChunkDbChunkSourceStat::OnLoadStarted

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.h, строка 117 · prototype

```
void BuildPatchServices::IChunkDbChunkSourceStat::OnLoadStarted(const FGuid & ChunkId)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499531"></a>

## BuildPatchServices::IChunkDbChunkSourceStat::OnLoadComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.h, строка 124 · prototype

```
void BuildPatchServices::IChunkDbChunkSourceStat::OnLoadComplete(const FGuid & ChunkId,ELoadResult Result)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499532"></a>

## BuildPatchServices::IChunkDbChunkSourceStat::OnReadComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.h, строка 127 · prototype

```
void BuildPatchServices::IChunkDbChunkSourceStat::OnReadComplete(const ISpeedRecorder::FRecord & Record)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499533"></a>

## BuildPatchServices::ToString

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkDbChunkSource.h, строка 133 · prototype

```
const TCHAR * BuildPatchServices::ToString(const IChunkDbChunkSourceStat::ELoadResult & LoadResult)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499519)

Комментарий исходника

```
A ToString implementation for IChunkDbChunkSourceStat::ELoadResult.
```

<a id="sym-1499534"></a>

## BuildPatchServices::FChunkEvictionPolicy::FChunkEvictionPolicy

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkEvictionPolicy.cpp, строка 11 · prototype

```
BuildPatchServices::FChunkEvictionPolicy::FChunkEvictionPolicy(IChunkReferenceTracker * InChunkReferenceTracker)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499537)

<a id="sym-1499535"></a>

## BuildPatchServices::FChunkEvictionPolicy::~FChunkEvictionPolicy

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkEvictionPolicy.cpp, строка 13 · prototype

```
BuildPatchServices::FChunkEvictionPolicy::~FChunkEvictionPolicy()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499538)

<a id="sym-1499536"></a>

## BuildPatchServices::FChunkEvictionPolicy::Query

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkEvictionPolicy.cpp, строка 16 · prototype

```
void BuildPatchServices::FChunkEvictionPolicy::Query(const TMap<FGuid,TUniquePtr<IChunkDataAccess>> & CurrentMap,int32 DesiredMax,TSet<FGuid> & OutCleanable,TSet<FGuid> & OutBootable) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499539)

Комментарий исходника

```
IChunkEvictionPolicy interface begin.
```

<a id="sym-1499537"></a>

## BuildPatchServices::FChunkEvictionPolicy::FChunkEvictionPolicy

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkEvictionPolicy.cpp, строка 23 · function

```
BuildPatchServices::FChunkEvictionPolicy::FChunkEvictionPolicy(IChunkReferenceTracker * InChunkReferenceTracker)
```

AST · строки 23–26

```
24 Инициализирует — : ChunkReferenceTracker(InChunkReferenceTracker)
25 Пустое тело функции.
```

<a id="sym-1499538"></a>

## BuildPatchServices::FChunkEvictionPolicy::~FChunkEvictionPolicy

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkEvictionPolicy.cpp, строка 28 · function

```
BuildPatchServices::FChunkEvictionPolicy::~FChunkEvictionPolicy()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1499539"></a>

## BuildPatchServices::FChunkEvictionPolicy::Query

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkEvictionPolicy.cpp, строка 32 · function

```
void BuildPatchServices::FChunkEvictionPolicy::Query(const TMap<FGuid,TUniquePtr<IChunkDataAccess>> & CurrentMap,int32 DesiredMax,TSet<FGuid> & OutCleanable,TSet<FGuid> & OutBootable) const
```

AST · строки 32–65

```
34 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Eviction_Query)
35 Перебор — for (const TPair<FGuid, TUniquePtr<IChunkDataAccess>>& Pair : CurrentMap)
37   Если (ChunkReferenceTracker->GetReferenceCount(Pair.Key) == 0)
39     Вызывает OutCleanable.Add(Pair.Key)
42 Объявляет — int32 BootsNeeded = (CurrentMap.Num() - OutCleanable.Num()) - DesiredMax;
43 Если (BootsNeeded > 0)
45   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Eviction_BootSort)
47   Объявляет — TArray<FGuid> ChunkUseOrder;
48   Перебор — for (const TPair<FGuid, TUniquePtr<IChunkDataAccess>>& Pair : CurrentMap)
50     Если (!OutCleanable.Contains(Pair.Key))
52       Вызывает ChunkUseOrder.Add(Pair.Key)
58   Вызывает ChunkReferenceTracker->SortByUseOrder(ChunkUseOrder, IChunkReferenceTracker::ESortDirection::Descending)
59   Цикл — for (int32 ChunkUseOrderIdx = 0; ChunkUseOrderIdx < ChunkUseOrder.Num() && BootsNeeded > 0; ++ChunkUseOrderIdx)
61     Операция — --BootsNeeded
62     Вызывает OutBootable.Add(ChunkUseOrder[ChunkUseOrderIdx])
```

<a id="sym-1499540"></a>

## BuildPatchServices::FChunkEvictionPolicyFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkEvictionPolicy.cpp, строка 67 · function

```
IChunkEvictionPolicy * BuildPatchServices::FChunkEvictionPolicyFactory::Create(IChunkReferenceTracker * ChunkReferenceTracker)
```

AST · строки 67–71

```
69 Вызывает check(ChunkReferenceTracker != nullptr)
70 Возвращает new FChunkEvictionPolicy(ChunkReferenceTracker)
```

<a id="sym-1499541"></a>

## BuildPatchServices::IChunkEvictionPolicy::~IChunkEvictionPolicy

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkEvictionPolicy.h, строка 18 · prototype

```
BuildPatchServices::IChunkEvictionPolicy::~IChunkEvictionPolicy()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499542"></a>

## BuildPatchServices::IChunkEvictionPolicy::Query

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkEvictionPolicy.h, строка 28 · prototype

```
void BuildPatchServices::IChunkEvictionPolicy::Query(const TMap<FGuid,TUniquePtr<IChunkDataAccess>> & CurrentMap,int32 DesiredMax,TSet<FGuid> & OutCleanable,TSet<FGuid> & OutBootable) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499543"></a>

## BuildPatchServices::FChunkEvictionPolicyFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkEvictionPolicy.h, строка 43 · prototype

```
IChunkEvictionPolicy * BuildPatchServices::FChunkEvictionPolicyFactory::Create(IChunkReferenceTracker * ChunkReferenceTracker)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499540)

Комментарий исходника

```
This implementation uses a chunk reference tracker in order to make decisions about cleaning up unreferenced chunks, and
booting out chunks that are not required for the longest time.
@param ChunkReferenceTracker     Required ptr to a chunk reference tracker which will be used to make decisions.
@return the new IChunkEvictionPolicy created.
```

<a id="sym-1499544"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChunkReferenceTracker,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1499545"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogChunkReferenceTracker)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1499546"></a>

## BuildPatchServices::FChunkReferenceTracker::FChunkReferenceTracker

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 18 · prototype

```
BuildPatchServices::FChunkReferenceTracker::FChunkReferenceTracker(const IBuildManifestSet * ManifestSet,const TSet<FString> & FilesToConstruct)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499559)

Комментарий исходника

```
Construct the list of chunks from a manifest and an ordered list of files to construct.
```

<a id="sym-1499547"></a>

## BuildPatchServices::FChunkReferenceTracker::FChunkReferenceTracker

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 21 · prototype

```
BuildPatchServices::FChunkReferenceTracker::FChunkReferenceTracker(TArray<FGuid> CustomUseList)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499560)

Комментарий исходника

```
Pass in a direct ordered list of guids to use as chunks.
```

<a id="sym-1499548"></a>

## BuildPatchServices::FChunkReferenceTracker::~FChunkReferenceTracker

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 23 · prototype

```
BuildPatchServices::FChunkReferenceTracker::~FChunkReferenceTracker()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499561)

<a id="sym-1499549"></a>

## BuildPatchServices::FChunkReferenceTracker::CopyOutOrderedUseList

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 26 · function

```
void BuildPatchServices::FChunkReferenceTracker::CopyOutOrderedUseList(TArray<FGuid> & OutUseList) const
```

AST · строки 26–30

```
28 Объявляет — int32 LocalCurrentPosition = CurrentPosition.load(std::memory_order_acquire);
29 Вызывает OutUseList.Append(UseList.GetData() + LocalCurrentPosition, UseList.Num() - LocalCurrentPosition)
```

<a id="sym-1499550"></a>

## BuildPatchServices::FChunkReferenceTracker::GetReferencedChunks

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 31 · prototype

```
TSet<FGuid> BuildPatchServices::FChunkReferenceTracker::GetReferencedChunks() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499562)

<a id="sym-1499551"></a>

## BuildPatchServices::FChunkReferenceTracker::GetReferenceCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 32 · prototype

```
int32 BuildPatchServices::FChunkReferenceTracker::GetReferenceCount(const FGuid & ChunkId) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499563)

<a id="sym-1499552"></a>

## BuildPatchServices::FChunkReferenceTracker::SortByUseOrder

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 33 · prototype

```
void BuildPatchServices::FChunkReferenceTracker::SortByUseOrder(TArray<FGuid> & ChunkList,ESortDirection Direction) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499564)

<a id="sym-1499553"></a>

## BuildPatchServices::FChunkReferenceTracker::GetNextReferences

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 34 · prototype

```
TArray<FGuid> BuildPatchServices::FChunkReferenceTracker::GetNextReferences(int32 Count,const TFunction<bool (const FGuid &)> & SelectPredicate) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499567)

<a id="sym-1499554"></a>

## BuildPatchServices::FChunkReferenceTracker::SelectFromNextReferences

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 35 · prototype

```
TArray<FGuid> BuildPatchServices::FChunkReferenceTracker::SelectFromNextReferences(int32 Count,const TFunction<bool (const FGuid &)> & SelectPredicate) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499570)

<a id="sym-1499555"></a>

## BuildPatchServices::FChunkReferenceTracker::PopReference

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 36 · prototype

```
bool BuildPatchServices::FChunkReferenceTracker::PopReference(const FGuid & ChunkId)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499571)

<a id="sym-1499556"></a>

## BuildPatchServices::FChunkReferenceTracker::GetRemainingChunkCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 37 · prototype

```
int32 BuildPatchServices::FChunkReferenceTracker::GetRemainingChunkCount() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499569)

<a id="sym-1499557"></a>

## BuildPatchServices::FChunkReferenceTracker::GetNextUsageForChunk

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 38 · prototype

```
int32 BuildPatchServices::FChunkReferenceTracker::GetNextUsageForChunk(const FGuid & ChunkId,int32 & OutLastUsageIndex) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499568)

<a id="sym-1499558"></a>

## BuildPatchServices::FChunkReferenceTracker::GetCurrentUsageIndex

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 39 · function

```
int32 BuildPatchServices::FChunkReferenceTracker::GetCurrentUsageIndex() const
```

Возвращает результат CurrentPosition.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает CurrentPosition.load(std::memory_order_relaxed)
```

<a id="sym-1499559"></a>

## BuildPatchServices::FChunkReferenceTracker::FChunkReferenceTracker

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 59 · function

```
BuildPatchServices::FChunkReferenceTracker::FChunkReferenceTracker(const IBuildManifestSet * ManifestSet,const TSet<FString> & FilesToConstruct)
```

AST · строки 59–79

```
63 Объявляет — int32 UsageIndex = 0;
64 Перебор — for (const FString& File : FilesToConstruct)
66   Объявляет — const FFileManifest* NewFileManifest = ManifestSet->GetNewFileManifest(File);
67   Если (NewFileManifest != nullptr)
69     Перебор — for (const FChunkPart& ChunkPart : NewFileManifest->ChunkParts)
71       Вызывает UseList.Add(ChunkPart.Guid)
72       Вызывает GuidUsagePositions.Add({ChunkPart.Guid, UsageIndex})
73       Операция — UsageIndex++
78 Вызывает Algo::Sort(GuidUsagePositions)
```

<a id="sym-1499560"></a>

## BuildPatchServices::FChunkReferenceTracker::FChunkReferenceTracker

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 81 · function

```
BuildPatchServices::FChunkReferenceTracker::FChunkReferenceTracker(TArray<FGuid> CustomChunkReferences)
```

AST · строки 81–92

```
82 Инициализирует — : UseList(MoveTemp(CustomChunkReferences))
84 Объявляет — int32 ChunkIndex = 0;
85 Перебор — for (const FGuid& Chunk : UseList)
87   Вызывает GuidUsagePositions.Add({Chunk, ChunkIndex})
88   Операция — ChunkIndex++
91 Вызывает Algo::Sort(GuidUsagePositions)
```

<a id="sym-1499561"></a>

## BuildPatchServices::FChunkReferenceTracker::~FChunkReferenceTracker

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 94 · function

```
BuildPatchServices::FChunkReferenceTracker::~FChunkReferenceTracker()
```

AST · строки 94–97

```
95 Пустое тело функции.
```

<a id="sym-1499562"></a>

## BuildPatchServices::FChunkReferenceTracker::GetReferencedChunks

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 99 · function

```
TSet<FGuid> BuildPatchServices::FChunkReferenceTracker::GetReferencedChunks() const
```

AST · строки 99–120

```
101 Объявляет — int32 LocalCurrentPosition = CurrentPosition.load(std::memory_order_acquire);
103 Объявляет — TSet<FGuid> ReferencedChunks;
105 Объявляет — FGuid CurrentGuid;
106 Перебор — for (const TPair<FGuid, int32>& ReferencedChunk : GuidUsagePositions)
108   Если (ReferencedChunk.Value < LocalCurrentPosition)
110     Переходит к следующей итерации — continue;
112   Если (CurrentGuid != ReferencedChunk.Key)
114     Вызывает ReferencedChunks.Add(ReferencedChunk.Key)
115     Записывает в CurrentGuid значение ReferencedChunk.Key
119 Возвращает ReferencedChunks
```

<a id="sym-1499563"></a>

## BuildPatchServices::FChunkReferenceTracker::GetReferenceCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 122 · function

```
int32 BuildPatchServices::FChunkReferenceTracker::GetReferenceCount(const FGuid & ChunkId) const
```

AST · строки 122–134

```
124 Объявляет — int32 LocalCurrentPosition = CurrentPosition.load(std::memory_order_acquire);
125 Объявляет — int32 GuidPosition = Algo::LowerBound(GuidUsagePositions, TPair<FGuid,int32> { ChunkId, CurrentPosition });
127 Объявляет — int32 StartGuidPosition = GuidPosition;
128 Цикл с условием — while (GuidPosition < GuidUsagePositions.Num() && GuidUsagePositions[GuidPosition].Key == ChunkId)
130   Операция — GuidPosition++
133 Возвращает GuidPosition - StartGuidPosition
```

<a id="sym-1499564"></a>

## BuildPatchServices::FChunkReferenceTracker::SortByUseOrder

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 136 · function

```
void BuildPatchServices::FChunkReferenceTracker::SortByUseOrder(TArray<FGuid> & ChunkList,ESortDirection Direction) const
```

AST · строки 136–169

```
138 Объявляет — int32 LocalCurrentPosition = CurrentPosition.load(std::memory_order_acquire);
141 Объявляет — TMap<FGuid, int32> NextUsageIndexes;
142 Перебор — for (FGuid& Guid : ChunkList)
144   Объявляет — int32 GuidPosition = Algo::LowerBound(GuidUsagePositions, TPair<FGuid,int32> { Guid, CurrentPosition });
146   Объявляет — int32 UsageIndex = TNumericLimits<int32>::Max();
147   Если (GuidPosition < GuidUsagePositions.Num() && GuidUsagePositions[GuidPosition].Key == Guid)
150     Записывает в UsageIndex значение GuidUsagePositions[GuidPosition].Value
153   Вызывает NextUsageIndexes.Add(Guid, UsageIndex)
156 Выбор ветви — switch (Direction)
158   Ветка ESortDirection::Ascending
160     Вызывает Algo::SortBy(ChunkList, [&NextUsageIndexes](const FGuid& Id) { return NextUsageIndexes[Id]; }, TLess<int32>())
161     Выходит из ближайшего цикла или switch — break;
163   Ветка ESortDirection::Descending
165     Вызывает Algo::SortBy(ChunkList, [&NextUsageIndexes](const FGuid& Id) { return NextUsageIndexes[Id]; }, TGreater<int32>())
166     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1499565"></a>

## BuildPatchServices::FChunkReferenceTracker::SortByUseOrder::__anondf69b3cb0102

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 160 · function

```
BuildPatchServices::FChunkReferenceTracker::SortByUseOrder::__anondf69b3cb0102(const FGuid& Id)
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — [&NextUsageIndexes]
160 Возвращает NextUsageIndexes[Id]
```

<a id="sym-1499566"></a>

## BuildPatchServices::FChunkReferenceTracker::SortByUseOrder::__anondf69b3cb0202

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 165 · function

```
BuildPatchServices::FChunkReferenceTracker::SortByUseOrder::__anondf69b3cb0202(const FGuid& Id)
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — [&NextUsageIndexes]
165 Возвращает NextUsageIndexes[Id]
```

<a id="sym-1499567"></a>

## BuildPatchServices::FChunkReferenceTracker::GetNextReferences

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 171 · function

```
TArray<FGuid> BuildPatchServices::FChunkReferenceTracker::GetNextReferences(int32 Count,const TFunction<bool (const FGuid &)> & SelectPredicate) const
```

AST · строки 171–190

```
175 Объявляет — int32 LocalCurrentPosition = CurrentPosition.load(std::memory_order_acquire);
176 Объявляет — TSet<FGuid> AddedIds;
177 Объявляет — TArray<FGuid> NextReferences;
179 Цикл — for (; LocalCurrentPosition < UseList.Num() && NextReferences.Num() < Count; LocalCurrentPosition++)
181   Объявляет — const FGuid& UseId = UseList[LocalCurrentPosition];
182   Если (AddedIds.Contains(UseId) == false && SelectPredicate(UseId))
184     Вызывает AddedIds.Add(UseId)
185     Вызывает NextReferences.Add(UseId)
189 Возвращает NextReferences
```

<a id="sym-1499568"></a>

## BuildPatchServices::FChunkReferenceTracker::GetNextUsageForChunk

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 192 · function

```
int32 BuildPatchServices::FChunkReferenceTracker::GetNextUsageForChunk(const FGuid & ChunkId,int32 & OutLastUsageIndex) const
```

AST · строки 192–212

```
194 Объявляет — int32 LocalCurrentPosition = CurrentPosition.load(std::memory_order_acquire);
196 Объявляет — int32 GuidPosition = Algo::LowerBound(GuidUsagePositions, TPair<FGuid,int32> { ChunkId, LocalCurrentPosition });
197 Если (GuidPosition >= GuidUsagePositions.Num() || GuidUsagePositions[GuidPosition].Key != ChunkId)
200   Возвращает -1
202 Объявляет — int32 NextUsage = GuidUsagePositions[GuidPosition].Value;
204 Цикл с условием — while (GuidPosition + 1 < GuidUsagePositions.Num() && GuidUsagePositions[GuidPosition + 1].Key == ChunkId)
207   Операция — GuidPosition++
210 Записывает в OutLastUsageIndex значение GuidUsagePositions[GuidPosition].Value
211 Возвращает NextUsage
```

<a id="sym-1499569"></a>

## BuildPatchServices::FChunkReferenceTracker::GetRemainingChunkCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 214 · function

```
int32 BuildPatchServices::FChunkReferenceTracker::GetRemainingChunkCount() const
```

AST · строки 214–218

```
216 Объявляет — int32 LocalCurrentPosition = CurrentPosition.load(std::memory_order_acquire);
217 Возвращает UseList.Num() - LocalCurrentPosition
```

<a id="sym-1499570"></a>

## BuildPatchServices::FChunkReferenceTracker::SelectFromNextReferences

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 220 · function

```
TArray<FGuid> BuildPatchServices::FChunkReferenceTracker::SelectFromNextReferences(int32 Count,const TFunction<bool (const FGuid &)> & SelectPredicate) const
```

Возвращает результат GetNextReferences с аргументами Count, SelectPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–241

```
240 Возвращает GetNextReferences(Count, SelectPredicate)
```

<a id="sym-1499571"></a>

## BuildPatchServices::FChunkReferenceTracker::PopReference

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 243 · function

```
bool BuildPatchServices::FChunkReferenceTracker::PopReference(const FGuid & ChunkId)
```

AST · строки 243–255

```
245 Объявляет — int32 LocalCurrentPosition = CurrentPosition.load(std::memory_order_acquire);
246 Тело цикла — do
248   Если (LocalCurrentPosition >= UseList.Num() || UseList[LocalCurrentPosition] != ChunkId)
250     Возвращает false
246 Условие продолжения — (!CurrentPosition.compare_exchange_weak(LocalCurrentPosition, LocalCurrentPosition + 1, std::memory_order_acq_rel))
254 Возвращает true
```

<a id="sym-1499572"></a>

## BuildPatchServices::FChunkReferenceTrackerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 257 · function

```
IChunkReferenceTracker * BuildPatchServices::FChunkReferenceTrackerFactory::Create(const IBuildManifestSet * ManifestSet,const TSet<FString> & FilesToConstruct)
```

AST · строки 257–260

```
259 Возвращает new FChunkReferenceTracker(ManifestSet, FilesToConstruct)
```

<a id="sym-1499573"></a>

## BuildPatchServices::FChunkReferenceTrackerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.cpp, строка 262 · function

```
IChunkReferenceTracker * BuildPatchServices::FChunkReferenceTrackerFactory::Create(TArray<FGuid> CustomChunkReferences)
```

AST · строки 262–265

```
264 Возвращает new FChunkReferenceTracker(MoveTemp(CustomChunkReferences))
```

<a id="sym-1499574"></a>

## BuildPatchServices::IChunkReferenceTracker::~IChunkReferenceTracker

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.h, строка 24 · prototype

```
BuildPatchServices::IChunkReferenceTracker::~IChunkReferenceTracker()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499575"></a>

## BuildPatchServices::IChunkReferenceTracker::GetReferencedChunks

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.h, строка 33 · prototype

```
TSet<FGuid> BuildPatchServices::IChunkReferenceTracker::GetReferencedChunks() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499576"></a>

## BuildPatchServices::IChunkReferenceTracker::GetReferenceCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.h, строка 40 · prototype

```
int32 BuildPatchServices::IChunkReferenceTracker::GetReferenceCount(const FGuid & ChunkId) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499577"></a>

## BuildPatchServices::IChunkReferenceTracker::SortByUseOrder

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.h, строка 47 · prototype

```
void BuildPatchServices::IChunkReferenceTracker::SortByUseOrder(TArray<FGuid> & ChunkList,ESortDirection Direction) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499578"></a>

## BuildPatchServices::IChunkReferenceTracker::GetNextReferences

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.h, строка 55 · prototype

```
TArray<FGuid> BuildPatchServices::IChunkReferenceTracker::GetNextReferences(int32 Count,const TFunction<bool (const FGuid &)> & SelectPredicate) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499579"></a>

## BuildPatchServices::IChunkReferenceTracker::SelectFromNextReferences

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.h, строка 63 · prototype

```
TArray<FGuid> BuildPatchServices::IChunkReferenceTracker::SelectFromNextReferences(int32 Count,const TFunction<bool (const FGuid &)> & SelectPredicate) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499580"></a>

## BuildPatchServices::IChunkReferenceTracker::PopReference

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.h, строка 75 · prototype

```
bool BuildPatchServices::IChunkReferenceTracker::PopReference(const FGuid & ChunkId)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499581"></a>

## BuildPatchServices::IChunkReferenceTracker::GetRemainingChunkCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.h, строка 78 · prototype

```
int32 BuildPatchServices::IChunkReferenceTracker::GetRemainingChunkCount() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499582"></a>

## BuildPatchServices::IChunkReferenceTracker::CopyOutOrderedUseList

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.h, строка 82 · prototype

```
void BuildPatchServices::IChunkReferenceTracker::CopyOutOrderedUseList(TArray<FGuid> & OutUseList) const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499583"></a>

## BuildPatchServices::IChunkReferenceTracker::GetNextUsageForChunk

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.h, строка 86 · prototype

```
int32 BuildPatchServices::IChunkReferenceTracker::GetNextUsageForChunk(const FGuid & ChunkId,int32 & OutLastUsageIndex) const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499584"></a>

## BuildPatchServices::IChunkReferenceTracker::GetCurrentUsageIndex

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.h, строка 88 · prototype

```
int32 BuildPatchServices::IChunkReferenceTracker::GetCurrentUsageIndex() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499585"></a>

## BuildPatchServices::FChunkReferenceTrackerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.h, строка 104 · prototype

```
IChunkReferenceTracker * BuildPatchServices::FChunkReferenceTrackerFactory::Create(const IBuildManifestSet * Manifest,const TSet<FString> & FilesToConstruct)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499572)

Комментарий исходника

```
This implementation takes the install manifest and generates the internal data and chunk reference tracking based
off of a set of files that will be constructed.
@param InstallManifest   The install manifest to enumerate references from.
@param FilesToConstruct  The set of files to be installed, other files will not be considered.
@return the new IChunkReferenceTracker instance created.
```

<a id="sym-1499586"></a>

## BuildPatchServices::FChunkReferenceTrackerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.h, строка 112 · prototype

```
IChunkReferenceTracker * BuildPatchServices::FChunkReferenceTrackerFactory::Create(TArray<FGuid> CustomChunkReferences)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499573)

Комментарий исходника

```
This implementation takes custom chunk references to track. The array should be every chunk reference, including duplicates, in order of use.
See namespace CustomChunkReferencesHelpers for common setup examples to use.
@param CustomChunkReferences    The custom chunk references to track.
@return the new IChunkReferenceTracker instance created.
```

<a id="sym-1499587"></a>

## BuildPatchServices::CustomChunkReferencesHelpers::OrderedUniqueReferences

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.h, строка 127 · function

```
TArray<FGuid> BuildPatchServices::CustomChunkReferencesHelpers::OrderedUniqueReferences(const FBuildPatchAppManifestRef & InstallManifest)
```

AST · строки 127–151

```
129 Объявляет — TArray<FGuid> ChunkReferences;
131 Объявляет — TArray<FString> AllFiles;
132 Объявляет — TSet<FGuid> AllChunks;
133 Вызывает InstallManifest->GetFileList(AllFiles)
134 Перебор — for (const FString& File : AllFiles)
136   Объявляет — const FFileManifest* NewFileManifest = InstallManifest->GetFileManifest(File);
137   Если (NewFileManifest != nullptr)
139     Перебор — for (const FChunkPart& ChunkPart : NewFileManifest->ChunkParts)
141       Объявляет — bool bWasAlreadyInSet = false;
142       Вызывает AllChunks.Add(ChunkPart.Guid, &bWasAlreadyInSet)
143       Если (!bWasAlreadyInSet)
145         Вызывает ChunkReferences.Add(ChunkPart.Guid)
150 Возвращает ChunkReferences
```

<a id="sym-1499588"></a>

## BuildPatchServices::CustomChunkReferencesHelpers::OrderedUniquePatchReferences

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.h, строка 161 · function

```
TArray<FGuid> BuildPatchServices::CustomChunkReferencesHelpers::OrderedUniquePatchReferences(const FBuildPatchAppManifestRef & InstallManifest,const FBuildPatchAppManifestRef & CurrentManifest)
```

AST · строки 161–191

```
163 Объявляет — TArray<FGuid> ChunkReferences;
165 Объявляет — TArray<FString> AllFiles;
166 Объявляет — TSet<FGuid> OldChunks;
167 Объявляет — TSet<FGuid> NewChunks;
168 Вызывает CurrentManifest->GetDataList(OldChunks)
169 Вызывает InstallManifest->GetFileList(AllFiles)
170 Перебор — for (const FString& File : AllFiles)
172   Объявляет — const FFileManifest* NewFileManifest = InstallManifest->GetFileManifest(File);
173   Если (NewFileManifest != nullptr)
175     Перебор — for (const FChunkPart& ChunkPart : NewFileManifest->ChunkParts)
177       Объявляет — const bool bIsNewChunk = !OldChunks.Contains(ChunkPart.Guid);
178       Если (bIsNewChunk)
180         Объявляет — bool bWasAlreadyInSet = false;
181         Вызывает NewChunks.Add(ChunkPart.Guid, &bWasAlreadyInSet)
182         Если (!bWasAlreadyInSet)
184           Вызывает ChunkReferences.Add(ChunkPart.Guid)
190 Возвращает ChunkReferences
```

<a id="sym-1499589"></a>

## BuildPatchServices::CustomChunkReferencesHelpers::OrderedUniqueReferencesTagged

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.h, строка 200 · function

```
TArray<FGuid> BuildPatchServices::CustomChunkReferencesHelpers::OrderedUniqueReferencesTagged(const FBuildPatchAppManifestRef & InstallManifest,const TSet<FString> & InstallTagSet)
```

AST · строки 200–224

```
202 Объявляет — TArray<FGuid> ChunkReferences;
204 Объявляет — TArray<FString> TaggedFiles;
205 Объявляет — TSet<FGuid> TaggedChunks;
206 Вызывает InstallManifest->GetTaggedFileList(InstallTagSet, TaggedFiles)
207 Перебор — for (const FString& File : TaggedFiles)
209   Объявляет — const FFileManifest* NewFileManifest = InstallManifest->GetFileManifest(File);
210   Если (NewFileManifest != nullptr)
212     Перебор — for (const FChunkPart& ChunkPart : NewFileManifest->ChunkParts)
214       Объявляет — bool bWasAlreadyInSet = false;
215       Вызывает TaggedChunks.Add(ChunkPart.Guid, &bWasAlreadyInSet)
216       Если (!bWasAlreadyInSet)
218         Вызывает ChunkReferences.Add(ChunkPart.Guid)
223 Возвращает ChunkReferences
```

<a id="sym-1499590"></a>

## BuildPatchServices::CustomChunkReferencesHelpers::OrderedUniquePatchReferencesTagged

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkReferenceTracker.h, строка 237 · function

```
TArray<FGuid> BuildPatchServices::CustomChunkReferencesHelpers::OrderedUniquePatchReferencesTagged(const FBuildPatchAppManifestRef & InstallManifest,const TSet<FString> & InstallTagSet,const FBuildPatchAppManifestRef & CurrentManifest,const TSet<FString> & CurrentTagSet)
```

AST · строки 237–274

```
240 Объявляет — TSet<FString> FilesInstalled;
241 Объявляет — TSet<FGuid> ChunksRequired;
242 Объявляет — TSet<FGuid> ChunksInstalled;
243 Вызывает CurrentManifest->GetTaggedFileList(CurrentTagSet, FilesInstalled)
244 Вызывает CurrentManifest->GetChunksRequiredForFiles(FilesInstalled, ChunksRequired)
245 Вызывает CurrentManifest->EnumerateProducibleChunks(CurrentTagSet, ChunksRequired, ChunksInstalled)
247 Объявляет — TArray<FGuid> ChunkReferences;
249 Объявляет — TArray<FString> TaggedFiles;
250 Объявляет — TSet<FGuid> TaggedNewChunks;
251 Вызывает InstallManifest->GetTaggedFileList(InstallTagSet, TaggedFiles)
252 Перебор — for (const FString& TaggedFile : TaggedFiles)
254   Объявляет — const FFileManifest* const OldFileManifest = CurrentManifest->GetFileManifest(TaggedFile);
255   Объявляет — const FFileManifest* const NewFileManifest = InstallManifest->GetFileManifest(TaggedFile);
256   Если (!OldFileManifest || OldFileManifest->SHA1Hash != NewFileManifest->SHA1Hash || !FilesInstalled.Contains(TaggedFile))
258     Перебор — for (const FChunkPart& ChunkPart : NewFileManifest->ChunkParts)
260       Объявляет — const bool bIsNewChunk = !ChunksInstalled.Contains(ChunkPart.Guid);
261       Если (bIsNewChunk)
263         Объявляет — bool bWasAlreadyInSet = false;
264         Вызывает TaggedNewChunks.Add(ChunkPart.Guid, &bWasAlreadyInSet)
265         Если (!bWasAlreadyInSet)
267           Вызывает ChunkReferences.Add(ChunkPart.Guid)
273 Возвращает ChunkReferences
```

<a id="sym-1499591"></a>

## BuildPatchServices::IConstructorChunkSource::~IConstructorChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkSource.h, строка 18 · prototype

```
BuildPatchServices::IConstructorChunkSource::~IConstructorChunkSource()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499592"></a>

## BuildPatchServices::IConstructorChunkSource::DECLARE_DELEGATE_FourParams

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkSource.h, строка 20 · prototype

```
BuildPatchServices::IConstructorChunkSource::DECLARE_DELEGATE_FourParams(FChunkRequestCompleteDelegate,const FGuid & DataId,bool bAborted,bool bFailedToRead,void * UserPtr)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FChunkRequestCompleteDelegate,const FGuid & DataId,bool bAborted,bool bFailedToRead,void * UserPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1499593"></a>

## BuildPatchServices::IConstructorChunkSource::CreateRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkSource.h, строка 24 · prototype

```
FRequestProcessFn BuildPatchServices::IConstructorChunkSource::CreateRequest(const FGuid & DataId,FMutableMemoryView DestinationBuffer,void * UserPtr,FChunkRequestCompleteDelegate CompleteFn)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499594"></a>

## BuildPatchServices::IConstructorChunkSource::GetChunkUnavailableAt

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkSource.h, строка 27 · prototype

```
int32 BuildPatchServices::IConstructorChunkSource::GetChunkUnavailableAt(const FGuid & DataId) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499595"></a>

## BuildPatchServices::IChunkSource::~IChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkSource.h, строка 36 · prototype

```
BuildPatchServices::IChunkSource::~IChunkSource()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499596"></a>

## BuildPatchServices::IChunkSource::Get

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkSource.h, строка 43 · prototype

```
IChunkDataAccess * BuildPatchServices::IChunkSource::Get(const FGuid & DataId)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499597"></a>

## BuildPatchServices::IChunkSource::AddRuntimeRequirements

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkSource.h, строка 51 · prototype

```
TSet<FGuid> BuildPatchServices::IChunkSource::AddRuntimeRequirements(TSet<FGuid> NewRequirements)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499598"></a>

## BuildPatchServices::IChunkSource::AddRepeatRequirement

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkSource.h, строка 59 · prototype

```
bool BuildPatchServices::IChunkSource::AddRepeatRequirement(const FGuid & RepeatRequirement)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499599"></a>

## BuildPatchServices::IChunkSource::SetUnavailableChunksCallback

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkSource.h, строка 65 · prototype

```
void BuildPatchServices::IChunkSource::SetUnavailableChunksCallback(TFunction<void (TSet<FGuid>)> Callback)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499600"></a>

## BuildPatchServices::IChunkStore::~IChunkStore

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkStore.h, строка 17 · prototype

```
BuildPatchServices::IChunkStore::~IChunkStore()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499601"></a>

## BuildPatchServices::IChunkStore::Put

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkStore.h, строка 27 · prototype

```
void BuildPatchServices::IChunkStore::Put(const FGuid & DataId,TUniquePtr<IChunkDataAccess> ChunkData)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499602"></a>

## BuildPatchServices::IChunkStore::Get

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkStore.h, строка 35 · prototype

```
IChunkDataAccess * BuildPatchServices::IChunkStore::Get(const FGuid & DataId)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499603"></a>

## BuildPatchServices::IChunkStore::Remove

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkStore.h, строка 44 · prototype

```
TUniquePtr<IChunkDataAccess> BuildPatchServices::IChunkStore::Remove(const FGuid & DataId)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499604"></a>

## BuildPatchServices::IChunkStore::GetSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkStore.h, строка 50 · prototype

```
int32 BuildPatchServices::IChunkStore::GetSize() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499605"></a>

## BuildPatchServices::IChunkStore::SetLostChunkCallback

Source/Runtime/Online/BuildPatchServices/Private/Installer/ChunkStore.h, строка 60 · prototype

```
void BuildPatchServices::IChunkStore::SetLostChunkCallback(TFunction<void (const FGuid &)> Callback)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499606"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 29 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCloudChunkSource,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1499607"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY(LogCloudChunkSource)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1499608"></a>

## BuildPatchServices::FChunkSuccessRate::FChunkSuccessRate

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 40 · prototype

```
BuildPatchServices::FChunkSuccessRate::FChunkSuccessRate()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499613)

<a id="sym-1499609"></a>

## BuildPatchServices::FChunkSuccessRate::GetOverall

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 42 · prototype

```
double BuildPatchServices::FChunkSuccessRate::GetOverall()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499614)

<a id="sym-1499610"></a>

## BuildPatchServices::FChunkSuccessRate::GetImmediate

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 43 · prototype

```
double BuildPatchServices::FChunkSuccessRate::GetImmediate()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499615)

<a id="sym-1499611"></a>

## BuildPatchServices::FChunkSuccessRate::AddSuccess

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 44 · prototype

```
void BuildPatchServices::FChunkSuccessRate::AddSuccess()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499616)

<a id="sym-1499612"></a>

## BuildPatchServices::FChunkSuccessRate::AddFail

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 45 · prototype

```
void BuildPatchServices::FChunkSuccessRate::AddFail()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499617)

<a id="sym-1499613"></a>

## BuildPatchServices::FChunkSuccessRate::FChunkSuccessRate

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 55 · function

```
BuildPatchServices::FChunkSuccessRate::FChunkSuccessRate()
```

AST · строки 55–62

```
56 Инициализирует — : LastAverage(1.0L) , ImmediateAccumulatedValue(0.0L) , ImmediateValueCount(0.0L) , TotalAccumulatedValue(0.0L) , TotalValueCount(0.0L)
61 Пустое тело функции.
```

<a id="sym-1499614"></a>

## BuildPatchServices::FChunkSuccessRate::GetOverall

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 64 · function

```
double BuildPatchServices::FChunkSuccessRate::GetOverall()
```

AST · строки 64–71

```
66 Если (!(TotalValueCount > 0.0L))
68   Возвращает 0.0L
70 Возвращает TotalAccumulatedValue / TotalValueCount
```

<a id="sym-1499615"></a>

## BuildPatchServices::FChunkSuccessRate::GetImmediate

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 72 · function

```
double BuildPatchServices::FChunkSuccessRate::GetImmediate()
```

AST · строки 72–83

```
74 Объявляет — static const uint32 MinimumCount = 3U;
76 Если (ImmediateValueCount >= MinimumCount)
78   Записывает в LastAverage значение ImmediateAccumulatedValue / ImmediateValueCount
79   Записывает в ImmediateAccumulatedValue значение ImmediateValueCount = 0.0L
82 Возвращает LastAverage
```

<a id="sym-1499616"></a>

## BuildPatchServices::FChunkSuccessRate::AddSuccess

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 84 · function

```
void BuildPatchServices::FChunkSuccessRate::AddSuccess()
```

AST · строки 84–90

```
86 Обновляет ImmediateAccumulatedValue операцией += с 1.0L
87 Обновляет ImmediateValueCount операцией += с 1.0L
88 Обновляет TotalAccumulatedValue операцией += с 1.0L
89 Обновляет TotalValueCount операцией += с 1.0L
```

<a id="sym-1499617"></a>

## BuildPatchServices::FChunkSuccessRate::AddFail

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 92 · function

```
void BuildPatchServices::FChunkSuccessRate::AddFail()
```

AST · строки 92–96

```
94 Обновляет ImmediateValueCount операцией += с 1.0L
95 Обновляет TotalValueCount операцией += с 1.0L
```

<a id="sym-1499618"></a>

## BuildPatchServices::GetRetryDelay

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 98 · function

```
float BuildPatchServices::GetRetryDelay(const TArray<float> & RetryDelayTimes,int32 RetryNum)
```

AST · строки 98–102

```
100 Объявляет — const int32 RetryTimeIndex = FMath::Clamp<int32>(RetryNum - 1, 0, RetryDelayTimes.Num() - 1);
101 Возвращает RetryDelayTimes[RetryTimeIndex]
```

<a id="sym-1499619"></a>

## BuildPatchServices::GetDownloadHealth

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 104 · function

```
EBuildPatchDownloadHealth BuildPatchServices::GetDownloadHealth(bool bIsDisconnected,const TArray<float> & HealthPercentages,float ChunkSuccessRate)
```

AST · строки 104–128

```
106 Объявляет — EBuildPatchDownloadHealth DownloadHealth;
107 Если (bIsDisconnected)
109   Записывает в DownloadHealth значение EBuildPatchDownloadHealth::Disconnected
111 Иначе
111   Если (ChunkSuccessRate >= HealthPercentages[(int32)EBuildPatchDownloadHealth::Excellent])
113     Записывает в DownloadHealth значение EBuildPatchDownloadHealth::Excellent
115   Иначе
115     Если (ChunkSuccessRate >= HealthPercentages[(int32)EBuildPatchDownloadHealth::Good])
117       Записывает в DownloadHealth значение EBuildPatchDownloadHealth::Good
119     Иначе
119       Если (ChunkSuccessRate >= HealthPercentages[(int32)EBuildPatchDownloadHealth::OK])
121         Записывает в DownloadHealth значение EBuildPatchDownloadHealth::OK
123       Иначе
125         Записывает в DownloadHealth значение EBuildPatchDownloadHealth::Poor
127 Возвращает DownloadHealth
```

<a id="sym-1499620"></a>

## BuildPatchServices::FDownloadRateLimiter::FDownloadRateLimiter

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 143 · function

```
BuildPatchServices::FDownloadRateLimiter::FDownloadRateLimiter(uint64 InRateLimitBps)
```

AST · строки 143–146

```
144 Инициализирует — : RateLimitBps(InRateLimitBps) , TokenCount(InRateLimitBps) , LastTickCycleCount(0)
146 Пустое тело функции.
```

<a id="sym-1499621"></a>

## BuildPatchServices::FDownloadRateLimiter::Tick

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 151 · function

```
void BuildPatchServices::FDownloadRateLimiter::Tick()
```

AST · строки 151–177

```
155 Объявляет — const uint64 MaxBurstValue = MaxBurstSize();
157 Объявляет — uint64 CurrentTickCycleCount = FStatsCollector::GetCycles();
160 Если (LastTickCycleCount != 0)
163   Объявляет — uint64 ExpectedTokenCount, NewTokenCount;
164   Тело цикла — do
166     Записывает в ExpectedTokenCount значение TokenCount.Load()
167     Записывает в CurrentTickCycleCount значение FStatsCollector::GetCycles()
168     Объявляет — const uint64 Increment = (uint64)(RateLimitBps.Load() * FStatsCollector::CyclesToSeconds(CurrentTickCycleCount - LastTickCycleCount));
169     Записывает в NewTokenCount значение FMath::Min(ExpectedTokenCount + Increment, MaxBurstValue)
164   Условие продолжения — (!TokenCount.CompareExchange(ExpectedTokenCount, NewTokenCount))
176 Записывает в LastTickCycleCount значение CurrentTickCycleCount
```

<a id="sym-1499622"></a>

## BuildPatchServices::FDownloadRateLimiter::SetRateLimitBps

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 183 · function

```
void BuildPatchServices::FDownloadRateLimiter::SetRateLimitBps(uint64 InRateLimitBps)
```

AST · строки 183–187

```
185 Вызывает RateLimitBps.Exchange(InRateLimitBps)
186 Вызывает TokenCount.Exchange(InRateLimitBps)
```

<a id="sym-1499623"></a>

## BuildPatchServices::FDownloadRateLimiter::TrySchedule

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 194 · function

```
uint64 BuildPatchServices::FDownloadRateLimiter::TrySchedule(uint64 ChunkSizeBytes)
```

AST · строки 194–241

```
198 Объявляет — const uint64 MaxBurstValue = MaxBurstSize();
207 Объявляет — const uint64 TokenCost = ChunkSizeBytes > MaxBurstValue ? MaxBurstValue : ChunkSizeBytes;
210 Объявляет — uint64 BytesPerSecondLimit = RateLimitBps.Load();
212 Если (BytesPerSecondLimit != 0)
216   Объявляет — uint64 ExpectedTokenCount, NewTokenCount;
217   Тело цикла — do
220     Записывает в ExpectedTokenCount значение TokenCount.Load()
221     Если (ExpectedTokenCount < TokenCost)
224       Объявляет — uint64 NeededBytes = TokenCost - ExpectedTokenCount;
225       Объявляет — uint64 BytesPerMsLimit = FMath::Max(1ULL, BytesPerSecondLimit / 1000);
228       Объявляет — uint64 MsUntilToken = FMath::Max(1ULL, NeededBytes / BytesPerMsLimit);
229       Возвращает MsUntilToken
233     Записывает в NewTokenCount значение ExpectedTokenCount - TokenCost
217   Условие продолжения — (!TokenCount.CompareExchange(ExpectedTokenCount, NewTokenCount))
240 Возвращает 0
```

<a id="sym-1499624"></a>

## BuildPatchServices::FDownloadRateLimiter::Refund

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 247 · function

```
void BuildPatchServices::FDownloadRateLimiter::Refund(uint64 ChunkSizeBytes)
```

AST · строки 247–259

```
249 Если (RateLimitBps.Load() != 0)
251   Объявляет — uint64 ExpectedTokenCount, NewTokenCount;
252   Тело цикла — do
254     Записывает в ExpectedTokenCount значение TokenCount.Load()
255     Записывает в NewTokenCount значение FMath::Min(MaxBurstSize(), ExpectedTokenCount + ChunkSizeBytes)
252   Условие продолжения — (!TokenCount.CompareExchange(ExpectedTokenCount, NewTokenCount))
```

<a id="sym-1499625"></a>

## BuildPatchServices::FDownloadRateLimiter::MaxBurstSize

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 266 · function

```
uint64 BuildPatchServices::FDownloadRateLimiter::MaxBurstSize(void) const
```

AST · строки 266–266

```
266 Возвращает RateLimitBps.Load() * BurstMultiplier
```

<a id="sym-1499626"></a>

## BuildPatchServices::FCloudChunkSource::FDownloadDelegates::OnDownloadProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 289 · prototype

```
void BuildPatchServices::FCloudChunkSource::FDownloadDelegates::OnDownloadProgress(int32 RequestId,uint64 BytesSoFar)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499644)

<a id="sym-1499627"></a>

## BuildPatchServices::FCloudChunkSource::FDownloadDelegates::OnDownloadComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 290 · prototype

```
void BuildPatchServices::FCloudChunkSource::FDownloadDelegates::OnDownloadComplete(int32 RequestId,const FDownloadRef & Download)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499645)

<a id="sym-1499628"></a>

## BuildPatchServices::FCloudChunkSource::FDownloadDelegates::GetCompletedDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 292 · prototype

```
TMap<int32,FDownloadRef> BuildPatchServices::FCloudChunkSource::FDownloadDelegates::GetCompletedDownloads()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499647)

<a id="sym-1499629"></a>

## BuildPatchServices::FCloudChunkSource::FDownloadDelegates::GetSecondsSinceLastData

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 296 · prototype

```
double BuildPatchServices::FCloudChunkSource::FDownloadDelegates::GetSecondsSinceLastData() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499646)

Комментарий исходника

```
Returns the number of seconds since the last data was received.
Tracking health and connection state
```

<a id="sym-1499630"></a>

## BuildPatchServices::FCloudChunkSource::FTaskInfo::FTaskInfo

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 312 · prototype

```
BuildPatchServices::FCloudChunkSource::FTaskInfo::FTaskInfo()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499648)

<a id="sym-1499631"></a>

## BuildPatchServices::FCloudChunkSource::FCloudChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 326 · prototype

```
BuildPatchServices::FCloudChunkSource::FCloudChunkSource(FCloudSourceConfig InConfiguration,IPlatform * Platform,IChunkStore * InChunkStore,IDownloadService * InDownloadService,IChunkReferenceTracker * InChunkReferenceTracker,IChunkDataSerialization * InChunkDataSerialization,IMessagePump * InMessagePump,IInstallerError * InInstallerError,IDownloadConnectionCount * InDownloadConnectionCount,ICloudChunkSourceStat * InCloudChunkSourceStat,IBuildManifestSet * ManifestSet,TSet<FGuid> InInitialDownloadSet)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499649)

<a id="sym-1499632"></a>

## BuildPatchServices::FCloudChunkSource::~FCloudChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 327 · prototype

```
BuildPatchServices::FCloudChunkSource::~FCloudChunkSource()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499651)

<a id="sym-1499633"></a>

## BuildPatchServices::FCloudChunkSource::SetPaused

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 330 · prototype

```
void BuildPatchServices::FCloudChunkSource::SetPaused(bool bInIsPaused)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499652)

Комментарий исходника

```
IControllable interface begin.
```

<a id="sym-1499634"></a>

## BuildPatchServices::FCloudChunkSource::Abort

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 331 · prototype

```
void BuildPatchServices::FCloudChunkSource::Abort()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499653)

<a id="sym-1499635"></a>

## BuildPatchServices::FCloudChunkSource::Reset

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 332 · prototype

```
void BuildPatchServices::FCloudChunkSource::Reset()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499654)

<a id="sym-1499636"></a>

## BuildPatchServices::FCloudChunkSource::Get

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 336 · prototype

```
IChunkDataAccess * BuildPatchServices::FCloudChunkSource::Get(const FGuid & DataId)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499655)

Комментарий исходника

```
IChunkSource interface begin.
```

<a id="sym-1499637"></a>

## BuildPatchServices::FCloudChunkSource::AddRuntimeRequirements

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 337 · prototype

```
TSet<FGuid> BuildPatchServices::FCloudChunkSource::AddRuntimeRequirements(TSet<FGuid> NewRequirements)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499656)

<a id="sym-1499638"></a>

## BuildPatchServices::FCloudChunkSource::AddRepeatRequirement

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 338 · prototype

```
bool BuildPatchServices::FCloudChunkSource::AddRepeatRequirement(const FGuid & RepeatRequirement)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499657)

<a id="sym-1499639"></a>

## BuildPatchServices::FCloudChunkSource::SetUnavailableChunksCallback

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 339 · prototype

```
void BuildPatchServices::FCloudChunkSource::SetUnavailableChunksCallback(TFunction<void (TSet<FGuid>)> Callback)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499658)

<a id="sym-1499640"></a>

## BuildPatchServices::FCloudChunkSource::SetDownloadBytesPerSecondLimit

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 343 · prototype

```
void BuildPatchServices::FCloudChunkSource::SetDownloadBytesPerSecondLimit(uint64 InDownloadRateLimitBps)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499659)

Комментарий исходника

```
ICloudChunkSource interface begin.
```

<a id="sym-1499641"></a>

## BuildPatchServices::FCloudChunkSource::ThreadRun

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 344 · prototype

```
void BuildPatchServices::FCloudChunkSource::ThreadRun()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499664)

<a id="sym-1499642"></a>

## BuildPatchServices::FCloudChunkSource::EnsureAquiring

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 348 · prototype

```
void BuildPatchServices::FCloudChunkSource::EnsureAquiring(const FGuid & DataId)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499660)

<a id="sym-1499643"></a>

## BuildPatchServices::FCloudChunkSource::GetNextTask

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 350 · prototype

```
FGuid BuildPatchServices::FCloudChunkSource::GetNextTask(const TMap<FGuid,FTaskInfo> & TaskInfos,const TMap<int32,FGuid> & InFlightDownloads,const TSet<FGuid> & TotalRequiredChunks,const TSet<FGuid> & PriorityRequests,const TSet<FGuid> & FailedDownloads,const TSet<FGuid> & Stored,TArray<FGuid> & DownloadQueue,EBuildPatchDownloadHealth DownloadHealth)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499661)

<a id="sym-1499644"></a>

## BuildPatchServices::FCloudChunkSource::FDownloadDelegates::OnDownloadProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 395 · function

```
void BuildPatchServices::FCloudChunkSource::FDownloadDelegates::OnDownloadProgress(int32 RequestId,uint64 BytesSoFar)
```

Границы Ctags · строки 395–398

```
397 Записывает в CyclesAtLastData значение FStatsCollector::GetCycles()
```

<a id="sym-1499645"></a>

## BuildPatchServices::FCloudChunkSource::FDownloadDelegates::OnDownloadComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 400 · function

```
void BuildPatchServices::FCloudChunkSource::FDownloadDelegates::OnDownloadComplete(int32 RequestId,const FDownloadRef & Download)
```

Границы Ctags · строки 400–404

```
402 Объявляет — FScopeLock ScopeLock(&CompletedDownloadsCS);
403 Вызывает CompletedDownloads.Add(RequestId, Download)
```

<a id="sym-1499646"></a>

## BuildPatchServices::FCloudChunkSource::FDownloadDelegates::GetSecondsSinceLastData

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 406 · function

```
double BuildPatchServices::FCloudChunkSource::FDownloadDelegates::GetSecondsSinceLastData() const
```

Границы Ctags · строки 406–409

```
408 Возвращает FStatsCollector::CyclesToSeconds(FStatsCollector::GetCycles() - CyclesAtLastData)
```

<a id="sym-1499647"></a>

## BuildPatchServices::FCloudChunkSource::FDownloadDelegates::GetCompletedDownloads

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 411 · function

```
TMap<int32,FDownloadRef> BuildPatchServices::FCloudChunkSource::FDownloadDelegates::GetCompletedDownloads()
```

Границы Ctags · строки 411–415

```
413 Объявляет — FScopeLock ScopeLock(&CompletedDownloadsCS);
414 Возвращает MoveTemp(CompletedDownloads)
```

<a id="sym-1499648"></a>

## BuildPatchServices::FCloudChunkSource::FTaskInfo::FTaskInfo

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 417 · function

```
BuildPatchServices::FCloudChunkSource::FTaskInfo::FTaskInfo()
```

Границы Ctags · строки 417–423

```
422 Пустое тело функции.
```

<a id="sym-1499649"></a>

## BuildPatchServices::FCloudChunkSource::FCloudChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 425 · function

```
BuildPatchServices::FCloudChunkSource::FCloudChunkSource(FCloudSourceConfig InConfiguration,IPlatform * InPlatform,IChunkStore * InChunkStore,IDownloadService * InDownloadService,IChunkReferenceTracker * InChunkReferenceTracker,IChunkDataSerialization * InChunkDataSerialization,IMessagePump * InMessagePump,IInstallerError * InInstallerError,IDownloadConnectionCount * InDownloadConnectionCount,ICloudChunkSourceStat * InCloudChunkSourceStat,IBuildManifestSet * InManifestSet,TSet<FGuid> InInitialDownloadSet)
```

AST · строки 425–456

```
426 Инициализирует — : Configuration(MoveTemp(InConfiguration)) , Platform(InPlatform) , ChunkStore(InChunkStore) , DownloadService(InDownloadService) , ChunkReferenceTracker(InChunkReferenceTracker) , ChunkDataSerialization(InChunkDataSerialization) , MessagePump(InMessagePump) , InstallerError(InInstallerError) , CloudChunkSourceStat(InCloudChunkSourceStat) , ManifestSet(InManifestSet) , InitialDownloadSet(MoveTemp(InInitialDownloadSet)) , Promise() , Future() , Thread(nullptr) , bIsPaused(false) , bShouldAbort(false) , DownloadRateLimiter(InConfiguration.DownloadRateLimitBps) , RequestedDownloadsCS() , RequestedDownloads() , DownloadCount(InDownloadConnectionCount)
447 Вызывает CloudDirFailureCount.SetNumZeroed(Configuration.CloudRoots.Num())
449 Записывает в Future значение Promise.GetFuture()
450 Если (Configuration.bRunOwnThread)
452   Вызывает check(Configuration.SharedContext)
453   Записывает в Thread значение Configuration.SharedContext->CreateThread()
454   Вызывает Thread->RunTask([this]() { ThreadRun(); })
```

<a id="sym-1499650"></a>

## BuildPatchServices::FCloudChunkSource::FCloudChunkSource::__anon4ed8b4580102

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 454 · function

```
BuildPatchServices::FCloudChunkSource::FCloudChunkSource::__anon4ed8b4580102()
```

Лямбда AST · строки 454–454

```
454 Захват лямбды — [this]
454 Вызывает ThreadRun()
```

<a id="sym-1499651"></a>

## BuildPatchServices::FCloudChunkSource::~FCloudChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 458 · function

```
BuildPatchServices::FCloudChunkSource::~FCloudChunkSource()
```

AST · строки 458–468

```
460 Записывает в bShouldAbort значение true
461 Вызывает Future.Wait()
463 Если (Thread)
465   Вызывает Configuration.SharedContext->ReleaseThread(Thread)
466   Записывает в Thread значение nullptr
```

<a id="sym-1499652"></a>

## BuildPatchServices::FCloudChunkSource::SetPaused

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 470 · function

```
void BuildPatchServices::FCloudChunkSource::SetPaused(bool bInIsPaused)
```

Выполняет присваивание bIsPaused из bInIsPaused. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 470–473

```
472 Записывает в bIsPaused значение bInIsPaused
```

<a id="sym-1499653"></a>

## BuildPatchServices::FCloudChunkSource::Abort

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 475 · function

```
void BuildPatchServices::FCloudChunkSource::Abort()
```

Выполняет присваивание bShouldAbort из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 475–478

```
477 Записывает в bShouldAbort значение true
```

<a id="sym-1499654"></a>

## BuildPatchServices::FCloudChunkSource::Reset

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 480 · function

```
void BuildPatchServices::FCloudChunkSource::Reset()
```

Выполняет присваивание bShouldAbort из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 480–483

```
482 Записывает в bShouldAbort значение false
```

<a id="sym-1499655"></a>

## BuildPatchServices::FCloudChunkSource::Get

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 485 · function

```
IChunkDataAccess * BuildPatchServices::FCloudChunkSource::Get(const FGuid & DataId)
```

AST · строки 485–500

```
487 Объявляет — IChunkDataAccess* ChunkData = ChunkStore->Get(DataId);
488 Если (ChunkData == nullptr)
491   Вызывает EnsureAquiring(DataId)
494   Цикл с условием — while ((ChunkData = ChunkStore->Get(DataId)) == nullptr && !bShouldAbort)
496     Вызывает Platform->Sleep(0.01f)
499 Возвращает ChunkData
```

<a id="sym-1499656"></a>

## BuildPatchServices::FCloudChunkSource::AddRuntimeRequirements

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 502 · function

```
TSet<FGuid> BuildPatchServices::FCloudChunkSource::AddRuntimeRequirements(TSet<FGuid> NewRequirements)
```

AST · строки 502–508

```
504 Вызывает CloudChunkSourceStat->OnAcceptedNewRequirements(NewRequirements)
505 Вызывает RuntimeRequestMessages.Enqueue(MoveTemp(NewRequirements))
507 Возвращает TSet<FGuid>()
```

<a id="sym-1499657"></a>

## BuildPatchServices::FCloudChunkSource::AddRepeatRequirement

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 510 · function

```
bool BuildPatchServices::FCloudChunkSource::AddRepeatRequirement(const FGuid & RepeatRequirement)
```

AST · строки 510–515

```
512 Вызывает RepeatRequirementMessages.Enqueue(RepeatRequirement)
514 Возвращает true
```

<a id="sym-1499658"></a>

## BuildPatchServices::FCloudChunkSource::SetUnavailableChunksCallback

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 517 · function

```
void BuildPatchServices::FCloudChunkSource::SetUnavailableChunksCallback(TFunction<void (TSet<FGuid>)> Callback)
```

AST · строки 517–520

```
518 Пустое тело функции.
```

<a id="sym-1499659"></a>

## BuildPatchServices::FCloudChunkSource::SetDownloadBytesPerSecondLimit

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 522 · function

```
void BuildPatchServices::FCloudChunkSource::SetDownloadBytesPerSecondLimit(uint64 InDownloadRateLimitBps)
```

Передаёт управление DownloadRateLimiter.SetRateLimitBps с аргументами InDownloadRateLimitBps. Сам вызов записан как отдельная инструкция.

AST · строки 522–525

```
524 Вызывает DownloadRateLimiter.SetRateLimitBps(InDownloadRateLimitBps)
```

<a id="sym-1499660"></a>

## BuildPatchServices::FCloudChunkSource::EnsureAquiring

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 527 · function

```
void BuildPatchServices::FCloudChunkSource::EnsureAquiring(const FGuid & DataId)
```

AST · строки 527–531

```
529 Объявляет — FScopeLock ScopeLock(&RequestedDownloadsCS);
530 Вызывает RequestedDownloads.Add(DataId)
```

<a id="sym-1499661"></a>

## BuildPatchServices::FCloudChunkSource::GetNextTask

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 533 · function

```
FGuid BuildPatchServices::FCloudChunkSource::GetNextTask(const TMap<FGuid,FTaskInfo> & TaskInfos,const TMap<int32,FGuid> & InFlightDownloads,const TSet<FGuid> & TotalRequiredChunks,const TSet<FGuid> & PriorityRequests,const TSet<FGuid> & FailedDownloads,const TSet<FGuid> & Stored,TArray<FGuid> & DownloadQueue,EBuildPatchDownloadHealth DownloadHealth)
```

AST · строки 533–600

```
536 Если (bShouldAbort)
538   Возвращает FGuid()
542 Если (PriorityRequests.Num() > 0)
544   Возвращает *PriorityRequests.CreateConstIterator()
548 Объявляет — const double SecondsNow = FStatsCollector::GetSeconds();
549 Объявляет — FGuid ChunkToRetry;
550 Цикл — for (auto FailedIt = FailedDownloads.CreateConstIterator(); FailedIt && !ChunkToRetry.IsValid(); ++FailedIt)
552   Объявляет — const FTaskInfo& FailedDownload = TaskInfos[*FailedIt];
553   Объявляет — const double SecondsSinceFailure = SecondsNow - FailedDownload.SecondsAtFail;
554   Если (SecondsSinceFailure >= GetRetryDelay(Configuration.RetryDelayTimes, FailedDownload.RetryNum))
556     Записывает в ChunkToRetry значение *FailedIt
559 Если (ChunkToRetry.IsValid())
561   Возвращает ChunkToRetry
565 Объявляет — uint32 NumProcessing = InFlightDownloads.Num() + FailedDownloads.Num();
566 Объявляет — const uint32 MaxDownloads = DownloadCount->GetAdjustedCount(InFlightDownloads.Num(), DownloadHealth);
568 Если ( NumProcessing < MaxDownloads)
571   Если (DownloadQueue.Num() == 0)
574     Объявляет — TFunction<bool(const FGuid&)> SelectPredicate = [&TotalRequiredChunks](const FGuid& ChunkId) { return TotalRequiredChunks.Contains(ChunkId); };
576     Объявляет — int32 SearchLength = FMath::Max(ChunkStore->GetSize(), Configuration.PreFetchMinimum);
577     Записывает в DownloadQueue значение ChunkReferenceTracker->SelectFromNextReferences(SearchLength, SelectPredicate)
579     Объявляет — TFunction<bool(const FGuid&)> RemovePredicate = [&TaskInfos, &FailedDownloads, &Stored](const FGuid& ChunkId) { const FTaskInfo* TaskInfo = TaskInfos.Find(ChunkId); return (TaskInfo && TaskInfo->bQueuedForDownload) || FailedDownloads.Contains(ChunkId) || Stored.Contains(ChunkId); };
585     Вызывает DownloadQueue.RemoveAll(RemovePredicate)
587     Вызывает DownloadQueue.SetNum(FMath::Min(DownloadQueue.Num(), Configuration.PreFetchMaximum), EAllowShrinking::No)
589     Вызывает Algo::Reverse(DownloadQueue)
593   Если (DownloadQueue.Num() > 0)
595     Возвращает DownloadQueue.Last()
599 Возвращает FGuid()
```

<a id="sym-1499662"></a>

## BuildPatchServices::FCloudChunkSource::GetNextTask::__anon4ed8b4580202

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 574 · function

```
BuildPatchServices::FCloudChunkSource::GetNextTask::__anon4ed8b4580202(const FGuid& ChunkId)
```

Лямбда AST · строки 574–574

```
574 Захват лямбды — [&TotalRequiredChunks]
574 Возвращает TotalRequiredChunks.Contains(ChunkId)
```

<a id="sym-1499663"></a>

## BuildPatchServices::FCloudChunkSource::GetNextTask::__anon4ed8b4580302

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 580 · function

```
BuildPatchServices::FCloudChunkSource::GetNextTask::__anon4ed8b4580302(const FGuid& ChunkId)
```

Лямбда AST · строки 580–583

```
579 Захват лямбды — [&TaskInfos, &FailedDownloads, &Stored]
581 Объявляет — const FTaskInfo* TaskInfo = TaskInfos.Find(ChunkId);
582 Возвращает (TaskInfo && TaskInfo->bQueuedForDownload) || FailedDownloads.Contains(ChunkId) || Stored.Contains(ChunkId)
```

<a id="sym-1499664"></a>

## BuildPatchServices::FCloudChunkSource::ThreadRun

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 602 · function

```
void BuildPatchServices::FCloudChunkSource::ThreadRun()
```

AST · строки 602–1055

```
604 Объявляет — TMap<FGuid, FTaskInfo> TaskInfos;
605 Объявляет — TMap<int32, FGuid> InFlightDownloads;
606 Объявляет — TSet<FGuid> FailedDownloads;
607 Объявляет — TSet<FGuid> PlacedInStore;
608 Объявляет — TSet<FGuid> PriorityRequests;
609 Объявляет — TArray<FGuid> DownloadQueue;
610 Объявляет — bool bDownloadsStarted = Configuration.bBeginDownloadsOnFirstGet == false;
611 Объявляет — bool bTotalRequiredTrimmed = false;
612 Объявляет — FMeanValue MeanChunkTime;
613 Объявляет — FChunkSuccessRate ChunkSuccessRate;
614 Объявляет — EBuildPatchDownloadHealth TrackedDownloadHealth = EBuildPatchDownloadHealth::Excellent;
615 Объявляет — int32 TrackedActiveRequestCount = 0;
616 Объявляет — int32 TrackedActiveRequestAverageSum = 0;
617 Объявляет — int32 TrackedActiveRequestAverageCount = 0;
618 Объявляет — double SecondsAtLastTrackedAverage = 0;
619 Объявляет — TSet<FGuid> TotalRequiredChunks = InitialDownloadSet;
620 Объявляет — uint64 TotalRequiredChunkSize = ManifestSet->GetDownloadSize(TotalRequiredChunks);
621 Объявляет — uint64 TotalReceivedData = 0;
622 Объявляет — uint64 RepeatRequirementSize = 0;
623 Объявляет — const TSharedRef<FDownloadDelegates, ESPMode::ThreadSafe> DownloadDelegates = MakeShared<FDownloadDelegates, ESPMode::ThreadSafe>();
625 Объявляет — FDownloadProgressDelegate OnDownloadProgressDelegate(FDownloadProgressDelegate::CreateThreadSafeSP(DownloadDelegates, &FDownloadDelegates::OnDownloadProgress));
626 Объявляет — FDownloadCompleteDelegate OnDownloadCompleteDelegate(FDownloadCompleteDelegate::CreateThreadSafeSP(DownloadDelegates, &FDownloadDelegates::OnDownloadComplete));
629 Операция — typedef TTuple<FGuid, FChunkUriResponse> FGuidUriResponse;
630 Операция — typedef TQueue<FGuidUriResponse, EQueueMode::Mpsc> FGuidUriResponseQueue;
631 Объявляет — TSharedRef<FGuidUriResponseQueue, ESPMode::ThreadSafe> ChunkUriResponsesRef = MakeShared<FGuidUriResponseQueue>();
632 Объявляет — TWeakPtr<FGuidUriResponseQueue, ESPMode::ThreadSafe> WeakChunkUriResponses = ChunkUriResponsesRef;
633 Объявляет — FGuidUriResponseQueue& ChunkUriResponses = ChunkUriResponsesRef.Get();
634 Объявляет — TSet<FGuid> RequestedChunkUris;
635 Объявляет — TMap<FGuid, FChunkUriResponse> ChunkUris;
638 Вызывает CloudChunkSourceStat->OnRequiredDataUpdated(TotalRequiredChunkSize + RepeatRequirementSize)
639 Вызывает CloudChunkSourceStat->OnReceivedDataUpdated(TotalReceivedData)
640 Вызывает CloudChunkSourceStat->OnDownloadHealthUpdated(TrackedDownloadHealth)
641 Вызывает CloudChunkSourceStat->OnSuccessRateUpdated(ChunkSuccessRate.GetOverall())
642 Вызывает CloudChunkSourceStat->OnActiveRequestCountUpdated(TrackedActiveRequestCount)
644 Цикл с условием — while (!bShouldAbort)
646   Объявляет — bool bRequiredDataUpdated = false;
647   Вызывает DownloadRateLimiter.Tick()
650   Объявляет — FGuid RepeatRequirement;
651   Цикл с условием — while (RepeatRequirementMessages.Dequeue(RepeatRequirement))
653     Если (PlacedInStore.Remove(RepeatRequirement) > 0)
655       Вызывает RequestedChunkUris.Remove(RepeatRequirement)
656       Обновляет RepeatRequirementSize операцией += с ManifestSet->GetDownloadSize(RepeatRequirement)
657       Записывает в bRequiredDataUpdated значение true
661   Объявляет — TSet<FGuid> Temp;
662   Цикл с условием — while (RuntimeRequestMessages.Dequeue(Temp))
664     Записывает в Temp значение Temp.Intersect(ChunkReferenceTracker->GetReferencedChunks())
665     Записывает в Temp значение Temp.Difference(TotalRequiredChunks)
666     Если (Temp.Num() > 0)
668       Обновляет TotalRequiredChunkSize операцией += с ManifestSet->GetDownloadSize(Temp)
669       Вызывает TotalRequiredChunks.Append(MoveTemp(Temp))
670       Записывает в bRequiredDataUpdated значение true
674   Объявляет — TArray<FGuid> FrameRequestedDownloads;
675   Вызывает RequestedDownloadsCS.Lock()
676   Записывает в FrameRequestedDownloads значение MoveTemp(RequestedDownloads)
677   Вызывает RequestedDownloadsCS.Unlock()
678   Объявляет — TSet<FGuid> PriorityUrlRequests;
679   Перебор — for (const FGuid& FrameRequestedDownload : FrameRequestedDownloads)
681     Записывает в bDownloadsStarted значение true
682     Если (!TaskInfos.Contains(FrameRequestedDownload) && !PlacedInStore.Contains(FrameRequestedDownload))
684       Вызывает PriorityRequests.Add(FrameRequestedDownload)
685       Если (!RequestedChunkUris.Contains(FrameRequestedDownload))
687         Вызывает PriorityUrlRequests.Add(FrameRequestedDownload)
688         Вызывает UE_LOGF(LogCloudChunkSource, Log, "New chunk uri priority request: %ls", *FrameRequestedDownload.ToString())
690       Иначе
692         Вызывает UE_LOGF(LogCloudChunkSource, Log, "New priority request: %ls", *FrameRequestedDownload.ToString())
694       Если (!TotalRequiredChunks.Contains(FrameRequestedDownload))
696         Вызывает TotalRequiredChunks.Add(FrameRequestedDownload)
697         Обновляет TotalRequiredChunkSize операцией += с ManifestSet->GetDownloadSize(FrameRequestedDownload)
698         Записывает в bRequiredDataUpdated значение true
703   Объявляет — TFunction<bool(const FGuid&)> SelectPredicate = [&TotalRequiredChunks, &RequestedChunkUris](const FGuid& ChunkId) { // if we requre it and we haven't already requested it. return TotalRequiredChunks.Contains(ChunkId) && !RequestedChunkUris.Contains(ChunkId); };
709   Объявляет — TSet<FGuid> ChunkUrisToRequest;
711   Если (TotalRequiredChunks.Num())
713     Записывает в ChunkUrisToRequest значение TSet<FGuid> { ChunkReferenceTracker->SelectFromNextReferences(FGenericPlatformMath::Max(1, Configuration.PreFetchMaximum - PriorityUrlRequests.Num()), SelectPredicate) }
715   Вызывает ChunkUrisToRequest.Append(MoveTemp(PriorityUrlRequests))
717   Перебор — for (const FGuid& ChunkUriToRequest : ChunkUrisToRequest)
719     Вызывает RequestedChunkUris.Add(ChunkUriToRequest)
720     Объявляет — FChunkUriRequest ChunkUriRequest;
722     Объявляет — FTaskInfo& Info = TaskInfos.FindOrAdd(ChunkUriToRequest);
723     Записывает в Info.CloudDirUsed значение CurrentBestCloudDir
724     Записывает в ChunkUriRequest.CloudDirectory значение Configuration.CloudRoots[CurrentBestCloudDir]
725     Записывает в ChunkUriRequest.ChunkCloudSubdirectory значение ManifestSet->GetChunkCloudSubdirectory(ChunkUriToRequest)
726     Вызывает ChunkUriRequest.ChunkCloudSubdirectory.RemoveFromStart(TEXT("/"))
727     Записывает в ChunkUriRequest.ChunkPath значение ManifestSet->GetChunkFilename(ChunkUriToRequest)
728     Записывает в ChunkUriRequest.UniqueBuildId значение ManifestSet->GetChunkUniqueBuildId(ChunkUriToRequest)
729     Записывает в ChunkUriRequest.bChunkFromDelta значение ManifestSet->GetChunkFromDeltaStatus(ChunkUriToRequest)
731     Объявляет — bool bMessageSent = MessagePump->SendRequest(ChunkUriRequest, [WeakChunkUriResponses, ChunkUriToRequest](FChunkUriResponse Response) { TSharedPtr<FGuidUriResponseQueue, ESPMode::ThreadSafe> ChunkUriResponsesPtr = WeakChunkUriResponses.Pin(); if (ChunkUriResponsesPtr.IsValid()) { ChunkUriResponsesPtr->Enqueue(FGuidUriResponse(ChunkUriToRequest, MoveTemp(Response))); } });
739     Если (!bMessageSent)
741       Объявляет — TSharedPtr<FGuidUriResponseQueue, ESPMode::ThreadSafe> ChunkUriResponsesPtr = WeakChunkUriResponses.Pin();
742       Если (ChunkUriResponsesPtr.IsValid())
745         Объявляет — FChunkUriResponse Response;
746         Записывает в Response.Uri значение ChunkUriRequest.CloudDirectory / ChunkUriRequest.ChunkCloudSubdirectory / ChunkUriRequest.ChunkPath
747         Вызывает ChunkUriResponsesPtr->Enqueue(FGuidUriResponse(ChunkUriToRequest, MoveTemp(Response)))
752   Объявляет — FGuidUriResponse ChunkUriResponse;
753   Цикл с условием — while (ChunkUriResponses.Dequeue(ChunkUriResponse))
755     Если (ChunkUriResponse.Get<1>().bFailed)
759       Вызывает InstallerError->SetError(EBuildPatchInstallError::DownloadError, DownloadErrorCodes::FailedUriRequest)
760       Записывает в bShouldAbort значение true
762     Иначе
764       Вызывает ChunkUris.Add(MoveTemp(ChunkUriResponse.Get<0>()), MoveTemp(ChunkUriResponse.Get<1>()))
768   Если (!bTotalRequiredTrimmed && bDownloadsStarted)
770     Записывает в bTotalRequiredTrimmed значение true
771     Записывает в TotalRequiredChunks значение TotalRequiredChunks.Intersect(ChunkReferenceTracker->GetReferencedChunks())
772     Объявляет — const int64 NewChunkSize = ManifestSet->GetDownloadSize(TotalRequiredChunks);
773     Если (NewChunkSize != TotalRequiredChunkSize)
775       Записывает в TotalRequiredChunkSize значение NewChunkSize
776       Записывает в bRequiredDataUpdated значение true
780   Если (bRequiredDataUpdated)
782     Вызывает CloudChunkSourceStat->OnRequiredDataUpdated(TotalRequiredChunkSize + RepeatRequirementSize)
786   Объявляет — const TMap<int32, FDownloadRef> FrameCompletedDownloads = DownloadDelegates->GetCompletedDownloads();
788   Перебор — for (const TPair<int32, FDownloadRef>& FrameCompletedDownload : FrameCompletedDownloads)
790     Объявляет — const int32& RequestId = FrameCompletedDownload.Key;
791     Объявляет — const FDownloadRef& Download = FrameCompletedDownload.Value;
792     Объявляет — const FGuid& DownloadId = InFlightDownloads[RequestId];
793     Объявляет — FTaskInfo& TaskInfo = TaskInfos.FindOrAdd(DownloadId);
794     Записывает в TaskInfo.bQueuedForDownload значение false
795     Объявляет — bool bDownloadSuccess = Download->ResponseSuccessful();
796     Если (bDownloadSuccess)
800       Объявляет — TArray<uint8> DownloadedData = Download->GetData();
803       Объявляет — FSHAHash ChunkShaHash;
804       Если (ManifestSet->GetChunkShaHash(DownloadId, ChunkShaHash))
808         Записывает в bDownloadSuccess значение ChunkDataSerialization->InjectShaToChunkData(DownloadedData, ChunkShaHash)
809         Если (!bDownloadSuccess)
811           Вызывает CloudChunkSourceStat->OnDownloadCorrupt(DownloadId, TaskInfo.UrlUsed, EChunkLoadResult::SerializationError)
812           Вызывает UE_LOGF(LogCloudChunkSource, Log, "Chunk download request succeeded but the data header was not valid to inject ShaHash. DownloadedData size: %d for chunk: %ls", DownloadedData.Num(), *TaskInfo.UrlUsed)
816       Если (bDownloadSuccess)
818         Объявляет — EChunkLoadResult LoadResult;
819         Объявляет — TUniquePtr<IChunkDataAccess> ChunkDataAccess(ChunkDataSerialization->LoadFromMemory(DownloadedData, LoadResult));
820         Если (LoadResult == EChunkLoadResult::Success || LoadResult == EChunkLoadResult::MissingSecretKey)
822           Обновляет TotalReceivedData операцией += с TaskInfo.ExpectedSize
823           Вызывает TaskInfos.Remove(DownloadId)
824           Вызывает PlacedInStore.Add(DownloadId)
825           Вызывает ChunkStore->Put(DownloadId, MoveTemp(ChunkDataAccess))
826           Вызывает CloudChunkSourceStat->OnDownloadSuccess(DownloadId)
827           Вызывает CloudChunkSourceStat->OnReceivedDataUpdated(TotalReceivedData)
828           Вызывает CloudChunkSourceStat->OnCloudDirectoryDataReceived(Configuration.CloudRoots[TaskInfo.CloudDirUsed], TaskInfo.ExpectedSize)
830         Иначе
832           Вызывает CloudChunkSourceStat->OnDownloadCorrupt(DownloadId, TaskInfo.UrlUsed, LoadResult)
833           Записывает в bDownloadSuccess значение false
834           Вызывает UE_LOGF(LogCloudChunkSource, Log, "Chunk download request succeeded but the data was not valid. Load result %ls (%d) for chunk: %ls", ToString(LoadResult), EnumToUnderlyingType(LoadResult), *TaskInfo.UrlUsed)
839       Если (TaskInfo.RetryNum > Configuration.RetriesToEnableVerbose && UE_GET_LOG_VERBOSITY(LogHttp) != ELogVerbosity::Error)
841         Вызывает UE_SET_LOG_VERBOSITY(LogHttp, Error)
844     Иначе
846       Вызывает CloudChunkSourceStat->OnDownloadFailed(DownloadId, TaskInfo.UrlUsed)
847       Объявляет — FChunkSourceEvent ChunkDownloadFailEvent{ FChunkSourceEvent::EType::HttpRequestFailed, TaskInfo.UrlUsed };
848       Вызывает MessagePump->SendMessage(ChunkDownloadFailEvent)
849       Вызывает UE_LOGF(LogCloudChunkSource, Log, "FAILED: %ls", *TaskInfo.UrlUsed)
853     Если (!bDownloadSuccess)
855       Вызывает ChunkSuccessRate.AddFail()
856       Вызывает FailedDownloads.Add(DownloadId)
857       Если (Configuration.MaxRetryCount >= 0 && TaskInfo.RetryNum >= Configuration.MaxRetryCount)
859         Вызывает InstallerError->SetError(EBuildPatchInstallError::DownloadError, DownloadErrorCodes::OutOfChunkRetries)
860         Записывает в bShouldAbort значение true
862       Операция — ++TaskInfo.RetryNum
865       Если (TaskInfo.RetryNum > Configuration.RetriesToEnableVerbose)
867         Вызывает UE_SET_LOG_VERBOSITY(LogHttp, Verbose)
873       Операция — CloudDirFailureCount[TaskInfo.CloudDirUsed]++
874       Если (CloudDirFailureCount[TaskInfo.CloudDirUsed] > (100 << 20))
878         Записывает в CloudDirFailureCount[TaskInfo.CloudDirUsed] значение 100 << 20
883       Объявляет — int32 MinFailCount = CloudDirFailureCount[0];
884       Объявляет — int32 MinAtIndex = 0;
885       Цикл — for (int32 CloudDirSeek = 1; CloudDirSeek < CloudDirFailureCount.Num(); CloudDirSeek++)
887         Если (CloudDirFailureCount[CloudDirSeek] < MinFailCount)
889           Записывает в MinFailCount значение CloudDirFailureCount[CloudDirSeek]
890           Записывает в MinAtIndex значение CloudDirSeek
894       Записывает в CurrentBestCloudDir значение MinAtIndex
895       Вызывает UE_LOGF(LogCloudChunkSource, Warning, "CDN %ls failed download, updating CDN selection to: %ls", *Configuration.CloudRoots[TaskInfo.CloudDirUsed], *Configuration.CloudRoots[MinAtIndex])
896       Вызывает CloudChunkSourceStat->OnCloudDirectoryError(Configuration.CloudRoots[TaskInfo.CloudDirUsed])
899       Записывает в TaskInfo.SecondsAtFail значение FStatsCollector::GetSeconds()
900       Объявляет — const int32 UnusedDownloadTokenSize = TaskInfo.ExpectedSize - Download->GetData().Num();
901       Если (UnusedDownloadTokenSize > 0)
903         Вызывает DownloadRateLimiter.Refund(UnusedDownloadTokenSize)
905       Вызывает RequestedChunkUris.Remove(DownloadId)
907       Вызывает UE_LOGF(LogCloudChunkSource, Log, "Retry '%d' for chunk '%ls'", TaskInfo.RetryNum, *TaskInfo.UrlUsed)
909     Иначе
911       Объявляет — const double ChunkTime = FStatsCollector::GetSeconds() - TaskInfo.SecondsAtRequested;
912       Вызывает MeanChunkTime.AddSample(ChunkTime)
913       Вызывает ChunkSuccessRate.AddSuccess()
915     Вызывает ChunkUris.Remove(DownloadId)
916     Вызывает InFlightDownloads.Remove(RequestId)
920   Объявляет — bool bAllDownloadsRetrying = FailedDownloads.Num() > 0 || InFlightDownloads.Num() > 0;
921   Цикл — for (auto InFlightIt = InFlightDownloads.CreateConstIterator(); InFlightIt && bAllDownloadsRetrying; ++InFlightIt)
923     Если (TaskInfos.FindOrAdd(InFlightIt.Value()).RetryNum == 0)
925       Записывает в bAllDownloadsRetrying значение false
926       Выходит из ближайшего цикла или switch — break;
929   Объявляет — const double SecondsSinceData = DownloadDelegates->GetSecondsSinceLastData();
930   Объявляет — const bool bReportAsDisconnected = (bAllDownloadsRetrying && SecondsSinceData > Configuration.DisconnectedDelay);
931   Объявляет — const float SuccessRate = ChunkSuccessRate.GetOverall();
932   Объявляет — EBuildPatchDownloadHealth OverallDownloadHealth = GetDownloadHealth(bReportAsDisconnected, Configuration.HealthPercentages, SuccessRate);
933   Если (TrackedDownloadHealth != OverallDownloadHealth)
935     Записывает в TrackedDownloadHealth значение OverallDownloadHealth
936     Вызывает CloudChunkSourceStat->OnDownloadHealthUpdated(TrackedDownloadHealth)
938   Если (FrameCompletedDownloads.Num() > 0)
940     Вызывает CloudChunkSourceStat->OnSuccessRateUpdated(SuccessRate)
942   Объявляет — const float ImmediateSuccessRate = ChunkSuccessRate.GetImmediate();
943   Объявляет — EBuildPatchDownloadHealth ImmediateDownloadHealth = GetDownloadHealth(bReportAsDisconnected, Configuration.HealthPercentages, ImmediateSuccessRate);
945   Если (bDownloadsStarted)
947     Объявляет — FGuid NextTask;
948     Цикл с условием — while ((NextTask = GetNextTask(TaskInfos, InFlightDownloads, TotalRequiredChunks, PriorityRequests, FailedDownloads, PlacedInStore, DownloadQueue, ImmediateDownloadHealth)).IsValid())
950       Объявляет — FChunkUriResponse* ChunkUri = ChunkUris.Find(NextTask);
951       Объявляет — uint64 DownloadSize = ManifestSet->GetDownloadSize(NextTask);
952       Если (ChunkUri && DownloadRateLimiter.TrySchedule(DownloadSize) == 0)
954         Объявляет — FTaskInfo& TaskInfo = TaskInfos.FindOrAdd(NextTask);
955         Записывает в TaskInfo.bQueuedForDownload значение true
956         Записывает в TaskInfo.UrlUsed значение ChunkUri->Uri
957         Записывает в TaskInfo.ExpectedSize значение DownloadSize
958         Записывает в TaskInfo.SecondsAtRequested значение FStatsCollector::GetSeconds()
959         Объявляет — int32 RequestId = 0;
960         Вызывает DownloadService->RequestFileWithHeaders(TaskInfo.UrlUsed, ChunkUri->AdditionalHeaders, OnDownloadCompleteDelegate, OnDownloadProgressDelegate, &RequestId)
961         Вызывает InFlightDownloads.Add(RequestId, NextTask)
962         Вызывает PriorityRequests.Remove(NextTask)
963         Вызывает FailedDownloads.Remove(NextTask)
964         Вызывает DownloadQueue.Remove(NextTask)
965         Вызывает CloudChunkSourceStat->OnDownloadRequested(NextTask)
967       Иначе
969         Выходит из ближайшего цикла или switch — break;
975   Объявляет — int32 ActiveRequestCount = InFlightDownloads.Num() + FailedDownloads.Num();
975   Операция — ;
976   Если (TrackedActiveRequestCount != ActiveRequestCount)
978     Записывает в TrackedActiveRequestCount значение ActiveRequestCount
979     Вызывает CloudChunkSourceStat->OnActiveRequestCountUpdated(TrackedActiveRequestCount)
983   Объявляет — const double CurrentSeconds = FStatsCollector::GetSeconds();
985   Если (SecondsAtLastTrackedAverage == 0 || CurrentSeconds - SecondsAtLastTrackedAverage > 1.0f)
987     Записывает в SecondsAtLastTrackedAverage значение CurrentSeconds
989     Если (TrackedActiveRequestAverageSum > 0 || TrackedActiveRequestCount > 0)
991       Обновляет TrackedActiveRequestAverageSum операцией += с TrackedActiveRequestCount
992       Операция — TrackedActiveRequestAverageCount++
993       Если (TrackedActiveRequestAverageCount > 0)
995         Вызывает CloudChunkSourceStat->OnActiveRequestCountAvgUpdated(TrackedActiveRequestAverageSum / TrackedActiveRequestAverageCount)
1002   Если (MeanChunkTime.IsReliable())
1004     Объявляет — bool bResetMeanChunkTime = false;
1005     Перебор — for (const TPair<int32, FGuid>& InFlightDownload : InFlightDownloads)
1007       Объявляет — FTaskInfo& TaskInfo = TaskInfos.FindOrAdd(InFlightDownload.Value);
1008       Если (TaskInfo.RetryNum == 0)
1010         Объявляет — double DownloadTime = FStatsCollector::GetSeconds() - TaskInfo.SecondsAtRequested;
1011         Объявляет — double DownloadTimeMean, DownloadTimeStd;
1012         Вызывает MeanChunkTime.GetValues(DownloadTimeMean, DownloadTimeStd)
1014         Объявляет — double BreakingPoint = FMath::Max<double>(Configuration.TcpZeroWindowMinimumSeconds, DownloadTimeMean + (DownloadTimeStd * 4.0));
1015         Если (DownloadTime > BreakingPoint && TaskInfo.UrlUsed.EndsWith(TEXT(".chunk")))
1017           Записывает в bResetMeanChunkTime значение true
1018           Вызывает DownloadService->RequestCancel(InFlightDownload.Key)
1019           Вызывает CloudChunkSourceStat->OnDownloadAborted(InFlightDownload.Value, TaskInfo.UrlUsed, DownloadTimeMean, DownloadTimeStd, DownloadTime, BreakingPoint)
1023     Если (bResetMeanChunkTime)
1025       Вызывает MeanChunkTime.Reset()
1030   Цикл с условием — while (bIsPaused && !bShouldAbort)
1032     Вызывает Platform->Sleep(0.1f)
1036   Вызывает Platform->Sleep(0.01f)
1040 Если (bShouldAbort)
1042   Перебор — for (const TPair<int32, FGuid>& InFlightDownload : InFlightDownloads)
1044     Вызывает DownloadService->RequestAbandon(InFlightDownload.Key)
1049 Вызывает CloudChunkSourceStat->OnDownloadHealthUpdated(TrackedDownloadHealth)
1050 Вызывает CloudChunkSourceStat->OnSuccessRateUpdated(ChunkSuccessRate.GetOverall())
1051 Вызывает CloudChunkSourceStat->OnActiveRequestCountUpdated(0)
1054 Вызывает Promise.SetValue()
```

<a id="sym-1499665"></a>

## BuildPatchServices::FCloudChunkSource::ThreadRun::__anon4ed8b4580402

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 704 · function

```
BuildPatchServices::FCloudChunkSource::ThreadRun::__anon4ed8b4580402(const FGuid& ChunkId)
```

Лямбда AST · строки 704–707

```
703 Захват лямбды — [&TotalRequiredChunks, &RequestedChunkUris]
706 Возвращает TotalRequiredChunks.Contains(ChunkId) && !RequestedChunkUris.Contains(ChunkId)
```

<a id="sym-1499666"></a>

## BuildPatchServices::FCloudChunkSource::ThreadRun::__anon4ed8b4580502

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 732 · function

```
BuildPatchServices::FCloudChunkSource::ThreadRun::__anon4ed8b4580502(FChunkUriResponse Response)
```

Лямбда AST · строки 732–738

```
731 Захват лямбды — [WeakChunkUriResponses, ChunkUriToRequest]
733 Объявляет — TSharedPtr<FGuidUriResponseQueue, ESPMode::ThreadSafe> ChunkUriResponsesPtr = WeakChunkUriResponses.Pin();
734 Если (ChunkUriResponsesPtr.IsValid())
736   Вызывает ChunkUriResponsesPtr->Enqueue(FGuidUriResponse(ChunkUriToRequest, MoveTemp(Response)))
```

<a id="sym-1499667"></a>

## BuildPatchServices::FCloudChunkSourceFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1058 · function

```
ICloudChunkSource * BuildPatchServices::FCloudChunkSourceFactory::Create(FCloudSourceConfig Configuration,IPlatform * Platform,IChunkStore * ChunkStore,IDownloadService * DownloadService,IChunkReferenceTracker * ChunkReferenceTracker,IChunkDataSerialization * ChunkDataSerialization,IMessagePump * MessagePump,IInstallerError * InstallerError,IDownloadConnectionCount * ConnectionCount,ICloudChunkSourceStat * CloudChunkSourceStat,IBuildManifestSet * ManifestSet,TSet<FGuid> InitialDownloadSet)
```

AST с фрагментами · строки 1058–1072

```
1060 Вызывает UE_LOGF(LogCloudChunkSource, Verbose, "FCloudChunkSourceFactory::Create for %d roots", Configuration.CloudRoots.Num())
1062 Вызывает check(Platform != nullptr)
1063 Вызывает check(ChunkStore != nullptr)
1064 Вызывает check(DownloadService != nullptr)
1065 Вызывает check(ChunkReferenceTracker != nullptr)
1066 Вызывает check(ChunkDataSerialization != nullptr)
1067 Вызывает check(MessagePump != nullptr)
1068 Вызывает check(InstallerError != nullptr)
1069 Вызывает check(ConnectionCount != nullptr)
1070 Вызывает check(CloudChunkSourceStat != nullptr)
1071 Возвращает new FCloudChunkSource(MoveTemp(Configuration), Platform, ChunkStore, DownloadService, ChunkReferenceTracker, ChunkDataSerialization, MessagePump, InstallerError, ConnectionCount, CloudChunkSourceStat, ManifestSet, MoveTemp(InitialDownloadSet))
```

<a id="sym-1499668"></a>

## BuildPatchServices::FConstructorCloudChunkSource::FDownloadDelegates::FDownloadDelegates

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1089 · function

```
BuildPatchServices::FConstructorCloudChunkSource::FDownloadDelegates::FDownloadDelegates(FConstructorCloudChunkSource & InCloudChunkSource)
```

AST · строки 1089–1092

```
1090 Инициализирует — : CloudSource(InCloudChunkSource)
1091 Пустое тело функции.
```

<a id="sym-1499669"></a>

## BuildPatchServices::FConstructorCloudChunkSource::FDownloadDelegates::OnDownloadProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1095 · function

```
void BuildPatchServices::FConstructorCloudChunkSource::FDownloadDelegates::OnDownloadProgress(int32 RequestId,uint64 BytesSoFar)
```

Передаёт управление CloudSource.OnDownloadProgress с аргументами RequestId, BytesSoFar. Сам вызов записан как отдельная инструкция.

AST · строки 1095–1098

```
1097 Вызывает CloudSource.OnDownloadProgress(RequestId, BytesSoFar)
```

<a id="sym-1499670"></a>

## BuildPatchServices::FConstructorCloudChunkSource::FDownloadDelegates::OnDownloadComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1099 · function

```
void BuildPatchServices::FConstructorCloudChunkSource::FDownloadDelegates::OnDownloadComplete(int32 RequestId,const FDownloadRef & Download)
```

Передаёт управление CloudSource.OnDownloadComplete с аргументами RequestId, Download. Сам вызов записан как отдельная инструкция.

AST · строки 1099–1102

```
1101 Вызывает CloudSource.OnDownloadComplete(RequestId, Download)
```

<a id="sym-1499671"></a>

## BuildPatchServices::FConstructorCloudChunkSource::FConstructorCloudChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1130 · function

```
BuildPatchServices::FConstructorCloudChunkSource::FConstructorCloudChunkSource(FConstructorCloudChunkSourceConfig && InConfiguration,IDownloadService * InDownloadService,IChunkDataSerialization * InChunkDataSerialization,ICloudChunkSourceStat * InCloudChunkSourceStat,IBuildManifestSet * InManifestSet,IDownloadConnectionCount * InDownloadCount,IMessagePump * InMessagePump)
```

AST · строки 1130–1145

```
1132 Инициализирует — : Configuration(MoveTemp(InConfiguration)) , DownloadDelegates(MakeShareable(new FDownloadDelegates(*this))) , OnDownloadProgressDelegate(FDownloadProgressDelegate::CreateThreadSafeSP(DownloadDelegates, &FDownloadDelegates::OnDownloadProgress)) , OnDownloadCompleteDelegate(FDownloadCompleteDelegate::CreateThreadSafeSP(DownloadDelegates, &FDownloadDelegates::OnDownloadComplete)) , DownloadService(InDownloadService) , ChunkDataSerialization(InChunkDataSerialization) , CloudChunkSourceStat(InCloudChunkSourceStat) , ManifestSet(InManifestSet) , DownloadCount(InDownloadCount) , MessagePump(InMessagePump) , DownloadRateLimiter(InConfiguration.DownloadRateLimitBps)
1144 Вызывает CloudDirFailureCount.SetNumZeroed(Configuration.CloudRoots.Num())
```

<a id="sym-1499672"></a>

## BuildPatchServices::FConstructorCloudChunkSource::~FConstructorCloudChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1147 · function

```
BuildPatchServices::FConstructorCloudChunkSource::~FConstructorCloudChunkSource()
```

Передаёт управление Abort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1147–1150

```
1149 Вызывает Abort()
```

<a id="sym-1499673"></a>

## BuildPatchServices::FConstructorCloudChunkSource::CreateRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1152 · function

```
FRequestProcessFn BuildPatchServices::FConstructorCloudChunkSource::CreateRequest(const FGuid & DataId,FMutableMemoryView DestinationBuffer,void * UserPtr,FChunkRequestCompleteDelegate CompleteFn)
```

AST · строки 1152–1177

```
1161 Объявляет — FCloudRead* Read = new FCloudRead();
1162 Записывает в Read->DataId значение DataId
1163 Записывает в Read->Destination значение DestinationBuffer
1164 Записывает в Read->CompleteFn значение CompleteFn
1165 Записывает в Read->UserPtr значение UserPtr
1166 Записывает в Read->ReadId значение NextReadId.fetch_add(1, std::memory_order_relaxed)
1168 Вызывает ReadQueueCS.Lock()
1169 Вызывает ReadQueue.Add(Read)
1170 Вызывает ReadQueueCS.Unlock()
1174 Вызывает WakeupMainThreadFn()
1176 Возвращает [](bool){return;}
```

<a id="sym-1499674"></a>

## BuildPatchServices::FConstructorCloudChunkSource::CreateRequest::__anon4ed8b4580602

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1176 · function

```
BuildPatchServices::FConstructorCloudChunkSource::CreateRequest::__anon4ed8b4580602(bool)
```

Лямбда AST · строки 1176–1176

```
1176 Захват лямбды — []
1176 Завершает вызов без значения
```

<a id="sym-1499675"></a>

## BuildPatchServices::FConstructorCloudChunkSource::GetChunkUnavailableAt

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1179 · function

```
int32 BuildPatchServices::FConstructorCloudChunkSource::GetChunkUnavailableAt(const FGuid & DataId) const
```

AST · строки 1179–1183

```
1182 Возвращает 0
```

<a id="sym-1499676"></a>

## BuildPatchServices::FConstructorCloudChunkSource::Abort

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1185 · prototype

```
void BuildPatchServices::FConstructorCloudChunkSource::Abort()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499687)

<a id="sym-1499677"></a>

## BuildPatchServices::FConstructorCloudChunkSource::Tick

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1186 · prototype

```
void BuildPatchServices::FConstructorCloudChunkSource::Tick(bool bStartNewDownloads,uint32 & OutTimeToNextTickMs,uint32 InMaxDownloads)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499688)

<a id="sym-1499678"></a>

## BuildPatchServices::FConstructorCloudChunkSource::SetWakeupFunction

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1187 · function

```
void BuildPatchServices::FConstructorCloudChunkSource::SetWakeupFunction(TUniqueFunction<void ()> && InWakeupMainThreadFn)
```

AST · строки 1187–1190

```
1189 Записывает в WakeupMainThreadFn значение MoveTemp(InWakeupMainThreadFn)
```

<a id="sym-1499679"></a>

## BuildPatchServices::FConstructorCloudChunkSource::PostRequiredByteCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1192 · function

```
void BuildPatchServices::FConstructorCloudChunkSource::PostRequiredByteCount(uint64 InDownloadExpected)
```

Передаёт управление CloudChunkSourceStat->OnRequiredDataUpdated с аргументами InDownloadExpected. Сам вызов записан как отдельная инструкция.

AST · строки 1192–1195

```
1194 Вызывает CloudChunkSourceStat->OnRequiredDataUpdated(InDownloadExpected)
```

<a id="sym-1499680"></a>

## BuildPatchServices::FConstructorCloudChunkSource::SetDownloadBytesPerSecondLimit

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1197 · function

```
void BuildPatchServices::FConstructorCloudChunkSource::SetDownloadBytesPerSecondLimit(uint64 BytesPerSecondLimit)
```

AST · строки 1197–1204

```
1199 Вызывает DownloadRateLimiter.SetRateLimitBps(BytesPerSecondLimit)
1203 Вызывает WakeupMainThreadFn()
```

<a id="sym-1499681"></a>

## BuildPatchServices::FConstructorCloudChunkSource::GetDisconnectionStatus

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1208 · function

```
bool BuildPatchServices::FConstructorCloudChunkSource::GetDisconnectionStatus()
```

AST · строки 1208–1230

```
1211 Объявляет — FScopeLock _(&ReadQueueCS);
1213 Если (ReadQueue.Num() == 0 || !Algo::AllOf(ReadQueue, [](const FCloudRead* CloudRead) { return CloudRead->RetryNum > 0; }))
1215   Вызывает AllDownloadsRetryingSince.store(-1.0f)
1216   Возвращает false
1221 Если (AllDownloadsRetryingSince < 0.0f)
1223   Вызывает AllDownloadsRetryingSince.store(FStatsCollector::GetCycles())
1224   Возвращает false
1228 Объявляет — const double SecondsSinceAllRetrying = FStatsCollector::CyclesToSeconds(FStatsCollector::GetCycles() - AllDownloadsRetryingSince.load(std::memory_order_relaxed));
1229 Возвращает SecondsSinceAllRetrying >= Configuration.DisconnectedDelay
```

<a id="sym-1499682"></a>

## BuildPatchServices::FConstructorCloudChunkSource::GetDisconnectionStatus::__anon4ed8b4580702

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1213 · function

```
BuildPatchServices::FConstructorCloudChunkSource::GetDisconnectionStatus::__anon4ed8b4580702(const FCloudRead* CloudRead)
```

Лямбда AST · строки 1213–1213

```
1213 Захват лямбды — []
1213 Возвращает CloudRead->RetryNum > 0
```

<a id="sym-1499683"></a>

## BuildPatchServices::FConstructorCloudChunkSource::OnDownloadProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1232 · function

```
void BuildPatchServices::FConstructorCloudChunkSource::OnDownloadProgress(int32 RequestId,uint64 BytesSoFar)
```

AST · строки 1232–1235

```
1234 Вызывает CyclesAtLastData.store(FStatsCollector::GetCycles(), std::memory_order_relaxed)
```

<a id="sym-1499684"></a>

## BuildPatchServices::FConstructorCloudChunkSource::OnDownloadComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1237 · function

```
void BuildPatchServices::FConstructorCloudChunkSource::OnDownloadComplete(int32 RequestId,const FDownloadRef & Download)
```

AST · строки 1237–1244

```
1240 Объявляет — FScopeLock ScopeLock(&CompletedRequestsCS);
1241 Вызывает CompletedDownloads.Add(RequestId, Download)
1243 Вызывает WakeupMainThreadFn()
```

<a id="sym-1499685"></a>

## BuildPatchServices::FConstructorCloudChunkSource::UpdateCloudDirFailure

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1246 · function

```
void BuildPatchServices::FConstructorCloudChunkSource::UpdateCloudDirFailure(FCloudRead * Read)
```

AST · строки 1246–1269

```
1250 Записывает в CloudDirFailureCount[Read->CloudDirUsed] значение FMath::Min(CloudDirFailureCount[Read->CloudDirUsed] + 1, 100 << 20)
1253 Объявляет — const int32* MinFailedCloudDir = Algo::MinElement(CloudDirFailureCount);
1255 Объявляет — const int32 MinAtIndex = MinFailedCloudDir - CloudDirFailureCount.GetData();
1257 Если (CurrentBestCloudDir != MinAtIndex)
1259   Записывает в CurrentBestCloudDir значение MinAtIndex
1260   Записывает в CurrentBestCloudDir значение MinAtIndex
1261   Объявляет — const TCHAR* Reason = Read->bDecompressionSuccess ? TEXT("download") : TEXT("decompress");
1262   Вызывает UE_LOGF(LogCloudChunkSource, Warning, "CDN %ls failed %ls, updating CDN selection to: %ls", *Configuration.CloudRoots[Read->CloudDirUsed], Reason, *Configuration.CloudRoots[MinAtIndex])
1268 Вызывает MessagePump->SendMessage({ FGenericMessage::EType::CDNDownloadFailed, Read->DataId, Configuration.CloudRoots[Read->CloudDirUsed], Configuration.CloudRoots[MinAtIndex] })
```

<a id="sym-1499686"></a>

## BuildPatchServices::FConstructorCloudChunkSource::OnDownloadOrDecompressionFailed

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1271 · function

```
void BuildPatchServices::FConstructorCloudChunkSource::OnDownloadOrDecompressionFailed(FCloudRead * Read)
```

AST · строки 1271–1294

```
1273 Вызывает UpdateCloudDirFailure(Read)
1275 Вызывает ChunkSuccessTracker.AddFail()
1277 Вызывает DownloadRateLimiter.Refund(Read->ExpectedSize)
1280 Операция — Read->RetryNum++
1281 Если (Configuration.MaxRetryCount >= 0 && Read->RetryNum >= Configuration.MaxRetryCount)
1284   Вызывает Read->CompleteFn.Execute(Read->DataId, false, true, Read->UserPtr)
1285   Операция — delete Read
1287 Иначе
1290   Записывает в Read->RetryTime значение FStatsCollector::GetSeconds() + GetRetryDelay(Configuration.RetryDelayTimes, Read->RetryNum)
1291   Объявляет — FScopeLock _(&ReadQueueCS);
1292   Вызывает ReadQueue.Add(Read)
```

<a id="sym-1499687"></a>

## BuildPatchServices::FConstructorCloudChunkSource::Abort

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1351 · function

```
void BuildPatchServices::FConstructorCloudChunkSource::Abort()
```

AST · строки 1351–1413

```
1355 Объявляет — FScopeLock _(&ReadQueueCS);
1356 Перебор — for (FCloudRead* Read : ReadQueue)
1358   Вызывает Read->CompleteFn.Execute(Read->DataId, true, false, Read->UserPtr)
1359   Операция — delete Read
1361 Вызывает ReadQueue.Empty()
1366 Если (InFlightURLRequests.Num())
1368   Объявляет — double LastReport = FPlatformTime::Seconds();
1369   Объявляет — double FirstReport = LastReport;
1370   Вызывает UE_LOGF(LogCloudChunkSource, Display, "Draining outstanding url requests on cancel... (%d)", InFlightURLRequests.Num())
1371   Цикл с условием — while (InFlightURLRequests.Num())
1373     Объявляет — double CurrentTime = FPlatformTime::Seconds();
1374     Если (CurrentTime - LastReport > 5)
1378       Вызывает UE_LOGF(LogCloudChunkSource, Display, "Still waiting on outstanding url requests, %.1f seconds, %d outstanding", CurrentTime - FirstReport, InFlightURLRequests.Num())
1379       Записывает в LastReport значение CurrentTime
1382     Объявляет — TMap<int32, FChunkUriResponse> FrameCompletedRequests;
1383     Вызывает CompletedRequestsCS.Lock()
1384     Записывает в FrameCompletedRequests значение MoveTemp(CompletedRequests)
1385     Вызывает CompletedRequestsCS.Unlock()
1387     Перебор — for (const TPair<int32, FChunkUriResponse>& Pair : FrameCompletedRequests)
1389       Объявляет — FCloudRead* Read = InFlightURLRequests.FindAndRemoveChecked(Pair.Key);
1390       Вызывает Read->CompleteFn.Execute(Read->DataId, true, false, Read->UserPtr)
1391       Операция — delete Read
1397     Если (InFlightURLRequests.Num())
1399       Вызывает FPlatformProcess::Sleep(.002f)
1405 Перебор — for (TPair<int32, FCloudRead*> Pair : InFlightDownloads)
1407   Объявляет — FCloudRead* Read = Pair.Value;
1408   Вызывает DownloadService->RequestAbandon(Read->RequestId)
1409   Вызывает Read->CompleteFn.Execute(Read->DataId, true, false, Read->UserPtr)
1410   Операция — delete Read
1412 Вызывает InFlightDownloads.Empty()
```

<a id="sym-1499688"></a>

## BuildPatchServices::FConstructorCloudChunkSource::Tick

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1420 · function

```
void BuildPatchServices::FConstructorCloudChunkSource::Tick(bool bStartNewDownloads,uint32 & OutTimeToNextTickMs,uint32 InMaxDownloads)
```

AST · строки 1420–1779

```
1422 Объявляет — int32 StartingDownloadCount = InFlightDownloads.Num();
1424 Вызывает DownloadRateLimiter.Tick()
1427 Объявляет — int32 PendingCount;
1429 Объявляет — FScopeLock _(&ReadQueueCS);
1430 Записывает в PendingCount значение ReadQueue.Num()
1433 Вызывает TRACE_INT_VALUE(TEXT("BPS.Cloud.ActiveURLRequests"), InFlightURLRequests.Num())
1434 Вызывает TRACE_INT_VALUE(TEXT("BPS.Cloud.ActiveReads"), InFlightDownloads.Num())
1435 Вызывает TRACE_INT_VALUE(TEXT("BPS.Cloud.PendingReads"), PendingCount)
1437 Вызывает UE_LOGF(LogCloudChunkSource, Verbose, "Cloud: Active: %d, Pending %d, URLS: %d", InFlightDownloads.Num(), PendingCount, InFlightURLRequests.Num())
1441 Объявляет — TMap<int32, FDownloadRef> FrameCompletedDownloads;
1442 Объявляет — TMap<int32, FChunkUriResponse> FrameCompletedRequests;
1443 Объявляет — TMap<int32, FCloudRead*> FrameCompletedDecompressions;
1445 Объявляет — FScopeLock ScopeLock(&CompletedRequestsCS);
1446 Записывает в FrameCompletedRequests значение MoveTemp(CompletedRequests)
1447 Записывает в FrameCompletedDownloads значение MoveTemp(CompletedDownloads)
1448 Записывает в FrameCompletedDecompressions значение MoveTemp(CompletedDecompressions)
1453 Перебор — for (const TPair<int32, FCloudRead*>& CompletedDecompression : FrameCompletedDecompressions)
1455   Объявляет — FCloudRead* Read = CompletedDecompression.Value;
1456   Если (Read->bDecompressionSuccess)
1458     Вызывает ChunkSuccessTracker.AddSuccess()
1459     Вызывает CloudChunkSourceStat->OnDownloadSuccess(Read->DataId)
1460     Вызывает Read->CompleteFn.Execute(Read->DataId, false, false, Read->UserPtr)
1461     Операция — delete Read
1463   Иначе
1466     Вызывает CloudChunkSourceStat->OnDownloadCorrupt(Read->DataId, Read->UrlUsed, EChunkLoadResult::HashCheckFailed)
1467     Вызывает OnDownloadOrDecompressionFailed(Read)
1474 Перебор — for (const TPair<int32, FChunkUriResponse>& FrameCompletedRequest : FrameCompletedRequests)
1476   Объявляет — FCloudRead* Read = InFlightURLRequests.FindAndRemoveChecked(FrameCompletedRequest.Key);
1478   Объявляет — const FChunkUriResponse& Response = FrameCompletedRequest.Value;
1479   Если (Response.bFailed)
1482     Вызывает Read->CompleteFn.Execute(Read->DataId, false, true, Read->UserPtr)
1483     Операция — delete Read
1485   Иначе
1485     Если (!bStartNewDownloads)
1488       Вызывает Read->CompleteFn.Execute(Read->DataId, true, false, Read->UserPtr)
1489       Операция — delete Read
1491     Иначе
1494       Если (Response.Uri.Len())
1496         Записывает в Read->UrlUsed значение Response.Uri
1498       Вызывает DownloadService->RequestFileWithHeaders(Read->UrlUsed, Response.AdditionalHeaders, OnDownloadCompleteDelegate, OnDownloadProgressDelegate, &Read->RequestId)
1499       Вызывает InFlightDownloads.Add(Read->RequestId, Read)
1501       Вызывает CloudChunkSourceStat->OnDownloadRequested(Read->DataId)
1507 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CDT_ProcessCompleted)
1508 Перебор — for (const TPair<int32, FDownloadRef>& FrameCompletedDownload : FrameCompletedDownloads)
1510   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CDT_ProcessOne)
1511   Объявляет — const int32& RequestId = FrameCompletedDownload.Key;
1512   Объявляет — const FDownloadRef& Download = FrameCompletedDownload.Value;
1514   Объявляет — FCloudRead** ReadPtr = InFlightDownloads.Find(RequestId);
1515   Если (ReadPtr == nullptr)
1519     Переходит к следующей итерации — continue;
1522   Объявляет — FCloudRead* Read = *ReadPtr;
1523   Вызывает InFlightDownloads.Remove(RequestId)
1525   Записывает в Read->bQueuedForDownload значение false
1527   Вызывает UE_LOGF(LogCloudChunkSource, VeryVerbose, "Downloaded chunk: %ls", *WriteToString<40>(Read->DataId))
1529   Объявляет — bool bDownloadSuccess = Download->ResponseSuccessful();
1530   Если (bDownloadSuccess)
1532     Объявляет — const TArray<uint8>& DownloadedData = Download->GetData();
1534     Обновляет TotalBytes операцией += с DownloadedData.Num()
1536     Объявляет — double MegaBytesPerSecond = (TotalBytes / (FStatsCollector::GetSeconds() - StartTime)) / (1024*1024);
1539     Вызывает CloudChunkSourceStat->OnReceivedDataUpdated(TotalBytes)
1540     Вызывает CloudChunkSourceStat->OnCloudDirectoryDataReceived(Configuration.CloudRoots[Read->CloudDirUsed], DownloadedData.Num())
1542     Объявляет — FMemoryReader ReaderThunk(DownloadedData);
1546     Объявляет — FChunkHeader Header;
1547     Объявляет — FUniqueBuffer CompressedBuffer;
1548     Объявляет — bool Result = ChunkDataSerialization->ValidateAndRead(ReaderThunk, Read->Destination, Header, CompressedBuffer);
1550     Если (!Result)
1553       Вызывает UE_LOGF(LogCloudChunkSource, Error, "Failed to ValidateAndRead chunk %ls, download size %d", *WriteToString<64>(Read->DataId), DownloadedData.Num())
1554       Записывает в bDownloadSuccess значение false
1556     Иначе
1560       Если (!EnumHasAnyFlags(Header.HashType, EChunkHashFlags::Sha1))
1562         Если (ManifestSet->GetChunkShaHash(Read->DataId, Header.SHAHash))
1564           Вызывает EnumAddFlags(Header.HashType, EChunkHashFlags::Sha1)
1570       Вызывает UE::Tasks::Launch(TEXT("CloudDecompressionAndHash"), [this, Read, Header, CompressedBuffer = MoveTemp(CompressedBuffer)]() { Read->bDecompressionSuccess = ChunkDataSerialization->DecompressAndDecryptValidatedRead(Header, Read->Destination, CompressedBuffer); { FScopeLock ScopeLock(&CompletedRequestsCS); CompletedDecompressions.Add(Read->ReadId, Read); } WakeupMainThreadFn(); } )
1582   Иначе
1584     Вызывает CloudChunkSourceStat->OnDownloadFailed(Read->DataId, Read->UrlUsed)
1585     Вызывает CloudChunkSourceStat->OnCloudDirectoryError(Configuration.CloudRoots[Read->CloudDirUsed])
1586     Вызывает UE_LOGF(LogCloudChunkSource, Error, "FAILED: %ls", *Read->UrlUsed)
1590   Если (!bDownloadSuccess)
1592     Вызывает OnDownloadOrDecompressionFailed(Read)
1598 Объявляет — EBuildPatchDownloadHealth DownloadHealth;
1600 Объявляет — const bool bReportAsDisconnected = GetDisconnectionStatus();
1601 Объявляет — const float SuccessRate = ChunkSuccessTracker.GetOverall();
1602 Объявляет — EBuildPatchDownloadHealth OverallDownloadHealth = GetDownloadHealth(bReportAsDisconnected, Configuration.HealthPercentages, SuccessRate);
1603 Если (LastSeenHealth != OverallDownloadHealth)
1605   Записывает в LastSeenHealth значение OverallDownloadHealth
1606   Вызывает CloudChunkSourceStat->OnDownloadHealthUpdated(LastSeenHealth)
1608 Если (LastSeenSuccessRate != SuccessRate)
1610   Записывает в LastSeenSuccessRate значение SuccessRate
1611   Вызывает CloudChunkSourceStat->OnSuccessRateUpdated(SuccessRate)
1614 Записывает в DownloadHealth значение GetDownloadHealth(bReportAsDisconnected, Configuration.HealthPercentages, ChunkSuccessTracker.GetImmediate())
1618 Объявляет — int32 WaitedForOldDownloads = 0;
1619 Объявляет — int32 OldestReadId = TNumericLimits<int32>::Max();
1620 Объявляет — int32 NewestReadId = 0;
1621 Перебор — for (TPair<int32, FCloudRead*>& InFlight : InFlightDownloads)
1623   Если (InFlight.Value->ReadId < OldestReadId)
1625     Записывает в OldestReadId значение InFlight.Value->ReadId
1627   Если (InFlight.Value->ReadId > NewestReadId)
1629     Записывает в NewestReadId значение InFlight.Value->ReadId
1632 Если (OldestReadId > NewestReadId)
1634   Записывает в OldestReadId значение NewestReadId
1637 Объявляет — uint64 WaitingForTokensUntilMs = 0;
1638 Цикл с условием — while (bStartNewDownloads)
1640   Объявляет — const uint32 MaxDownloads = FMath::Min(InMaxDownloads, FMath::Max(1U, DownloadCount->GetAdjustedCount(InFlightDownloads.Num(), DownloadHealth)));
1641   Если (((uint32)InFlightDownloads.Num() + (uint32)InFlightURLRequests.Num()) >= MaxDownloads)
1643     Выходит из ближайшего цикла или switch — break;
1646   Объявляет — FCloudRead* Read = nullptr;
1647   Объявляет — uint64 DownloadSize;
1650   Объявляет — FScopeLock _(&ReadQueueCS);
1652   Если (ReadQueue.Num() == 0)
1654     Выходит из ближайшего цикла или switch — break;
1657   Записывает в Read значение ReadQueue[0]
1658   Записывает в DownloadSize значение ManifestSet->GetDownloadSize(Read->DataId)
1659   Объявляет — uint64 MsUntilScheduled = DownloadRateLimiter.TrySchedule(DownloadSize);
1660   Если (MsUntilScheduled)
1662     Записывает в WaitingForTokensUntilMs значение MsUntilScheduled
1663     Выходит из ближайшего цикла или switch — break;
1665   Вызывает ReadQueue.RemoveAt(0)
1670   Объявляет — FChunkUriRequest ChunkUriRequest;
1671   Записывает в ChunkUriRequest.CloudDirectory значение Configuration.CloudRoots[CurrentBestCloudDir]
1672   Записывает в ChunkUriRequest.ChunkCloudSubdirectory значение ManifestSet->GetChunkCloudSubdirectory(Read->DataId)
1673   Вызывает ChunkUriRequest.ChunkCloudSubdirectory.RemoveFromStart(TEXT("/"))
1674   Записывает в ChunkUriRequest.ChunkPath значение ManifestSet->GetChunkFilename(Read->DataId)
1675   Записывает в ChunkUriRequest.UniqueBuildId значение ManifestSet->GetChunkUniqueBuildId(Read->DataId)
1676   Записывает в ChunkUriRequest.bChunkFromDelta значение ManifestSet->GetChunkFromDeltaStatus(Read->DataId)
1678   Записывает в Read->CloudDirUsed значение CurrentBestCloudDir
1679   Записывает в Read->bQueuedForDownload значение true
1680   Записывает в Read->ExpectedSize значение ManifestSet->GetDownloadSize(Read->DataId)
1681   Записывает в Read->SecondsAtRequested значение FStatsCollector::GetSeconds()
1682   Записывает в Read->UrlUsed значение ChunkUriRequest.CloudDirectory / ChunkUriRequest.ChunkCloudSubdirectory / ChunkUriRequest.ChunkPath
1683   Вызывает UE_LOGF(LogCloudChunkSource, VeryVerbose, "Downloading: %ls", *Read->UrlUsed)
1685   Вызывает InFlightURLRequests.Add(Read->ReadId, Read)
1686   Объявляет — bool bMessageSent = MessagePump->SendRequest(ChunkUriRequest, [this, ReadId = Read->ReadId](FChunkUriResponse Response) { CompletedRequestsCS.Lock(); CompletedRequests.Add(ReadId, MoveTemp(Response)); CompletedRequestsCS.Unlock(); WakeupMainThreadFn(); });
1695   Если (!bMessageSent)
1698     Вызывает InFlightURLRequests.Remove(Read->ReadId)
1700     Вызывает DownloadService->RequestFileWithHeaders(Read->UrlUsed, {}, OnDownloadCompleteDelegate, OnDownloadProgressDelegate, &Read->RequestId)
1701     Вызывает InFlightDownloads.Add(Read->RequestId, Read)
1703     Вызывает CloudChunkSourceStat->OnDownloadRequested(Read->DataId)
1706   Если (StartTime == -1)
1708     Записывает в StartTime значение Read->SecondsAtRequested
1712 Вызывает TRACE_INT_VALUE(TEXT("BPS.Cloud.OldestDownload"), NewestReadId - OldestReadId)
1714 Если (StartingDownloadCount != InFlightDownloads.Num())
1716   Вызывает CloudChunkSourceStat->OnActiveRequestCountUpdated(InFlightDownloads.Num())
1723 Объявляет — uint32 WaitTimeMs = TNumericLimits<uint32>::Max();
1724 Объявляет — double CurrentTime = FStatsCollector::GetSeconds();
1726 Объявляет — FScopeLock _(&ReadQueueCS);
1727 Если (ReadQueue.Num())
1735   Объявляет — double ClosestRetry = TNumericLimits<double>::Max();
1736   Перебор — for (FCloudRead* Read : ReadQueue)
1738     Если (Read->RetryNum && Read->RetryTime < ClosestRetry)
1740       Записывает в ClosestRetry значение Read->RetryTime
1744   Если (ClosestRetry != TNumericLimits<double>::Max())
1746     Объявляет — double TimeToClosestRetry = ClosestRetry - CurrentTime;
1747     Если (TimeToClosestRetry <= 0)
1749       Записывает в WaitTimeMs значение 0
1751     Иначе
1755       Записывает в WaitTimeMs значение FMath::Min(30U, (uint32)(TimeToClosestRetry * 1000))
1761 Если (InFlightDownloads.Num())
1765   Если (WaitTimeMs == TNumericLimits<uint32>::Max() || WaitTimeMs > 1000)
1768     Записывает в WaitTimeMs значение 1000
1773 Если (WaitingForTokensUntilMs)
1775   Записывает в WaitTimeMs значение WaitingForTokensUntilMs
1778 Записывает в OutTimeToNextTickMs значение WaitTimeMs
```

<a id="sym-1499689"></a>

## BuildPatchServices::FConstructorCloudChunkSource::Tick::__anon4ed8b4580802

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1571 · function

```
BuildPatchServices::FConstructorCloudChunkSource::Tick::__anon4ed8b4580802()
```

Лямбда AST · строки 1571–1578

```
1570 Захват лямбды — [this, Read, Header, CompressedBuffer = MoveTemp(CompressedBuffer)]
1572 Записывает в Read->bDecompressionSuccess значение ChunkDataSerialization->DecompressAndDecryptValidatedRead(Header, Read->Destination, CompressedBuffer)
1574 Объявляет — FScopeLock ScopeLock(&CompletedRequestsCS);
1575 Вызывает CompletedDecompressions.Add(Read->ReadId, Read)
1577 Вызывает WakeupMainThreadFn()
```

<a id="sym-1499690"></a>

## BuildPatchServices::FConstructorCloudChunkSource::Tick::__anon4ed8b4580902

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1687 · function

```
BuildPatchServices::FConstructorCloudChunkSource::Tick::__anon4ed8b4580902(FChunkUriResponse Response)
```

Лямбда AST · строки 1687–1693

```
1686 Захват лямбды — [this, ReadId = Read->ReadId]
1688 Вызывает CompletedRequestsCS.Lock()
1689 Вызывает CompletedRequests.Add(ReadId, MoveTemp(Response))
1690 Вызывает CompletedRequestsCS.Unlock()
1692 Вызывает WakeupMainThreadFn()
```

<a id="sym-1499691"></a>

## BuildPatchServices::IConstructorCloudChunkSource::CreateCloudSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.cpp, строка 1782 · function

```
IConstructorCloudChunkSource * BuildPatchServices::IConstructorCloudChunkSource::CreateCloudSource(FConstructorCloudChunkSourceConfig && Configuration,IDownloadService * InDownloadService,IChunkDataSerialization * InChunkDataSerialization,IDownloadConnectionCount * InDownloadCount,IMessagePump * InMessagePump,ICloudChunkSourceStat * InCloudChunkSourceStat,IBuildManifestSet * InManifestSet)
```

AST · строки 1782–1787

```
1786 Возвращает new FConstructorCloudChunkSource(MoveTemp(Configuration), InDownloadService, InChunkDataSerialization, InCloudChunkSourceStat, InManifestSet, InDownloadCount, InMessagePump)
```

<a id="sym-1499692"></a>

## BuildPatchServices::FConstructorCloudChunkSourceConfig::FConstructorCloudChunkSourceConfig

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 46 · function

```
BuildPatchServices::FConstructorCloudChunkSourceConfig::FConstructorCloudChunkSourceConfig(const TArray<FString> & InCloudRoots)
```

AST · строки 46–56

```
47 Инициализирует — : CloudRoots(InCloudRoots)
49 Объявляет — const float RetryFloats[] = {0.5f, 1.0f, 1.0f, 3.0f, 3.0f, 10.0f, 10.0f, 20.0f, 20.0f, 30.0f};
50 Вызывает RetryDelayTimes.Empty(UE_ARRAY_COUNT(RetryFloats))
51 Вызывает RetryDelayTimes.Append(RetryFloats, UE_ARRAY_COUNT(RetryFloats))
52 Объявляет — const float HealthFloats[] = {0.0f, 0.0f, 0.9f, 0.99f, 1.0f};
53 Вызывает check((int32)EBuildPatchDownloadHealth::NUM_Values == UE_ARRAY_COUNT(HealthFloats))
54 Вызывает HealthPercentages.Empty(UE_ARRAY_COUNT(HealthFloats))
55 Вызывает HealthPercentages.Append(HealthFloats, UE_ARRAY_COUNT(HealthFloats))
```

<a id="sym-1499693"></a>

## BuildPatchServices::IConstructorCloudChunkSource::~IConstructorCloudChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 62 · prototype

```
BuildPatchServices::IConstructorCloudChunkSource::~IConstructorCloudChunkSource()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499694"></a>

## BuildPatchServices::IConstructorCloudChunkSource::Abort

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 65 · prototype

```
void BuildPatchServices::IConstructorCloudChunkSource::Abort()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499695"></a>

## BuildPatchServices::IConstructorCloudChunkSource::Tick

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 67 · prototype

```
void BuildPatchServices::IConstructorCloudChunkSource::Tick(bool bStartNewDownloads,uint32 & OutTimeToNextTickMs,uint32 InMaxDownloads)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499696"></a>

## BuildPatchServices::IConstructorCloudChunkSource::SetWakeupFunction

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 70 · prototype

```
void BuildPatchServices::IConstructorCloudChunkSource::SetWakeupFunction(TUniqueFunction<void ()> && WakeupMainThreadFn)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499697"></a>

## BuildPatchServices::IConstructorCloudChunkSource::PostRequiredByteCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 73 · prototype

```
void BuildPatchServices::IConstructorCloudChunkSource::PostRequiredByteCount(uint64 InDownloadExpected)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499698"></a>

## BuildPatchServices::IConstructorCloudChunkSource::SetDownloadBytesPerSecondLimit

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 75 · prototype

```
void BuildPatchServices::IConstructorCloudChunkSource::SetDownloadBytesPerSecondLimit(uint64 BytesPerSecondLimit)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499699"></a>

## BuildPatchServices::IConstructorCloudChunkSource::CreateCloudSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 77 · prototype

```
IConstructorCloudChunkSource * BuildPatchServices::IConstructorCloudChunkSource::CreateCloudSource(FConstructorCloudChunkSourceConfig && Configuration,IDownloadService * InDownloadService,IChunkDataSerialization * InChunkDataSerialization,IDownloadConnectionCount * InDownloadCount,IMessagePump * InMessagePump,ICloudChunkSourceStat * InCloudChunkSourceStat,IBuildManifestSet * InManifestSet)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499691)

<a id="sym-1499700"></a>

## BuildPatchServices::ICloudChunkSource::~ICloudChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 90 · prototype

```
BuildPatchServices::ICloudChunkSource::~ICloudChunkSource()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499701"></a>

## BuildPatchServices::ICloudChunkSource::SetDownloadBytesPerSecondLimit

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 96 · prototype

```
void BuildPatchServices::ICloudChunkSource::SetDownloadBytesPerSecondLimit(uint64 InDownloadRateLimitBps)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499702"></a>

## BuildPatchServices::ICloudChunkSource::ThreadRun

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 102 · prototype

```
void BuildPatchServices::ICloudChunkSource::ThreadRun()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499703"></a>

## BuildPatchServices::FCloudSourceConfig::FCloudSourceConfig

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 148 · function

```
BuildPatchServices::FCloudSourceConfig::FCloudSourceConfig(const TArray<FString> & InCloudRoots)
```

AST · строки 148–159

```
149 Инициализирует — : CloudRoots(InCloudRoots) , RetriesToEnableVerbose(MaxRetryCount - 1)
152 Объявляет — const float RetryFloats[] = {0.5f, 1.0f, 1.0f, 3.0f, 3.0f, 10.0f, 10.0f, 20.0f, 20.0f, 30.0f};
153 Вызывает RetryDelayTimes.Empty(UE_ARRAY_COUNT(RetryFloats))
154 Вызывает RetryDelayTimes.Append(RetryFloats, UE_ARRAY_COUNT(RetryFloats))
155 Объявляет — const float HealthFloats[] = {0.0f, 0.0f, 0.9f, 0.99f, 1.0f};
156 Вызывает check((int32)EBuildPatchDownloadHealth::NUM_Values == UE_ARRAY_COUNT(HealthFloats))
157 Вызывает HealthPercentages.Empty(UE_ARRAY_COUNT(HealthFloats))
158 Вызывает HealthPercentages.Append(HealthFloats, UE_ARRAY_COUNT(HealthFloats))
```

<a id="sym-1499704"></a>

## BuildPatchServices::FCloudChunkSourceFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 187 · prototype

```
ICloudChunkSource * BuildPatchServices::FCloudChunkSourceFactory::Create(FCloudSourceConfig Configuration,IPlatform * Platform,IChunkStore * ChunkStore,IDownloadService * DownloadService,IChunkReferenceTracker * ChunkReferenceTracker,IChunkDataSerialization * ChunkDataSerialization,IMessagePump * MessagePump,IInstallerError * InstallerError,IDownloadConnectionCount * InConnectionCount,ICloudChunkSourceStat * CloudChunkSourceStat,IBuildManifestSet * ManifestSet,TSet<FGuid> InitialDownloadSet)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499667)

Комментарий исходника

```
This implementation requests chunks from a list of cloud sources, which is iterated as failures occur. It supports a configurable
number of simultaneous requests, pre-fetching of chunks which are required next, depending on store slack, and tracking of success rates.
A chunk can be requested which was not in the initial set, and it will be downloaded as a priority.
@param Configuration             The configuration struct for this cloud source.
@param Platform                  The platform access interface.
@param ChunkStore                The chunk store where received chunks will be put.
@param DownloadService           The service used to request each chunk via url.
@param ChunkReferenceTracker     The reference tracker for the installation, used to decide which chunks to fetch and when.
@param ChunkDataSerialization    Chunk data serialization implementation for converting downloaded bytes into chunk data.
@param MessagePump               The message pump to receive messages about source events.
@param InstallerError            Error tracker where fatal errors will be reported.
@param ConnectionCount           The class that provides an approximately optimal number of simultaneous download connections
@param CloudChunkSourceStat      The class to receive statistics and event information.
@param InstallManifest           The manifest that chunks are required for.
@param InitialDownloadSet        The initial set of chunks to be sourced from cloud.
@return the new ICloudChunkSource instance created.
```

<a id="sym-1499705"></a>

## BuildPatchServices::ICloudChunkSourceStat::~ICloudChunkSourceStat

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 208 · prototype

```
BuildPatchServices::ICloudChunkSourceStat::~ICloudChunkSourceStat()
```

Явное объявление · строки 208–208

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499706"></a>

## BuildPatchServices::ICloudChunkSourceStat::OnDownloadRequested

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 214 · prototype

```
void BuildPatchServices::ICloudChunkSourceStat::OnDownloadRequested(const FGuid & ChunkId)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499707"></a>

## BuildPatchServices::ICloudChunkSourceStat::OnDownloadSuccess

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 220 · prototype

```
void BuildPatchServices::ICloudChunkSourceStat::OnDownloadSuccess(const FGuid & ChunkId)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499708"></a>

## BuildPatchServices::ICloudChunkSourceStat::OnDownloadFailed

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 227 · prototype

```
void BuildPatchServices::ICloudChunkSourceStat::OnDownloadFailed(const FGuid & ChunkId,const FString & Url)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499709"></a>

## BuildPatchServices::ICloudChunkSourceStat::OnDownloadCorrupt

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 235 · prototype

```
void BuildPatchServices::ICloudChunkSourceStat::OnDownloadCorrupt(const FGuid & ChunkId,const FString & Url,EChunkLoadResult LoadResult)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499710"></a>

## BuildPatchServices::ICloudChunkSourceStat::OnDownloadAborted

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 246 · prototype

```
void BuildPatchServices::ICloudChunkSourceStat::OnDownloadAborted(const FGuid & ChunkId,const FString & Url,double DownloadTimeMean,double DownloadTimeStd,double DownloadTime,double BreakingPoint)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499711"></a>

## BuildPatchServices::ICloudChunkSourceStat::OnReceivedDataUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 252 · prototype

```
void BuildPatchServices::ICloudChunkSourceStat::OnReceivedDataUpdated(int64 TotalBytes)
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499712"></a>

## BuildPatchServices::ICloudChunkSourceStat::OnRequiredDataUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 259 · prototype

```
void BuildPatchServices::ICloudChunkSourceStat::OnRequiredDataUpdated(int64 TotalBytes)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499713"></a>

## BuildPatchServices::ICloudChunkSourceStat::OnDownloadHealthUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 265 · prototype

```
void BuildPatchServices::ICloudChunkSourceStat::OnDownloadHealthUpdated(EBuildPatchDownloadHealth DownloadHealth)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499714"></a>

## BuildPatchServices::ICloudChunkSourceStat::OnSuccessRateUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 272 · prototype

```
void BuildPatchServices::ICloudChunkSourceStat::OnSuccessRateUpdated(float SuccessRate)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499715"></a>

## BuildPatchServices::ICloudChunkSourceStat::OnActiveRequestCountUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 278 · prototype

```
void BuildPatchServices::ICloudChunkSourceStat::OnActiveRequestCountUpdated(uint32 RequestCount)
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499716"></a>

## BuildPatchServices::ICloudChunkSourceStat::OnActiveRequestCountAvgUpdated

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 284 · prototype

```
void BuildPatchServices::ICloudChunkSourceStat::OnActiveRequestCountAvgUpdated(int32 AverageRequestCount)
```

Явное объявление · строки 284–284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499717"></a>

## BuildPatchServices::ICloudChunkSourceStat::OnAcceptedNewRequirements

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 290 · prototype

```
void BuildPatchServices::ICloudChunkSourceStat::OnAcceptedNewRequirements(const TSet<FGuid> & ChunkIds)
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499718"></a>

## BuildPatchServices::ICloudChunkSourceStat::OnChunkDecrypted

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 296 · prototype

```
void BuildPatchServices::ICloudChunkSourceStat::OnChunkDecrypted(uint64 DecryptionCycles)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499719"></a>

## BuildPatchServices::ICloudChunkSourceStat::OnCloudDirectoryDataReceived

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 303 · prototype

```
void BuildPatchServices::ICloudChunkSourceStat::OnCloudDirectoryDataReceived(const FString & CloudDirectory,uint64 ReceivedData)
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499720"></a>

## BuildPatchServices::ICloudChunkSourceStat::OnCloudDirectoryError

Source/Runtime/Online/BuildPatchServices/Private/Installer/CloudChunkSource.h, строка 309 · prototype

```
void BuildPatchServices::ICloudChunkSourceStat::OnCloudDirectoryError(const FString & CloudDirectory)
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499721"></a>

## BuildPatchServices::IControllable::~IControllable

Source/Runtime/Online/BuildPatchServices/Private/Installer/Controllable.h, строка 12 · prototype

```
BuildPatchServices::IControllable::~IControllable()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499722"></a>

## BuildPatchServices::IControllable::SetPaused

Source/Runtime/Online/BuildPatchServices/Private/Installer/Controllable.h, строка 18 · prototype

```
void BuildPatchServices::IControllable::SetPaused(bool bIsPaused)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499723"></a>

## BuildPatchServices::IControllable::Abort

Source/Runtime/Online/BuildPatchServices/Private/Installer/Controllable.h, строка 23 · prototype

```
void BuildPatchServices::IControllable::Abort()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499724"></a>

## BuildPatchServices::IControllable::Reset

Source/Runtime/Online/BuildPatchServices/Private/Installer/Controllable.h, строка 28 · prototype

```
void BuildPatchServices::IControllable::Reset()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499725"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Installer/CustomUninstallAction.cpp, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCustomUninstallAction,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1499726"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Installer/CustomUninstallAction.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogCustomUninstallAction)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1499727"></a>

## BuildPatchServices::FCustomUninstallAction::FCustomUninstallAction

Source/Runtime/Online/BuildPatchServices/Private/Installer/CustomUninstallAction.cpp, строка 31 · prototype

```
BuildPatchServices::FCustomUninstallAction::FCustomUninstallAction(IInstallerError * InstallerError,IFileSystem * FileSystem,IPlatform * Platform)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499729)

Комментарий исходника

```
Constructor with configuration values.
@param InstallerError         A pointer to the class used to record errors during installation.
@param FileSystem             A pointer to a filesystem abstraction used to interact with the filesystem.
@param Platform               A pointer to a platform abstraction used to perform platform operations.
```

<a id="sym-1499728"></a>

## BuildPatchServices::FCustomUninstallAction::RunAction

Source/Runtime/Online/BuildPatchServices/Private/Installer/CustomUninstallAction.cpp, строка 34 · prototype

```
bool BuildPatchServices::FCustomUninstallAction::RunAction(const IBuildManifestSet * ManifestSet,const FBuildInstallerConfiguration & Configuration,const FString & InstallStagingDir,FBuildPatchProgress & BuildProgress) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499730)

Комментарий исходника

```
ICustomUninstallAction interface begin.
```

<a id="sym-1499729"></a>

## BuildPatchServices::FCustomUninstallAction::FCustomUninstallAction

Source/Runtime/Online/BuildPatchServices/Private/Installer/CustomUninstallAction.cpp, строка 48 · function

```
BuildPatchServices::FCustomUninstallAction::FCustomUninstallAction(IInstallerError * InInstallerError,IFileSystem * InFileSystem,IPlatform * InPlatform)
```

AST · строки 48–53

```
49 Инициализирует — : InstallerError(InInstallerError) , FileSystem(InFileSystem) , Platform(InPlatform)
52 Пустое тело функции.
```

<a id="sym-1499730"></a>

## BuildPatchServices::FCustomUninstallAction::RunAction

Source/Runtime/Online/BuildPatchServices/Private/Installer/CustomUninstallAction.cpp, строка 55 · function

```
bool BuildPatchServices::FCustomUninstallAction::RunAction(const IBuildManifestSet * ManifestSet,const FBuildInstallerConfiguration & Configuration,const FString & InstallStagingDir,FBuildPatchProgress & BuildProgress) const
```

AST · строки 55–129

```
57 Объявляет — bool bRunSuccessfull = true;
58 Объявляет — TArray<FUninstallActionInfo> UninstallActionsInfo;
59 Вызывает ManifestSet->GetUninstallActionInfo(UninstallActionsInfo)
61 Перебор — for (const FUninstallActionInfo& UninstallActionInfo: UninstallActionsInfo)
63   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::RunningCustomUninstallAction, 0.0f)
65   Объявляет — const FString InstallDirWithSlash = Configuration.InstallDirectory / TEXT("");
66   Объявляет — const FString StageDirWithSlash = InstallStagingDir / TEXT("");
68   Объявляет — FString FullActionPath;
70   Объявляет — bool bUsingInstallRoot = false;
71   Объявляет — bool bUsingStageRoot = false;
73   Если (Configuration.InstallMode == EInstallMode::StageFiles)
75     Записывает в FullActionPath значение StageDirWithSlash + UninstallActionInfo.Path
76     Если (FileSystem->FileExists(*FullActionPath))
78       Записывает в bUsingStageRoot значение true
81   Если (!bUsingStageRoot)
83     Записывает в FullActionPath значение InstallDirWithSlash + UninstallActionInfo.Path
84     Если (FileSystem->FileExists(*FullActionPath))
86       Записывает в bUsingInstallRoot значение true
92   Если (!bUsingInstallRoot && !bUsingStageRoot)
94     Вызывает UE_LOGF(LogCustomUninstallAction, Error, "Could not find the custom action executable file %ls on disk.", *FullActionPath)
96   Иначе
98     Вызывает UE_LOGF(LogCustomUninstallAction, Log, "Running the custom uninstall action executable %ls %ls", *FullActionPath, *UninstallActionInfo.Args)
102     Объявляет — int32 ReturnCode = INDEX_NONE;
103     Если (Platform->ExecElevatedProcess(*FullActionPath, *UninstallActionInfo.Args, &ReturnCode))
105       Если (ReturnCode != 0)
107         Вызывает UE_LOGF(LogCustomUninstallAction, Error, "Custom uninstall action executable failed with code %u", ReturnCode)
108         Вызывает InstallerError->SetError(EBuildPatchInstallError::CustomUninstallActionError, *FString::Printf(TEXT("%s%u"), UninstallCustomActionErrorPrefixes::ReturnCode, ReturnCode))
109         Записывает в bRunSuccessfull значение false
111       Иначе
113         Вызывает UE_LOGF(LogCustomUninstallAction, Log, "Custom uninstall action complete")
116     Иначе
118       Записывает в ReturnCode значение Platform->GetLastError()
119       Вызывает UE_LOGF(LogCustomUninstallAction, Error, "Failed to start the custom uninstall action process %u", ReturnCode)
120       Вызывает InstallerError->SetError(EBuildPatchInstallError::CustomUninstallActionError, *FString::Printf(TEXT("%s%u"), UninstallCustomActionErrorPrefixes::ExecuteCode, ReturnCode))
121       Записывает в bRunSuccessfull значение false
126 Вызывает BuildProgress.SetStateProgress(EBuildPatchState::RunningCustomUninstallAction, 1.0f)
128 Возвращает bRunSuccessfull
```

<a id="sym-1499731"></a>

## BuildPatchServices::FCustomUninstallActionFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/CustomUninstallAction.cpp, строка 131 · function

```
ICustomUninstallAction * BuildPatchServices::FCustomUninstallActionFactory::Create(IInstallerError * InstallerError,IFileSystem * FileSystem,IPlatform * Platform)
```

AST · строки 131–134

```
133 Возвращает new FCustomUninstallAction(InstallerError, FileSystem, Platform)
```

<a id="sym-1499732"></a>

## BuildPatchServices::ICustomUninstallAction::~ICustomUninstallAction

Source/Runtime/Online/BuildPatchServices/Private/Installer/CustomUninstallAction.h, строка 21 · function

```
BuildPatchServices::ICustomUninstallAction::~ICustomUninstallAction()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1499733"></a>

## BuildPatchServices::ICustomUninstallAction::RunAction

Source/Runtime/Online/BuildPatchServices/Private/Installer/CustomUninstallAction.h, строка 32 · prototype

```
bool BuildPatchServices::ICustomUninstallAction::RunAction(const IBuildManifestSet * ManifestSet,const FBuildInstallerConfiguration & Configuration,const FString & InstallStagingDir,FBuildPatchProgress & BuildProgress) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499734"></a>

## BuildPatchServices::FCustomUninstallActionFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/CustomUninstallAction.h, строка 46 · prototype

```
ICustomUninstallAction * BuildPatchServices::FCustomUninstallActionFactory::Create(IInstallerError * InstallerError,IFileSystem * FileSystem,IPlatform * Platform)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499731)

Комментарий исходника

```
FCustomUninstallActionFactory - Create
Creates an instance of ICustomUninstallAction.
@param InstallerError          The error handling implementation which any installation errors will be reported to.
@param FileSystem              An abstraction representing the filesystem.
@param Platform                An abstraction providing access to platform operations.
@return the new ICustomUninstallAction instance created.
```

<a id="sym-1499735"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDownloadConnectionCount,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1499736"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogDownloadConnectionCount)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1499737"></a>

## BuildPatchServices::FDownloadConnectionCount::FDownloadConnectionCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 35 · prototype

```
BuildPatchServices::FDownloadConnectionCount::FDownloadConnectionCount(FDownloadConnectionCountConfig InConfiguration,IDownloadServiceStatistics * InDownloadStatistics)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499756)

<a id="sym-1499738"></a>

## BuildPatchServices::FDownloadConnectionCount::~FDownloadConnectionCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 36 · prototype

```
BuildPatchServices::FDownloadConnectionCount::~FDownloadConnectionCount()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499758)

<a id="sym-1499739"></a>

## BuildPatchServices::FDownloadConnectionCount::GetAdjustedCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 37 · prototype

```
uint32 BuildPatchServices::FDownloadConnectionCount::GetAdjustedCount(uint32 NumProcessing,EBuildPatchDownloadHealth CurrentHealth)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499759)

<a id="sym-1499740"></a>

## BuildPatchServices::FDownloadConnectionCount::SetConnectionScaling

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 38 · prototype

```
void BuildPatchServices::FDownloadConnectionCount::SetConnectionScaling(bool bEnableScaling)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499760)

<a id="sym-1499741"></a>

## BuildPatchServices::FDownloadConnectionCount::GetSpeedStatus

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 41 · prototype

```
EDownloadSpeedStatus BuildPatchServices::FDownloadConnectionCount::GetSpeedStatus(double Speed) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499767)

<a id="sym-1499742"></a>

## BuildPatchServices::FDownloadConnectionCount::GetSpeedIncreaseStatus

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 42 · prototype

```
EDownloadSpeedStatus BuildPatchServices::FDownloadConnectionCount::GetSpeedIncreaseStatus() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499770)

<a id="sym-1499743"></a>

## BuildPatchServices::FDownloadConnectionCount::GetSpeedDecreaseStatus

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 43 · prototype

```
EDownloadSpeedStatus BuildPatchServices::FDownloadConnectionCount::GetSpeedDecreaseStatus() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499771)

<a id="sym-1499744"></a>

## BuildPatchServices::FDownloadConnectionCount::IsHealthAcceptable

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 44 · prototype

```
bool BuildPatchServices::FDownloadConnectionCount::IsHealthAcceptable(EBuildPatchDownloadHealth CurrentHealth) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499761)

<a id="sym-1499745"></a>

## BuildPatchServices::FDownloadConnectionCount::IsCountAcceptable

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 45 · prototype

```
bool BuildPatchServices::FDownloadConnectionCount::IsCountAcceptable(uint32 NumProcessing) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499762)

<a id="sym-1499746"></a>

## BuildPatchServices::FDownloadConnectionCount::IsSpeedIncreasing

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 46 · prototype

```
bool BuildPatchServices::FDownloadConnectionCount::IsSpeedIncreasing(double Speed) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499768)

<a id="sym-1499747"></a>

## BuildPatchServices::FDownloadConnectionCount::IsSpeedDecreasing

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 47 · prototype

```
bool BuildPatchServices::FDownloadConnectionCount::IsSpeedDecreasing(double Speed) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499769)

<a id="sym-1499748"></a>

## BuildPatchServices::FDownloadConnectionCount::ShouldIncreaseAllowance

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 48 · prototype

```
bool BuildPatchServices::FDownloadConnectionCount::ShouldIncreaseAllowance(EDownloadSpeedStatus SpeedStatus) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499765)

<a id="sym-1499749"></a>

## BuildPatchServices::FDownloadConnectionCount::ShouldDecreaseAllowance

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 49 · prototype

```
bool BuildPatchServices::FDownloadConnectionCount::ShouldDecreaseAllowance(EDownloadSpeedStatus SpeedStatus) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499766)

<a id="sym-1499750"></a>

## BuildPatchServices::FDownloadConnectionCount::GetAllowance

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 50 · prototype

```
uint32 BuildPatchServices::FDownloadConnectionCount::GetAllowance() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499764)

<a id="sym-1499751"></a>

## BuildPatchServices::FDownloadConnectionCount::UpdateTrackingSpeed

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 51 · prototype

```
void BuildPatchServices::FDownloadConnectionCount::UpdateTrackingSpeed(double Speed)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499773)

<a id="sym-1499752"></a>

## BuildPatchServices::FDownloadConnectionCount::UpdateSpeedStatus

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 52 · prototype

```
void BuildPatchServices::FDownloadConnectionCount::UpdateSpeedStatus(EDownloadSpeedStatus SpeedStatus)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499772)

<a id="sym-1499753"></a>

## BuildPatchServices::FDownloadConnectionCount::UpdateAllowance

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 53 · prototype

```
void BuildPatchServices::FDownloadConnectionCount::UpdateAllowance(int32 Adjustment)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499763)

<a id="sym-1499754"></a>

## BuildPatchServices::FDownloadConnectionCount::UpdateHealth

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 54 · prototype

```
void BuildPatchServices::FDownloadConnectionCount::UpdateHealth(EBuildPatchDownloadHealth CurrentHealth)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499774)

<a id="sym-1499755"></a>

## BuildPatchServices::FDownloadConnectionCount::Reset

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 55 · prototype

```
void BuildPatchServices::FDownloadConnectionCount::Reset()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499757)

<a id="sym-1499756"></a>

## BuildPatchServices::FDownloadConnectionCount::FDownloadConnectionCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 73 · function

```
BuildPatchServices::FDownloadConnectionCount::FDownloadConnectionCount(FDownloadConnectionCountConfig InConfiguration,IDownloadServiceStatistics * InDownloadStatistics)
```

AST · строки 73–86

```
74 Инициализирует — : DownloadStatistics(InDownloadStatistics) , Configuration(InConfiguration) , ConsecutiveDecreases(0U) , RequestAllowance(Configuration.FallbackCount) , ConsecutiveIncreases(0U) , ConsecutiveFailedHealth(0U) , HighBandwidthLevel(0.0) , LowBandwidthLevel(0.0) , AveragesSeen(0U) , bConnectionScalingEnabled(!Configuration.bDisableConnectionScaling) , bPreviousConnectionScalingEnabledStatus(!Configuration.bDisableConnectionScaling)
85 Пустое тело функции.
```

<a id="sym-1499757"></a>

## BuildPatchServices::FDownloadConnectionCount::Reset

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 88 · function

```
void BuildPatchServices::FDownloadConnectionCount::Reset()
```

AST · строки 88–100

```
90 Записывает в ConsecutiveDecreases значение 0U
91 Записывает в RequestAllowance значение Configuration.FallbackCount
92 Записывает в ConsecutiveIncreases значение 0U
93 Записывает в ConsecutiveFailedHealth значение 0U
94 Записывает в HighBandwidthLevel значение 0.0
95 Записывает в LowBandwidthLevel значение 0.0
96 Записывает в AveragesSeen значение 0U
99 Вызывает DownloadStatistics->GetImmediateAverageSpeedPerRequest(0)
```

<a id="sym-1499758"></a>

## BuildPatchServices::FDownloadConnectionCount::~FDownloadConnectionCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 102 · function

```
BuildPatchServices::FDownloadConnectionCount::~FDownloadConnectionCount()
```

AST · строки 102–104

```
103 Пустое тело функции.
```

<a id="sym-1499759"></a>

## BuildPatchServices::FDownloadConnectionCount::GetAdjustedCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 106 · function

```
uint32 BuildPatchServices::FDownloadConnectionCount::GetAdjustedCount(uint32 NumProcessing,EBuildPatchDownloadHealth CurrentHealth)
```

AST · строки 106–182

```
108 Если (bConnectionScalingEnabled == false)
110   Записывает в bPreviousConnectionScalingEnabledStatus значение false
111   Возвращает Configuration.FallbackCount
113 Иначе
113   Если (!bPreviousConnectionScalingEnabledStatus)
115     Вызывает Reset()
117 Записывает в bPreviousConnectionScalingEnabledStatus значение true
119 Объявляет — uint32 OldCount = GetAllowance();
121 Если ((RequestAllowance - NumProcessing) < MaximumAllowanceExcess)
123   Объявляет — const bool bShouldInitiate = IsCountAcceptable(NumProcessing) && IsHealthAcceptable(CurrentHealth);
124   Если (!bShouldInitiate)
126     Вызывает UpdateAllowance(-1)
129   Вызывает UpdateHealth(CurrentHealth)
131   Если ((nullptr != DownloadStatistics) && bShouldInitiate)
133     Объявляет — const TPair<double, uint32> SpeedPair = DownloadStatistics->GetImmediateAverageSpeedPerRequest(Configuration.AverageSpeedMinCount);
134     Объявляет — const double Speed = SpeedPair.Get<0U>();
135     Объявляет — const uint32 SampleCount = SpeedPair.Get<1U>();
136     Если ((SampleCount >= Configuration.AverageSpeedMinCount))
143       Если (AveragesSeen < MinimumAveragesBeforeHighSet)
145         Обновляет AveragesSeen операцией += с 1U
147       Иначе
149         Объявляет — const EDownloadSpeedStatus SpeedStatus = GetSpeedStatus(Speed);
150         Если (ShouldIncreaseAllowance(SpeedStatus))
152           Вызывает UpdateAllowance(1)
153           Вызывает UpdateTrackingSpeed(Speed)
155         Иначе
155           Если (ShouldDecreaseAllowance(SpeedStatus))
157             Вызывает UpdateAllowance(-1)
158             Вызывает UpdateTrackingSpeed(Speed)
160         Вызывает UpdateSpeedStatus(SpeedStatus)
164   Иначе
164     Если (bShouldInitiate)
166       Вызывает UpdateAllowance(1)
169 Иначе
171   Вызывает UpdateAllowance(-1)
174 Объявляет — bool bLog = (OldCount != GetAllowance());
176 Если (bLog)
178   Вызывает UE_LOGF(LogDownloadConnectionCount, Verbose, "New Request Count = %d", GetAllowance())
181 Возвращает GetAllowance()
```

<a id="sym-1499760"></a>

## BuildPatchServices::FDownloadConnectionCount::SetConnectionScaling

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 184 · function

```
void BuildPatchServices::FDownloadConnectionCount::SetConnectionScaling(bool bEnableScaling)
```

Выполняет присваивание bConnectionScalingEnabled из bEnableScaling. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–187

```
186 Записывает в bConnectionScalingEnabled значение bEnableScaling
```

<a id="sym-1499761"></a>

## BuildPatchServices::FDownloadConnectionCount::IsHealthAcceptable

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 189 · function

```
bool BuildPatchServices::FDownloadConnectionCount::IsHealthAcceptable(EBuildPatchDownloadHealth CurrentHealth) const
```

AST · строки 189–209

```
191 Объявляет — bool bIsOk = true;
192 Выбор ветви — switch (CurrentHealth)
194   Ветка EBuildPatchDownloadHealth::Good
195   Ветка EBuildPatchDownloadHealth::Excellent
196     Записывает в bIsOk значение true
197     Выходит из ближайшего цикла или switch — break;
198   Ветка default
199     Если (0 == (ConsecutiveFailedHealth % Configuration.HealthHysteresis))
201       Если (ConsecutiveFailedHealth > 0)
203         Записывает в bIsOk значение false
206     Выходит из ближайшего цикла или switch — break;
208 Возвращает bIsOk
```

<a id="sym-1499762"></a>

## BuildPatchServices::FDownloadConnectionCount::IsCountAcceptable

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 211 · function

```
bool BuildPatchServices::FDownloadConnectionCount::IsCountAcceptable(uint32 NumProcessing) const
```

AST · строки 211–214

```
213 Возвращает (NumProcessing < Configuration.MaxLimit)
```

<a id="sym-1499763"></a>

## BuildPatchServices::FDownloadConnectionCount::UpdateAllowance

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 216 · function

```
void BuildPatchServices::FDownloadConnectionCount::UpdateAllowance(int32 Adjustment)
```

AST · строки 216–224

```
218 Если (Adjustment < 0 && RequestAllowance <= Configuration.MinLimit)
220   Записывает в Adjustment значение 0
222 Обновляет RequestAllowance операцией += с Adjustment
223 Записывает в RequestAllowance значение FMath::Clamp(RequestAllowance, Configuration.MinLimit, Configuration.MaxLimit)
```

<a id="sym-1499764"></a>

## BuildPatchServices::FDownloadConnectionCount::GetAllowance

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 226 · function

```
uint32 BuildPatchServices::FDownloadConnectionCount::GetAllowance() const
```

AST · строки 226–229

```
228 Возвращает RequestAllowance
```

<a id="sym-1499765"></a>

## BuildPatchServices::FDownloadConnectionCount::ShouldIncreaseAllowance

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 231 · function

```
bool BuildPatchServices::FDownloadConnectionCount::ShouldIncreaseAllowance(EDownloadSpeedStatus SpeedStatus) const
```

Результат определяет оператор == для левого операнда EDownloadSpeedStatus::Headroom и правого операнда SpeedStatus.

AST · строки 231–234

```
233 Возвращает EDownloadSpeedStatus::Headroom == SpeedStatus
```

<a id="sym-1499766"></a>

## BuildPatchServices::FDownloadConnectionCount::ShouldDecreaseAllowance

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 236 · function

```
bool BuildPatchServices::FDownloadConnectionCount::ShouldDecreaseAllowance(EDownloadSpeedStatus SpeedStatus) const
```

Результат определяет оператор == для левого операнда EDownloadSpeedStatus::Saturated и правого операнда SpeedStatus.

AST · строки 236–239

```
238 Возвращает EDownloadSpeedStatus::Saturated == SpeedStatus
```

<a id="sym-1499767"></a>

## BuildPatchServices::FDownloadConnectionCount::GetSpeedStatus

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 241 · function

```
FDownloadConnectionCount::EDownloadSpeedStatus BuildPatchServices::FDownloadConnectionCount::GetSpeedStatus(double Speed) const
```

AST · строки 241–254

```
243 Если (IsSpeedIncreasing(Speed))
245   Возвращает GetSpeedIncreaseStatus()
248 Иначе
248   Если (IsSpeedDecreasing(Speed))
250     Возвращает GetSpeedDecreaseStatus()
253 Возвращает EDownloadSpeedStatus::Steady
```

<a id="sym-1499768"></a>

## BuildPatchServices::FDownloadConnectionCount::IsSpeedIncreasing

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 256 · function

```
bool BuildPatchServices::FDownloadConnectionCount::IsSpeedIncreasing(double Speed) const
```

AST · строки 256–259

```
258 Возвращает Speed > (HighBandwidthLevel * Configuration.HighBandwidthFactor)
```

<a id="sym-1499769"></a>

## BuildPatchServices::FDownloadConnectionCount::IsSpeedDecreasing

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 261 · function

```
bool BuildPatchServices::FDownloadConnectionCount::IsSpeedDecreasing(double Speed) const
```

Результат определяет оператор < для левого операнда Speed и правого операнда LowBandwidthLevel.

AST · строки 261–264

```
263 Возвращает Speed < LowBandwidthLevel
```

<a id="sym-1499770"></a>

## BuildPatchServices::FDownloadConnectionCount::GetSpeedIncreaseStatus

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 266 · function

```
FDownloadConnectionCount::EDownloadSpeedStatus BuildPatchServices::FDownloadConnectionCount::GetSpeedIncreaseStatus() const
```

AST · строки 266–277

```
269 Если (ConsecutiveIncreases >= Configuration.PositiveHysteresis)
271   Возвращает EDownloadSpeedStatus::Headroom
273 Иначе
275   Возвращает EDownloadSpeedStatus::TransientIncrease
```

<a id="sym-1499771"></a>

## BuildPatchServices::FDownloadConnectionCount::GetSpeedDecreaseStatus

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 279 · function

```
FDownloadConnectionCount::EDownloadSpeedStatus BuildPatchServices::FDownloadConnectionCount::GetSpeedDecreaseStatus() const
```

AST · строки 279–290

```
282 Если (ConsecutiveDecreases >= Configuration.NegativeHysteresis)
284   Возвращает EDownloadSpeedStatus::Saturated
286 Иначе
288   Возвращает EDownloadSpeedStatus::TransientDecrease
```

<a id="sym-1499772"></a>

## BuildPatchServices::FDownloadConnectionCount::UpdateSpeedStatus

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 292 · function

```
void BuildPatchServices::FDownloadConnectionCount::UpdateSpeedStatus(EDownloadSpeedStatus SpeedStatus)
```

AST · строки 292–314

```
294 Выбор ветви — switch (SpeedStatus)
296   Ветка EDownloadSpeedStatus::Steady
297   Ветка EDownloadSpeedStatus::Headroom
298   Ветка EDownloadSpeedStatus::Saturated
302     Записывает в ConsecutiveIncreases значение 0U
303     Записывает в ConsecutiveDecreases значение 0U
304     Выходит из ближайшего цикла или switch — break;
305   Ветка EDownloadSpeedStatus::TransientIncrease
306     Обновляет ConsecutiveIncreases операцией += с 1U
307     Записывает в ConsecutiveDecreases значение 0U
308     Выходит из ближайшего цикла или switch — break;
309   Ветка EDownloadSpeedStatus::TransientDecrease
310     Записывает в ConsecutiveIncreases значение 0U
311     Обновляет ConsecutiveDecreases операцией += с 1U
312     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1499773"></a>

## BuildPatchServices::FDownloadConnectionCount::UpdateTrackingSpeed

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 316 · function

```
void BuildPatchServices::FDownloadConnectionCount::UpdateTrackingSpeed(double Speed)
```

AST · строки 316–332

```
318 Если (Speed > HighBandwidthLevel)
320   Записывает в HighBandwidthLevel значение Speed
321   Записывает в LowBandwidthLevel значение HighBandwidthLevel * Configuration.LowBandwidthFactor
323 Иначе
323   Если (Speed < LowBandwidthLevel)
325     Записывает в LowBandwidthLevel значение Speed
326     Записывает в HighBandwidthLevel значение LowBandwidthLevel / Configuration.LowBandwidthFactor
327     Если (ensure(HighBandwidthLevel > LowBandwidthLevel) == false)
329       Записывает в LowBandwidthLevel значение HighBandwidthLevel * 0.6L
```

<a id="sym-1499774"></a>

## BuildPatchServices::FDownloadConnectionCount::UpdateHealth

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 333 · function

```
void BuildPatchServices::FDownloadConnectionCount::UpdateHealth(EBuildPatchDownloadHealth CurrentHealth)
```

AST · строки 333–345

```
335 Выбор ветви — switch (CurrentHealth)
337   Ветка EBuildPatchDownloadHealth::Good
338   Ветка EBuildPatchDownloadHealth::Excellent
339     Записывает в ConsecutiveFailedHealth значение 0
340     Выходит из ближайшего цикла или switch — break;
341   Ветка default
342     Обновляет ConsecutiveFailedHealth операцией += с 1
343     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1499775"></a>

## BuildPatchServices::FDownloadConnectionCountFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.cpp, строка 346 · function

```
IDownloadConnectionCount * BuildPatchServices::FDownloadConnectionCountFactory::Create(FDownloadConnectionCountConfig Configuration,IDownloadServiceStatistics * InDownloadStatistics)
```

AST · строки 346–349

```
348 Возвращает new FDownloadConnectionCount(Configuration, InDownloadStatistics)
```

<a id="sym-1499776"></a>

## BuildPatchServices::IDownloadConnectionCount::GetAdjustedCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.h, строка 25 · prototype

```
uint32 BuildPatchServices::IDownloadConnectionCount::GetAdjustedCount(uint32 NumProcessing,EBuildPatchDownloadHealth CurrentHealth)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499777"></a>

## BuildPatchServices::IDownloadConnectionCount::SetConnectionScaling

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.h, строка 31 · prototype

```
void BuildPatchServices::IDownloadConnectionCount::SetConnectionScaling(bool bEnableScaling)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499778"></a>

## BuildPatchServices::IDownloadConnectionCount::~IDownloadConnectionCount

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.h, строка 33 · prototype

```
BuildPatchServices::IDownloadConnectionCount::~IDownloadConnectionCount()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499779"></a>

## BuildPatchServices::FDownloadConnectionCountConfig::FDownloadConnectionCountConfig

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.h, строка 60 · function

```
BuildPatchServices::FDownloadConnectionCountConfig::FDownloadConnectionCountConfig()
```

AST · строки 60–72

```
61 Инициализирует — : MaxLimit(100U) , MinLimit(8U) , NegativeHysteresis(8U) , AverageSpeedMinCount(8U) , PositiveHysteresis(4U) , HighBandwidthFactor(0.85L) , LowBandwidthFactor(0.65L) , bDisableConnectionScaling(false) , FallbackCount(16) , HealthHysteresis(8)
71 Пустое тело функции.
```

<a id="sym-1499780"></a>

## BuildPatchServices::FDownloadConnectionCountConfig::FDownloadConnectionCountConfig

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.h, строка 73 · function

```
BuildPatchServices::FDownloadConnectionCountConfig::FDownloadConnectionCountConfig(const FDownloadConnectionCountConfig & CopyThis)
```

AST · строки 73–86

```
74 Инициализирует — : MaxLimit(CopyThis.MaxLimit) , MinLimit(CopyThis.MinLimit) , NegativeHysteresis(CopyThis.NegativeHysteresis) , AverageSpeedMinCount(CopyThis.AverageSpeedMinCount) , PositiveHysteresis(CopyThis.PositiveHysteresis) , HighBandwidthFactor(CopyThis.HighBandwidthFactor) , LowBandwidthFactor(CopyThis.LowBandwidthFactor) , bDisableConnectionScaling(CopyThis.bDisableConnectionScaling) , FallbackCount(CopyThis.FallbackCount) , HealthHysteresis(CopyThis.HealthHysteresis)
84 Пустое тело функции.
```

<a id="sym-1499781"></a>

## BuildPatchServices::FDownloadConnectionCountFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadConnectionCount.h, строка 97 · prototype

```
IDownloadConnectionCount * BuildPatchServices::FDownloadConnectionCountFactory::Create(FDownloadConnectionCountConfig Configuration,IDownloadServiceStatistics * InDownloadStatistics)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499775)

Комментарий исходника

```
Create a download connection count calculator.
@param Configuration -- configuration values.
@param InDownloadStatistics -- A download statistics object. Can be null. If null, the object will use an implementation that does not take into account download speed changes.
```

<a id="sym-1499782"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDownloadService,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1499783"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogDownloadService)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1499784"></a>

## BuildPatchServices::FHttpDownload::FHttpDownload

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 37 · function

```
BuildPatchServices::FHttpDownload::FHttpDownload(FHttpRequestPtr InHttpRequest,bool bInSuccess)
```

AST · строки 37–41

```
38 Инициализирует — : HttpRequest(MoveTemp(InHttpRequest)) , HttpResponse(HttpRequest ? HttpRequest->GetResponse() : nullptr) , bSuccess(bInSuccess)
41 Пустое тело функции.
```

<a id="sym-1499785"></a>

## BuildPatchServices::FHttpDownload::RequestSuccessful

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 44 · function

```
bool BuildPatchServices::FHttpDownload::RequestSuccessful() const
```

AST · строки 44–44

```
44 Возвращает bSuccess
```

<a id="sym-1499786"></a>

## BuildPatchServices::FHttpDownload::ResponseSuccessful

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 45 · function

```
bool BuildPatchServices::FHttpDownload::ResponseSuccessful() const
```

AST · строки 45–45

```
45 Возвращает EHttpResponseCodes::IsOk(GetResponseCode())
```

<a id="sym-1499787"></a>

## BuildPatchServices::FHttpDownload::GetResponseCode

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 46 · function

```
int32 BuildPatchServices::FHttpDownload::GetResponseCode() const
```

AST · строки 46–46

```
46 Возвращает HttpResponse.IsValid() ? HttpResponse->GetResponseCode() : INDEX_NONE
```

<a id="sym-1499788"></a>

## BuildPatchServices::FHttpDownload::GetData

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 47 · function

```
const TArray<uint8> & BuildPatchServices::FHttpDownload::GetData() const
```

Границы Ctags · строки 47–47

```
47 Возвращает HttpResponse.IsValid() ? HttpResponse->GetContent() : NoData
```

<a id="sym-1499789"></a>

## BuildPatchServices::FFileDownload::FFileDownload

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 61 · function

```
BuildPatchServices::FFileDownload::FFileDownload(TArray<uint8> InDataArray,bool bInSuccess)
```

AST · строки 61–64

```
62 Инициализирует — : DataArray(MoveTemp(InDataArray)) , bSuccess(bInSuccess)
64 Пустое тело функции.
```

<a id="sym-1499790"></a>

## BuildPatchServices::FFileDownload::RequestSuccessful

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 67 · function

```
bool BuildPatchServices::FFileDownload::RequestSuccessful() const
```

AST · строки 67–67

```
67 Возвращает bSuccess
```

<a id="sym-1499791"></a>

## BuildPatchServices::FFileDownload::ResponseSuccessful

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 68 · function

```
bool BuildPatchServices::FFileDownload::ResponseSuccessful() const
```

AST · строки 68–68

```
68 Возвращает EHttpResponseCodes::IsOk(GetResponseCode())
```

<a id="sym-1499792"></a>

## BuildPatchServices::FFileDownload::GetResponseCode

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 69 · function

```
int32 BuildPatchServices::FFileDownload::GetResponseCode() const
```

AST · строки 69–69

```
69 Возвращает RequestSuccessful() ? EHttpResponseCodes::Ok : EHttpResponseCodes::NotFound
```

<a id="sym-1499793"></a>

## BuildPatchServices::FFileDownload::GetData

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 70 · function

```
const TArray<uint8> & BuildPatchServices::FFileDownload::GetData() const
```

Границы Ctags · строки 70–70

```
70 Возвращает DataArray
```

<a id="sym-1499794"></a>

## BuildPatchServices::FDownloadDelegates::FDownloadDelegates

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 81 · prototype

```
BuildPatchServices::FDownloadDelegates::FDownloadDelegates()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499795"></a>

## BuildPatchServices::FDownloadDelegates::FDownloadDelegates

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 82 · prototype

```
BuildPatchServices::FDownloadDelegates::FDownloadDelegates(const FDownloadCompleteDelegate & InOnCompleteDelegate,const FDownloadProgressDelegate & InOnProgressDelegate)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499796)

<a id="sym-1499796"></a>

## BuildPatchServices::FDownloadDelegates::FDownloadDelegates

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 89 · function

```
BuildPatchServices::FDownloadDelegates::FDownloadDelegates(const FDownloadCompleteDelegate & InOnCompleteDelegate,const FDownloadProgressDelegate & InOnProgressDelegate)
```

AST · строки 89–93

```
90 Инициализирует — : OnCompleteDelegate(InOnCompleteDelegate) , OnProgressDelegate(InOnProgressDelegate)
92 Пустое тело функции.
```

<a id="sym-1499797"></a>

## BuildPatchServices::FDownloadServiceImpl::FDownloadServiceImpl

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 103 · prototype

```
BuildPatchServices::FDownloadServiceImpl::FDownloadServiceImpl(TSharedPtr<IHttpManager> HttpManager,TSharedPtr<IFileSystem> FileSystem,TSharedPtr<IDownloadServiceStat> DownloadServiceStat,TSharedPtr<IInstallerAnalytics> InstallerAnalytics)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499813)

<a id="sym-1499798"></a>

## BuildPatchServices::FDownloadServiceImpl::~FDownloadServiceImpl

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 104 · prototype

```
BuildPatchServices::FDownloadServiceImpl::~FDownloadServiceImpl()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499799"></a>

## BuildPatchServices::FDownloadServiceImpl::CancelAllRequests

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 106 · prototype

```
void BuildPatchServices::FDownloadServiceImpl::CancelAllRequests()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499814)

<a id="sym-1499800"></a>

## BuildPatchServices::FDownloadServiceImpl::RequestFileWithHeaders

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 109 · prototype

```
bool BuildPatchServices::FDownloadServiceImpl::RequestFileWithHeaders(const FString & FileUri,const TMap<FString,FString> & RequestHeaders,const FDownloadCompleteDelegate & OnCompleteDelegate,const FDownloadProgressDelegate & OnProgressDelegate,int32 * OutRequestId=nullptr)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499815)

Комментарий исходника

```
IDownloadService interface begin.
```

<a id="sym-1499801"></a>

## BuildPatchServices::FDownloadServiceImpl::RequestCancel

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 110 · prototype

```
void BuildPatchServices::FDownloadServiceImpl::RequestCancel(int32 RequestId)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499816)

<a id="sym-1499802"></a>

## BuildPatchServices::FDownloadServiceImpl::RequestAbandon

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 111 · prototype

```
void BuildPatchServices::FDownloadServiceImpl::RequestAbandon(int32 RequestId)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499817)

<a id="sym-1499803"></a>

## BuildPatchServices::FDownloadServiceImpl::MakeFileLoadTask

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 115 · prototype

```
UE::Tasks::FTask BuildPatchServices::FDownloadServiceImpl::MakeFileLoadTask(int32 RequestId,const FString & FileUri,FFileRequest * FileRequest)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499818)

<a id="sym-1499804"></a>

## BuildPatchServices::FDownloadServiceImpl::MakeDownloadRecord

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 117 · prototype

```
IDownloadServiceStat::FDownloadRecord BuildPatchServices::FDownloadServiceImpl::MakeDownloadRecord(int32 RequestId,FString Uri)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499820)

<a id="sym-1499805"></a>

## BuildPatchServices::FDownloadServiceImpl::OnRequestProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 119 · prototype

```
void BuildPatchServices::FDownloadServiceImpl::OnRequestProgress(FHttpRequestPtr Request,uint64 BytesSent,uint64 BytesReceived,const int32 RequestId)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499821)

<a id="sym-1499806"></a>

## BuildPatchServices::FDownloadServiceImpl::OnProcessRequestComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 121 · prototype

```
void BuildPatchServices::FDownloadServiceImpl::OnProcessRequestComplete(FHttpRequestPtr Request,FHttpResponsePtr Response,bool bSucceeded,IDownloadServiceStat::FDownloadRecord DownloadRecord)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499822)

<a id="sym-1499807"></a>

## BuildPatchServices::FDownloadService::FDownloadService

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 143 · function

```
BuildPatchServices::FDownloadService::FDownloadService(TSharedPtr<IHttpManager> HttpManager,TSharedPtr<IFileSystem> FileSystem,TSharedPtr<IDownloadServiceStat> DownloadServiceStat,TSharedPtr<IInstallerAnalytics> InstallerAnalytics)
```

AST · строки 143–145

```
144 Инициализирует — : Impl(MakeShared<FDownloadServiceImpl>(HttpManager, FileSystem, DownloadServiceStat, InstallerAnalytics))
145 Пустое тело функции.
```

<a id="sym-1499808"></a>

## BuildPatchServices::FDownloadService::~FDownloadService

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 146 · function

```
BuildPatchServices::FDownloadService::~FDownloadService()
```

Передаёт управление Impl->CancelAllRequests без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает Impl->CancelAllRequests()
```

<a id="sym-1499809"></a>

## BuildPatchServices::FDownloadService::RequestFile

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 152 · function

```
bool BuildPatchServices::FDownloadService::RequestFile(const FString & FileUri,const FDownloadCompleteDelegate & OnCompleteDelegate,const FDownloadProgressDelegate & OnProgressDelegate,int32 * OutRequestId=nullptr)
```

AST · строки 152–156

```
154 Объявляет — TMap<FString, FString> RequestHeaders;
155 Возвращает Impl->RequestFileWithHeaders(FileUri, RequestHeaders, OnCompleteDelegate, OnProgressDelegate, OutRequestId)
```

<a id="sym-1499810"></a>

## BuildPatchServices::FDownloadService::RequestFileWithHeaders

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 157 · function

```
bool BuildPatchServices::FDownloadService::RequestFileWithHeaders(const FString & FileUri,const TMap<FString,FString> & RequestHeaders,const FDownloadCompleteDelegate & OnCompleteDelegate,const FDownloadProgressDelegate & OnProgressDelegate,int32 * OutRequestId=nullptr)
```

Возвращает результат Impl->RequestFileWithHeaders с аргументами FileUri, RequestHeaders, OnCompleteDelegate, OnProgressDelegate, OutRequestId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает Impl->RequestFileWithHeaders(FileUri, RequestHeaders, OnCompleteDelegate, OnProgressDelegate, OutRequestId)
```

<a id="sym-1499811"></a>

## BuildPatchServices::FDownloadService::RequestCancel

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 161 · function

```
void BuildPatchServices::FDownloadService::RequestCancel(int32 RequestId)
```

Передаёт управление Impl->RequestCancel с аргументами RequestId. Сам вызов записан как отдельная инструкция.

AST · строки 161–161

```
161 Вызывает Impl->RequestCancel(RequestId)
```

<a id="sym-1499812"></a>

## BuildPatchServices::FDownloadService::RequestAbandon

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 162 · function

```
void BuildPatchServices::FDownloadService::RequestAbandon(int32 RequestId)
```

Передаёт управление Impl->RequestAbandon с аргументами RequestId. Сам вызов записан как отдельная инструкция.

AST · строки 162–162

```
162 Вызывает Impl->RequestAbandon(RequestId)
```

<a id="sym-1499813"></a>

## BuildPatchServices::FDownloadServiceImpl::FDownloadServiceImpl

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 169 · function

```
BuildPatchServices::FDownloadServiceImpl::FDownloadServiceImpl(TSharedPtr<IHttpManager> InHttpManager,TSharedPtr<IFileSystem> InFileSystem,TSharedPtr<IDownloadServiceStat> InDownloadServiceStat,TSharedPtr<IInstallerAnalytics> InInstallerAnalytics)
```

AST · строки 169–174

```
170 Инициализирует — : HttpManager(InHttpManager) , FileSystem(InFileSystem) , DownloadServiceStat(InDownloadServiceStat) , InstallerAnalytics(InInstallerAnalytics)
174 Пустое тело функции.
```

<a id="sym-1499814"></a>

## BuildPatchServices::FDownloadServiceImpl::CancelAllRequests

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 176 · function

```
void BuildPatchServices::FDownloadServiceImpl::CancelAllRequests()
```

AST · строки 176–192

```
180 Объявляет — FScopeLock ScopeLock(&ActiveRequestsCS);
181 Перебор — for (const TPair<int32, TSharedRef<IHttpRequest>>& ActiveHttpRequest : ActiveHttpRequests)
183   Вызывает ActiveHttpRequest.Value->CancelRequest()
185 Перебор — for (const TPair<int32, TUniquePtr<FFileRequest>>& ActiveFileRequest : ActiveFileRequests)
187   Вызывает ActiveFileRequest.Value->ShouldCancel.Cancel()
```

<a id="sym-1499815"></a>

## BuildPatchServices::FDownloadServiceImpl::RequestFileWithHeaders

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 194 · function

```
bool BuildPatchServices::FDownloadServiceImpl::RequestFileWithHeaders(const FString & FileUri,const TMap<FString,FString> & RequestHeaders,const FDownloadCompleteDelegate & OnCompleteDelegate,const FDownloadProgressDelegate & OnProgressDelegate,int32 * OutRequestId)
```

AST · строки 194–254

```
196 Объявляет — const int32 RequestId = ++RequestIdCounter;
197 Если (OutRequestId)
199   Записывает в *OutRequestId значение RequestId
205 Объявляет — FScopeLock ScopeLock(&RequestDelegatesCS);
206 Вызывает RequestDelegates.Emplace(RequestId, FDownloadDelegates(OnCompleteDelegate, OnProgressDelegate))
209 Объявляет — const bool bIsHttpRequest = FileUri.StartsWith(TEXT("http"), ESearchCase::IgnoreCase);
210 Если (bIsHttpRequest)
213   Объявляет — FHttpRequestPtr HttpRequest;
215   Объявляет — FScopeLock ScopeLock(&ActiveRequestsCS);
216   Записывает в HttpRequest значение ActiveHttpRequests.Emplace(RequestId, HttpManager->CreateRequest())
219   Вызывает HttpRequest->SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread)
220   Вызывает HttpRequest->SetURL(FileUri)
221   Вызывает HttpRequest->SetVerb(TEXT("GET"))
223   Перебор — for (const TPair<FString, FString>& Header : RequestHeaders)
225     Вызывает HttpRequest->SetHeader(Header.Key, Header.Value)
229   Вызывает HttpRequest->OnRequestProgress64().BindSP(this, &FDownloadServiceImpl::OnRequestProgress, RequestId)
230   Вызывает HttpRequest->OnProcessRequestComplete().BindSP(this, &FDownloadServiceImpl::OnProcessRequestComplete, MakeDownloadRecord(RequestId, FileUri))
231   Вызывает HttpRequest->ProcessRequest()
233 Иначе
236   Объявляет — TUniquePtr<FFileRequest> FileRequest = MakeUnique<FFileRequest>();
237   Объявляет — FFileRequest* FileRequestPtr = FileRequest.Get();
239   Объявляет — FScopeLock ScopeLock(&ActiveRequestsCS);
240   Вызывает ActiveFileRequests.Add(RequestId, MoveTemp(FileRequest))
243   Объявляет — UE::Tasks::FTask FileLoadTask = MakeFileLoadTask(RequestId, FileUri, FileRequestPtr);
245   Объявляет — FScopeLock ScopeLock(&ActiveRequestsCS);
246   Если (ActiveFileRequests.Contains(RequestId))
248     Записывает в FileRequestPtr->Task значение MoveTemp(FileLoadTask)
252 Вызывает DownloadServiceStat->OnDownloadStarted(RequestId, FileUri)
253 Возвращает true
```

<a id="sym-1499816"></a>

## BuildPatchServices::FDownloadServiceImpl::RequestCancel

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 256 · function

```
void BuildPatchServices::FDownloadServiceImpl::RequestCancel(int32 RequestId)
```

AST · строки 256–270

```
258 Объявляет — FScopeLock ScopeLock(&ActiveRequestsCS);
260 Если (FHttpRequestRef* MaybeRequest = ActiveHttpRequests.Find(RequestId))
262   Вызывает (*MaybeRequest)->CancelRequest()
264 Если (TUniquePtr<FFileRequest>* MaybeRequest = ActiveFileRequests.Find(RequestId))
266   Вызывает (*MaybeRequest)->ShouldCancel.Cancel()
```

<a id="sym-1499817"></a>

## BuildPatchServices::FDownloadServiceImpl::RequestAbandon

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 272 · function

```
void BuildPatchServices::FDownloadServiceImpl::RequestAbandon(int32 RequestId)
```

AST · строки 272–280

```
275 Объявляет — FScopeLock ScopeLock(&RequestDelegatesCS);
276 Вызывает RequestDelegates.Remove(RequestId)
279 Вызывает RequestCancel(RequestId)
```

<a id="sym-1499818"></a>

## BuildPatchServices::FDownloadServiceImpl::MakeFileLoadTask

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 282 · function

```
UE::Tasks::FTask BuildPatchServices::FDownloadServiceImpl::MakeFileLoadTask(const int32 RequestId,const FString & FileUri,FFileRequest * FileRequest)
```

AST · строки 282–364

```
284 Возвращает UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, WeakThis = AsWeak(), RequestId, FileUri, FileRequest] { TSharedPtr<FDownloadServiceImpl> PinThis = WeakThis.Pin(); if (!PinThis) { return; } TArray<uint8> FileDataArray; bool bSuccess = !FileRequest->ShouldCancel.IsCanceled(); IDownloadServiceStat::FDownloadRecord DownloadRecord = MakeDownloadRecord(RequestId, FileUri); if (bSuccess) { TUniquePtr<FArchive> Reader = FileSystem->CreateFileReader(*FileUri); bSuccess = Reader.IsValid(); if (bSuccess) { const int64 FileSize = Reader->TotalSize(); FileDataArray.Reset(); FileDataArray.AddUninitialized(FileSize); int64 BytesRead = 0; while (BytesRead < FileSize) { bool bIsCanceled = FileRequest->ShouldCancel.IsCanceled(); if (bIsCanceled) { bSuccess = false; break; } const int64 ReadLen = FMath::Min<int64>(FileReaderBufferSize, FileSize - BytesRead); Reader->Serialize(FileDataArray.GetData() + BytesRead, ReadLen); BytesRead += ReadLen; { FScopeLock ScopeLock(&RequestDelegatesCS); if (FDownloadDelegates* MaybeDelegates = RequestDelegates.Find(RequestId)) { MaybeDelegates->OnProgressDelegate.ExecuteIfBound(RequestId, BytesRead); } } DownloadServiceStat->OnDownloadProgress(RequestId, BytesRead); } DownloadRecord.SpeedRecord.Size = BytesRead; bSuccess = bSuccess && Reader->Close() && BytesRead == FileSize; } DownloadRecord.SpeedRecord.CyclesEnd = FStatsCollector::GetCycles(); DownloadRecord.bSuccess = bSuccess; DownloadRecord.ResponseCode = bSuccess ? EHttpResponseCodes::Ok : EHttpResponseCodes::NotFound; } if (!bSuccess) { FileDataArray.Empty(); } FDownloadDelegates Delegates; bool bFoundDelegates = false; { FScopeLock ScopeLock(&RequestDelegatesCS); bFoundDelegates = RequestDelegates.RemoveAndCopyValue(RequestId, Delegates); } if (bFoundDelegates) { TSharedRef<FFileDownload> CompletedDownload = MakeShared<FFileDownload>(MoveTemp(FileDataArray), bSuccess); Delegates.OnCompleteDelegate.ExecuteIfBound(RequestId, CompletedDownload); } { FScopeLock ScopeLock(&ActiveRequestsCS); ActiveFileRequests.Remove(RequestId); // FileRequest is dangling at this point } DownloadServiceStat->OnDownloadComplete(DownloadRecord); }, UE::Tasks::ETaskPriority::BackgroundHigh)
```

<a id="sym-1499819"></a>

## BuildPatchServices::FDownloadServiceImpl::MakeFileLoadTask::__anon2e3f37a00102

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 286 · function

```
BuildPatchServices::FDownloadServiceImpl::MakeFileLoadTask::__anon2e3f37a00102
```

Лямбда AST · строки 286–363

```
285 Захват лямбды — [this, WeakThis = AsWeak(), RequestId, FileUri, FileRequest]
287 Объявляет — TSharedPtr<FDownloadServiceImpl> PinThis = WeakThis.Pin();
288 Если (!PinThis)
290   Завершает вызов без значения
293 Объявляет — TArray<uint8> FileDataArray;
294 Объявляет — bool bSuccess = !FileRequest->ShouldCancel.IsCanceled();
295 Объявляет — IDownloadServiceStat::FDownloadRecord DownloadRecord = MakeDownloadRecord(RequestId, FileUri);
296 Если (bSuccess)
298   Объявляет — TUniquePtr<FArchive> Reader = FileSystem->CreateFileReader(*FileUri);
299   Записывает в bSuccess значение Reader.IsValid()
300   Если (bSuccess)
302     Объявляет — const int64 FileSize = Reader->TotalSize();
303     Вызывает FileDataArray.Reset()
304     Вызывает FileDataArray.AddUninitialized(FileSize)
305     Объявляет — int64 BytesRead = 0;
306     Цикл с условием — while (BytesRead < FileSize)
308       Объявляет — bool bIsCanceled = FileRequest->ShouldCancel.IsCanceled();
309       Если (bIsCanceled)
311         Записывает в bSuccess значение false
312         Выходит из ближайшего цикла или switch — break;
315       Объявляет — const int64 ReadLen = FMath::Min<int64>(FileReaderBufferSize, FileSize - BytesRead);
316       Вызывает Reader->Serialize(FileDataArray.GetData() + BytesRead, ReadLen)
317       Обновляет BytesRead операцией += с ReadLen
320       Объявляет — FScopeLock ScopeLock(&RequestDelegatesCS);
321       Если (FDownloadDelegates* MaybeDelegates = RequestDelegates.Find(RequestId))
323         Вызывает MaybeDelegates->OnProgressDelegate.ExecuteIfBound(RequestId, BytesRead)
327       Вызывает DownloadServiceStat->OnDownloadProgress(RequestId, BytesRead)
329     Записывает в DownloadRecord.SpeedRecord.Size значение BytesRead
330     Записывает в bSuccess значение bSuccess && Reader->Close() && BytesRead == FileSize
332   Записывает в DownloadRecord.SpeedRecord.CyclesEnd значение FStatsCollector::GetCycles()
333   Записывает в DownloadRecord.bSuccess значение bSuccess
334   Записывает в DownloadRecord.ResponseCode значение bSuccess ? EHttpResponseCodes::Ok : EHttpResponseCodes::NotFound
337 Если (!bSuccess)
339   Вызывает FileDataArray.Empty()
342 Объявляет — FDownloadDelegates Delegates;
343 Объявляет — bool bFoundDelegates = false;
345 Объявляет — FScopeLock ScopeLock(&RequestDelegatesCS);
346 Записывает в bFoundDelegates значение RequestDelegates.RemoveAndCopyValue(RequestId, Delegates)
349 Если (bFoundDelegates)
351   Объявляет — TSharedRef<FFileDownload> CompletedDownload = MakeShared<FFileDownload>(MoveTemp(FileDataArray), bSuccess);
352   Вызывает Delegates.OnCompleteDelegate.ExecuteIfBound(RequestId, CompletedDownload)
356 Объявляет — FScopeLock ScopeLock(&ActiveRequestsCS);
357 Вызывает ActiveFileRequests.Remove(RequestId)
362 Вызывает DownloadServiceStat->OnDownloadComplete(DownloadRecord)
```

<a id="sym-1499820"></a>

## BuildPatchServices::FDownloadServiceImpl::MakeDownloadRecord

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 366 · function

```
IDownloadServiceStat::FDownloadRecord BuildPatchServices::FDownloadServiceImpl::MakeDownloadRecord(int32 RequestId,FString Uri)
```

AST · строки 366–377

```
368 Объявляет — IDownloadServiceStat::FDownloadRecord DownloadRecord;
369 Записывает в DownloadRecord.RequestId значение RequestId
370 Записывает в DownloadRecord.Uri значение MoveTemp(Uri)
371 Записывает в DownloadRecord.bSuccess значение false
372 Записывает в DownloadRecord.ResponseCode значение INDEX_NONE
373 Записывает в DownloadRecord.SpeedRecord.CyclesStart значение FStatsCollector::GetCycles()
374 Записывает в DownloadRecord.SpeedRecord.CyclesEnd значение DownloadRecord.SpeedRecord.CyclesStart
375 Записывает в DownloadRecord.SpeedRecord.Size значение 0
376 Возвращает DownloadRecord
```

<a id="sym-1499821"></a>

## BuildPatchServices::FDownloadServiceImpl::OnRequestProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 379 · function

```
void BuildPatchServices::FDownloadServiceImpl::OnRequestProgress(FHttpRequestPtr Request,uint64 BytesSent,uint64 BytesReceived,const int32 RequestId)
```

AST · строки 379–394

```
381 Ветка препроцессора — #if USING_ADDRESS_SANITISER
383   Вызывает UE_LOGF(LogDownloadService, Verbose, "[FDownloadServiceImpl::RequestFile] %ls %ls received %d bytes", *Request->GetVerb(), *Request->GetURL(), BytesReceived)
386 Объявляет — FScopeLock ScopeLock(&RequestDelegatesCS);
387 Если (FDownloadDelegates* MaybeDelegates = RequestDelegates.Find(RequestId))
389   Вызывает MaybeDelegates->OnProgressDelegate.ExecuteIfBound(RequestId, BytesReceived)
393 Вызывает DownloadServiceStat->OnDownloadProgress(RequestId, BytesReceived)
```

<a id="sym-1499822"></a>

## BuildPatchServices::FDownloadServiceImpl::OnProcessRequestComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 396 · function

```
void BuildPatchServices::FDownloadServiceImpl::OnProcessRequestComplete(FHttpRequestPtr Request,FHttpResponsePtr Response,bool bSucceeded,IDownloadServiceStat::FDownloadRecord DownloadRecord)
```

AST · строки 396–425

```
398 Вызывает InstallerAnalytics->TrackRequest(Request)
400 Записывает в DownloadRecord.bSuccess значение bSucceeded
401 Записывает в DownloadRecord.ResponseCode значение Response.IsValid() ? Response->GetResponseCode() : (int32)Request->GetFailureReason()
402 Записывает в DownloadRecord.SpeedRecord.CyclesEnd значение FStatsCollector::GetCycles()
403 Записывает в DownloadRecord.SpeedRecord.Size значение Response.IsValid() ? Response->GetContent().Num() : 0
404 Записывает в DownloadRecord.FailureReason значение Request->GetFailureReason()
406 Объявляет — FDownloadDelegates Delegates;
407 Объявляет — bool bFoundDelegates = false;
409 Объявляет — FScopeLock ScopeLock(&RequestDelegatesCS);
410 Записывает в bFoundDelegates значение RequestDelegates.RemoveAndCopyValue(DownloadRecord.RequestId, Delegates)
413 Если (bFoundDelegates)
415   Объявляет — TSharedRef<FHttpDownload> CompletedDownload = MakeShared<FHttpDownload>(Request, bSucceeded);
416   Вызывает Delegates.OnCompleteDelegate.ExecuteIfBound(DownloadRecord.RequestId, CompletedDownload)
420 Объявляет — FScopeLock ScopeLock(&ActiveRequestsCS);
421 Вызывает ActiveHttpRequests.Remove(DownloadRecord.RequestId)
424 Вызывает DownloadServiceStat->OnDownloadComplete(DownloadRecord)
```

<a id="sym-1499823"></a>

## BuildPatchServices::FDownloadServiceFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.cpp, строка 427 · function

```
IDownloadService * BuildPatchServices::FDownloadServiceFactory::Create(TSharedPtr<IHttpManager> HttpManager,TSharedPtr<IFileSystem> FileSystem,TSharedPtr<IDownloadServiceStat> DownloadServiceStat,TSharedPtr<IInstallerAnalytics> InstallerAnalytics)
```

AST · строки 427–434

```
429 Вызывает check(HttpManager != nullptr)
430 Вызывает check(FileSystem != nullptr)
431 Вызывает check(DownloadServiceStat != nullptr)
432 Вызывает check(InstallerAnalytics != nullptr)
433 Возвращает new FDownloadService(HttpManager, FileSystem, DownloadServiceStat, InstallerAnalytics)
```

<a id="sym-1499824"></a>

## BuildPatchServices::IDownload::~IDownload

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.h, строка 22 · prototype

```
BuildPatchServices::IDownload::~IDownload()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499825"></a>

## BuildPatchServices::IDownload::RequestSuccessful

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.h, строка 28 · prototype

```
bool BuildPatchServices::IDownload::RequestSuccessful() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499826"></a>

## BuildPatchServices::IDownload::ResponseSuccessful

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.h, строка 34 · prototype

```
bool BuildPatchServices::IDownload::ResponseSuccessful() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499827"></a>

## BuildPatchServices::IDownload::GetResponseCode

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.h, строка 40 · prototype

```
int32 BuildPatchServices::IDownload::GetResponseCode() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499828"></a>

## BuildPatchServices::IDownload::GetData

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.h, строка 46 · prototype

```
const TArray<uint8> & BuildPatchServices::IDownload::GetData() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499829"></a>

## BuildPatchServices::DECLARE_DELEGATE_TwoParams

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.h, строка 55 · prototype

```
BuildPatchServices::DECLARE_DELEGATE_TwoParams(FDownloadProgressDelegate,int32,uint64)
```

Явное объявление · строки 55–55

```
Объявляет одноадресный делегат. Аргументы объявления — (FDownloadProgressDelegate,int32,uint64). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1499830"></a>

## BuildPatchServices::DECLARE_DELEGATE_TwoParams

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.h, строка 62 · prototype

```
BuildPatchServices::DECLARE_DELEGATE_TwoParams(FDownloadCompleteDelegate,int32,const FDownloadRef &)
```

Явное объявление · строки 62–62

```
Объявляет одноадресный делегат. Аргументы объявления — (FDownloadCompleteDelegate,int32,const FDownloadRef &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1499831"></a>

## BuildPatchServices::IDownloadService::~IDownloadService

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.h, строка 70 · prototype

```
BuildPatchServices::IDownloadService::~IDownloadService()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499832"></a>

## BuildPatchServices::IDownloadService::RequestFile

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.h, строка 80 · prototype

```
bool BuildPatchServices::IDownloadService::RequestFile(const FString & FileUri,const FDownloadCompleteDelegate & OnCompleteDelegate,const FDownloadProgressDelegate & OnProgressDelegate,int32 * OutRequestId=nullptr)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499833"></a>

## BuildPatchServices::IDownloadService::RequestFileWithHeaders

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.h, строка 83 · prototype

```
bool BuildPatchServices::IDownloadService::RequestFileWithHeaders(const FString & FileUri,const TMap<FString,FString> & RequestHeaders,const FDownloadCompleteDelegate & OnCompleteDelegate,const FDownloadProgressDelegate & OnProgressDelegate,int32 * OutRequestId=nullptr)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499834"></a>

## BuildPatchServices::IDownloadService::RequestCancel

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.h, строка 89 · prototype

```
void BuildPatchServices::IDownloadService::RequestCancel(int32 RequestId)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499835"></a>

## BuildPatchServices::IDownloadService::RequestAbandon

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.h, строка 95 · prototype

```
void BuildPatchServices::IDownloadService::RequestAbandon(int32 RequestId)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499836"></a>

## BuildPatchServices::FDownloadServiceFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.h, строка 112 · prototype

```
IDownloadService * BuildPatchServices::FDownloadServiceFactory::Create(TSharedPtr<IHttpManager> HttpManager,TSharedPtr<IFileSystem> FileSystem,TSharedPtr<IDownloadServiceStat> DownloadServiceStat,TSharedPtr<IInstallerAnalytics> InstallerAnalytics)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499823)

Комментарий исходника

```
Instantiates an instance of an IDownloadService, using the HTTP module, and platform file API.
@param HttpManager           The HTTP manager interface for making HTTP(s) requests.
@param FileSystem            The file system interface for network and disk file loading.
@param DownloadServiceStat   The class to receive statistics and event information.
@param InstallerAnalytics    The analytics implementation for tracking HTTP requests.
@return the new IDownloadService instance created.
```

<a id="sym-1499837"></a>

## BuildPatchServices::IDownloadServiceStat::~IDownloadServiceStat

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.h, строка 122 · prototype

```
BuildPatchServices::IDownloadServiceStat::~IDownloadServiceStat()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499838"></a>

## BuildPatchServices::IDownloadServiceStat::OnDownloadStarted

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.h, строка 148 · prototype

```
void BuildPatchServices::IDownloadServiceStat::OnDownloadStarted(int32 RequestId,const FString & Uri)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499839"></a>

## BuildPatchServices::IDownloadServiceStat::OnDownloadProgress

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.h, строка 155 · prototype

```
void BuildPatchServices::IDownloadServiceStat::OnDownloadProgress(int32 RequestId,uint64 BytesReceived)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499840"></a>

## BuildPatchServices::IDownloadServiceStat::OnDownloadComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/DownloadService.h, строка 161 · prototype

```
void BuildPatchServices::IDownloadServiceStat::OnDownloadComplete(const FDownloadRecord & DownloadRecord)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499841"></a>

## BuildPatchServices::FFileAttribution::FFileAttribution

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 16 · prototype

```
BuildPatchServices::FFileAttribution::FFileAttribution(IFileSystem * FileSystem,IBuildManifestSet * ManifestSet,TSet<FString> TouchedFiles,const FString & InstallDirectory,const FString & StagedFileDirectory,bool bUseStageDirectory,FBuildPatchProgress * BuildProgress,const TMap<FString,FString> & PerFileSubdirectories)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499850)

<a id="sym-1499842"></a>

## BuildPatchServices::FFileAttribution::~FFileAttribution

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 19 · function

```
BuildPatchServices::FFileAttribution::~FFileAttribution()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1499843"></a>

## BuildPatchServices::FFileAttribution::SetPaused

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 22 · prototype

```
void BuildPatchServices::FFileAttribution::SetPaused(bool bInIsPaused)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499851)

Комментарий исходника

```
IControllable interface begin.
```

<a id="sym-1499844"></a>

## BuildPatchServices::FFileAttribution::Abort

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 23 · prototype

```
void BuildPatchServices::FFileAttribution::Abort()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499852)

<a id="sym-1499845"></a>

## BuildPatchServices::FFileAttribution::Reset

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 24 · prototype

```
void BuildPatchServices::FFileAttribution::Reset()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499853)

<a id="sym-1499846"></a>

## BuildPatchServices::FFileAttribution::ApplyAttributes

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 28 · prototype

```
bool BuildPatchServices::FFileAttribution::ApplyAttributes()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499854)

Комментарий исходника

```
IFileAttribution interface begin.
```

<a id="sym-1499847"></a>

## BuildPatchServices::FFileAttribution::SelectFullFilePath

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 32 · prototype

```
FString BuildPatchServices::FFileAttribution::SelectFullFilePath(const FString & BuildFile) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499856)

<a id="sym-1499848"></a>

## BuildPatchServices::FFileAttribution::HasSameAttributes

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 33 · prototype

```
bool BuildPatchServices::FFileAttribution::HasSameAttributes(const FFileManifest * NewFileManifest,const FFileManifest * OldFileManifest) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499857)

<a id="sym-1499849"></a>

## BuildPatchServices::FFileAttribution::SetupFileAttributes

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 34 · prototype

```
void BuildPatchServices::FFileAttribution::SetupFileAttributes(const FString & FilePath,const FFileManifest & FileManifest,bool bForce) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499858)

<a id="sym-1499850"></a>

## BuildPatchServices::FFileAttribution::FFileAttribution

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 49 · function

```
BuildPatchServices::FFileAttribution::FFileAttribution(IFileSystem * InFileSystem,IBuildManifestSet * InManifestSet,TSet<FString> InTouchedFiles,const FString & InInstallDirectory,const FString & InStagedFileDirectory,bool bInUseStageDirectory,FBuildPatchProgress * InBuildProgress,const TMap<FString,FString> & InPerFileSubdirectories)
```

AST · строки 49–63

```
51 Инициализирует — : FileSystem(InFileSystem) , ManifestSet(InManifestSet) , TouchedFiles(MoveTemp(InTouchedFiles)) , InstallDirectory(InInstallDirectory) , StagedFileDirectory(InStagedFileDirectory) , bUseStageDirectory(bInUseStageDirectory) , BuildProgress(InBuildProgress) , bIsPaused(false) , bShouldAbort(false) , PerFileSubdirectories(InPerFileSubdirectories)
62 Вызывает BuildProgress->SetStateProgress(EBuildPatchState::SettingAttributes, 0.0f)
```

<a id="sym-1499851"></a>

## BuildPatchServices::FFileAttribution::SetPaused

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 65 · function

```
void BuildPatchServices::FFileAttribution::SetPaused(bool bInIsPaused)
```

Выполняет присваивание bIsPaused из bInIsPaused. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в bIsPaused значение bInIsPaused
```

<a id="sym-1499852"></a>

## BuildPatchServices::FFileAttribution::Abort

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 70 · function

```
void BuildPatchServices::FFileAttribution::Abort()
```

Выполняет присваивание bShouldAbort из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в bShouldAbort значение true
```

<a id="sym-1499853"></a>

## BuildPatchServices::FFileAttribution::Reset

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 75 · function

```
void BuildPatchServices::FFileAttribution::Reset()
```

Выполняет присваивание bShouldAbort из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в bShouldAbort значение false
```

<a id="sym-1499854"></a>

## BuildPatchServices::FFileAttribution::ApplyAttributes

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 80 · function

```
bool BuildPatchServices::FFileAttribution::ApplyAttributes()
```

AST · строки 80–122

```
83 Объявляет — TSet<FString> BuildFileList;
84 Вызывает ManifestSet->GetExpectedFiles(BuildFileList)
85 Вызывает BuildProgress->SetStateProgress(EBuildPatchState::SettingAttributes, 0.0f)
87 Объявляет — FTaskCoresScheduler<void> ApplyAttributesTasks = BuildPatchServices::CreateTaskSchedulerLimitedByCoresNumber(EAsyncExecution::TaskGraph);
89 Объявляет — std::atomic<int32> BuildFileIdx{ 0 };
90 Объявляет — float FilesNum = BuildFileList.Num();
91 Перебор — for (const FString& BuildFile : BuildFileList)
93   Если (bShouldAbort)
95     Выходит из ближайшего цикла или switch — break;
97   Объявляет — auto TaskFunc = [&]() { const FFileManifest* NewFileManifest = ManifestSet->GetNewFileManifest(BuildFile); const FFileManifest* OldFileManifest = ManifestSet->GetCurrentFileManifest(BuildFile); const bool bForce = ManifestSet->IsFileRepairAction(BuildFile); bool bHasChanged = bForce || (TouchedFiles.Contains(BuildFile) && !HasSameAttributes(NewFileManifest, OldFileManifest)); if (NewFileManifest != nullptr && bHasChanged) { SetupFileAttributes(SelectFullFilePath(BuildFile), *NewFileManifest, bForce); } BuildProgress->SetStateProgress(EBuildPatchState::SettingAttributes, float(BuildFileIdx.fetch_add(1)) / FilesNum); };
109   Вызывает ApplyAttributesTasks.ScheduleTask(MoveTemp(TaskFunc))
111   Цикл с условием — while (bIsPaused && !bShouldAbort)
113     Вызывает FPlatformProcess::Sleep(0.5f)
117 Вызывает ApplyAttributesTasks.WaitAll()
118 Вызывает BuildProgress->SetStateProgress(EBuildPatchState::SettingAttributes, 1.0f)
121 Возвращает true
```

<a id="sym-1499855"></a>

## BuildPatchServices::FFileAttribution::ApplyAttributes::__anon963cfa8c0102

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 98 · function

```
BuildPatchServices::FFileAttribution::ApplyAttributes::__anon963cfa8c0102()
```

Лямбда AST · строки 98–108

```
97 Захват лямбды — [&]
99 Объявляет — const FFileManifest* NewFileManifest = ManifestSet->GetNewFileManifest(BuildFile);
100 Объявляет — const FFileManifest* OldFileManifest = ManifestSet->GetCurrentFileManifest(BuildFile);
101 Объявляет — const bool bForce = ManifestSet->IsFileRepairAction(BuildFile);
102 Объявляет — bool bHasChanged = bForce || (TouchedFiles.Contains(BuildFile) && !HasSameAttributes(NewFileManifest, OldFileManifest));
103 Если (NewFileManifest != nullptr && bHasChanged)
105   Вызывает SetupFileAttributes(SelectFullFilePath(BuildFile), *NewFileManifest, bForce)
107 Вызывает BuildProgress->SetStateProgress(EBuildPatchState::SettingAttributes, float(BuildFileIdx.fetch_add(1)) / FilesNum)
```

<a id="sym-1499856"></a>

## BuildPatchServices::FFileAttribution::SelectFullFilePath

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 124 · function

```
FString BuildPatchServices::FFileAttribution::SelectFullFilePath(const FString & BuildFile) const
```

AST · строки 124–138

```
126 Объявляет — FString InstallFilename;
127 Если (bUseStageDirectory)
129   Записывает в InstallFilename значение StagedFileDirectory / BuildFile
130   Объявляет — int64 FileSize;
131   Если (FileSystem->GetFileSize(*InstallFilename, FileSize))
133     Возвращает InstallFilename
137 Возвращает FBuildPatchUtils::ResolveInstallationFileName(InstallDirectory, PerFileSubdirectories, BuildFile)
```

<a id="sym-1499857"></a>

## BuildPatchServices::FFileAttribution::HasSameAttributes

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 140 · function

```
bool BuildPatchServices::FFileAttribution::HasSameAttributes(const FFileManifest * NewFileManifest,const FFileManifest * OldFileManifest) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 140–150

```
144 Возвращает false
```

<a id="sym-1499858"></a>

## BuildPatchServices::FFileAttribution::SetupFileAttributes

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 152 · function

```
void BuildPatchServices::FFileAttribution::SetupFileAttributes(const FString & FilePath,const FFileManifest & FileManifest,bool bForce) const
```

AST · строки 152–208

```
154 Объявляет — using namespace BuildPatchServices;
155 Объявляет — EAttributeFlags FileAttributes = EAttributeFlags::None;
158 Объявляет — bool bKnownAttributes = FileSystem->GetAttributes(*FilePath, FileAttributes);
159 Объявляет — const bool bFileExists = EnumHasAllFlags(FileAttributes, EAttributeFlags::Exists);
160 Объявляет — bool bIsReadOnly = EnumHasAllFlags(FileAttributes, EAttributeFlags::ReadOnly);
161 Объявляет — const bool bIsCompressed = EnumHasAllFlags(FileAttributes, EAttributeFlags::Compressed);
162 Объявляет — const bool bIsUnixExecutable = EnumHasAllFlags(FileAttributes, EAttributeFlags::Executable);
163 Объявляет — const bool bFileManifestIsReadOnly = EnumHasAllFlags(FileManifest.FileMetaFlags, EFileMetaFlags::ReadOnly);
164 Объявляет — const bool bFileManifestIsCompressed = EnumHasAllFlags(FileManifest.FileMetaFlags, EFileMetaFlags::Compressed);
165 Объявляет — const bool bFileManifestIsUnixExecutable = EnumHasAllFlags(FileManifest.FileMetaFlags, EFileMetaFlags::UnixExecutable);
168 Если (bKnownAttributes && !bFileExists)
170   Завершает вызов без значения
174 Если (bForce)
176   Записывает в bKnownAttributes значение false
180 Если (!bKnownAttributes || bIsCompressed != bFileManifestIsCompressed)
183   Если (!bKnownAttributes || bIsReadOnly)
185     Записывает в bIsReadOnly значение false
186     Вызывает FileSystem->SetReadOnly(*FilePath, false)
188   Вызывает FileSystem->SetCompressed(*FilePath, bFileManifestIsCompressed)
192 Если (!bKnownAttributes || bIsUnixExecutable != bFileManifestIsUnixExecutable)
195   Если (!bKnownAttributes || bIsReadOnly)
197     Записывает в bIsReadOnly значение false
198     Вызывает FileSystem->SetReadOnly(*FilePath, false)
200   Вызывает FileSystem->SetExecutable(*FilePath, bFileManifestIsUnixExecutable)
204 Если (!bKnownAttributes || bIsReadOnly != bFileManifestIsReadOnly)
206   Вызывает FileSystem->SetReadOnly(*FilePath, bFileManifestIsReadOnly)
```

<a id="sym-1499859"></a>

## BuildPatchServices::FFileAttributionFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.cpp, строка 210 · function

```
IFileAttribution * BuildPatchServices::FFileAttributionFactory::Create(IFileSystem * FileSystem,IBuildManifestSet * ManifestSet,TSet<FString> TouchedFiles,const FString & InstallDirectory,const FString & StagedFileDirectory,FBuildPatchProgress * BuildProgress,const TMap<FString,FString> & PerFileSubdirectories)
```

AST · строки 210–215

```
213 Вызывает check(BuildProgress != nullptr)
214 Возвращает new FFileAttribution(FileSystem, ManifestSet, MoveTemp(TouchedFiles), InstallDirectory, StagedFileDirectory, !StagedFileDirectory.IsEmpty(), BuildProgress, PerFileSubdirectories)
```

<a id="sym-1499860"></a>

## BuildPatchServices::IFileAttribution::ApplyAttributes

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.h, строка 23 · prototype

```
bool BuildPatchServices::IFileAttribution::ApplyAttributes()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499861"></a>

## BuildPatchServices::FFileAttributionFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/FileAttribution.h, строка 42 · prototype

```
IFileAttribution * BuildPatchServices::FFileAttributionFactory::Create(IFileSystem * FileSystem,IBuildManifestSet * ManifestSet,TSet<FString> TouchedFiles,const FString & InstallDirectory,const FString & StagedFileDirectory,FBuildPatchProgress * BuildProgress,const TMap<FString,FString> & PerFileSubdirectories)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499859)

Комментарий исходника

```
Creates a file attribute class that can be used to setup file attributes that are contained in the build manifest, optionally
taking account of a staging directory where alternative files are.
@param FileSystem            The file system interface.
@param NewManifest           The manifest describing the build data.
@param OldManifest           The manifest describing the build data.
@param TouchedFiles          The set of files that were touched by the installation, these will filter the list of actions performed when not forcing.
@param InstallDirectory      The directory to analyze.
@param StagedFileDirectory   A stage directory for updated files, ignored if empty string. If a file exists here, it will be
                             checked instead of the one in InstallDirectory.
@param BuildProgress         The build progress class to update with progress information.
@return     Ref of an object that can be used to perform the operation.
```

<a id="sym-1499862"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInstallChunkSource,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1499863"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogInstallChunkSource)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1499864"></a>

## BuildPatchServices::GetShaHashForDataSet

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 22 · function

```
FSHAHash BuildPatchServices::GetShaHashForDataSet(const void * ChunkData,const uint32 ChunkSize)
```

AST · строки 22–27

```
24 Объявляет — FSHAHash ShaHashCheck;
25 Вызывает FSHA1::HashBuffer(ChunkData, ChunkSize, ShaHashCheck.Hash)
26 Возвращает ShaHashCheck
```

<a id="sym-1499865"></a>

## BuildPatchServices::FInstallChunkSource::FInstallChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 32 · prototype

```
BuildPatchServices::FInstallChunkSource::FInstallChunkSource(IFileSystem * FileSystem,IInstallChunkSourceStat * InInstallChunkSourceStat,const TMultiMap<FString,FBuildPatchAppManifestRef> & InInstallationSources,const TSet<FGuid> & ChunksThatWillBeNeeded,bool bInAllowLoadingAnyChunk,const TMap<FString,FString> & PerFileSubdirectories)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499876)

<a id="sym-1499866"></a>

## BuildPatchServices::FInstallChunkSource::~FInstallChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 34 · prototype

```
BuildPatchServices::FInstallChunkSource::~FInstallChunkSource()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499877)

<a id="sym-1499867"></a>

## BuildPatchServices::FInstallChunkSource::CreateRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 36 · prototype

```
FRequestProcessFn BuildPatchServices::FInstallChunkSource::CreateRequest(const FGuid & DataId,FMutableMemoryView DestinationBuffer,void * UserPtr,FChunkRequestCompleteDelegate CompleteFn)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499879)

<a id="sym-1499868"></a>

## BuildPatchServices::FInstallChunkSource::GetAvailableChunks

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 37 · function

```
const TSet<FGuid> & BuildPatchServices::FInstallChunkSource::GetAvailableChunks() const
```

Границы Ctags · строки 37–40

```
39 Возвращает AvailableInBuilds
```

<a id="sym-1499869"></a>

## BuildPatchServices::FInstallChunkSource::OnBeforeDeleteFile

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 41 · function

```
void BuildPatchServices::FInstallChunkSource::OnBeforeDeleteFile(const FString & FilePath)
```

AST · строки 41–66

```
46 Объявляет — UE::TUniqueLock _(OpenedFileHandlesLock);
48 Объявляет — TUniquePtr<FOpenedFile>* File = OpenedFileHandles.Find(FilePath);
49 Если (File)
51   Если ((*File)->FileHandleLock.TryLock() == false)
56     Вызывает UE_LOGF(LogInstallChunkSource, Error, "Critical error: trying to delete %ls while read lock is held.", *FilePath)
60     Вызывает (*File)->FileHandleLock.Lock()
63   Вызывает OpenedFileHandles.Remove(FilePath)
```

<a id="sym-1499870"></a>

## BuildPatchServices::FInstallChunkSource::GetChunkUnavailableAt

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 67 · prototype

```
int32 BuildPatchServices::FInstallChunkSource::GetChunkUnavailableAt(const FGuid & DataId) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499883)

<a id="sym-1499871"></a>

## BuildPatchServices::FInstallChunkSource::SetFileRetirementPositions

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 68 · function

```
void BuildPatchServices::FInstallChunkSource::SetFileRetirementPositions(TMap<FString,int32> && InFileRetirementPositions)
```

AST · строки 68–71

```
70 Записывает в FileRetirementPositions значение MoveTemp(InFileRetirementPositions)
```

<a id="sym-1499872"></a>

## BuildPatchServices::FInstallChunkSource::GetChunksForFile

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 73 · prototype

```
void BuildPatchServices::FInstallChunkSource::GetChunksForFile(const FString & InstallationDirectory,const FString & FilenameInManifest,TSet<FGuid> & OutChunks) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499878)

<a id="sym-1499873"></a>

## BuildPatchServices::FInstallChunkSource::EnumerateFilesForChunk

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 75 · function

```
void BuildPatchServices::FInstallChunkSource::EnumerateFilesForChunk(const FGuid & DataId,TUniqueFunction<void (const FString & NormalizedInstallDirectory,const FString & NormalizedFileName)> && Callback) const
```

AST · строки 75–101

```
77 Объявляет — const FString* FoundInstallDirectory;
78 Объявляет — const FBuildPatchAppManifest* FoundInstallManifest;
79 Вызывает FindChunkLocation(DataId, &FoundInstallDirectory, &FoundInstallManifest)
81 Объявляет — const TArray<FChunkSourceDetails>* ChunkSource = ChunkSources.Find(DataId);
83 Если (FoundInstallDirectory == nullptr || FoundInstallManifest == nullptr || ChunkSource == nullptr)
85   Завершает вызов без значения
91 Объявляет — FString NormalizedInstallDirectory = *FoundInstallDirectory;
92 Вызывает FPaths::NormalizeDirectoryName(NormalizedInstallDirectory)
94 Перебор — for (const FChunkSourceDetails& ChunkDetails : *ChunkSource)
99   Вызывает Callback(NormalizedInstallDirectory, ChunkDetails.InstalledFileManifest->Filename)
```

<a id="sym-1499874"></a>

## BuildPatchServices::FInstallChunkSource::FindChunkLocation

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 104 · prototype

```
void BuildPatchServices::FInstallChunkSource::FindChunkLocation(const FGuid & DataId,const FString ** FoundInstallDirectory,const FBuildPatchAppManifest ** FoundInstallManifest) const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499884)

<a id="sym-1499875"></a>

## BuildPatchServices::FInstallChunkSource::FOpenedFile::FOpenedFile

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 117 · function

```
BuildPatchServices::FInstallChunkSource::FOpenedFile::FOpenedFile(TUniquePtr<FArchive> && InFileHandle)
```

AST · строки 117–117

```
117 Инициализирует — : FileHandle(MoveTemp(InFileHandle))
117 Пустое тело функции.
```

<a id="sym-1499876"></a>

## BuildPatchServices::FInstallChunkSource::FInstallChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 153 · function

```
BuildPatchServices::FInstallChunkSource::FInstallChunkSource(IFileSystem * InFileSystem,IInstallChunkSourceStat * InInstallChunkSourceStat,const TMultiMap<FString,FBuildPatchAppManifestRef> & InInstallationSources,const TSet<FGuid> & ChunksThatWillBeNeeded,bool bInAllowLoadingAnyChunk,const TMap<FString,FString> & InPerFileSubdirectories)
```

AST · строки 153–346

```
156 Инициализирует — : FileSystem(InFileSystem) , InstallChunkSourceStat(InInstallChunkSourceStat) , bAllowLoadingAnyChunk(bInAllowLoadingAnyChunk) , PerFileSubdirectories(InPerFileSubdirectories)
161 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InstallChunkSource_ctor)
164 Перебор — for (const TPair<FString, FBuildPatchAppManifestRef>& InstallationSourcePair : InInstallationSources)
166   Объявляет — const FString& InstallationDirectory = InstallationSourcePair.Key;
167   Объявляет — const FBuildPatchAppManifestRef& InstalledManifest = InstallationSourcePair.Value;
175   Объявляет — TSet<FString> InstalledFiles;
176   Вызывает InstalledManifest->GetFileList(InstalledFiles)
178   Операция — struct FChunkAssemblyInfo { TArray<FChunkSourceDetails> SourceDetails; bool bComplete; }
185   Объявляет — TMap<FGuid, FBlockStructure> ChunkStructures;
186   Объявляет — TMap<FGuid, FChunkAssemblyInfo> ChunkAssemblyInfos;
188   Объявляет — int32 MaxChunkStructures = 0;
190   Перебор — for (const FString& InstalledFileName : InstalledFiles)
192     Объявляет — const FFileManifest* InstalledFileManifest = InstalledManifest->GetFileManifest(InstalledFileName);
193     Если (!InstalledFileManifest)
196       Вызывает UE_LOGF(LogInstallChunkSource, Error, "Missing file manifest from file provided from manifest? %ls", *InstalledFileName)
197       Переходит к следующей итерации — continue;
200     Объявляет — bool bExistenceCheckPassed = false;
202     Объявляет — int32 ChunksForFile = 0;
204     Объявляет — uint32 ChunkPartSize = 0;
205     Объявляет — uint64 FileOffset = 0;
206     Цикл — for (int32 ChunkPartIndex = 0; ChunkPartIndex < InstalledFileManifest->ChunkParts.Num(); ChunkPartIndex++, FileOffset += ChunkPartSize)
208       Объявляет — const FChunkPart& ChunkPart = InstalledFileManifest->ChunkParts[ChunkPartIndex];
209       Записывает в ChunkPartSize значение ChunkPart.Size
211       Если (!ChunksThatWillBeNeeded.Contains(ChunkPart.Guid))
213         Переходит к следующей итерации — continue;
219       Если (!bExistenceCheckPassed)
221         Объявляет — const FString DiskFileName = FBuildPatchUtils::ResolveInstallationFileName(InstallationDirectory, PerFileSubdirectories, InstalledFileName);
223         Объявляет — int64 SizeOnDisk = 0;
224         Объявляет — bool bGotFileSizeSuccessfully = InFileSystem->GetFileSize(*DiskFileName, SizeOnDisk);
225         Объявляет — uint64 ExpectedSize = InstalledManifest->GetFileSize(InstalledFileName);
226         Если (bGotFileSizeSuccessfully && (uint64)SizeOnDisk == ExpectedSize)
229           Записывает в bExistenceCheckPassed значение true
231         Иначе
234           Выходит из ближайшего цикла или switch — break;
240       Объявляет — FChunkAssemblyInfo& ChunkAssemblyInfo = ChunkAssemblyInfos.FindOrAdd(ChunkPart.Guid);
241       Если (ChunkAssemblyInfo.SourceDetails.Num() == 0)
244         Объявляет — const FChunkInfo* ChunkInfoPtr = InstalledManifest->GetChunkInfo(ChunkPart.Guid);
245         Если (!ChunkInfoPtr)
247           Вызывает UE_LOGF(LogInstallChunkSource, Display, "Missing chunk info for guid: %ls", *LexToString(ChunkPart.Guid))
248           Переходит к следующей итерации — continue;
251         Если (ChunkPart.Offset == 0 && ChunkInfoPtr->DataSizeUncompressed == ChunkPart.Size)
255           Объявляет — FChunkSourceDetails NewInfo;
256           Записывает в NewInfo.InstalledFileManifest значение InstalledFileManifest
257           Записывает в NewInfo.OffsetInInstalledFile значение FileOffset
258           Записывает в NewInfo.OffsetInChunk значение ChunkPart.Offset
259           Записывает в NewInfo.SizeOfChunkPart значение ChunkPart.Size
260           Вызывает ChunkAssemblyInfo.SourceDetails.Add(NewInfo)
261           Записывает в ChunkAssemblyInfo.bComplete значение true
262           Операция — ChunksForFile++
263           Переходит к следующей итерации — continue;
269       Если (ChunkAssemblyInfo.bComplete)
272         Переходит к следующей итерации — continue;
275       Объявляет — FBlockStructure& PartialStructure = ChunkStructures.FindOrAdd(ChunkPart.Guid);
276       Вызывает PartialStructure.Add(ChunkPart.Offset, ChunkPart.Size, ESearchDir::FromEnd)
278       Если (ChunkStructures.Num() > MaxChunkStructures)
280         Записывает в MaxChunkStructures значение ChunkStructures.Num()
283       Объявляет — FChunkSourceDetails PartInfo;
284       Записывает в PartInfo.InstalledFileManifest значение InstalledFileManifest
285       Записывает в PartInfo.OffsetInInstalledFile значение FileOffset
286       Записывает в PartInfo.OffsetInChunk значение ChunkPart.Offset
287       Записывает в PartInfo.SizeOfChunkPart значение ChunkPart.Size
288       Вызывает ChunkAssemblyInfo.SourceDetails.Add(PartInfo)
290       Объявляет — const FChunkInfo* ChunkInfoPtr = InstalledManifest->GetChunkInfo(ChunkPart.Guid);
292       Если (PartialStructure.GetHead() == PartialStructure.GetTail() && PartialStructure.GetHead()->GetSize() == ChunkInfoPtr->DataSizeUncompressed)
296         Записывает в ChunkAssemblyInfo.bComplete значение true
297         Вызывает ChunkStructures.Remove(ChunkPart.Guid)
298         Операция — ChunksForFile++
302     Вызывает UE_CLOGF(ChunksForFile, LogInstallChunkSource, Verbose, "%ls produced %d chunks", *InstalledFileName, ChunksForFile)
306   Объявляет — uint32 IncompleteChunks = 0;
307   Объявляет — uint32 ChunksInAnotherSource = 0;
308   Объявляет — uint32 CompleteChunks = 0;
309   Перебор — for (TPair<FGuid, FChunkAssemblyInfo>& ChunkAssemblyPair : ChunkAssemblyInfos)
311     Если (!ChunkAssemblyPair.Value.bComplete)
313       Операция — IncompleteChunks++
315       Если (!bAllowLoadingAnyChunk)
317         Переходит к следующей итерации — continue;
321     Объявляет — TArray<FChunkSourceDetails>& ChunkSource = ChunkSources.FindOrAdd(ChunkAssemblyPair.Key);
322     Если (ChunkSource.Num())
324       Операция — ChunksInAnotherSource++
325       Переходит к следующей итерации — continue;
328     Записывает в ChunkSource значение MoveTemp(ChunkAssemblyPair.Value.SourceDetails)
329     Если (ChunkAssemblyPair.Value.bComplete)
331       Операция — CompleteChunks++
334     Вызывает AvailableInBuilds.Add(ChunkAssemblyPair.Key)
337   Вызывает UE_LOGF(LogInstallChunkSource, Verbose, "Got %u complete chunks, %u incomplete chunks, %u repeat chunks", CompleteChunks, IncompleteChunks, ChunksInAnotherSource)
338   Если (CompleteChunks)
340     Вызывает InstallationSources.Add(InstallationSourcePair)
345 Вызывает UE_LOGF(LogInstallChunkSource, Log, "Useful Sources:%d/%d. Available Chunks:%d/%d.", InstallationSources.Num(), InInstallationSources.Num(), AvailableInBuilds.Num(), ChunksThatWillBeNeeded.Num())
```

<a id="sym-1499877"></a>

## BuildPatchServices::FInstallChunkSource::~FInstallChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 348 · function

```
BuildPatchServices::FInstallChunkSource::~FInstallChunkSource()
```

AST · строки 348–351

```
349 Пустое тело функции.
```

<a id="sym-1499878"></a>

## BuildPatchServices::FInstallChunkSource::GetChunksForFile

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 353 · function

```
void BuildPatchServices::FInstallChunkSource::GetChunksForFile(const FString & InstallationDirectory,const FString & FileInManifest,TSet<FGuid> & OutChunks) const
```

AST · строки 353–388

```
355 Объявляет — const FFileManifest* FileManifest = nullptr;
356 Объявляет — FString NormalisedInstallDirectory = InstallationDirectory;
357 Вызывает FPaths::NormalizeDirectoryName(NormalisedInstallDirectory)
358 Перебор — for (const TPair<FString, FBuildPatchAppManifestRef>& Pair : InstallationSources)
360   Объявляет — FString NormaliasedInstallSourcePath = Pair.Key;
361   Вызывает FPaths::NormalizeDirectoryName(NormaliasedInstallSourcePath)
362   Если (FPaths::IsSamePath(NormalisedInstallDirectory, NormaliasedInstallSourcePath))
364     Записывает в FileManifest значение Pair.Value->GetFileManifest(FileInManifest)
365     Выходит из ближайшего цикла или switch — break;
368 Если (FileManifest != nullptr)
370   Перебор — for (const TPair<FGuid, TArray<FChunkSourceDetails>>& ChunkSource : ChunkSources)
372     Объявляет — bool bNeedsThisFile = false;
373     Перебор — for (const FChunkSourceDetails& Details : ChunkSource.Value)
375       Если (Details.InstalledFileManifest == FileManifest)
377         Записывает в bNeedsThisFile значение true
378         Выходит из ближайшего цикла или switch — break;
382     Если (bNeedsThisFile)
384       Вызывает OutChunks.Add(ChunkSource.Key)
```

<a id="sym-1499879"></a>

## BuildPatchServices::FInstallChunkSource::CreateRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 390 · function

```
IConstructorChunkSource::FRequestProcessFn BuildPatchServices::FInstallChunkSource::CreateRequest(const FGuid & DataId,FMutableMemoryView DestinationBuffer,void * UserPtr,FChunkRequestCompleteDelegate CompleteFn)
```

AST с фрагментами · строки 390–605

```
392 Объявляет — const FString* FoundInstallDirectory;
393 Объявляет — const FBuildPatchAppManifest* FoundInstallManifest;
394 Вызывает FindChunkLocation(DataId, &FoundInstallDirectory, &FoundInstallManifest)
395 Если (FoundInstallDirectory == nullptr || FoundInstallManifest == nullptr)
397   Вызывает CompleteFn.Execute(DataId, false, true, UserPtr)
398   Возвращает [](bool) {return;}
402 Возвращает [this, FoundInstallManifest, FoundInstallDirectory = *FoundInstallDirectory, DataId, DestinationBuffer, UserPtr, CompleteFn](bool bIsAborted) { ISpeedRecorder::FRecord ActivityRecord; ActivityRecord.CyclesStart = FStatsCollector::GetCycles(); InstallChunkSourceStat->OnLoadStarted(DataId); TRACE_CPUPROFILER_EVENT_SCOPE(InstallRead); if (bIsAborted) { ActivityRecord.CyclesEnd = ActivityRecord.CyclesStart; InstallChunkSourceStat->OnLoadComplete(DataId, IInstallChunkSourceStat::ELoadResult::Aborted, ActivityRecord); CompleteFn.Execute(DataId, true, false, UserPtr); return; } const TArray<FChunkSourceDetails>* ChunkSource = ChunkSources.Find(DataId); const FChunkInfo* ChunkInfoPtr = FoundInstallManifest->GetChunkInfo(DataId); if (!ChunkInfoPtr || !ChunkSource) { if (!ChunkSource) { UE_LOGF(LogInstallChunkSource, Error, "Chunk %ls not found in sources.", *DataId.ToString()); } else { UE_LOGF(LogInstallChunkSource, Error, "Chunk info for %ls not found in install manifest.", *DataId.ToString()); } ActivityRecord.CyclesEnd = FStatsCollector::GetCycles(); InstallChunkSourceStat->OnLoadComplete(DataId, IInstallChunkSourceStat::ELoadResult::MissingPartInfo, ActivityRecord); CompleteFn.Execute(DataId, false, true, UserPtr); return; } FBlockStructure ChunkBlocks; IInstallChunkSourceStat::ELoadResult Result = IInstallChunkSourceStat::ELoadResult::Success; bool bLoadedWholeChunk = false; for (int32 FileChunkPartsIdx = 0; FileChunkPartsIdx < ChunkSource->Num(); ++FileChunkPartsIdx) { if (bLoadedWholeChunk) { // The manifest gave us more chunk parts than we needed to generate the full chunk. This shouldn't happen,
					// and so conceptually is an error, but since we have all the data we can technically proceed.
					// This seems to happen with some regularity - need to understand why.
					//UE_LOGF(LogInstallChunkSource, Display, "Chunk %ls had more chunk sources than necessary to re-assemble", *WriteToString<40>(DataId));
					break;
				}
				const FChunkSourceDetails& FileChunkPart = ChunkSource->operator[](FileChunkPartsIdx);

				// Validate the chunk can load into the destination.
				uint32 ChunkEndLocation = FileChunkPart.OffsetInChunk + FileChunkPart.SizeOfChunkPart;
				if (ChunkEndLocation > DestinationBuffer.GetSize())
				{
					// The chunk metadata tried to assemble larger than the chunk itself - error
					UE_LOGF(LogInstallChunkSource, Error, "Chunk %ls assembled larger than the actual chunk size (chunk wanted end %u vs buffer size %llu", *WriteToString<40>(DataId), ChunkEndLocation, DestinationBuffer.GetSize());
					Result = IInstallChunkSourceStat::ELoadResult::InvalidChunkParts;
					break;
				}

				// We use the internal FArchive pointer so that we don't have to hold the file handle // lock over the read - the uniqueptr might move around, but the managed pointer will not. // We do know that our specific file won't get deleted until we are done, but it's possible that // multiple threads are here looking for the same file. FOpenedFile* OpenedFile = nullptr; { const FString DiskFileName = FBuildPatchUtils::ResolveInstallationFileName(FoundInstallDirectory, PerFileSubdirectories, FileChunkPart.InstalledFileManifest->Filename); OpenedFileHandlesLock.Lock(); TUniquePtr<FOpenedFile>* OpenedFilePtr = OpenedFileHandles.Find(DiskFileName); if (OpenedFilePtr == nullptr) { TRACE_CPUPROFILER_EVENT_SCOPE(Install_OpenSource); TUniquePtr<FArchive> NewReader = FileSystem->CreateFileReader(*DiskFileName); if (NewReader.IsValid()) { TUniquePtr<FOpenedFile> NewOpenedFile = MakeUnique<FOpenedFile>(MoveTemp(NewReader)); OpenedFileHandles.Add(DiskFileName, MoveTemp(NewOpenedFile)); OpenedFilePtr = OpenedFileHandles.Find(DiskFileName); } } if (OpenedFilePtr) { OpenedFile = OpenedFilePtr->Get(); } OpenedFileHandlesLock.Unlock(); } if (OpenedFile == nullptr) { UE_LOGF(LogInstallChunkSource, Error, "Failed to open: %ls on chunk %ls", *FileChunkPart.InstalledFileManifest->Filename, *LexToString(DataId)); Result = IInstallChunkSourceStat::ELoadResult::OpenFileFail; break; } { UE::TUniqueLock HandleLock(OpenedFile->FileHandleLock); TRACE_CPUPROFILER_EVENT_SCOPE(Install_Serialize); OpenedFile->FileHandle->Seek(FileChunkPart.OffsetInInstalledFile); OpenedFile->FileHandle->Serialize((uint8*)DestinationBuffer.GetData() + FileChunkPart.OffsetInChunk, FileChunkPart.SizeOfChunkPart); ActivityRecord.Size += FileChunkPart.SizeOfChunkPart; FBlockStructure NewChunk; NewChunk.Add(FileChunkPart.OffsetInChunk, FileChunkPart.SizeOfChunkPart); if (NewChunk.Intersect(ChunkBlocks).GetHead() != nullptr) { // This used to be allowed but in advance of multi threaded reading we want to make sure this // doesn't happen anymore (already shouldn't be...) OpenedFile->FileHandleLock.Unlock(); UE_LOGF(LogInstallChunkSource, Error, "Chunk %ls had overlapping chunk parts", *WriteToString<40>(DataId)); Result = IInstallChunkSourceStat::ELoadResult::InvalidChunkParts; break; } ChunkBlocks.Add(FileChunkPart.OffsetInChunk, FileChunkPart.SizeOfChunkPart); } // The expectation is that we get the full chunk only once we've assembled all of the parts
				// provided by the manifest, so the last iteration should set this to true. If it isn't the last // iteration, then we'll hit the faux-error case at the top of the loop.
				bLoadedWholeChunk = ChunkBlocks.GetHead() && ChunkBlocks.GetHead() == ChunkBlocks.GetTail() && ChunkBlocks.GetHead()->GetSize() == ChunkInfoPtr->DataSizeUncompressed;
			}

			// If we didn't have enough parts but we're allowing loading partial chunks, succeed the chunk
			// and zero fill what we didn't have. if (!bLoadedWholeChunk && Result == IInstallChunkSourceStat::ELoadResult::Success && bAllowLoadingAnyChunk) { FBlockStructure Remnants; Remnants.Add(0, ChunkInfoPtr->DataSizeUncompressed); Remnants.Remove(ChunkBlocks); const FBlockEntry* Entry = Remnants.GetHead(); while (Entry) { FMemory::Memset((uint8*)DestinationBuffer.GetData() + Entry->GetOffset(), 0, Entry->GetSize()); Entry = Entry->GetNext(); } bLoadedWholeChunk = true; } if (!bLoadedWholeChunk) { if (Result == IInstallChunkSourceStat::ELoadResult::Success) { // If we failed without hitting a different case, then we just didn't have enough parts.
					Result = IInstallChunkSourceStat::ELoadResult::InvalidChunkParts;
				}

				ActivityRecord.CyclesEnd = FStatsCollector::GetCycles();
				InstallChunkSourceStat->OnLoadComplete(DataId, IInstallChunkSourceStat::ELoadResult::MissingPartInfo, ActivityRecord);

				CompleteFn.Execute(DataId, false, !bLoadedWholeChunk, UserPtr);
				return;
			}

			// We set this here because it is used to compute the IO speeds, however we can't call OnLoadComplete because we don't know // the hash result yet. ActivityRecord.CyclesEnd = FStatsCollector::GetCycles(); // Check chunk hash. UE::Tasks::Launch(TEXT("Install_Hash"), [DataId, UserPtr, DestinationBuffer, FoundInstallManifest, CompleteFn, ActivityRecord, InstallChunkSourceStat=InstallChunkSourceStat]() { IInstallChunkSourceStat::ELoadResult Result = IInstallChunkSourceStat::ELoadResult::Success; { TRACE_CPUPROFILER_EVENT_SCOPE(InstallHash); FSHAHash ChunkShaHash; uint64 ChunkRollingHash = 0; if (FoundInstallManifest->GetChunkShaHash(DataId, ChunkShaHash)) { if (GetShaHashForDataSet(DestinationBuffer.GetData(), DestinationBuffer.GetSize()) != ChunkShaHash) { Result = IInstallChunkSourceStat::ELoadResult::HashCheckFailed; } } else if (FoundInstallManifest->GetChunkHash(DataId, ChunkRollingHash)) { if (FRollingHash::GetHashForDataSet((const uint8*)DestinationBuffer.GetData(), DestinationBuffer.GetSize()) != ChunkRollingHash) { Result = IInstallChunkSourceStat::ELoadResult::HashCheckFailed; } } else { Result = IInstallChunkSourceStat::ELoadResult::MissingHashInfo; } } InstallChunkSourceStat->OnLoadComplete( DataId, Result, ActivityRecord); CompleteFn.Execute(DataId, false, Result != IInstallChunkSourceStat::ELoadResult::Success, UserPtr); } ); }
```

<a id="sym-1499880"></a>

## BuildPatchServices::FInstallChunkSource::CreateRequest::__anon25c8e4980102

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 398 · function

```
BuildPatchServices::FInstallChunkSource::CreateRequest::__anon25c8e4980102(bool)
```

Лямбда AST · строки 398–398

```
398 Захват лямбды — []
398 Завершает вызов без значения
```

<a id="sym-1499881"></a>

## BuildPatchServices::FInstallChunkSource::CreateRequest::__anon25c8e4980202

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 403 · function

```
BuildPatchServices::FInstallChunkSource::CreateRequest::__anon25c8e4980202(bool bIsAborted)
```

Лямбда AST с фрагментами · строки 403–604

```
402 Захват лямбды — [this, FoundInstallManifest, FoundInstallDirectory = *FoundInstallDirectory, DataId, DestinationBuffer, UserPtr, CompleteFn]
404 Объявляет — ISpeedRecorder::FRecord ActivityRecord;
405 Записывает в ActivityRecord.CyclesStart значение FStatsCollector::GetCycles()
406 Вызывает InstallChunkSourceStat->OnLoadStarted(DataId)
408 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InstallRead)
409 Если (bIsAborted)
411   Записывает в ActivityRecord.CyclesEnd значение ActivityRecord.CyclesStart
412   Вызывает InstallChunkSourceStat->OnLoadComplete(DataId, IInstallChunkSourceStat::ELoadResult::Aborted, ActivityRecord)
414   Вызывает CompleteFn.Execute(DataId, true, false, UserPtr)
415   Завершает вызов без значения
418 Объявляет — const TArray<FChunkSourceDetails>* ChunkSource = ChunkSources.Find(DataId);
419 Объявляет — const FChunkInfo* ChunkInfoPtr = FoundInstallManifest->GetChunkInfo(DataId);
420 Если (!ChunkInfoPtr || !ChunkSource)
422   Если (!ChunkSource)
424     Вызывает UE_LOGF(LogInstallChunkSource, Error, "Chunk %ls not found in sources.", *DataId.ToString())
426   Иначе
428     Вызывает UE_LOGF(LogInstallChunkSource, Error, "Chunk info for %ls not found in install manifest.", *DataId.ToString())
430   Записывает в ActivityRecord.CyclesEnd значение FStatsCollector::GetCycles()
431   Вызывает InstallChunkSourceStat->OnLoadComplete(DataId, IInstallChunkSourceStat::ELoadResult::MissingPartInfo, ActivityRecord)
433   Вызывает CompleteFn.Execute(DataId, false, true, UserPtr)
434   Завершает вызов без значения
437 Объявляет — FBlockStructure ChunkBlocks;
439 Объявляет — IInstallChunkSourceStat::ELoadResult Result = IInstallChunkSourceStat::ELoadResult::Success;
441 Объявляет — bool bLoadedWholeChunk = false;
442 Цикл — for (int32 FileChunkPartsIdx = 0; FileChunkPartsIdx < ChunkSource->Num(); ++FileChunkPartsIdx)
444   Если (bLoadedWholeChunk)
450     Выходит из ближайшего цикла или switch — break;
452   Объявляет — const FChunkSourceDetails& FileChunkPart = ChunkSource->operator[](FileChunkPartsIdx);
455   Объявляет — uint32 ChunkEndLocation = FileChunkPart.OffsetInChunk + FileChunkPart.SizeOfChunkPart;
456   Если (ChunkEndLocation > DestinationBuffer.GetSize())
459     Вызывает UE_LOGF(LogInstallChunkSource, Error, "Chunk %ls assembled larger than the actual chunk size (chunk wanted end %u vs buffer size %llu", *WriteToString<40>(DataId), ChunkEndLocation, DestinationBuffer.GetSize())
460     Записывает в Result значение IInstallChunkSourceStat::ELoadResult::InvalidChunkParts
461     Выходит из ближайшего цикла или switch — break;
468   Объявляет — FOpenedFile* OpenedFile = nullptr;
470   Объявляет — const FString DiskFileName = FBuildPatchUtils::ResolveInstallationFileName(FoundInstallDirectory, PerFileSubdirectories, FileChunkPart.InstalledFileManifest->Filename);
471   Вызывает OpenedFileHandlesLock.Lock()
472   Объявляет — TUniquePtr<FOpenedFile>* OpenedFilePtr = OpenedFileHandles.Find(DiskFileName);
473   Если (OpenedFilePtr == nullptr)
475     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Install_OpenSource)
476     Объявляет — TUniquePtr<FArchive> NewReader = FileSystem->CreateFileReader(*DiskFileName);
477     Если (NewReader.IsValid())
479       Объявляет — TUniquePtr<FOpenedFile> NewOpenedFile = MakeUnique<FOpenedFile>(MoveTemp(NewReader));
481       Вызывает OpenedFileHandles.Add(DiskFileName, MoveTemp(NewOpenedFile))
482       Записывает в OpenedFilePtr значение OpenedFileHandles.Find(DiskFileName)
485   Если (OpenedFilePtr)
487     Записывает в OpenedFile значение OpenedFilePtr->Get()
489   Вызывает OpenedFileHandlesLock.Unlock()
492   Если (OpenedFile == nullptr)
494     Вызывает UE_LOGF(LogInstallChunkSource, Error, "Failed to open: %ls on chunk %ls", *FileChunkPart.InstalledFileManifest->Filename, *LexToString(DataId))
495     Записывает в Result значение IInstallChunkSourceStat::ELoadResult::OpenFileFail
496     Выходит из ближайшего цикла или switch — break;
500   Объявляет — UE::TUniqueLock HandleLock(OpenedFile->FileHandleLock);
502   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Install_Serialize)
504   Вызывает OpenedFile->FileHandle->Seek(FileChunkPart.OffsetInInstalledFile)
505   Вызывает OpenedFile->FileHandle->Serialize((uint8*)DestinationBuffer.GetData() + FileChunkPart.OffsetInChunk, FileChunkPart.SizeOfChunkPart)
507   Обновляет ActivityRecord.Size операцией += с FileChunkPart.SizeOfChunkPart
509   Объявляет — FBlockStructure NewChunk;
510   Вызывает NewChunk.Add(FileChunkPart.OffsetInChunk, FileChunkPart.SizeOfChunkPart)
511   Если (NewChunk.Intersect(ChunkBlocks).GetHead() != nullptr)
515     Вызывает OpenedFile->FileHandleLock.Unlock()
516     Вызывает UE_LOGF(LogInstallChunkSource, Error, "Chunk %ls had overlapping chunk parts", *WriteToString<40>(DataId))
517     Записывает в Result значение IInstallChunkSourceStat::ELoadResult::InvalidChunkParts
518     Выходит из ближайшего цикла или switch — break;
520   Вызывает ChunkBlocks.Add(FileChunkPart.OffsetInChunk, FileChunkPart.SizeOfChunkPart)
526   Записывает в bLoadedWholeChunk значение ChunkBlocks.GetHead() && ChunkBlocks.GetHead() == ChunkBlocks.GetTail() && ChunkBlocks.GetHead()->GetSize() == ChunkInfoPtr->DataSizeUncompressed
531 Если (!bLoadedWholeChunk && Result == IInstallChunkSourceStat::ELoadResult::Success && bAllowLoadingAnyChunk)
535   Объявляет — FBlockStructure Remnants;
536   Вызывает Remnants.Add(0, ChunkInfoPtr->DataSizeUncompressed)
537   Вызывает Remnants.Remove(ChunkBlocks)
539   Объявляет — const FBlockEntry* Entry = Remnants.GetHead();
540   Цикл с условием — while (Entry)
542     Вызывает FMemory::Memset((uint8*)DestinationBuffer.GetData() + Entry->GetOffset(), 0, Entry->GetSize())
543     Записывает в Entry значение Entry->GetNext()
545   Записывает в bLoadedWholeChunk значение true
548 Если (!bLoadedWholeChunk)
550   Если (Result == IInstallChunkSourceStat::ELoadResult::Success)
553     Записывает в Result значение IInstallChunkSourceStat::ELoadResult::InvalidChunkParts
556   Записывает в ActivityRecord.CyclesEnd значение FStatsCollector::GetCycles()
557   Вызывает InstallChunkSourceStat->OnLoadComplete(DataId, IInstallChunkSourceStat::ELoadResult::MissingPartInfo, ActivityRecord)
559   Вызывает CompleteFn.Execute(DataId, false, !bLoadedWholeChunk, UserPtr)
560   Завершает вызов без значения
565 Записывает в ActivityRecord.CyclesEnd значение FStatsCollector::GetCycles()
568 Вызывает UE::Tasks::Launch(TEXT("Install_Hash"), [DataId, UserPtr, DestinationBuffer, FoundInstallManifest, CompleteFn, ActivityRecord, InstallChunkSourceStat=InstallChunkSourceStat]() { IInstallChunkSourceStat::ELoadResult Result = IInstallChunkSourceStat::ELoadResult::Success; { TRACE_CPUPROFILER_EVENT_SCOPE(InstallHash); FSHAHash ChunkShaHash; uint64 ChunkRollingHash = 0; if (FoundInstallManifest->GetChunkShaHash(DataId, ChunkShaHash)) { if (GetShaHashForDataSet(DestinationBuffer.GetData(), DestinationBuffer.GetSize()) != ChunkShaHash) { Result = IInstallChunkSourceStat::ELoadResult::HashCheckFailed; } } else if (FoundInstallManifest->GetChunkHash(DataId, ChunkRollingHash)) { if (FRollingHash::GetHashForDataSet((const uint8*)DestinationBuffer.GetData(), DestinationBuffer.GetSize()) != ChunkRollingHash) { Result = IInstallChunkSourceStat::ELoadResult::HashCheckFailed; } } else { Result = IInstallChunkSourceStat::ELoadResult::MissingHashInfo; } } InstallChunkSourceStat->OnLoadComplete( DataId, Result, ActivityRecord); CompleteFn.Execute(DataId, false, Result != IInstallChunkSourceStat::ELoadResult::Success, UserPtr); } )
```

<a id="sym-1499882"></a>

## BuildPatchServices::FInstallChunkSource::CreateRequest::__anon25c8e4980202::__anon25c8e4980302

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 569 · function

```
BuildPatchServices::FInstallChunkSource::CreateRequest::__anon25c8e4980202::__anon25c8e4980302()
```

Лямбда AST · строки 569–602

```
568 Захват лямбды — [DataId, UserPtr, DestinationBuffer, FoundInstallManifest, CompleteFn, ActivityRecord, InstallChunkSourceStat=InstallChunkSourceStat]
570 Объявляет — IInstallChunkSourceStat::ELoadResult Result = IInstallChunkSourceStat::ELoadResult::Success;
572 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InstallHash)
573 Объявляет — FSHAHash ChunkShaHash;
574 Объявляет — uint64 ChunkRollingHash = 0;
576 Если (FoundInstallManifest->GetChunkShaHash(DataId, ChunkShaHash))
578   Если (GetShaHashForDataSet(DestinationBuffer.GetData(), DestinationBuffer.GetSize()) != ChunkShaHash)
580     Записывает в Result значение IInstallChunkSourceStat::ELoadResult::HashCheckFailed
583 Иначе
583   Если (FoundInstallManifest->GetChunkHash(DataId, ChunkRollingHash))
585     Если (FRollingHash::GetHashForDataSet((const uint8*)DestinationBuffer.GetData(), DestinationBuffer.GetSize()) != ChunkRollingHash)
587       Записывает в Result значение IInstallChunkSourceStat::ELoadResult::HashCheckFailed
590   Иначе
592     Записывает в Result значение IInstallChunkSourceStat::ELoadResult::MissingHashInfo
596 Вызывает InstallChunkSourceStat->OnLoadComplete( DataId, Result, ActivityRecord)
601 Вызывает CompleteFn.Execute(DataId, false, Result != IInstallChunkSourceStat::ELoadResult::Success, UserPtr)
```

<a id="sym-1499883"></a>

## BuildPatchServices::FInstallChunkSource::GetChunkUnavailableAt

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 607 · function

```
int32 BuildPatchServices::FInstallChunkSource::GetChunkUnavailableAt(const FGuid & DataId) const
```

AST · строки 607–641

```
609 Если (FileRetirementPositions.Num() == 0)
612   Возвращает TNumericLimits<int32>::Max()
615 Объявляет — const FString* FoundInstallDirectory;
616 Объявляет — const FBuildPatchAppManifest* FoundInstallManifest;
617 Вызывает FindChunkLocation(DataId, &FoundInstallDirectory, &FoundInstallManifest)
618 Если (FoundInstallDirectory == nullptr || FoundInstallManifest == nullptr)
620   Возвращает TNumericLimits<int32>::Max()
624 Объявляет — int32 ChunkUnavailableAt = TNumericLimits<int32>::Max();
626 Объявляет — const TArray<FChunkSourceDetails>* ChunkSource = ChunkSources.Find(DataId);
627 Если (ChunkSource)
629   Перебор — for (const FChunkSourceDetails& Part : *ChunkSource)
631     Объявляет — const int32* FirstIndexAfterFile = FileRetirementPositions.Find(Part.InstalledFileManifest->Filename);
632     Если (FirstIndexAfterFile && *FirstIndexAfterFile < ChunkUnavailableAt)
635       Записывает в ChunkUnavailableAt значение *FirstIndexAfterFile
640 Возвращает ChunkUnavailableAt
```

<a id="sym-1499884"></a>

## BuildPatchServices::FInstallChunkSource::FindChunkLocation

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 643 · function

```
void BuildPatchServices::FInstallChunkSource::FindChunkLocation(const FGuid & DataId,const FString ** FoundInstallDirectory,const FBuildPatchAppManifest ** FoundInstallManifest) const
```

AST · строки 643–658

```
645 Объявляет — uint64 ChunkHash;
646 Записывает в *FoundInstallDirectory значение nullptr
647 Записывает в *FoundInstallManifest значение nullptr
648 Перебор — for (const TPair<FString, FBuildPatchAppManifestRef>& Pair : InstallationSources)
651   Если (Pair.Value->GetChunkHash(DataId, ChunkHash))
653     Записывает в *FoundInstallDirectory значение &Pair.Key
654     Записывает в *FoundInstallManifest значение &Pair.Value.Get()
655     Завершает вызов без значения
```

<a id="sym-1499885"></a>

## BuildPatchServices::IConstructorInstallChunkSource::CreateInstallSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 660 · function

```
IConstructorInstallChunkSource * BuildPatchServices::IConstructorInstallChunkSource::CreateInstallSource(IFileSystem * FileSystem,IInstallChunkSourceStat * InstallChunkSourceStat,const TMultiMap<FString,FBuildPatchAppManifestRef> & InstallationSources,const TSet<FGuid> & ChunksThatWillBeNeeded,bool bAllowLoadingAnyChunk,const TMap<FString,FString> & PerFileSubdirectories)
```

AST · строки 660–664

```
663 Возвращает new FInstallChunkSource(FileSystem, InstallChunkSourceStat, InstallationSources, ChunksThatWillBeNeeded, bAllowLoadingAnyChunk, PerFileSubdirectories)
```

<a id="sym-1499886"></a>

## BuildPatchServices::ToString

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.cpp, строка 666 · function

```
const TCHAR * BuildPatchServices::ToString(const IInstallChunkSourceStat::ELoadResult & LoadResult)
```

AST · строки 666–687

```
668 Выбор ветви — switch(LoadResult)
670   Ветка IInstallChunkSourceStat::ELoadResult::Success
671     Возвращает TEXT("Success")
672   Ветка IInstallChunkSourceStat::ELoadResult::MissingHashInfo
673     Возвращает TEXT("MissingHashInfo")
674   Ветка IInstallChunkSourceStat::ELoadResult::MissingPartInfo
675     Возвращает TEXT("MissingPartInfo")
676   Ветка IInstallChunkSourceStat::ELoadResult::OpenFileFail
677     Возвращает TEXT("OpenFileFail")
678   Ветка IInstallChunkSourceStat::ELoadResult::HashCheckFailed
679     Возвращает TEXT("HashCheckFailed")
680   Ветка IInstallChunkSourceStat::ELoadResult::Aborted
681     Возвращает TEXT("Aborted")
682   Ветка IInstallChunkSourceStat::ELoadResult::InvalidChunkParts
683     Возвращает TEXT("InvalidChunkParts")
684   Ветка default
685     Возвращает TEXT("Unknown")
```

<a id="sym-1499887"></a>

## BuildPatchServices::IConstructorInstallChunkSource::~IConstructorInstallChunkSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.h, строка 27 · prototype

```
BuildPatchServices::IConstructorInstallChunkSource::~IConstructorInstallChunkSource()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499888"></a>

## BuildPatchServices::IConstructorInstallChunkSource::GetAvailableChunks

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.h, строка 30 · prototype

```
const TSet<FGuid> & BuildPatchServices::IConstructorInstallChunkSource::GetAvailableChunks() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499889"></a>

## BuildPatchServices::IConstructorInstallChunkSource::OnBeforeDeleteFile

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.h, строка 33 · prototype

```
void BuildPatchServices::IConstructorInstallChunkSource::OnBeforeDeleteFile(const FString & FilePath)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499890"></a>

## BuildPatchServices::IConstructorInstallChunkSource::GetChunksForFile

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.h, строка 37 · prototype

```
void BuildPatchServices::IConstructorInstallChunkSource::GetChunksForFile(const FString & InstallationDirectory,const FString & FilenameInManifest,TSet<FGuid> & OutChunks) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499891"></a>

## BuildPatchServices::IConstructorInstallChunkSource::EnumerateFilesForChunk

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.h, строка 40 · prototype

```
void BuildPatchServices::IConstructorInstallChunkSource::EnumerateFilesForChunk(const FGuid & DataId,TUniqueFunction<void (const FString & NormalizedInstallDirectory,const FString & NormalizedFileName)> && Callback) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499892"></a>

## BuildPatchServices::IConstructorInstallChunkSource::SetFileRetirementPositions

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.h, строка 44 · prototype

```
void BuildPatchServices::IConstructorInstallChunkSource::SetFileRetirementPositions(TMap<FString,int32> && FileRetirementPositions)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499893"></a>

## BuildPatchServices::IConstructorInstallChunkSource::CreateInstallSource

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.h, строка 50 · prototype

```
IConstructorInstallChunkSource * BuildPatchServices::IConstructorInstallChunkSource::CreateInstallSource(IFileSystem * FileSystem,IInstallChunkSourceStat * InstallChunkSourceStat,const TMultiMap<FString,FBuildPatchAppManifestRef> & InstallationSources,const TSet<FGuid> & ChunksThatWillBeNeeded,bool bAllowLoadingAnyChunk,const TMap<FString,FString> & InPerFileSubdirectories)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499885)

Комментарий исходника

```
InstallationSources is the install manifest for each installed app that we can pull from. This
is expected to be a single entry.
LONGTERM question -- how does this work during delta generation? It is expected that all apps
are installed and chunks are pulled from everything?
```

<a id="sym-1499894"></a>

## BuildPatchServices::IInstallChunkSourceStat::~IInstallChunkSourceStat

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.h, строка 96 · prototype

```
BuildPatchServices::IInstallChunkSourceStat::~IInstallChunkSourceStat()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499895"></a>

## BuildPatchServices::IInstallChunkSourceStat::OnBatchStarted

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.h, строка 103 · function

```
void BuildPatchServices::IInstallChunkSourceStat::OnBatchStarted(const TArray<FGuid> & ChunkIds)
```

Границы Ctags · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1499896"></a>

## BuildPatchServices::IInstallChunkSourceStat::OnLoadStarted

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.h, строка 109 · prototype

```
void BuildPatchServices::IInstallChunkSourceStat::OnLoadStarted(const FGuid & ChunkId)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499897"></a>

## BuildPatchServices::IInstallChunkSourceStat::OnLoadComplete

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.h, строка 117 · prototype

```
void BuildPatchServices::IInstallChunkSourceStat::OnLoadComplete(const FGuid & ChunkId,const ELoadResult & Result,const ISpeedRecorder::FRecord & Record)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499898"></a>

## BuildPatchServices::IInstallChunkSourceStat::OnAcceptedNewRequirements

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.h, строка 124 · function

```
void BuildPatchServices::IInstallChunkSourceStat::OnAcceptedNewRequirements(const TSet<FGuid> & ChunkIds)
```

Границы Ctags · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-1499899"></a>

## BuildPatchServices::ToString

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallChunkSource.h, строка 130 · prototype

```
const TCHAR * BuildPatchServices::ToString(const IInstallChunkSourceStat::ELoadResult & LoadResult)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499886)

Комментарий исходника

```
A ToString implementation for IInstallChunkSourceStat::ELoadResult.
```

<a id="sym-1499900"></a>

## BuildPatchServices::FAnalyticsEventInfo::FAnalyticsEventInfo

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 22 · prototype

```
BuildPatchServices::FAnalyticsEventInfo::FAnalyticsEventInfo(FString InEventName,TArray<FAnalyticsEventAttribute> InAttributes)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499901)

<a id="sym-1499901"></a>

## BuildPatchServices::FAnalyticsEventInfo::FAnalyticsEventInfo

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 31 · function

```
BuildPatchServices::FAnalyticsEventInfo::FAnalyticsEventInfo(FString InEventName,TArray<FAnalyticsEventAttribute> InAttributes)
```

AST · строки 31–35

```
32 Инициализирует — : EventName(MoveTemp(InEventName)) , Attributes(MoveTemp(InAttributes))
34 Пустое тело функции.
```

<a id="sym-1499902"></a>

## BuildPatchServices::FNullInstallerAnalytics::RecordChunkDownloadError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 42 · function

```
void BuildPatchServices::FNullInstallerAnalytics::RecordChunkDownloadError(const FString & ChunkUrl,int32 ResponseCode,const FString & ErrorString)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1499903"></a>

## BuildPatchServices::FNullInstallerAnalytics::RecordMissingDelta

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 43 · function

```
void BuildPatchServices::FNullInstallerAnalytics::RecordMissingDelta(const FString & DeltaUrl,const FString & BaseVersion,const FString & PatchVersion)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1499904"></a>

## BuildPatchServices::FNullInstallerAnalytics::RecordChunkDownloadAborted

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 44 · function

```
void BuildPatchServices::FNullInstallerAnalytics::RecordChunkDownloadAborted(const FString & ChunkUrl,double ChunkTime,double ChunkMean,double ChunkStd,double BreakingPoint)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1499905"></a>

## BuildPatchServices::FNullInstallerAnalytics::RecordChunkCacheError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 45 · function

```
void BuildPatchServices::FNullInstallerAnalytics::RecordChunkCacheError(const FGuid & ChunkGuid,const FString & Filename,int32 LastError,const FString & SystemName,const FString & ErrorString)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1499906"></a>

## BuildPatchServices::FNullInstallerAnalytics::RecordConstructionError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 46 · function

```
void BuildPatchServices::FNullInstallerAnalytics::RecordConstructionError(const FString & Filename,int32 LastError,const FString & ErrorString)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1499907"></a>

## BuildPatchServices::FNullInstallerAnalytics::RecordPrereqInstallationError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 47 · function

```
void BuildPatchServices::FNullInstallerAnalytics::RecordPrereqInstallationError(const FString & AppName,const FString & AppVersion,const FString & Filename,const FString & CommandLine,int32 ErrorCode,const FString & ErrorString)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1499908"></a>

## BuildPatchServices::FNullInstallerAnalytics::TrackRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 48 · function

```
void BuildPatchServices::FNullInstallerAnalytics::TrackRequest(const FHttpRequestPtr & Request)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1499909"></a>

## BuildPatchServices::FNullInstallerAnalytics::Flush

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 49 · function

```
void BuildPatchServices::FNullInstallerAnalytics::Flush()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1499910"></a>

## BuildPatchServices::FInstallerAnalytics::FInstallerAnalytics

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 57 · prototype

```
BuildPatchServices::FInstallerAnalytics::FInstallerAnalytics(IAnalyticsProvider * InAnalyticsProvider)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499922)

<a id="sym-1499911"></a>

## BuildPatchServices::FInstallerAnalytics::~FInstallerAnalytics

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 58 · prototype

```
BuildPatchServices::FInstallerAnalytics::~FInstallerAnalytics()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499923)

<a id="sym-1499912"></a>

## BuildPatchServices::FInstallerAnalytics::RecordChunkDownloadError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 61 · prototype

```
void BuildPatchServices::FInstallerAnalytics::RecordChunkDownloadError(const FString & ChunkUrl,int32 ResponseCode,const FString & ErrorString)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499924)

Комментарий исходника

```
IInstallerAnalytics interface begin.
```

<a id="sym-1499913"></a>

## BuildPatchServices::FInstallerAnalytics::RecordMissingDelta

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 62 · prototype

```
void BuildPatchServices::FInstallerAnalytics::RecordMissingDelta(const FString & DeltaUrl,const FString & BaseVersion,const FString & PatchVersion)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499925)

<a id="sym-1499914"></a>

## BuildPatchServices::FInstallerAnalytics::RecordChunkDownloadAborted

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 63 · prototype

```
void BuildPatchServices::FInstallerAnalytics::RecordChunkDownloadAborted(const FString & ChunkUrl,double ChunkTime,double ChunkMean,double ChunkStd,double BreakingPoint)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499926)

<a id="sym-1499915"></a>

## BuildPatchServices::FInstallerAnalytics::RecordChunkCacheError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 64 · prototype

```
void BuildPatchServices::FInstallerAnalytics::RecordChunkCacheError(const FGuid & ChunkGuid,const FString & Filename,int32 LastError,const FString & SystemName,const FString & ErrorString)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499927)

<a id="sym-1499916"></a>

## BuildPatchServices::FInstallerAnalytics::RecordConstructionError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 65 · prototype

```
void BuildPatchServices::FInstallerAnalytics::RecordConstructionError(const FString & Filename,int32 LastError,const FString & ErrorString)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499928)

<a id="sym-1499917"></a>

## BuildPatchServices::FInstallerAnalytics::RecordPrereqInstallationError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 66 · prototype

```
void BuildPatchServices::FInstallerAnalytics::RecordPrereqInstallationError(const FString & AppName,const FString & AppVersion,const FString & Filename,const FString & CommandLine,int32 ErrorCode,const FString & ErrorString)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499929)

<a id="sym-1499918"></a>

## BuildPatchServices::FInstallerAnalytics::TrackRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 67 · prototype

```
void BuildPatchServices::FInstallerAnalytics::TrackRequest(const FHttpRequestPtr & Request)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499930)

<a id="sym-1499919"></a>

## BuildPatchServices::FInstallerAnalytics::Flush

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 68 · prototype

```
void BuildPatchServices::FInstallerAnalytics::Flush()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499931)

<a id="sym-1499920"></a>

## BuildPatchServices::FInstallerAnalytics::QueueAnalyticsEvent

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 72 · prototype

```
void BuildPatchServices::FInstallerAnalytics::QueueAnalyticsEvent(FString EventName,TArray<FAnalyticsEventAttribute> Attributes)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499932)

<a id="sym-1499921"></a>

## BuildPatchServices::FInstallerAnalytics::Tick

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 73 · prototype

```
bool BuildPatchServices::FInstallerAnalytics::Tick(float Delta)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499933)

<a id="sym-1499922"></a>

## BuildPatchServices::FInstallerAnalytics::FInstallerAnalytics

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 85 · function

```
BuildPatchServices::FInstallerAnalytics::FInstallerAnalytics(IAnalyticsProvider * InAnalyticsProvider)
```

AST · строки 85–95

```
86 Инициализирует — : Analytics(InAnalyticsProvider) , DownloadErrors(0) , CacheErrors(0) , ConstructionErrors(0) , AnalyticsEventQueueCS() , AnalyticsEventQueue()
93 Вызывает check(Analytics)
94 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FInstallerAnalytics::Tick))
```

<a id="sym-1499923"></a>

## BuildPatchServices::FInstallerAnalytics::~FInstallerAnalytics

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 97 · function

```
BuildPatchServices::FInstallerAnalytics::~FInstallerAnalytics()
```

Передаёт управление FTSTicker::RemoveTicker с аргументами TickerHandle. Сам вызов записан как отдельная инструкция.

AST · строки 97–101

```
100 Вызывает FTSTicker::RemoveTicker(TickerHandle)
```

<a id="sym-1499924"></a>

## BuildPatchServices::FInstallerAnalytics::RecordChunkDownloadError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 103 · function

```
void BuildPatchServices::FInstallerAnalytics::RecordChunkDownloadError(const FString & ChunkUrl,int32 ResponseCode,const FString & ErrorString)
```

AST · строки 103–113

```
105 Если (DownloadErrors.Increment() <= ERROR_EVENT_SEND_LIMIT)
107   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
108   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ChunkURL"), ChunkUrl))
109   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ResponseCode"), ResponseCode))
110   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ErrorString"), ErrorString))
111   Вызывает QueueAnalyticsEvent(TEXT("Patcher.Error.Download"), MoveTemp(Attributes))
```

<a id="sym-1499925"></a>

## BuildPatchServices::FInstallerAnalytics::RecordMissingDelta

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 115 · function

```
void BuildPatchServices::FInstallerAnalytics::RecordMissingDelta(const FString & DeltaUrl,const FString & BaseVersion,const FString & PatchVersion)
```

AST · строки 115–122

```
117 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
118 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("DeltaUrl"), DeltaUrl))
119 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("BaseVersion"), BaseVersion))
120 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("PatchVersion"), PatchVersion))
121 Вызывает QueueAnalyticsEvent(TEXT("Patcher.Error.Delta"), MoveTemp(Attributes))
```

<a id="sym-1499926"></a>

## BuildPatchServices::FInstallerAnalytics::RecordChunkDownloadAborted

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 124 · function

```
void BuildPatchServices::FInstallerAnalytics::RecordChunkDownloadAborted(const FString & ChunkUrl,double ChunkTime,double ChunkMean,double ChunkStd,double BreakingPoint)
```

AST · строки 124–133

```
126 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
127 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ChunkURL"), ChunkUrl))
128 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ChunkTime"), ChunkTime))
129 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ChunkMean"), ChunkMean))
130 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ChunkStd"), ChunkStd))
131 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("BreakingPoint"), BreakingPoint))
132 Вызывает QueueAnalyticsEvent(TEXT("Patcher.Warning.ChunkAborted"), MoveTemp(Attributes))
```

<a id="sym-1499927"></a>

## BuildPatchServices::FInstallerAnalytics::RecordChunkCacheError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 135 · function

```
void BuildPatchServices::FInstallerAnalytics::RecordChunkCacheError(const FGuid & ChunkGuid,const FString & Filename,int32 LastError,const FString & SystemName,const FString & ErrorString)
```

AST · строки 135–147

```
137 Если (CacheErrors.Increment() <= ERROR_EVENT_SEND_LIMIT)
139   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
140   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ChunkGuid"), ChunkGuid.ToString()))
141   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Filename"), Filename))
142   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("LastError"), LastError))
143   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("SystemName"), SystemName))
144   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ErrorString"), ErrorString))
145   Вызывает QueueAnalyticsEvent(TEXT("Patcher.Error.Cache"), MoveTemp(Attributes))
```

<a id="sym-1499928"></a>

## BuildPatchServices::FInstallerAnalytics::RecordConstructionError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 149 · function

```
void BuildPatchServices::FInstallerAnalytics::RecordConstructionError(const FString & Filename,int32 LastError,const FString & ErrorString)
```

AST · строки 149–159

```
151 Если (ConstructionErrors.Increment() <= ERROR_EVENT_SEND_LIMIT)
153   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
154   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Filename"), Filename))
155   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("LastError"), LastError))
156   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ErrorString"), ErrorString))
157   Вызывает QueueAnalyticsEvent(TEXT("Patcher.Error.Construction"), MoveTemp(Attributes))
```

<a id="sym-1499929"></a>

## BuildPatchServices::FInstallerAnalytics::RecordPrereqInstallationError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 161 · function

```
void BuildPatchServices::FInstallerAnalytics::RecordPrereqInstallationError(const FString & AppName,const FString & AppVersion,const FString & Filename,const FString & CommandLine,int32 ErrorCode,const FString & ErrorString)
```

AST · строки 161–171

```
163 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
164 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("AppName"), AppName))
165 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("AppVersion"), AppVersion))
166 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Filename"), Filename))
167 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("CommandLine"), CommandLine))
168 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ReturnCode"), ErrorCode))
169 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ErrorString"), ErrorString))
170 Вызывает QueueAnalyticsEvent(TEXT("Patcher.Error.Prerequisites"), MoveTemp(Attributes))
```

<a id="sym-1499930"></a>

## BuildPatchServices::FInstallerAnalytics::TrackRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 173 · function

```
void BuildPatchServices::FInstallerAnalytics::TrackRequest(const FHttpRequestPtr & Request)
```

AST · строки 173–176

```
174 Пустое тело функции.
```

<a id="sym-1499931"></a>

## BuildPatchServices::FInstallerAnalytics::Flush

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 178 · function

```
void BuildPatchServices::FInstallerAnalytics::Flush()
```

AST · строки 178–192

```
180 Вызывает check(IsInGameThread())
181 Вызывает check(Analytics)
183 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FInstallerAnalytics_Tick)
186 Объявляет — FScopeLock ScopeLock(&AnalyticsEventQueueCS);
187 Перебор — for (FAnalyticsEventInfo& AnalyticsEvent : AnalyticsEventQueue)
189   Вызывает Analytics->RecordEvent(AnalyticsEvent.EventName, AnalyticsEvent.Attributes)
191 Вызывает AnalyticsEventQueue.Reset()
```

<a id="sym-1499932"></a>

## BuildPatchServices::FInstallerAnalytics::QueueAnalyticsEvent

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 194 · function

```
void BuildPatchServices::FInstallerAnalytics::QueueAnalyticsEvent(FString EventName,TArray<FAnalyticsEventAttribute> Attributes)
```

AST · строки 194–198

```
196 Объявляет — FScopeLock ScopeLock(&AnalyticsEventQueueCS);
197 Вызывает AnalyticsEventQueue.Emplace(MoveTemp(EventName), MoveTemp(Attributes))
```

<a id="sym-1499933"></a>

## BuildPatchServices::FInstallerAnalytics::Tick

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 200 · function

```
bool BuildPatchServices::FInstallerAnalytics::Tick(float Delta)
```

AST · строки 200–204

```
202 Вызывает Flush()
203 Возвращает true
```

<a id="sym-1499934"></a>

## BuildPatchServices::FInstallerAnalyticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.cpp, строка 206 · function

```
IInstallerAnalytics * BuildPatchServices::FInstallerAnalyticsFactory::Create(IAnalyticsProvider * AnalyticsProvider)
```

AST · строки 206–214

```
208 Если (AnalyticsProvider)
210   Возвращает new FInstallerAnalytics(AnalyticsProvider)
213 Возвращает new FNullInstallerAnalytics()
```

<a id="sym-1499935"></a>

## BuildPatchServices::IInstallerAnalytics::~IInstallerAnalytics

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.h, строка 19 · prototype

```
BuildPatchServices::IInstallerAnalytics::~IInstallerAnalytics()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499936"></a>

## BuildPatchServices::IInstallerAnalytics::RecordChunkDownloadError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.h, строка 34 · prototype

```
void BuildPatchServices::IInstallerAnalytics::RecordChunkDownloadError(const FString & ChunkUrl,int32 ResponseCode,const FString & ErrorString)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499937"></a>

## BuildPatchServices::IInstallerAnalytics::RecordMissingDelta

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.h, строка 48 · prototype

```
void BuildPatchServices::IInstallerAnalytics::RecordMissingDelta(const FString & DeltaUrl,const FString & BaseVersion,const FString & PatchVersion)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499938"></a>

## BuildPatchServices::IInstallerAnalytics::RecordChunkDownloadAborted

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.h, строка 65 · prototype

```
void BuildPatchServices::IInstallerAnalytics::RecordChunkDownloadAborted(const FString & ChunkUrl,double ChunkTime,double ChunkMean,double ChunkStd,double BreakingPoint)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499939"></a>

## BuildPatchServices::IInstallerAnalytics::RecordChunkCacheError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.h, строка 82 · prototype

```
void BuildPatchServices::IInstallerAnalytics::RecordChunkCacheError(const FGuid & ChunkGuid,const FString & Filename,int32 LastError,const FString & SystemName,const FString & ErrorString)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499940"></a>

## BuildPatchServices::IInstallerAnalytics::RecordConstructionError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.h, строка 97 · prototype

```
void BuildPatchServices::IInstallerAnalytics::RecordConstructionError(const FString & Filename,int32 LastError,const FString & ErrorString)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499941"></a>

## BuildPatchServices::IInstallerAnalytics::RecordPrereqInstallationError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.h, строка 115 · prototype

```
void BuildPatchServices::IInstallerAnalytics::RecordPrereqInstallationError(const FString & AppName,const FString & AppVersion,const FString & Filename,const FString & CommandLine,int32 ErrorCode,const FString & ErrorString)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499942"></a>

## BuildPatchServices::IInstallerAnalytics::TrackRequest

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.h, строка 139 · prototype

```
void BuildPatchServices::IInstallerAnalytics::TrackRequest(const FHttpRequestPtr & Request)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499943"></a>

## BuildPatchServices::IInstallerAnalytics::Flush

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.h, строка 144 · prototype

```
void BuildPatchServices::IInstallerAnalytics::Flush()
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499944"></a>

## BuildPatchServices::FInstallerAnalyticsFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerAnalytics.h, строка 158 · prototype

```
IInstallerAnalytics * BuildPatchServices::FInstallerAnalyticsFactory::Create(IAnalyticsProvider * AnalyticsProvider)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499934)

Комментарий исходника

```
Creates an instance of an installer analytics handler, for use by other classes which report the events.
@param AnalyticsProvider The analytics provider interface.
@return the new IInstallerAnalytics instance created.
```

<a id="sym-1499945"></a>

## BuildPatchServices::GetStandardErrorText

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 11 · function

```
FText BuildPatchServices::GetStandardErrorText(EBuildPatchInstallError ErrorType)
```

AST · строки 11–44

```
13 Выбор ветви — switch (ErrorType)
15   Ветка EBuildPatchInstallError::NoError
16     Возвращает NSLOCTEXT("BuildPatchInstallError", "BuildPatchInstallShortError_NoError", "The operation was successful.")
17   Ветка EBuildPatchInstallError::DownloadError
18     Возвращает NSLOCTEXT("BuildPatchInstallError", "BuildPatchInstallShortError_DownloadError", "Could not download patch data. Please check your internet connection, and try again.")
19   Ветка EBuildPatchInstallError::FileConstructionFail
20     Возвращает NSLOCTEXT("BuildPatchInstallError", "BuildPatchInstallShortError_FileConstructionFail", "A file corruption has occurred. Please try again.")
21   Ветка EBuildPatchInstallError::MoveFileToInstall
22     Возвращает NSLOCTEXT("BuildPatchInstallError", "BuildPatchInstallShortError_MoveFileToInstall", "A file access error has occurred. Please check your running processes.")
23   Ветка EBuildPatchInstallError::BuildVerifyFail
24     Возвращает NSLOCTEXT("BuildPatchInstallError", "BuildPatchInstallShortError_BuildCorrupt", "The installation is corrupt. Please contact support.")
25   Ветка EBuildPatchInstallError::ApplicationClosing
26     Возвращает NSLOCTEXT("BuildPatchInstallError", "BuildPatchInstallShortError_ApplicationClosing", "The application is closing.")
27   Ветка EBuildPatchInstallError::ApplicationError
28     Возвращает NSLOCTEXT("BuildPatchInstallError", "BuildPatchInstallShortError_ApplicationError", "Patching service could not start. Please contact support.")
29   Ветка EBuildPatchInstallError::UserCanceled
30     Возвращает NSLOCTEXT("BuildPatchInstallError", "BuildPatchInstallShortError_UserCanceled", "User cancelled.")
31   Ветка EBuildPatchInstallError::PrerequisiteError
32     Возвращает NSLOCTEXT("BuildPatchInstallError", "BuildPatchInstallShortError_PrerequisiteError", "The necessary prerequisites have failed to install. Please contact support.")
33   Ветка EBuildPatchInstallError::CustomUninstallActionError
34     Возвращает NSLOCTEXT("BuildPatchInstallError", "BuildPatchInstallShortError_UninstallCustomActionError", "The application's uninstall action has failed to execute. Please contact support.")
35   Ветка EBuildPatchInstallError::InitializationError
36     Возвращает NSLOCTEXT("BuildPatchInstallError", "BuildPatchInstallShortError_InitializationError", "The installer failed to initialize. Please contact support.")
37   Ветка EBuildPatchInstallError::PathLengthExceeded
38     Возвращает NSLOCTEXT("BuildPatchInstallError", "BuildPatchInstallShortError_PathLengthExceeded", "Maximum path length exceeded. Please specify a shorter install location.")
39   Ветка EBuildPatchInstallError::OutOfDiskSpace
40     Возвращает NSLOCTEXT("BuildPatchInstallError", "BuildPatchInstallShortError_OutOfDiskSpace", "Not enough disk space available. Please free up some disk space and try again.")
41   Ветка default
42     Возвращает NSLOCTEXT("BuildPatchInstallError", "BuildPatchInstallShortError_InvalidOrMax", "An unknown error ocurred. Please contact support.")
```

<a id="sym-1499946"></a>

## BuildPatchServices::GetDiskSpaceMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 46 · function

```
FText BuildPatchServices::GetDiskSpaceMessage(const FString & Location,uint64 RequiredBytes,uint64 AvailableBytes,const FNumberFormattingOptions * FormatOptions)
```

AST · строки 46–63

```
48 Ветка препроцессора — #if PLATFORM_DESKTOP
49   Объявляет — const FText OutOfDiskSpace(NSLOCTEXT("BuildPatchInstallError", "InstallDirectoryDiskSpace", "There is not enough space at {Location}\n{RequiredBytes} is required.\n{AvailableBytes} is available.\nYou need an additional {SpaceAdditional} to perform the installation."));
50   Ветка препроцессора — #else
51     Объявляет — const FText OutOfDiskSpace(NSLOCTEXT("BuildPatchInstallError", "InstallDirectoryDiskSpaceDevice", "There is not enough space on your device.\n{RequiredBytes} is required.\n{AvailableBytes} is available.\nYou need an additional {SpaceAdditional} to perform the installation."));
53 Объявляет — const FNumberFormattingOptions DefaultOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(2) .SetMaximumFractionalDigits(2);
56 Записывает в FormatOptions значение FormatOptions == nullptr ? &DefaultOptions : FormatOptions
57 Объявляет — FFormatNamedArguments Arguments;
58 Вызывает Arguments.Emplace(TEXT("Location"), FText::FromString(Location))
59 Вызывает Arguments.Emplace(TEXT("RequiredBytes"), FText::AsMemory(RequiredBytes, FormatOptions, nullptr, EMemoryUnitStandard::SI))
60 Вызывает Arguments.Emplace(TEXT("AvailableBytes"), FText::AsMemory(AvailableBytes, FormatOptions, nullptr, EMemoryUnitStandard::SI))
61 Вызывает Arguments.Emplace(TEXT("SpaceAdditional"), FText::AsMemory(RequiredBytes - AvailableBytes, FormatOptions, nullptr, EMemoryUnitStandard::SI))
62 Возвращает FText::Format(OutOfDiskSpace, Arguments)
```

<a id="sym-1499947"></a>

## BuildPatchServices::FInstallerError::FInstallerError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 69 · prototype

```
BuildPatchServices::FInstallerError::FInstallerError()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499959)

<a id="sym-1499948"></a>

## BuildPatchServices::FInstallerError::~FInstallerError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 70 · prototype

```
BuildPatchServices::FInstallerError::~FInstallerError()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499960)

<a id="sym-1499949"></a>

## BuildPatchServices::FInstallerError::HasError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 73 · prototype

```
bool BuildPatchServices::FInstallerError::HasError() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499961)

Комментарий исходника

```
IInstallerError interface begin.
```

<a id="sym-1499950"></a>

## BuildPatchServices::FInstallerError::IsCancelled

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 74 · prototype

```
bool BuildPatchServices::FInstallerError::IsCancelled() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499962)

<a id="sym-1499951"></a>

## BuildPatchServices::FInstallerError::CanRetry

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 75 · prototype

```
bool BuildPatchServices::FInstallerError::CanRetry() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499963)

<a id="sym-1499952"></a>

## BuildPatchServices::FInstallerError::GetErrorType

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 76 · prototype

```
EBuildPatchInstallError BuildPatchServices::FInstallerError::GetErrorType() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499964)

<a id="sym-1499953"></a>

## BuildPatchServices::FInstallerError::GetErrorCode

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 77 · prototype

```
FString BuildPatchServices::FInstallerError::GetErrorCode() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499965)

<a id="sym-1499954"></a>

## BuildPatchServices::FInstallerError::GetErrorText

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 78 · prototype

```
FText BuildPatchServices::FInstallerError::GetErrorText() const
```

[Разбор связанной реализации](symbols-1500.md#sym-1499966)

<a id="sym-1499955"></a>

## BuildPatchServices::FInstallerError::SetError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 79 · prototype

```
void BuildPatchServices::FInstallerError::SetError(EBuildPatchInstallError InErrorType,const TCHAR * InErrorSubType,uint32 InErrorCode,FText InErrorText)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499967)

<a id="sym-1499956"></a>

## BuildPatchServices::FInstallerError::RegisterForErrors

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 80 · prototype

```
int32 BuildPatchServices::FInstallerError::RegisterForErrors(FOnErrorDelegate Delegate)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499968)

<a id="sym-1499957"></a>

## BuildPatchServices::FInstallerError::UnregisterForErrors

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 81 · prototype

```
void BuildPatchServices::FInstallerError::UnregisterForErrors(int32 Handle)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499969)

<a id="sym-1499958"></a>

## BuildPatchServices::FInstallerError::ResetError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 82 · prototype

```
void BuildPatchServices::FInstallerError::ResetError(bool bPreserveCancelled)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499970)

<a id="sym-1499959"></a>

## BuildPatchServices::FInstallerError::FInstallerError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 94 · function

```
BuildPatchServices::FInstallerError::FInstallerError()
```

AST · строки 94–102

```
95 Инициализирует — : ThreadLockCs() , ErrorType(EBuildPatchInstallError::NoError) , ErrorCode(InstallErrorPrefixes::ErrorTypeStrings[static_cast<int32>(ErrorType)]) , ErrorText(GetStandardErrorText(ErrorType)) , DelegateCounter(0) , RegisteredDelegates()
101 Пустое тело функции.
```

<a id="sym-1499960"></a>

## BuildPatchServices::FInstallerError::~FInstallerError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 104 · function

```
BuildPatchServices::FInstallerError::~FInstallerError()
```

AST · строки 104–106

```
105 Пустое тело функции.
```

<a id="sym-1499961"></a>

## BuildPatchServices::FInstallerError::HasError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 108 · function

```
bool BuildPatchServices::FInstallerError::HasError() const
```

AST · строки 108–112

```
110 Объявляет — FScopeLock ScopeLock(&ThreadLockCs);
111 Возвращает ErrorType != EBuildPatchInstallError::NoError
```

<a id="sym-1499962"></a>

## BuildPatchServices::FInstallerError::IsCancelled

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 114 · function

```
bool BuildPatchServices::FInstallerError::IsCancelled() const
```

AST · строки 114–119

```
116 Объявляет — FScopeLock ScopeLock(&ThreadLockCs);
117 Возвращает ErrorType == EBuildPatchInstallError::UserCanceled || ErrorType == EBuildPatchInstallError::ApplicationClosing
```

<a id="sym-1499963"></a>

## BuildPatchServices::FInstallerError::CanRetry

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 121 · function

```
bool BuildPatchServices::FInstallerError::CanRetry() const
```

AST · строки 121–126

```
123 Объявляет — FScopeLock ScopeLock(&ThreadLockCs);
124 Возвращает ErrorType == EBuildPatchInstallError::FileConstructionFail || ErrorType == EBuildPatchInstallError::BuildVerifyFail
```

<a id="sym-1499964"></a>

## BuildPatchServices::FInstallerError::GetErrorType

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 128 · function

```
EBuildPatchInstallError BuildPatchServices::FInstallerError::GetErrorType() const
```

AST · строки 128–132

```
130 Объявляет — FScopeLock ScopeLock(&ThreadLockCs);
131 Возвращает ErrorType
```

<a id="sym-1499965"></a>

## BuildPatchServices::FInstallerError::GetErrorCode

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 134 · function

```
FString BuildPatchServices::FInstallerError::GetErrorCode() const
```

AST · строки 134–138

```
136 Объявляет — FScopeLock ScopeLock(&ThreadLockCs);
137 Возвращает ErrorCode
```

<a id="sym-1499966"></a>

## BuildPatchServices::FInstallerError::GetErrorText

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 140 · function

```
FText BuildPatchServices::FInstallerError::GetErrorText() const
```

AST · строки 140–144

```
142 Объявляет — FScopeLock ScopeLock(&ThreadLockCs);
143 Возвращает ErrorText
```

<a id="sym-1499967"></a>

## BuildPatchServices::FInstallerError::SetError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 146 · function

```
void BuildPatchServices::FInstallerError::SetError(EBuildPatchInstallError InErrorType,const TCHAR * InErrorSubType,uint32 InErrorCode,FText InErrorText)
```

AST · строки 146–173

```
149 Объявляет — TArray<FOnErrorDelegate> DelegatesToCall;
150 Вызывает ThreadLockCs.Lock()
151 Если (!HasError())
153   Записывает в ErrorType значение InErrorType
154   Записывает в ErrorCode значение InstallErrorPrefixes::ErrorTypeStrings[static_cast<int32>(InErrorType)]
155   Обновляет ErrorCode операцией += с InErrorSubType
156   Обновляет ErrorCode операцией += с (InErrorCode > 0) ? FString::Printf(TEXT("-%u"), InErrorCode): TEXT("")
157   Записывает в ErrorText значение InErrorText.IsEmpty() ? GetStandardErrorText(ErrorType) : MoveTemp(InErrorText)
158   Вызывает RegisteredDelegates.GenerateValueArray(DelegatesToCall)
159   Если (IsCancelled())
161     Вызывает UE_LOGF(LogBuildPatchServices, Log, "EBuildPatchInstallError::%ls %ls", LexToString(ErrorType), *ErrorCode)
163   Иначе
165     Вызывает UE_LOGF(LogBuildPatchServices, Error, "EBuildPatchInstallError::%ls %ls", LexToString(ErrorType), *ErrorCode)
168 Вызывает ThreadLockCs.Unlock()
169 Перебор — for (const FOnErrorDelegate& DelegateToCall : DelegatesToCall)
171   Вызывает DelegateToCall()
```

<a id="sym-1499968"></a>

## BuildPatchServices::FInstallerError::RegisterForErrors

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 175 · function

```
int32 BuildPatchServices::FInstallerError::RegisterForErrors(FOnErrorDelegate Delegate)
```

AST · строки 175–181

```
177 Объявляет — FScopeLock ScopeLock(&ThreadLockCs);
178 Объявляет — int32 Handle = DelegateCounter.Increment();
179 Вызывает RegisteredDelegates.Add(Handle, Delegate)
180 Возвращает Handle
```

<a id="sym-1499969"></a>

## BuildPatchServices::FInstallerError::UnregisterForErrors

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 183 · function

```
void BuildPatchServices::FInstallerError::UnregisterForErrors(int32 Handle)
```

AST · строки 183–187

```
185 Объявляет — FScopeLock ScopeLock(&ThreadLockCs);
186 Вызывает RegisteredDelegates.Remove(Handle)
```

<a id="sym-1499970"></a>

## BuildPatchServices::FInstallerError::ResetError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 189 · function

```
void BuildPatchServices::FInstallerError::ResetError(bool bPreserveCancelled)
```

AST · строки 189–199

```
191 Объявляет — FScopeLock ScopeLock(&ThreadLockCs);
192 Если (bPreserveCancelled && IsCancelled())
194   Завершает вызов без значения
196 Записывает в ErrorType значение EBuildPatchInstallError::NoError
197 Записывает в ErrorCode значение InstallErrorPrefixes::ErrorTypeStrings[static_cast<int32>(ErrorType)]
198 Записывает в ErrorText значение GetStandardErrorText(ErrorType)
```

<a id="sym-1499971"></a>

## BuildPatchServices::FInstallerErrorFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.cpp, строка 201 · function

```
IInstallerError * BuildPatchServices::FInstallerErrorFactory::Create()
```

AST · строки 201–204

```
203 Возвращает new FInstallerError()
```

<a id="sym-1499972"></a>

## BuildPatchServices::GetStandardErrorText

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.h, строка 141 · prototype

```
FText BuildPatchServices::GetStandardErrorText(EBuildPatchInstallError ErrorType)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499945)

Комментарий исходника

```
Get the standard error message for an error type.
@param ErrorType     The enum value for the error.
@return the displayable text for the error type.
```

<a id="sym-1499973"></a>

## BuildPatchServices::GetDiskSpaceMessage

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.h, строка 151 · prototype

```
FText BuildPatchServices::GetDiskSpaceMessage(const FString & Location,uint64 RequiredBytes,uint64 AvailableBytes,const FNumberFormattingOptions * FormatOptions=nullptr)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499946)

Комментарий исходника

```
Get the standard error message for for a disk space issue.
@param Location          The disk path requiring more space.
@param RequiredBytes     The number of bytes required for the installation.
@param AvailableBytes    The number of bytes available on the drive.
@param FormatOptions     Optionally override the default number formatting.
@return the displayable text for the out of space error.
```

<a id="sym-1499974"></a>

## BuildPatchServices::IInstallerError::~IInstallerError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.h, строка 162 · prototype

```
BuildPatchServices::IInstallerError::~IInstallerError()
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1499975"></a>

## BuildPatchServices::IInstallerError::HasError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.h, строка 168 · prototype

```
bool BuildPatchServices::IInstallerError::HasError() const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499976"></a>

## BuildPatchServices::IInstallerError::IsCancelled

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.h, строка 174 · prototype

```
bool BuildPatchServices::IInstallerError::IsCancelled() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499977"></a>

## BuildPatchServices::IInstallerError::CanRetry

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.h, строка 180 · prototype

```
bool BuildPatchServices::IInstallerError::CanRetry() const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499978"></a>

## BuildPatchServices::IInstallerError::GetErrorType

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.h, строка 186 · prototype

```
EBuildPatchInstallError BuildPatchServices::IInstallerError::GetErrorType() const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499979"></a>

## BuildPatchServices::IInstallerError::GetErrorCode

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.h, строка 192 · prototype

```
FString BuildPatchServices::IInstallerError::GetErrorCode() const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499980"></a>

## BuildPatchServices::IInstallerError::GetErrorText

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.h, строка 198 · prototype

```
FText BuildPatchServices::IInstallerError::GetErrorText() const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499981"></a>

## BuildPatchServices::IInstallerError::SetError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.h, строка 207 · prototype

```
void BuildPatchServices::IInstallerError::SetError(EBuildPatchInstallError ErrorType,const TCHAR * ErrorSubType,uint32 ErrorCode=0,FText ErrorText=FText::GetEmpty ())
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499982"></a>

## BuildPatchServices::IInstallerError::ResetError

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.h, строка 213 · prototype

```
void BuildPatchServices::IInstallerError::ResetError(bool bPreserveCancelled)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499983"></a>

## BuildPatchServices::IInstallerError::RegisterForErrors

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.h, строка 220 · prototype

```
int32 BuildPatchServices::IInstallerError::RegisterForErrors(FOnErrorDelegate Delegate)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499984"></a>

## BuildPatchServices::IInstallerError::UnregisterForErrors

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.h, строка 226 · prototype

```
void BuildPatchServices::IInstallerError::UnregisterForErrors(int32 Handle)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1499985"></a>

## BuildPatchServices::FInstallerErrorFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerError.h, строка 240 · prototype

```
IInstallerError * BuildPatchServices::FInstallerErrorFactory::Create()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499971)

Комментарий исходника

```
Creates an instance of an error class which should be shared between all systems created for the same installation.
@return the new IInstallerError instance created.
```

<a id="sym-1499986"></a>

## BuildPatchServices::ENUM_CLASS_FLAGS

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.cpp, строка 14 · prototype

```
BuildPatchServices::ENUM_CLASS_FLAGS(FBuildInstallerThread::EMsg)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1499987"></a>

## BuildPatchServices::FBuildInstallerThread::~FBuildInstallerThread

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.cpp, строка 16 · function

```
BuildPatchServices::FBuildInstallerThread::~FBuildInstallerThread()
```

AST · строки 16–26

```
18 Если (Thread != nullptr)
20   Операция — delete Thread
21   Записывает в Thread значение nullptr
24 Вызывает FPlatformProcess::ReturnSynchEventToPool(DoWorkEvent)
25 Записывает в DoWorkEvent значение nullptr
```

<a id="sym-1499988"></a>

## BuildPatchServices::FBuildInstallerThread::StartThread

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.cpp, строка 28 · function

```
bool BuildPatchServices::FBuildInstallerThread::StartThread(const TCHAR * DebugName)
```

AST · строки 28–37

```
31 Записывает в DoWorkEvent значение FPlatformProcess::GetSynchEventFromPool()
33 Записывает в Thread значение FForkProcessHelper::CreateForkableThread(this, DebugName, 0, TPri_Normal, FGenericPlatformAffinity::GetNoAffinityMask(), EThreadCreateFlags::None, true)
34 Вызывает check(Thread != nullptr)
36 Возвращает DoWorkEvent && Thread
```

<a id="sym-1499989"></a>

## BuildPatchServices::FBuildInstallerThread::RunTask

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.cpp, строка 39 · function

```
void BuildPatchServices::FBuildInstallerThread::RunTask(TUniqueFunction<void ()> InTask)
```

AST · строки 39–46

```
41 Вызывает check(InTask)
43 Вызывает MsgQueue.Enqueue(MoveTemp(InTask), EMsg::RunTask)
45 Вызывает DoWorkEvent->Trigger()
```

<a id="sym-1499990"></a>

## BuildPatchServices::FBuildInstallerThread::Run

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.cpp, строка 48 · function

```
uint32 BuildPatchServices::FBuildInstallerThread::Run()
```

AST · строки 48–73

```
50 Объявляет — bool bExit = false;
51 Цикл с условием — while (!bExit)
54   Вызывает DoWorkEvent->Wait()
56   Объявляет — FMsg Msg;
57   Цикл с условием — while (MsgQueue.Dequeue(Msg))
59     Если (EnumHasAnyFlags(Msg.Msg, EMsg::RunTask))
61       Вызывает check(!bExit)
62       Вызывает Msg.Task()
65     Если (EnumHasAnyFlags(Msg.Msg, EMsg::Exit))
67       Записывает в bExit значение true
72 Возвращает 0
```

<a id="sym-1499991"></a>

## BuildPatchServices::FBuildInstallerThread::Stop

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.cpp, строка 75 · function

```
void BuildPatchServices::FBuildInstallerThread::Stop()
```

AST · строки 75–80

```
77 Вызывает MsgQueue.Enqueue(nullptr, EMsg::Exit)
79 Вызывает DoWorkEvent->Trigger()
```

<a id="sym-1499992"></a>

## BuildPatchServices::FBuildInstallerSharedContext::CreateThreadInternal

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.cpp, строка 82 · function

```
IBuildInstallerThread * BuildPatchServices::FBuildInstallerSharedContext::CreateThreadInternal()
```

AST · строки 82–101

```
84 Объявляет — TStringBuilder<512> ThreadNameBuilder;
85 Вызывает ThreadNameBuilder.Appendf(TEXT("%s #%d"), DebugName, ThreadCount)
87 Вызывает UE_LOGF(LogBuildPatchServices, Display, "Creating thread %ls #%d", DebugName, ThreadCount)
89 Объявляет — FBuildInstallerThread* Thread = new FBuildInstallerThread();
90 Если (Thread->StartThread(ThreadNameBuilder.ToString()))
92   Операция — ++ThreadCount
94 Иначе
96   Операция — delete Thread
97   Записывает в Thread значение nullptr
100 Возвращает Thread
```

<a id="sym-1499993"></a>

## BuildPatchServices::FBuildInstallerSharedContext::PreallocateThreads

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.cpp, строка 103 · function

```
void BuildPatchServices::FBuildInstallerSharedContext::PreallocateThreads(uint32 NumThreads)
```

AST · строки 103–121

```
105 Если (NumThreads == 0)
107   Завершает вызов без значения
110 Объявляет — FScopeLock Lock(&ThreadFreeListCS);
111 Вызывает ThreadFreeList.Reserve(NumThreads)
112 Цикл — for (uint32 i = 0; i < NumThreads; ++i)
114   Если (IBuildInstallerThread* Thread = CreateThreadInternal())
116     Вызывает ThreadFreeList.Push(Thread)
120 Записывает в bWarnOnCreateThread значение true
```

<a id="sym-1499994"></a>

## BuildPatchServices::FBuildInstallerSharedContext::NumThreadsPerInstaller

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.cpp, строка 123 · function

```
uint32 BuildPatchServices::FBuildInstallerSharedContext::NumThreadsPerInstaller(bool bUseChunkDBs,bool bHasInstallSource) const
```

AST · строки 123–138

```
125 Объявляет — const uint32 NumInstallerMainThreads = 1;
126 Объявляет — const uint32 NumWriteThreads = 1;
128 Объявляет — const uint32 NumChunkDBThreads = bUseChunkDBs ? 1 : 0;
129 Объявляет — const uint32 NumInstallSourceThreads = bHasInstallSource ? 1 : 0;
131 Объявляет — const uint32 NumExpectedThreads = NumInstallerMainThreads + NumWriteThreads + NumInstallSourceThreads + NumChunkDBThreads;
137 Возвращает NumExpectedThreads
```

<a id="sym-1499995"></a>

## BuildPatchServices::FBuildInstallerSharedContext::~FBuildInstallerSharedContext

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.cpp, строка 140 · function

```
BuildPatchServices::FBuildInstallerSharedContext::~FBuildInstallerSharedContext()
```

AST · строки 140–165

```
142 Объявляет — FScopeLock Lock(&ThreadFreeListCS);
145 Если (ThreadFreeList.Num() != ThreadCount)
147   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Threads still allocated: Expected %d, Actual %u", ThreadFreeList.Num(), ThreadCount)
149   Вызывает checkf(false, TEXT("Threads still allocated: Expected %d, Actual %u"), ThreadFreeList.Num(), ThreadCount)
152 Перебор — for (IBuildInstallerThread* Thread : ThreadFreeList)
154   Объявляет — FBuildInstallerThread* ThreadActual = static_cast<FBuildInstallerThread*>(Thread);
155   Вызывает ThreadActual->Stop()
158 Перебор — for (IBuildInstallerThread* Thread : ThreadFreeList)
160   Объявляет — FBuildInstallerThread* ThreadActual = static_cast<FBuildInstallerThread*>(Thread);
161   Операция — delete ThreadActual
164 Вызывает ThreadFreeList.Empty()
```

<a id="sym-1499996"></a>

## BuildPatchServices::FBuildInstallerSharedContext::CreateThread

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.cpp, строка 167 · function

```
IBuildInstallerThread * BuildPatchServices::FBuildInstallerSharedContext::CreateThread()
```

AST · строки 167–183

```
169 Объявляет — IBuildInstallerThread* Thread = nullptr;
171 Объявляет — FScopeLock Lock(&ThreadFreeListCS);
172 Записывает в Thread значение ThreadFreeList.IsEmpty() ? nullptr : ThreadFreeList.Pop(EAllowShrinking::No)
175 Если (!Thread)
177   Вызывает UE_CLOGF(bWarnOnCreateThread, LogBuildPatchServices, Warning, "Allocating installer thread, free list exhausted, check PreallocateResources()")
178   Объявляет — FScopeLock Lock(&ThreadFreeListCS);
179   Записывает в Thread значение CreateThreadInternal()
182 Возвращает Thread
```

<a id="sym-1499997"></a>

## BuildPatchServices::FBuildInstallerSharedContext::ReleaseThread

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.cpp, строка 185 · function

```
void BuildPatchServices::FBuildInstallerSharedContext::ReleaseThread(IBuildInstallerThread * Thread)
```

AST · строки 185–193

```
187 Если (Thread)
189   Объявляет — FScopeLock Lock(&ThreadFreeListCS);
190   Вызывает check(!ThreadFreeList.Contains(Thread))
191   Вызывает ThreadFreeList.Push(Thread)
```

<a id="sym-1499998"></a>

## BuildPatchServices::FBuildInstallerSharedContextFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.cpp, строка 195 · function

```
IBuildInstallerSharedContextRef BuildPatchServices::FBuildInstallerSharedContextFactory::Create(const TCHAR * DebugName)
```

AST · строки 195–198

```
197 Возвращает MakeShared<FBuildInstallerSharedContext>(DebugName)
```

<a id="sym-1499999"></a>

## BuildPatchServices::FBuildInstallerThread::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.h, строка 24 · prototype

```
BuildPatchServices::FBuildInstallerThread::FRIEND_ENUM_CLASS_FLAGS(EMsg)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1500000"></a>

## BuildPatchServices::FBuildInstallerThread::FMsg::FMsg

Source/Runtime/Online/BuildPatchServices/Private/Installer/InstallerSharedContext.h, строка 28 · prototype

```
BuildPatchServices::FBuildInstallerThread::FMsg::FMsg()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

